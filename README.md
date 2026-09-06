# FIRST Driver Status Button Board

Firmware for a team-ready USB button board built on either a Raspberry Pi Pico
(RP2040) or Pico 2 (RP2350). The board presents itself as a SINPUT controller named
`Button Board`, exposes 23 active-low digital controls to SDL, and shows both
driver-station assignment and joystick color on dedicated LEDs. The onboard LED
acts as a firmware heartbeat.

The firmware uses Embassy for its async runtime, USB, GPIO, and PIO support. It
also uses `flip-link` for stack-overflow protection and `defmt` over probe-rs RTT
for logging and panic diagnostics.

## Driver Station classification

The SINPUT feature response intentionally sets `sub_product` to `0x1F`. This
makes the FIRST Driver Station list the Button Board as a joystick rather than a
gamepad. Using `0x00` instead causes it to appear as a gamepad, so keep `0x1F`
unless that classification change is desired.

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
| GP25 | Onboard watchdog LED | Firmware heartbeat | Active high for 5 seconds, then low for 1 second |
| GP26 | Button 21 | Power / extra button | Active-low input with pull-up |
| GP27 | Button 22 | Misc 1 / extra button | Active-low input with pull-up |
| GP28 | Button 23 | Misc 2 / extra button | Active-low input with pull-up |

Use a suitable series resistor with each single-color LED. GP0 and GP1 source
3.3 V when active. Give the Pico and WS2812 a common ground. For a production
board with a 5 V WS2812 supply, use a logic-level shifter or a WS2812-compatible
part whose data input is specified for a 3.3 V signal.

The GP25 pattern is a liveness indicator rather than a hardware reset watchdog.
It repeats for as long as the Embassy application is running: five seconds on,
then one second off.

### Player-slot behavior

`CORRECT_PLAYER_SLOT` in `src/lib.rs` is the expected one-based SDL player slot
and defaults to `1`. SDL player index zero is sent by its SINPUT driver as player
number one. An unassigned board receives player number zero, so the wrong-slot
LED is lit until the board is assigned to its configured slot.

### SINPUT grouping notes

SINPUT groups some button capabilities with related controls. Advertising the
two stick-click buttons also advertises two sticks, whose axes remain centered.
Advertising the two touchpad-click buttons also advertises touchpads, but this
board sends no contacts. SDL's current SINPUT driver may also expose an
always-centered POV/hat even though the firmware advertises no D-pad and no GPIO
can drive its direction bits.

## Project layout

```text
pico_controller_rs/
|-- firmware/
|   |-- pico1/       # RP2040 entry point and memory map
|   `-- pico2/       # RP2350 entry point and memory map
|-- sinput-hid/      # In-tree, transport-independent SINPUT implementation
|-- xtask/           # Host build task for ELF-to-UF2 conversion
`-- src/
    |-- firmware.rs  # Shared Embassy USB, GPIO, and WS2812 runtime
    `-- lib.rs       # Pin/control assignments and device configuration
```

All packages are members of one Cargo workspace. The in-tree `sinput-hid` crate
is marked `publish = false` and is maintained with the firmware.

## Prerequisites

Install stable Rust, `flip-link`, and the current probe-rs tools. The checked-in
toolchain file installs both Arm compilation targets and the LLVM tools needed by
`flip-link`.

```powershell
rustup toolchain install stable
cargo install flip-link --locked
cargo install probe-rs-tools --locked
```

UF2 conversion uses the `elf2uf2-core` library from
[`elf2uf2-rs`](https://github.com/JoNil/elf2uf2-rs). Cargo fetches and builds it
automatically; no separate UF2 tool installation is needed. The dependency is
pinned to a Git revision because the library and RP2350 support are not yet
published on crates.io.

## Build and flash

Build either release firmware and its drag-and-drop UF2. Cargo invokes
`flip-link` and then converts the linked ELF automatically.

```powershell
cargo build-pico1
cargo build-pico2
```

With an SWD probe connected, build, flash, reset, and stream RTT logs with
probe-rs:

```powershell
cargo flash-pico1
cargo flash-pico2
```

The probe-rs targets are `RP2040` and `RP235x`, respectively. The `build-pico`
and `flash-pico` aliases are retained as Pico 2 shortcuts.

To include debug-level application logs for a run:

```powershell
$env:DEFMT_LOG = "debug"
cargo flash-pico1
Remove-Item Env:DEFMT_LOG
```

`panic-probe` sends panic details through the same RTT channel.

The build aliases use a host-side Cargo task to convert the ELF after a
successful build. Plain `cargo build` and the SWD flash commands produce only
the ELF. To create a debug UF2 or pass additional Cargo build options:

```powershell
cargo xtask pico1
cargo xtask pico2 --release --locked
```

The release UF2 files are written beside the ELF files:

- `target\thumbv6m-none-eabi\release\pico-controller-pico1.uf2`
- `target\thumbv8m.main-none-eabihf\release\pico-controller-pico2.uf2`

Custom Cargo target directories and profiles are supported; the task uses the
executable path reported by Cargo. Hold BOOTSEL while connecting the board over
USB, then copy the matching UF2 to the mounted board drive.

## Tests

The hardware-independent board configuration, output decoding, identity, serial
formatting, and SINPUT protocol have host tests:

```powershell
cargo test --workspace
```

## Continuous integration

The [CI workflow](.github/workflows/ci.yml) runs on pushes, pull requests, and
manual dispatch. It checks formatting, runs the host tests, and builds release
firmware and UF2 files for both Pico and Pico 2 using the Cargo build task.
Successful firmware jobs upload `firmware-pico1` and `firmware-pico2` artifacts
containing the corresponding UF2 files.

## License

MIT-0. See `LICENSE`.
