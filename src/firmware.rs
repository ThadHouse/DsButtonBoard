use core::cell::{Cell, RefCell};

use embassy_futures::{
    join::{join, join5},
    select::{Either, select},
};
use embassy_rp::{
    Peri,
    adc::{Adc, Blocking, Channel, Config as AdcConfig},
    bind_interrupts,
    gpio::{AnyPin, Input, Level, Output, Pull},
    peripherals::{ADC, DMA_CH0, PIN_0, PIN_1, PIN_24, PIN_25, PIN_26, PIO0, USB},
    pio::{self, Pio},
    pio_programs::ws2812::{Grb, PioWs2812, PioWs2812Program},
    usb::{Driver as UsbDriver, InterruptHandler as UsbInterruptHandler},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Instant, Ticker, Timer};
use embassy_usb::{
    Builder, Config as UsbConfig, Handler as UsbHandler, UsbVersion,
    class::hid::{
        Config as HidConfig, HidBootProtocol, HidReaderWriter, HidSubclass, HidWriter, ReportId,
        RequestHandler, State as HidState,
    },
    control::OutResponse,
};
use smart_leds::RGB8;

use crate::{
    BUTTON_ASSIGNMENTS, BUTTON_INPUT_COUNT, REPORT_PERIOD_US, device_config,
    hid_output::control_output_report, player_slot_is_correct, rgb_channels, usb_serial_number,
};
use sinput_hid::{
    Buttons, ConnectionStatus, GamepadInput, Hooks, OutputCommand, OutputReportStatus, Power,
    Sinput,
    descriptors::{
        DEFAULT_PRODUCT_ID, DEFAULT_VENDOR_ID, HID_REPORT_DESCRIPTOR, OUTPUT_REPORT_ID,
        OUTPUT_REPORT_LEN,
    },
};

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => UsbInterruptHandler<USB>;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => embassy_rp::dma::InterruptHandler<DMA_CH0>;
});

const USB_PACKET_SIZE: usize = 64;

// WS2812B-V5/V6 receivers need more than 280 us of low time to latch.
// Also covers SK6812 variants. Delay after the driver's write (the 55 us
// built into that driver already outlasts this single 30 us pixel frame).
const RGB_RESET_GAP_US: u64 = 350;

static RGB_LED: Signal<CriticalSectionRawMutex, [u8; 3]> = Signal::new();

/// Board resources shared by the Pico and Pico 2 firmware entry points.
pub struct BoardPeripherals {
    pub usb: Peri<'static, USB>,
    pub pio: Peri<'static, PIO0>,
    pub dma: Peri<'static, DMA_CH0>,
    pub correct_slot_led: Peri<'static, PIN_0>,
    pub rgb_led: Peri<'static, PIN_1>,
    pub vbus_sense: Peri<'static, PIN_24>,
    pub watchdog_led: Peri<'static, PIN_25>,
    pub adc: Peri<'static, ADC>,
    pub left_trigger: Peri<'static, PIN_26>,
    // Pass additional ADC pins separately with their concrete pin types.
    pub buttons: [Peri<'static, AnyPin>; BUTTON_INPUT_COUNT],
}

struct Board<'d> {
    buttons: [Input<'d>; BUTTON_INPUT_COUNT],
    correct_slot_led: Output<'d>,
    adc: Adc<'d, Blocking>,
    left_trigger: Channel<'d>,
}

impl Hooks for Board<'_> {
    fn read_power(&mut self) -> Option<Power> {
        Some(Power {
            charge_percent: 100,
            connection_status: ConnectionStatus::PluggedNoBattery,
        })
    }

    fn read_input(&mut self) -> Option<GamepadInput> {
        let mut buttons = Buttons::default();
        for (input, button) in self.buttons.iter().zip(BUTTON_ASSIGNMENTS) {
            buttons.set(button, input.is_low());
        }

        // Triggers take the raw 12-bit reading. Center readings for added stick
        // axes as shown in the README's analog input example.
        let left_trigger = self.adc.blocking_read(&mut self.left_trigger).unwrap_or(0);
        Some(GamepadInput {
            buttons,
            left_trigger,
            ..GamepadInput::default()
        })
    }

    fn set_player_leds(&mut self, player_number: u8) {
        self.correct_slot_led
            .set_level(Level::from(player_slot_is_correct(player_number)));
    }

    fn set_joystick_rgb(&mut self, rgb: u32) {
        RGB_LED.signal(rgb_channels(rgb));
    }
}

struct Controller<'d> {
    // USB callbacks and report generation borrow the engine within a single task.
    sinput: RefCell<Sinput<Board<'d>>>,
    vbus_present: Cell<bool>,
    configured: Cell<bool>,
    session_ended: Signal<CriticalSectionRawMutex, ()>,
}

impl Controller<'_> {
    fn end_usb_session(&self) {
        self.configured.set(false);
        self.sinput.borrow_mut().reset_session();
        self.session_ended.signal(());
    }
}

struct OutputRequestHandler<'a, 'd> {
    controller: &'a Controller<'d>,
    on_control_pipe: bool,
}

struct UsbEventHandler<'a, 'd> {
    controller: &'a Controller<'d>,
}

impl UsbHandler for UsbEventHandler<'_, '_> {
    fn enabled(&mut self, enabled: bool) {
        if enabled {
            defmt::debug!("USB enabled");
        } else {
            self.controller.end_usb_session();
            defmt::debug!("USB disabled");
        }
    }

    fn reset(&mut self) {
        self.controller.end_usb_session();
        defmt::debug!("USB bus reset");
    }

    fn configured(&mut self, configured: bool) {
        if configured && self.controller.vbus_present.get() {
            self.controller.configured.set(true);
            defmt::info!("SINPUT USB configured");
        } else {
            self.controller.end_usb_session();
            defmt::info!("SINPUT USB configuration cleared");
        }
    }
}

fn make_usb_config(serial_number: &str) -> UsbConfig<'_> {
    let mut config = UsbConfig::new(DEFAULT_VENDOR_ID, DEFAULT_PRODUCT_ID);
    config.bcd_usb = UsbVersion::Two;
    config.device_class = 0;
    config.device_sub_class = 0;
    config.device_protocol = 0;
    config.device_release = 0x0210;
    config.max_packet_size_0 = 64;
    config.manufacturer = Some("FIRST");
    config.product = Some("Button Board");
    config.serial_number = Some(serial_number);
    config.composite_with_iads = false;
    config.max_power = 350;
    config
}

async fn run_watchdog_led(mut led: Output<'_>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_secs(5)).await;
        led.set_low();
        Timer::after(Duration::from_secs(1)).await;
    }
}

async fn run_input<'d>(
    controller: &Controller<'_>,
    mut writer: HidWriter<'d, UsbDriver<'d, USB>, USB_PACKET_SIZE>,
) {
    let period = Duration::from_micros(u64::from(REPORT_PERIOD_US));
    let mut ticker = Ticker::every(period);

    loop {
        ticker.next().await;
        if !controller.configured.get() {
            continue;
        }

        // Cancel a report still waiting to be written when its session ends.
        controller.session_ended.reset();
        let started = Instant::now();
        let report = controller.sinput.borrow_mut().generate_input_report();
        let result = select(controller.session_ended.wait(), writer.write(&report)).await;
        // USB polling can stop during suspend. Skip missed samples instead
        // of sending a burst of reports when polling resumes.
        if matches!(result, Either::First(())) || started.elapsed() >= period {
            ticker.reset();
        }
    }
}

impl RequestHandler for OutputRequestHandler<'_, '_> {
    fn set_report(&mut self, id: ReportId, data: &[u8]) -> OutResponse {
        if !matches!(id, ReportId::Out(OUTPUT_REPORT_ID)) || !self.controller.configured.get() {
            return OutResponse::Rejected;
        }

        let mut framed = [0; OUTPUT_REPORT_LEN];
        let report = if self.on_control_pipe {
            control_output_report(data, &mut framed)
        } else {
            (!data.is_empty()).then_some(data)
        };
        let Some(report) = report else {
            return OutResponse::Rejected;
        };

        let status = self
            .controller
            .sinput
            .borrow_mut()
            .handle_output_report(report);
        match status {
            Ok(OutputReportStatus::Handled(command)) => log_output_command(command),
            Ok(OutputReportStatus::Ignored) => {
                defmt::debug!("Ignored unknown SINPUT output report");
            }
            Err(error) => defmt::warn!(
                "Short SINPUT output command {=u8:x}: needed {=usize}, got {=usize}",
                error.command,
                error.needed,
                error.actual
            ),
        }
        OutResponse::Accepted
    }
}

/// Runs the board-independent Embassy USB and SINPUT application.
pub async fn run(hardware: BoardPeripherals, identity: [u8; 6]) {
    let serial_bytes = usb_serial_number(identity);
    let serial_number = core::str::from_utf8(&serial_bytes).unwrap_or("000000000000");

    let board = Board {
        buttons: hardware.buttons.map(|pin| Input::new(pin, Pull::Up)),
        correct_slot_led: Output::new(hardware.correct_slot_led, Level::Low),
        adc: Adc::new_blocking(hardware.adc, AdcConfig::default()),
        // Keep the trigger released when no potentiometer is wired.
        left_trigger: Channel::new_pin(hardware.left_trigger, Pull::Down),
    };
    let controller = Controller {
        sinput: RefCell::new(Sinput::new(device_config(identity), board)),
        vbus_present: Cell::new(false),
        configured: Cell::new(false),
        session_ended: Signal::new(),
    };

    let Pio {
        mut common, sm0, ..
    } = Pio::new(hardware.pio, Irqs);
    let ws2812_program = PioWs2812Program::new(&mut common);
    let mut ws2812 = PioWs2812::<_, 0, 1, Grb>::new(
        &mut common,
        sm0,
        hardware.dma,
        Irqs,
        hardware.rgb_led,
        &ws2812_program,
    );

    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    let mut msos_descriptor = [0; 256];
    let mut control_buffer = [0; USB_PACKET_SIZE];
    let mut hid_state = HidState::new();
    let mut usb_event_handler = UsbEventHandler {
        controller: &controller,
    };
    let mut control_output_handler = OutputRequestHandler {
        controller: &controller,
        on_control_pipe: true,
    };

    let mut builder = Builder::new(
        UsbDriver::new(hardware.usb, Irqs),
        make_usb_config(serial_number),
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut msos_descriptor,
        &mut control_buffer,
    );
    builder.handler(&mut usb_event_handler);
    let hid_config = HidConfig {
        report_descriptor: &HID_REPORT_DESCRIPTOR,
        request_handler: Some(&mut control_output_handler),
        poll_ms: 1,
        max_packet_size: 64,
        hid_subclass: HidSubclass::No,
        hid_boot_protocol: HidBootProtocol::None,
    };
    let hid = HidReaderWriter::<_, USB_PACKET_SIZE, USB_PACKET_SIZE>::new(
        &mut builder,
        &mut hid_state,
        hid_config,
    );
    let mut usb = builder.build();
    let (reader, writer) = hid.split();

    let vbus_fut = async {
        let mut vbus = Input::new(hardware.vbus_sense, Pull::None);
        loop {
            vbus.wait_for_high().await;
            controller.vbus_present.set(true);
            vbus.wait_for_low().await;
            // The RP USB driver does not report VBUS removal.
            controller.vbus_present.set(false);
            controller.end_usb_session();
        }
    };
    let usb_fut = join(vbus_fut, usb.run());
    let input_fut = run_input(&controller, writer);
    let output_fut = async {
        let mut endpoint_output_handler = OutputRequestHandler {
            controller: &controller,
            on_control_pipe: false,
        };
        reader.run(true, &mut endpoint_output_handler).await;
    };
    let rgb_fut = async {
        ws2812.write(&[RGB8::default()]).await;
        loop {
            Timer::after_micros(RGB_RESET_GAP_US).await;
            let [r, g, b] = RGB_LED.wait().await;
            ws2812.write(&[RGB8::new(r, g, b)]).await;
        }
    };
    let watchdog_fut = run_watchdog_led(Output::new(hardware.watchdog_led, Level::High));

    join5(usb_fut, input_fut, output_fut, rgb_fut, watchdog_fut).await;
}

fn log_output_command(command: OutputCommand) {
    match command {
        OutputCommand::Haptics => defmt::debug!("Applied SINPUT haptics command"),
        OutputCommand::Rumble => defmt::debug!("Applied SINPUT rumble command"),
        OutputCommand::FeaturesRequested => defmt::debug!("SINPUT features requested"),
        OutputCommand::PlayerLeds => defmt::debug!("Applied SINPUT player LED command"),
        OutputCommand::JoystickRgb => defmt::debug!("Applied SINPUT joystick RGB command"),
    }
}
