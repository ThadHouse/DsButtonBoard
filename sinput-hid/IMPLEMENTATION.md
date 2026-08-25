# Integration guide

## Architecture

Your USB or Bluetooth stack owns enumeration, endpoints, notifications,
pairing, scheduling, and transport errors. sinput-hid owns only the SINPUT
wire protocol:

~~~text
transport IN  <- Sinput::generate_input_report()
transport OUT -> Sinput::handle_output_report()
                         |
                         v
                 your Hooks implementation
~~~

Create one Sinput<H> per logical controller and keep calling it from one
execution context. If interrupts and a main loop can both reach the instance,
put it behind the synchronization primitive appropriate for the target.

## Configuration

Fill a DeviceConfig with the hardware that actually exists. Sinput::new
normalizes polling periods below 125 microseconds to 8,000 microseconds, matching
the upstream implementation. Use Sinput::new_with_status if the caller needs
to observe whether normalization occurred.

The visible product name is not part of DeviceConfig. USB hosts obtain it
from the string descriptor referenced by product string index 2. Bluetooth
hosts obtain it from the name records managed by the Bluetooth stack.

## USB

Register the constants from sinput_hid::descriptors:

1. DEVICE_DESCRIPTOR as the USB device descriptor.
2. CONFIGURATION_DESCRIPTOR as the full-speed configuration descriptor.
3. HID_REPORT_DESCRIPTOR as the HID report descriptor.

The default VID/PID are 0x2e8a and 0x10c6. A shipping product should use
identifiers it is authorized to use.

Send each 64-byte array returned by generate_input_report on the interrupt-IN
endpoint. Forward interrupt-OUT or SET_REPORT bytes unchanged to
handle_output_report.

## Bluetooth HID

Register HID_REPORT_DESCRIPTOR with the Classic HID or HID-over-GATT service.
Send generated reports on the appropriate input notification or interrupt
channel. Forward output/control payloads, including the report ID byte, to
handle_output_report.

## Hook behavior

Input hooks return Some(sample) when a complete fresh sample is available.
Returning None preserves that entire input group's previous state:

- read_power: charge and connection state
- read_input: buttons, both joysticks, and both triggers together
- read_motion: timestamp, accelerometer, and gyroscope together
- read_touchpads: left and right surfaces together

Output callbacks are:

- set_haptics
- set_rumble
- set_player_leds
- set_joystick_rgb

Hosts may use either haptics format. Firmware intended for broad compatibility
should implement both haptic callbacks, mapping them onto the available
actuators as necessary.

## Input report layout

All multi-byte fields are little-endian.

| Bytes | Data |
|---:|---|
| 0 | Report ID: 0x01 normally, 0x02 for a requested feature reply |
| 1 | Plug status: 0 unknown, 1 no battery, 2 charging, 3 charged, 4 on battery |
| 2 | Charge percentage |
| 3–6 | 32 digital button bits |
| 7–14 | Left X/Y and right X/Y as four signed 16-bit values |
| 15–18 | Left/right triggers as signed 16-bit values |
| 19–22 | Low 32 bits of the IMU microsecond timestamp |
| 23–34 | Accelerometer X/Y/Z then gyroscope X/Y/Z |
| 35–46 | Left touch X/Y/pressure then right touch X/Y/pressure |
| 47–63 | Reserved, zero |

Joystick values are multiplied by 16 and clamped to the signed 16-bit range.
Trigger values are clamped to 0 through 4,095, then mapped to -32,768 through
32,767.

## Output reports

The first byte must be report ID 0x03; the second byte is the command.

| Command | Minimum length | Action |
|---:|---:|---|
| 0x01, haptics type 1 | 19 | Four frequency/amplitude pairs, left then right |
| 0x01, haptics type 2 | 7 | Left amplitude/brake, then right amplitude/brake |
| 0x02 | 2 | Request a feature reply on the next generated report |
| 0x03 | 3 | Set player LEDs from byte 2 |
| 0x04 | 6 | Set a little-endian 32-bit joystick RGB value from bytes 2–5 |

Unknown reports are ignored. A recognized but truncated report returns
OutputReportError and does not invoke its callback.
