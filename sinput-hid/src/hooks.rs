use crate::{GamepadInput, Motion, Power, StereoHaptics, StereoRumble, Touchpads};

/// Board-specific input providers and output callbacks.
///
/// This is the Rust replacement for the upstream library's weak
/// `sinput_api_hook_*` symbols. All methods default to no data or no action.
/// Implementations may therefore override only the capabilities they expose.
pub trait Hooks {
    /// Returns a fresh power sample, or `None` to keep the previous sample.
    fn read_power(&mut self) -> Option<Power> {
        None
    }

    /// Returns fresh buttons, sticks, and triggers, or `None` to keep the
    /// complete previous gamepad sample.
    fn read_input(&mut self) -> Option<GamepadInput> {
        None
    }

    /// Returns a fresh motion sample, or `None` to keep the previous sample.
    fn read_motion(&mut self) -> Option<Motion> {
        None
    }

    /// Returns fresh touchpad samples, or `None` to keep the previous samples.
    fn read_touchpads(&mut self) -> Option<Touchpads> {
        None
    }

    /// Handles host-requested classic ERM rumble.
    fn set_rumble(&mut self, _rumble: StereoRumble) {}

    /// Handles host-requested dual-frequency haptics.
    fn set_haptics(&mut self, _haptics: StereoHaptics) {}

    /// Handles a host-requested player LED value.
    fn set_player_leds(&mut self, _player_number: u8) {}

    /// Handles a host-requested packed 32-bit joystick RGB value.
    fn set_joystick_rgb(&mut self, _rgb: u32) {}
}

impl Hooks for () {}

impl<H: Hooks + ?Sized> Hooks for &mut H {
    fn read_power(&mut self) -> Option<Power> {
        (**self).read_power()
    }

    fn read_input(&mut self) -> Option<GamepadInput> {
        (**self).read_input()
    }

    fn read_motion(&mut self) -> Option<Motion> {
        (**self).read_motion()
    }

    fn read_touchpads(&mut self) -> Option<Touchpads> {
        (**self).read_touchpads()
    }

    fn set_rumble(&mut self, rumble: StereoRumble) {
        (**self).set_rumble(rumble);
    }

    fn set_haptics(&mut self, haptics: StereoHaptics) {
        (**self).set_haptics(haptics);
    }

    fn set_player_leds(&mut self, player_number: u8) {
        (**self).set_player_leds(player_number);
    }

    fn set_joystick_rgb(&mut self, rgb: u32) {
        (**self).set_joystick_rgb(rgb);
    }
}
