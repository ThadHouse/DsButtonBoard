#![no_std]

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod firmware;

#[cfg(any(test, all(target_arch = "arm", target_os = "none")))]
mod hid_output;

use sinput_hid::{
    Button, ButtonCapabilities, DeviceConfig, FaceButtonStyle, GamepadFormat, GamepadType,
    JoystickCapabilities, LedCapabilities, MotionCapabilities, TouchpadCapabilities,
    TriggerCapabilities,
};

/// SINPUT input-report cadence for the button board.
pub const REPORT_PERIOD_US: u16 = 8_000;

/// Zero-based Driver Station slot for the correct-slot LED.
///
/// Slot 0 is the first slot, slot 1 is the second, and so on.
pub const CORRECT_PLAYER_SLOT: u8 = 2;

/// Number of active-low button inputs exposed on the Pico headers.
///
/// If you move a pin to ADC, reduce this count, remove its entry from
/// `BUTTON_ASSIGNMENTS`, and clear its button capability in `device_config`.
pub const BUTTON_INPUT_COUNT: usize = 23;

/// SINPUT controls assigned, in order, to GP2-GP22, GP27, and GP28.
///
/// D-pad controls are intentionally absent so none of the physical inputs are
/// converted into an SDL POV/hat direction.
pub const BUTTON_ASSIGNMENTS: [Button; BUTTON_INPUT_COUNT] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftStick,
    Button::RightStick,
    Button::LeftBumper,
    Button::RightBumper,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftUpperGrip,
    Button::RightUpperGrip,
    Button::Start,
    Button::Select,
    Button::Guide,
    Button::Share,
    Button::LeftLowerGrip,
    Button::RightLowerGrip,
    Button::LeftTouchpad,
    Button::RightTouchpad,
    Button::Power,
    Button::Misc1,
    Button::Misc2,
];

/// Reports whether a SINPUT player number matches this board's configured slot.
///
/// SDL sends the zero-based slot plus one and uses zero for an unassigned board.
#[must_use]
pub const fn player_slot_is_correct(player_number: u8) -> bool {
    matches!(player_number.checked_sub(1), Some(slot) if slot == CORRECT_PLAYER_SLOT)
}

/// Extracts red, green, and blue bytes from a packed SINPUT RGB command.
#[must_use]
pub const fn rgb_channels(rgb: u32) -> [u8; 3] {
    let bytes = rgb.to_le_bytes();
    [bytes[0], bytes[1], bytes[2]]
}

/// Creates the capabilities advertised by this controller firmware.
#[must_use]
pub fn device_config(mac_address: [u8; 6]) -> DeviceConfig {
    DeviceConfig {
        polling_rate_us: REPORT_PERIOD_US,
        mac_address,
        buttons: ButtonCapabilities {
            face: true,
            dpad: false,
            bumpers: true,
            triggers: true,
            upper_grips: true,
            lower_grips: true,
            start_select: true,
            home: true,
            share: true,
            power: true,
            misc1: true,
            misc2: true,
            misc3: false,
        },
        touchpads: TouchpadCapabilities {
            left: true,
            right: true,
        },
        motion: MotionCapabilities::default(),
        joysticks: JoystickCapabilities {
            // These flags advertise both the axes and stick-click buttons.
            left: true,
            right: true,
        },
        triggers: TriggerCapabilities {
            left: true,
            right: false,
        },
        rumble: false,
        leds: LedCapabilities {
            player: true,
            joystick_rgb: true,
        },
        gamepad_format: GamepadFormat::Joypad,
        gamepad_type: GamepadType::Standard,
        face_button_style: FaceButtonStyle::Abxy,
        sub_product: 0x1F, // 0x1F to show in DS as a joystick, 0x00 to show in DS as a gamepad
    }
}

/// Derives a stable 48-bit controller identity from a board-specific 64-bit ID.
#[must_use]
pub fn controller_identity(chip_id: u64) -> [u8; 6] {
    let bytes = chip_id.to_be_bytes();
    [bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]]
}

/// Formats the controller identity as the twelve-character USB serial number.
#[must_use]
pub fn usb_serial_number(identity: [u8; 6]) -> [u8; 12] {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";

    let mut serial = [0_u8; 12];
    let mut index = 0;
    while index < identity.len() {
        serial[index * 2] = HEX[(identity[index] >> 4) as usize];
        serial[index * 2 + 1] = HEX[(identity[index] & 0x0f) as usize];
        index += 1;
    }
    serial
}

#[cfg(test)]
mod tests {
    use super::{
        BUTTON_ASSIGNMENTS, CORRECT_PLAYER_SLOT, controller_identity, device_config,
        player_slot_is_correct, rgb_channels, usb_serial_number,
    };
    use sinput_hid::{Button, FaceButtonStyle, GamepadType};

    #[test]
    fn config_matches_advertised_capabilities() {
        let config = device_config([1, 2, 3, 4, 5, 6]);

        assert_eq!(config.polling_rate_us, 8_000);
        assert_eq!(config.mac_address, [1, 2, 3, 4, 5, 6]);
        assert!(config.buttons.face);
        assert!(!config.buttons.dpad);
        assert!(config.buttons.misc1 && config.buttons.misc2);
        assert!(config.joysticks.left && config.joysticks.right);
        assert!(config.triggers.left && !config.triggers.right);
        assert!(!config.rumble);
        assert!(config.leds.player && config.leds.joystick_rgb);
        assert_eq!(config.gamepad_type, GamepadType::Standard);
        assert_eq!(config.face_button_style, FaceButtonStyle::Abxy);
        assert_eq!(config.sub_product, 0x1f);
    }

    #[test]
    fn identity_and_serial_are_stable() {
        let identity = controller_identity(0x0011_2233_4455_6677);

        assert_eq!(identity, [0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);
        assert_eq!(usb_serial_number(identity), *b"223344556677");
    }

    #[test]
    fn physical_inputs_avoid_dpad_bits() {
        assert_eq!(BUTTON_ASSIGNMENTS.len(), 23);
        for button in BUTTON_ASSIGNMENTS {
            assert!(!matches!(
                button,
                Button::DpadUp | Button::DpadDown | Button::DpadLeft | Button::DpadRight
            ));
        }
    }

    #[test]
    fn output_command_helpers_match_wire_encoding() {
        assert!(!player_slot_is_correct(0));
        for slot in 0..u8::MAX {
            assert_eq!(
                player_slot_is_correct(slot + 1),
                slot == CORRECT_PLAYER_SLOT
            );
        }
        assert_eq!(rgb_channels(0x00_33_22_11), [0x11, 0x22, 0x33]);
    }
}
