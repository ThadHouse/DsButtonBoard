# sinput-hid

A dependency-free, no_std Rust implementation of
[HandHeldLegend/SINPUT-LIB-HID](https://github.com/HandHeldLegend/SINPUT-LIB-HID).
It provides the same 64-byte HID input reports, feature-discovery response,
host output commands, trigger and joystick scaling, input caching, and USB/HID
descriptor bytes as the upstream C library.

The transport remains yours. Use the report descriptor with a USB HID,
Bluetooth Classic HID, or HID-over-GATT implementation, send reports returned
by this crate, and forward host output reports back into it.

## Why the hook API is different

The C library uses weak sinput_api_hook_* symbols for hardware integration.
Rust does not provide a portable equivalent. This crate uses a Hooks trait
instead:

- Every method has a no-op or no-new-data default.
- A board implements only the inputs and outputs it supports.
- Hooks can own driver state without globals.
- Sinput<H> statically dispatches callbacks and does not allocate.
- Mutable access prevents concurrent protocol calls in safe Rust.

## Quick start

~~~rust
use sinput_hid::{
    Button, Buttons, DeviceConfig, GamepadInput, Hooks, Sinput, StereoRumble,
};

struct Board {
    rumble: StereoRumble,
}

impl Hooks for Board {
    fn read_input(&mut self) -> Option<GamepadInput> {
        Some(GamepadInput {
            buttons: Buttons::default().with(Button::South, true),
            ..GamepadInput::default()
        })
    }

    fn set_rumble(&mut self, rumble: StereoRumble) {
        self.rumble = rumble;
    }
}

let config = DeviceConfig::default();
let board = Board {
    rumble: StereoRumble::default(),
};
let mut sinput = Sinput::new(config, board);

// Send this unchanged over the HID interrupt-IN path.
let input_report: [u8; 64] = sinput.generate_input_report();
assert_eq!(input_report[0], 0x01);

// Forward complete host output reports, including report ID 0x03.
let _ = sinput.handle_output_report(&[0x03, 0x01, 0x02, 80, 0, 40, 0]);
~~~

See [IMPLEMENTATION.md](IMPLEMENTATION.md) for transport wiring, report
layouts, callback semantics, and command lengths.

## Descriptors

The descriptors module exposes:

- DEVICE_DESCRIPTOR
- HID_REPORT_DESCRIPTOR
- CONFIGURATION_DESCRIPTOR
- DEFAULT_VENDOR_ID and DEFAULT_PRODUCT_ID

USB string descriptors are intentionally not included. The USB integration
must serve manufacturer, product, and serial strings at indices 1, 2, and 3.
Bluetooth integrations should expose the analogous device/service name.

## Compatibility and deliberate safety differences

Wire encoding is explicitly little-endian and matches the upstream C source.
Unknown report IDs, commands, and haptic types are ignored. Unlike the C
implementation, recognized commands return OutputReportError when their
payload is too short, preventing an out-of-bounds read.

The crate keeps the upstream feature behavior where touchpad capabilities are
advertised only when the left touchpad is present.

## License

MIT-0, matching the upstream project. See [LICENSE](LICENSE).

