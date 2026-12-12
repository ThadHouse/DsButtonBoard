#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use panic_probe as _;
use pico_controller::{
    controller_identity,
    firmware::{self, BoardPeripherals},
    usb_serial_number,
};

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(spawner: Spawner) {
    let _ = spawner;
    let peripherals = embassy_rp::init(embassy_rp::config::Config::default());

    let chip_id = embassy_rp::otp::get_chipid().unwrap_or(0);
    defmt::info!("Button Board starting; RP2350 chip ID {=u64:x}", chip_id);
    let identity = controller_identity(chip_id);
    let serial = usb_serial_number(identity);
    defmt::debug!("USB serial number: {=[u8]:a}", serial);

    let hardware = BoardPeripherals {
        usb: peripherals.USB,
        pio: peripherals.PIO0,
        dma: peripherals.DMA_CH0,
        correct_slot_led: peripherals.PIN_0,
        wrong_slot_led: peripherals.PIN_1,
        rgb_led: peripherals.PIN_2,
        watchdog_led: peripherals.PIN_25,
        buttons: [
            peripherals.PIN_3.into(),
            peripherals.PIN_4.into(),
            peripherals.PIN_5.into(),
            peripherals.PIN_6.into(),
            peripherals.PIN_7.into(),
            peripherals.PIN_8.into(),
            peripherals.PIN_9.into(),
            peripherals.PIN_10.into(),
            peripherals.PIN_11.into(),
            peripherals.PIN_12.into(),
            peripherals.PIN_13.into(),
            peripherals.PIN_14.into(),
            peripherals.PIN_15.into(),
            peripherals.PIN_16.into(),
            peripherals.PIN_17.into(),
            peripherals.PIN_18.into(),
            peripherals.PIN_19.into(),
            peripherals.PIN_20.into(),
            peripherals.PIN_21.into(),
            peripherals.PIN_22.into(),
            peripherals.PIN_26.into(),
            peripherals.PIN_27.into(),
            // For the README's analog example, move GP28 out of this list and
            // pass peripherals.PIN_28 and peripherals.ADC to the shared firmware.
            peripherals.PIN_28.into(),
        ],
    };

    firmware::run(hardware, identity).await;
}
