/// A digital control's bit position in the four-byte SINPUT button field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Button {
    /// South face button.
    South = 0,
    /// East face button.
    East = 1,
    /// West face button.
    West = 2,
    /// North face button.
    North = 3,
    /// D-pad up.
    DpadUp = 4,
    /// D-pad down.
    DpadDown = 5,
    /// D-pad left.
    DpadLeft = 6,
    /// D-pad right.
    DpadRight = 7,
    /// Left stick click.
    LeftStick = 8,
    /// Right stick click.
    RightStick = 9,
    /// Left bumper.
    LeftBumper = 10,
    /// Right bumper.
    RightBumper = 11,
    /// Left digital trigger.
    LeftTrigger = 12,
    /// Right digital trigger.
    RightTrigger = 13,
    /// Left upper grip.
    LeftUpperGrip = 14,
    /// Right upper grip.
    RightUpperGrip = 15,
    /// Start button.
    Start = 16,
    /// Select button.
    Select = 17,
    /// Guide or home button.
    Guide = 18,
    /// Share or capture button.
    Share = 19,
    /// Left lower grip.
    LeftLowerGrip = 20,
    /// Right lower grip.
    RightLowerGrip = 21,
    /// Left touchpad click.
    LeftTouchpad = 22,
    /// Right touchpad click.
    RightTouchpad = 23,
    /// Power button.
    Power = 24,
    /// Miscellaneous button 1.
    Misc1 = 25,
    /// Miscellaneous button 2.
    Misc2 = 26,
    /// Miscellaneous button 3.
    Misc3 = 27,
}

/// The packed 32-button field used by SINPUT input reports.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Buttons(u32);

impl Buttons {
    /// Creates a button set from the exact protocol bits.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns the exact protocol bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Reports whether a button is pressed.
    #[must_use]
    pub const fn is_pressed(self, button: Button) -> bool {
        self.0 & (1_u32 << button as u8) != 0
    }

    /// Updates one button and returns the changed set.
    #[must_use]
    pub const fn with(mut self, button: Button, pressed: bool) -> Self {
        self.set(button, pressed);
        self
    }

    /// Updates one button in place.
    pub const fn set(&mut self, button: Button, pressed: bool) {
        let mask = 1_u32 << button as u8;
        if pressed {
            self.0 |= mask;
        } else {
            self.0 &= !mask;
        }
    }

    pub(crate) const fn to_le_bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
}

/// One signed joystick sample.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Joystick {
    /// Horizontal raw axis value.
    pub x: i16,
    /// Vertical raw axis value.
    pub y: i16,
}

/// One consolidated gamepad sample.
///
/// Joystick inputs use the upstream 12-bit-style signed scale and are multiplied
/// by 16 when encoded. Trigger inputs are clamped to 0 through 4,095 and mapped
/// across the full signed 16-bit wire range.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamepadInput {
    /// Packed digital controls.
    pub buttons: Buttons,
    /// Left joystick.
    pub left_stick: Joystick,
    /// Right joystick.
    pub right_stick: Joystick,
    /// Left raw analog trigger.
    pub left_trigger: u16,
    /// Right raw analog trigger.
    pub right_trigger: u16,
}

/// A signed three-axis sample.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Vector3 {
    /// X component.
    pub x: i16,
    /// Y component.
    pub y: i16,
    /// Z component.
    pub z: i16,
}

/// One IMU sample.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Motion {
    /// Sample timestamp in microseconds. The report transmits its low 32 bits.
    pub timestamp_us: u64,
    /// Gyroscope vector.
    pub gyro: Vector3,
    /// Accelerometer vector.
    pub accel: Vector3,
}

/// One touch-surface contact.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TouchContact {
    /// Horizontal coordinate.
    pub x: i16,
    /// Vertical coordinate.
    pub y: i16,
    /// Contact pressure.
    pub pressure: i16,
}

/// Left and right touch-surface samples.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Touchpads {
    /// Left touch surface.
    pub left: TouchContact,
    /// Right touch surface.
    pub right: TouchContact,
}

/// Device power-source state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ConnectionStatus {
    /// External power with no battery.
    PluggedNoBattery = 0,
    /// External power while charging.
    PluggedCharging = 1,
    /// External power with charging complete.
    PluggedCharged = 2,
    /// Running from battery.
    Unplugged = 3,
}

/// Battery charge and connection state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Power {
    /// Charge percentage. Values over 100 are clamped.
    pub charge_percent: u8,
    /// Current power-source state.
    pub connection_status: ConnectionStatus,
}

/// One ERM rumble channel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RumbleChannel {
    /// Motor amplitude.
    pub amplitude: u8,
    /// Whether the motor brake should be engaged.
    pub brake: bool,
}

/// A left/right ERM rumble request.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StereoRumble {
    /// Left channel.
    pub left: RumbleChannel,
    /// Right channel.
    pub right: RumbleChannel,
}

/// One dual-frequency haptic channel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HapticChannel {
    /// First frequency.
    pub frequency_1: u16,
    /// First amplitude.
    pub amplitude_1: u16,
    /// Second frequency.
    pub frequency_2: u16,
    /// Second amplitude.
    pub amplitude_2: u16,
}

/// A left/right dual-frequency haptic request.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StereoHaptics {
    /// Left channel.
    pub left: HapticChannel,
    /// Right channel.
    pub right: HapticChannel,
}

/// High-level controller identity advertised to hosts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum GamepadType {
    /// Unknown controller type.
    #[default]
    Unknown = 0,
    /// Standard controller.
    Standard = 1,
    /// Xbox 360 controller.
    Xbox360 = 2,
    /// Xbox One controller.
    XboxOne = 3,
    /// PS3 controller.
    Ps3 = 4,
    /// PS4 controller.
    Ps4 = 5,
    /// PS5 controller.
    Ps5 = 6,
    /// Nintendo Pro controller.
    NintendoPro = 7,
    /// Left Nintendo Joy-Con.
    NintendoJoyconLeft = 8,
    /// Right Nintendo Joy-Con.
    NintendoJoyconRight = 9,
    /// Paired Nintendo Joy-Con controllers.
    NintendoJoyconPair = 10,
    /// Game Cube controller.
    Gamecube = 11,
    /// Steam controller.
    Steam = 12,
}

/// Physical face-button label arrangement.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum FaceButtonStyle {
    /// Unknown or default style.
    #[default]
    Unknown = 0,
    /// Xbox-style ABXY.
    Abxy = 1,
    /// GameCube-style AXBY.
    Axby = 2,
    /// Nintendo-style BAYX.
    Bayx = 3,
    /// Sony symbol layout.
    Sony = 4,
}

/// Whether the controls are separate or integrated into a handheld.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum GamepadFormat {
    /// Separate controller body.
    #[default]
    Joypad = 0,
    /// Controls attached to a handheld console.
    Handheld = 1,
}

/// Advertised digital button groups.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "these booleans map directly to independent SINPUT capability bits"
)]
pub struct ButtonCapabilities {
    /// Four face buttons.
    pub face: bool,
    /// Four-way D-pad.
    pub dpad: bool,
    /// Left and right bumpers.
    pub bumpers: bool,
    /// Left and right digital triggers.
    pub triggers: bool,
    /// Upper grip pair.
    pub upper_grips: bool,
    /// Lower grip pair.
    pub lower_grips: bool,
    /// Start and select.
    pub start_select: bool,
    /// Home or guide.
    pub home: bool,
    /// Share or capture.
    pub share: bool,
    /// Power button.
    pub power: bool,
    /// Miscellaneous button 1.
    pub misc1: bool,
    /// Miscellaneous button 2.
    pub misc2: bool,
    /// Miscellaneous button 3.
    pub misc3: bool,
}

/// Advertised touch surfaces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TouchpadCapabilities {
    /// Left touch surface.
    pub left: bool,
    /// Right touch surface.
    pub right: bool,
}

/// Advertised IMU hardware and ranges.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MotionCapabilities {
    /// Accelerometer present.
    pub accelerometer: bool,
    /// Gyroscope present.
    pub gyroscope: bool,
    /// Accelerometer full-scale range in g.
    pub accelerometer_g_range: u16,
    /// Gyroscope full-scale range in degrees per second.
    pub gyroscope_dps_range: u16,
}

/// Advertised analog joysticks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct JoystickCapabilities {
    /// Left joystick.
    pub left: bool,
    /// Right joystick.
    pub right: bool,
}

/// Advertised analog triggers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TriggerCapabilities {
    /// Left analog trigger.
    pub left: bool,
    /// Right analog trigger.
    pub right: bool,
}

/// Advertised LEDs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LedCapabilities {
    /// Player-index LEDs.
    pub player: bool,
    /// Joystick RGB lighting.
    pub joystick_rgb: bool,
}

/// Static identity and capabilities published in feature reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceConfig {
    /// Intended report period in microseconds. Values below 125 are normalized
    /// to 8,000.
    pub polling_rate_us: u16,
    /// Device MAC address or serial number.
    pub mac_address: [u8; 6],
    /// Digital button groups.
    pub buttons: ButtonCapabilities,
    /// Touch surfaces.
    pub touchpads: TouchpadCapabilities,
    /// Motion sensors.
    pub motion: MotionCapabilities,
    /// Analog joysticks.
    pub joysticks: JoystickCapabilities,
    /// Analog triggers.
    pub triggers: TriggerCapabilities,
    /// Whether rumble is supported.
    pub rumble: bool,
    /// LED hardware.
    pub leds: LedCapabilities,
    /// Separate joypad or integrated handheld.
    pub gamepad_format: GamepadFormat,
    /// High-level controller identity.
    pub gamepad_type: GamepadType,
    /// Face-button label arrangement.
    pub face_button_style: FaceButtonStyle,
    /// Device sub-product identifier in the range 0 through 31.
    pub sub_product: u8,
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            polling_rate_us: 8_000,
            mac_address: [0; 6],
            buttons: ButtonCapabilities::default(),
            touchpads: TouchpadCapabilities::default(),
            motion: MotionCapabilities::default(),
            joysticks: JoystickCapabilities::default(),
            triggers: TriggerCapabilities::default(),
            rumble: false,
            leds: LedCapabilities::default(),
            gamepad_format: GamepadFormat::default(),
            gamepad_type: GamepadType::default(),
            face_button_style: FaceButtonStyle::default(),
            sub_product: 0,
        }
    }
}
