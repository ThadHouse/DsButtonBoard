//! A transport-independent, no-std implementation of the SINPUT HID protocol.
//!
//! The crate builds 64-byte device-to-host reports, parses host-to-device
//! commands, and exposes the standard USB descriptors. It does not own a USB or
//! Bluetooth stack.
//!
//! The upstream C library uses weak symbols for board-specific behavior. This
//! crate replaces them with the [`Hooks`] trait. Every method has a safe default,
//! so an implementation only needs to override the hardware it supports.

#![no_std]
#![forbid(unsafe_code)]

mod config;
pub mod descriptors;
mod hooks;
mod protocol;
mod types;

pub use config::ConfigStatus;
pub use hooks::Hooks;
pub use protocol::{
    INPUT_REPORT_LEN, OutputCommand, OutputReportError, OutputReportStatus, Sinput,
};
pub use types::{
    Button, ButtonCapabilities, Buttons, ConnectionStatus, DeviceConfig, FaceButtonStyle,
    GamepadFormat, GamepadInput, GamepadType, HapticChannel, Joystick, JoystickCapabilities,
    LedCapabilities, Motion, MotionCapabilities, Power, RumbleChannel, StereoHaptics, StereoRumble,
    TouchContact, TouchpadCapabilities, Touchpads, TriggerCapabilities, Vector3,
};
