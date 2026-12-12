# FIRST Driver Status Button Board

Firmware for a USB button board built on a Raspberry Pi Pico (RP2040) or Pico 2
(RP2350). The board presents itself as a SINPUT controller named `Button Board`,
reports 23 active-low digital inputs, and shows Driver Station assignment and
joystick color on dedicated LEDs. The onboard LED acts as a firmware heartbeat.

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
   button and verify the intended input. Assign the expected slot and check
   that the correct-slot LED lights. Move the board to a different slot and
   check the wrong-slot LED. If the board has an RGB LED, check it when the host
   sets a joystick color.

The CI builds use the pin assignments below and expect the first Driver Station
slot. If an artifact has expired or you need different settings, use the
[source build instructions](#build-from-source). This project targets the
non-wireless Pico and Pico 2, which both have their onboard LED on GP25.

## Driver Station classification

Support for this board was introduced in
[FIRST Driver Station 2027 Alpha 7](https://github.com/wpilibsuite/FirstDriverStation-Public/releases/tag/v2027.0.0-alpha-7).
The SINPUT feature response intentionally sets `sub_product` to `0x1F`. This
selects joystick handling in compatible FIRST Driver Station versions. Changing
the value to `0x00` selects gamepad handling.

## Pin assignment

The table uses GPIO numbers, not physical header pin numbers. GP25 is connected
internally to the onboard LED and is not exposed on the headers. Every button
input uses an internal pull-up: wire a normally-open switch between its GPIO and
GND. No physical input is assigned to a D-pad direction.

| GPIO | Purpose | SINPUT / SDL control | Electrical behavior |
| --- | --- | --- | --- |
| GP0 | Correct-slot LED | Player assignment | Active high when the received player number equals `CORRECT_PLAYER_SLOT` |
| GP1 | Wrong-slot LED | Player assignment | Active high when the received player number does not equal `CORRECT_PLAYER_SLOT` |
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

`CORRECT_PLAYER_SLOT` in [src/lib.rs](src/lib.rs) defaults to `1`, which
corresponds to SDL player index zero. To use another slot, change that constant,
rebuild the UF2 for your board, and flash it over USB. The wrong-slot LED starts
on. The host can also turn it on by sending player number zero (unassigned) or a
slot that differs from `CORRECT_PLAYER_SLOT`. A USB reset or deconfiguration
clears the assignment and turns off the joystick RGB LED until the host sends a
new color.

### SINPUT grouping notes

SINPUT groups some button capabilities with related controls. Advertising the
two stick-click buttons also advertises two sticks, whose axes remain centered.
Advertising the two touchpad-click buttons also advertises touchpads, but this
board sends no contacts. SDL's current SINPUT driver may also expose an
always-centered POV/hat even though the firmware advertises no D-pad and no GPIO
can drive its direction bits.

### Analog inputs

GP26, GP27, and GP28 can serve as ADC inputs on both boards. The standard
firmware uses those pins for buttons 21–23. A custom analog build would use one
pin per axis, such as two pins for a thumbstick, and replace the buttons on those
pins. [Raspberry Pi pinouts and specifications](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html)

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
