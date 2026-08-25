//! Minimal hooks and report-generation example.

use sinput_hid::{Button, Buttons, DeviceConfig, GamepadInput, Hooks, Sinput, StereoRumble};

#[derive(Default)]
struct Board {
    last_rumble: StereoRumble,
}

impl Hooks for Board {
    fn read_input(&mut self) -> Option<GamepadInput> {
        Some(GamepadInput {
            buttons: Buttons::default().with(Button::South, true),
            ..GamepadInput::default()
        })
    }

    fn set_rumble(&mut self, rumble: StereoRumble) {
        self.last_rumble = rumble;
    }
}

fn main() {
    let mut sinput = Sinput::new(DeviceConfig::default(), Board::default());

    let report = sinput.generate_input_report();
    assert_eq!(report[0], 0x01);

    sinput
        .handle_output_report(&[0x03, 0x01, 0x02, 80, 0, 40, 0])
        .expect("complete output report");
    assert_eq!(sinput.hooks().last_rumble.left.amplitude, 80);
}
