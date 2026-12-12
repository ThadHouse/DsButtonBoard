# FIRST Driver Status Button Board

Firmware for a USB button board built on a Raspberry Pi Pico (RP2040) or Pico 2
(RP2350). The board presents itself as a SINPUT controller named `Button Board`,
reports 23 active-low digital inputs, and shows Driver Station assignment and
joystick color on dedicated LEDs. The onboard LED acts as a firmware heartbeat.

[Build and customize a UF2](#build-from-source) to use a different slot, change
the controls, or add analog inputs.

## Install or update over USB

You can install the firmware or update an existing board with a board-specific
UF2 file, a USB data cable, and access to **BOOTSEL**.

| Board | CI artifact | Firmware file | BOOTSEL drive |
| --- | --- | --- | --- |
| Raspberry Pi Pico (RP2040) | `firmware-pico1` | `pico-controller-pico1.uf2` | `RPI-RP2` |
| Raspberry Pi Pico 2 (RP2350) | `firmware-pico2` | `pico-controller-pico2.uf2` | `RP2350` |

1. Sign in to GitHub and open a successful `main` run. Download the matching
   artifact from **Artifacts** at the bottom of the run and extract the UF2 from
   the ZIP. [Actions → CI](https://github.com/ThadHouse/DsButtonBoard/actions/workflows/ci.yml)
2. Unplug the board, hold **BOOTSEL**, and reconnect it over USB. Release the
   button when the drive appears.
3. Copy the matching `.uf2` file to the drive. The drive ejects automatically and
   the board reboots. You can repeat these steps to restore an earlier UF2.
   [Raspberry Pi BOOTSEL instructions](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html)
4. Check that the onboard LED shows its heartbeat and that `Button Board`
   appears in the Driver Station's joystick view. Press and release each wired
   button and verify the intended input. Assign it to the expected slot (slot 2
   in the standard build) and check that the correct-slot LED lights. Move the
   board to a different slot and check the wrong-slot LED. If the board has an
   RGB LED, check it when the host sets a joystick color.

The CI builds use the pin assignments below and expect Driver Station slot 2
(the third slot). If an artifact has expired or you need different settings,
use the [source build instructions](#build-from-source). This project targets the
non-wireless Pico and Pico 2, which both have their onboard LED on GP25.

## Driver Station classification

The standard Pico and Pico 2 builds both appear as joysticks in the FIRST
Driver Station. The firmware's SINPUT `sub_product` setting selects the mode.

| `sub_product` | Driver Station mode |
| --- | --- |
| `0x1F` (default) | Joystick with raw buttons and axes |
| `0x00` | Gamepad with gamepad mapping |

To change the mode, edit `sub_product` in `device_config` in
[src/lib.rs](src/lib.rs). [Build the firmware](#build-from-source) for your
board and [flash the new UF2](#install-or-update-over-usb). Check your button
and axis assignments in the Driver Station's Gamepad Tab after switching modes.
If you run the host tests for a custom build, update the expected `sub_product`
value in `config_matches_advertised_capabilities`.

## Pin assignment

The table uses GPIO numbers, not physical header pin numbers. GP25 is connected
internally to the onboard LED and is not exposed on the headers. Every button
input uses an internal pull-up: wire a normally-open switch between its GPIO and
GND. No physical input is assigned to a D-pad direction.

| GPIO | Purpose | SINPUT / SDL control | Electrical behavior |
| --- | --- | --- | --- |
| GP0 | Correct-slot LED | Player assignment | Active high when the board is assigned to `CORRECT_PLAYER_SLOT` |
| GP1 | Wrong-slot LED | Player assignment | Active high when the board is unassigned or assigned to a different slot |
| GP2 | Addressable RGB LED | Joystick RGB | WS2812 data, GRB byte order |
| GP3 | Button 1 | South / A | Active-low input with pull-up |
| GP4 | Button 2 | East / B | Active-low input with pull-up |
| GP5 | Button 3 | West / X | Active-low input with pull-up |
| GP6 | Button 4 | North / Y | Active-low input with pull-up |
| GP7 | Button 5 | Left-stick click | Active-low input with pull-up |
| GP8 | Button 6 | Right-stick click | Active-low input with pull-up |
| GP9 | Button 7 | Left bumper | Active-low input with pull-up |
| GP10 | Button 8 | Right bumper | Active-low input with pull-up |
| GP11 | Button 9 | Left digital trigger | Active-low input with pull-up |
| GP12 | Button 10 | Right digital trigger | Active-low input with pull-up |
| GP13 | Button 11 | Left upper grip / paddle | Active-low input with pull-up |
| GP14 | Button 12 | Right upper grip / paddle | Active-low input with pull-up |
| GP15 | Button 13 | Start | Active-low input with pull-up |
| GP16 | Button 14 | Select / Back | Active-low input with pull-up |
| GP17 | Button 15 | Guide / Home | Active-low input with pull-up |
| GP18 | Button 16 | Share / Capture | Active-low input with pull-up |
| GP19 | Button 17 | Left lower grip / paddle | Active-low input with pull-up |
| GP20 | Button 18 | Right lower grip / paddle | Active-low input with pull-up |
| GP21 | Button 19 | Left touchpad click | Active-low input with pull-up |
| GP22 | Button 20 | Right touchpad click | Active-low input with pull-up |
| GP25 | Onboard LED | Firmware heartbeat | Active high for 5 seconds, then low for 1 second |
| GP26 | Button 21 | Power / extra button | Active-low input with pull-up |
| GP27 | Button 22 | Misc 1 / extra button | Active-low input with pull-up |
| GP28 | Button 23 | Misc 2 / extra button | Active-low input with pull-up |

Use a suitable series resistor with each single-color LED. GP0 and GP1 source
3.3 V when active. Give the Pico and WS2812 a common ground. For a production
board with a 5 V WS2812 supply, use a logic-level shifter or a WS2812-compatible
part whose data input is specified for a 3.3 V signal.

The GP25 heartbeat repeats for as long as the Embassy application is running.

### Player-slot behavior

`CORRECT_PLAYER_SLOT` defaults to `2`, the third slot in the Driver Station.
Set it to the slot number shown in the Gamepad Tab, such as `0` for slot 0 or
`1` for slot 1, then rebuild and flash the UF2 for your board.
[Source setting](src/lib.rs)

GP0 lights when the Driver Station assigns the board to that slot. GP1 lights
at startup and whenever the board is unassigned or in a different slot. A USB
reset or deconfiguration clears the assignment and turns off the joystick RGB
LED until the host sends a new color.

SDL sends the slot number plus one over USB and reserves zero for an
unassigned board. The firmware converts that value to the Driver Station slot
number before checking the setting. If you used a custom value with the older
one-based setting, subtract one when migrating it.

### SINPUT grouping notes

SINPUT groups some button capabilities with related controls. Advertising the
two stick-click buttons also advertises two sticks, whose axes remain centered.
Advertising the two touchpad-click buttons also advertises touchpads, but this
board sends no contacts. SDL's current SINPUT driver may also expose an
always-centered POV/hat even though the firmware advertises no D-pad and no GPIO
can drive its direction bits.

### Change a button assignment

The order of `BUTTON_ASSIGNMENTS` in [src/lib.rs](src/lib.rs) matches the order
of GPIOs in the board's `buttons` array. For example, swap the first two entries,
`Button::South` and `Button::East`, to make GP3 report East (B) and GP4 report
South (A). Rebuild and flash the UF2, then press both switches in the Driver
Station's Gamepad Tab to see the new assignments.

### Analog inputs

GP26, GP27, and GP28 can serve as ADC inputs on both boards. The standard
firmware uses those pins for buttons 21–23. This example replaces button 23
(`Misc2`) on **GP28** with a potentiometer on the left stick's X axis. The
standard configuration already advertises that stick.

#### Wire the potentiometer

With the board unplugged, disconnect the switch on GP28. Connect one outer
terminal of a linear potentiometer to `3V3(OUT)` (header pin 36), the other to
`AGND` (pin 33), and the wiper to `GP28` (pin 34). Keep the wiper voltage within
the ADC range of 0 to approximately 3.3 V. The header pins are the same on both
boards. [Raspberry Pi pinouts](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html#non-wireless-board-layout)

#### Make the firmware changes

1. In [src/lib.rs](src/lib.rs), set `BUTTON_INPUT_COUNT` to `22`, remove
   `Button::Misc2` from `BUTTON_ASSIGNMENTS`, and set `buttons.misc2` to `false`
   in `device_config`. This keeps the remaining buttons in their original order.
2. In [src/firmware.rs](src/firmware.rs), import the ADC types and add two fields
   to `BoardPeripherals`.

   ```rust
   use embassy_rp::{
       adc::{Adc, Blocking, Channel, Config as AdcConfig},
       peripherals::{ADC, PIN_28},
   };
   ```

   ```rust
   pub adc: Peri<'static, ADC>,
   pub analog_x_pin: Peri<'static, PIN_28>,
   ```

   In both [Pico](firmware/pico1/src/main.rs) and [Pico 2](firmware/pico2/src/main.rs)
   entry points, remove `peripherals.PIN_28.into()` from `buttons` and add these
   fields to the `BoardPeripherals` initializer.

   ```rust
   adc: peripherals.ADC,
   analog_x_pin: peripherals.PIN_28,
   ```

3. In `src/firmware.rs`, add the ADC driver and channel to `struct Board<'d>`.
   Initialize them in `run` alongside the digital inputs.

   ```rust
   // Fields in Board<'d>
   adc: Adc<'d, Blocking>,
   analog_x: Channel<'d>,
   ```

   ```rust
   // Fields in the Board initializer in run
   adc: Adc::new_blocking(hardware.adc, AdcConfig::default()),
   analog_x: Channel::new_pin(hardware.analog_x_pin, Pull::None),
   ```

4. In `Board::read_input`, replace the `Some(GamepadInput { ... })` at the end
   with the following. Subtracting the midpoint maps the ADC's `0..=4095` to the
   stick's `-2048..=2047`. A failed read uses the midpoint and leaves X centered.

   ```rust
   let raw = self.adc.blocking_read(&mut self.analog_x).unwrap_or(2_048);
   let x = i16::try_from(raw).unwrap_or(2_048) - 2_048;
   Some(GamepadInput {
       buttons,
       left_stick: sinput_hid::Joystick { x, y: 0 },
       ..GamepadInput::default()
   })
   ```

5. [Build](#build-from-source) and [flash](#install-or-update-over-usb) the UF2
   for your board. In the Driver Station's joystick view, turn the potentiometer
   and check that the first axis moves through center. For this custom build,
   update the count to `22` in `physical_inputs_avoid_dpad_bits` and expect
   `misc2` to be `false` in `config_matches_advertised_capabilities` if you run
   the host tests.

For a two-axis thumbstick, repeat the pin and button changes for GP27 (button 22,
`Misc1`), update the button count to `21`, and create a second `Channel` on the
same ADC. Center that reading and put it in `left_stick.y`. If the physical
stick centers away from the nominal midpoint, calibrate its center and apply a
small dead zone.

## Project layout

```text
DsButtonBoard/
|-- firmware/
|   |-- pico1/       # RP2040 entry point and memory map
|   `-- pico2/       # RP2350 entry point and memory map
|-- sinput-hid/      # In-tree, transport-independent SINPUT implementation
|-- xtask/           # Host build task for ELF-to-UF2 conversion
`-- src/
    |-- firmware.rs  # Shared Embassy USB, GPIO, and WS2812 runtime
    `-- lib.rs       # Pin/control assignments and device configuration
```

All packages are members of one Cargo workspace. The firmware uses Embassy for
the async runtime, USB, GPIO, and PIO, `flip-link` for stack-overflow protection,
and `defmt` over RTT for logs and panic diagnostics. The in-tree `sinput-hid`
crate is maintained with the firmware.

## Build from source

Choose any [customizations](#custom-build-examples) you want before building
your board's UF2.

Install [Rust with rustup](https://rustup.rs/), clone this repository, and run the
commands below from its root. The checked-in toolchain file selects stable Rust,
both Arm targets, and the LLVM tools needed by `flip-link`.

```sh
cargo install flip-link --version 0.1.12 --locked
```

UF2 conversion uses the `elf2uf2-core` library from
[`elf2uf2-rs`](https://github.com/JoNil/elf2uf2-rs), which Cargo fetches at the
pinned Git revision.

Run the command for your board to build a release UF2.

```sh
cargo build-pico1
cargo build-pico2
```

The release UF2 files are written beside the ELF files. Use the
[BOOTSEL steps above](#install-or-update-over-usb) to flash them.

- `target/thumbv6m-none-eabi/release/pico-controller-pico1.uf2`
- `target/thumbv8m.main-none-eabihf/release/pico-controller-pico2.uf2`

The build aliases run a host-side task that converts the linked ELF to UF2.
Use `cargo xtask` to build a debug UF2 or pass additional Cargo build options.
The task uses Cargo's reported executable path, so custom target directories and
profiles are supported.

```sh
cargo xtask pico1
cargo xtask pico2 --release --locked
```

### Custom build examples

- [Match a different Driver Station slot](#player-slot-behavior) by setting the expected slot for the indicator LEDs.
- [Select joystick or gamepad mode](#driver-station-classification) by changing the advertised SINPUT sub-product.
- [Swap two button assignments](#change-a-button-assignment) by editing the control list.
- [Add a potentiometer or thumbstick](#analog-inputs) by using a GPIO as an ADC channel.

### Optional SWD debugging

With an SWD probe connected, use probe-rs to build, flash, reset, and stream RTT
logs.

```sh
cargo install probe-rs-tools --locked
cargo flash-pico1
cargo flash-pico2
```

The probe-rs targets are `RP2040` and `RP235x`, respectively. The `build-pico` and
`flash-pico` aliases are Pico 2 shortcuts.

In PowerShell, set `DEFMT_LOG` to include debug-level logs for a run.

```powershell
$env:DEFMT_LOG = "debug"
cargo flash-pico1
Remove-Item Env:DEFMT_LOG
```

`panic-probe` sends panic details through the same RTT channel.

## Tests

Host tests cover board configuration, output decoding, identity, serial
formatting, and the SINPUT protocol.

```sh
cargo fmt --all --check
cargo test --workspace --locked
```

## Continuous integration

The [CI workflow](.github/workflows/ci.yml) runs on pushes, pull requests, and
manual dispatch. It checks formatting, runs the host tests, and builds release
firmware and UF2 files for both Pico and Pico 2 using the Cargo build task.
Successful firmware jobs upload `firmware-pico1` and `firmware-pico2` artifacts
containing the corresponding UF2 files. GitHub retains these downloads for a
limited time. See [GitHub's artifact download instructions](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts).

## License

MIT-0. See `LICENSE`.
