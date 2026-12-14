# Shared wiring and mechanical reference

Use this reference for the [Pico 2 SL3 carrier](../pico2-sl3/README.md).
Leave clearance for the Micro-USB plug at the USB end and for the
height of the removable Pico 2 above its sockets.

## Wiring

Use **Molex circuit numbers** when wiring. The square pad marks pin 1.
J15–J24 face the opposite way from J1–J14. The pinout printed on the
back applies only to the three-pin ports. **J26 uses a different pinout.**

Use the [connector pinout](connector-pinout.csv) to look up individual
buttons and the [harness parts list](harness-parts.csv) for mating
housings and contacts.

| Port | Pin 1 | Pin 2 | Pin 3 | Pin 4 |
| --- | --- | --- | --- | --- |
| J1–J23, B00–B22 | GND | Protected 3.3 V out | Active-low signal | — |
| J24, TRIGGER | Analog return | Protected 3.3 V out | Potentiometer wiper | — |
| J25, SLOT | LED cathode / GND | Protected 3.3 V out | LED anode / slot signal | — |
| J26, 5V RGB | 5 V WS2812 data | Protected 5 V out | GND | Not connected |

- Wire normally open switches between pins 1 and 3. Leave pin 2 unused
  for a simple switch. The firmware's internal pull-up makes a pressed
  switch read low.
- Connect a 10 kΩ linear trigger potentiometer across pins 1 and 2 and
  connect the wiper to pin 3. The input range is 0–3.3 V.
- Connect a bare low-forward-voltage slot LED from pin 3 (anode) to pin 1
  (cathode). The board supplies its series resistor. By default, this LED
  and green D1 light in Driver Station slot 2 (the third slot).
- Use one 5 V WS2812-compatible GRB pixel of at most 60 mA on J26.
  Both RGB pixels mirror the host's color through separate 5 V data
  buffers. The 4-position RGB housing cannot accept a 3-position
  input harness.

The input and slot headers share one protected 3.3 V rail. Budget at
most **80 mA total** there. The connectors use a SystemCore-style
pinout, but are not general-purpose SystemCore outputs. Do not tie
their power outputs to another powered device.

## Enclosure and assembly

- PCB outline is 70 × 90 mm with 3 mm corner radii. All four 3.2 mm M3
  holes are plated and electrically isolated.
- With USB at the top, the hole centers are (18, 4.5), (52, 4.5),
  (18, 85.5), and (52, 85.5) mm from the upper-left corner of the outline.
- J1–J26 are omitted from the factory assembly BOM and CPL. Hand-fit
  25 Molex SL `171971-0103` headers and one `171971-0104` per board.
- In **Assembly B3**, D2 (JLCPCB C524052) is **0° in the JLCPCB CPL**.
  With USB at the top, pin 1 (+5 V) belongs lower-right and the chamfer
  at pin 3 (GND) belongs upper-left. This corrects the vendor model.
  The KiCad footprint is unchanged. Verify actual placement before ordering.

The [sourcing CSV](jlcpcb-sourcing-review.csv) is a purchasing reference,
not a JLCPCB upload.
