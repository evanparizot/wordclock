# r1 schematic change list

Step-by-step changes to `schematics/circuit/wordclock-r1` in KiCad 10, with the reason for each, so
the board matches `FEATURES.md` and fixes the problems found in the circuit review
(`hardware-requirements.md` §10). Work through the groups in order; each ends with a check.

**How to use this**

- Commit before starting each group, so a mistake is one `git checkout` away.
- After each group: run **Inspect → Electrical Rules Checker** in KiCad, save, and ask Claude to
  re-export the netlist and check the group. (Claude reads the files; it doesn't edit them.)
- Facts marked *(verify)* come from memory: check them in the part's datasheet before drawing.
- This list covers the **schematic**. Board layout (placement, routing, mounting holes) comes after,
  in a later list.
- The same controller fixes apply to `wordclock-proto-r1` if it's built first.

**A few terms used below**

- **Net:** one electrical connection; every pin on a net is joined. KiCad names nets from labels.
- **Pull-up / pull-down:** a resistor (typically 1–100 kΩ) from a signal to the supply / to ground. It
  sets the signal's level when nothing is driving it, weakly enough that a chip can still override it.
- **Decoupling capacitor:** a capacitor right next to a chip's power pin. When the chip suddenly draws
  current, the capacitor supplies it locally, so the supply voltage doesn't dip. Small values (100 nF)
  handle fast spikes; larger ones (10 µF+) handle bigger, slower demands.
- **Open-drain output:** a pin that can only pull low; a pull-up resistor makes the high level.

---

## Group 0: Project library

**0.1 Move custom symbols into the project.**
*Why:* the `Evan` symbol library is registered only in your Windows KiCad settings, so KiCad 10 (and
any other computer) can't find U7 (Issue #12). A project library travels with the repository.
*How:* Preferences → Manage Symbol Libraries → *Project Specific Libraries* tab → add a library file
inside the project folder (e.g. `wordclock.kicad_sym`). If step 1.2 replaces U7 with an LDO, the
`Evan` symbol is no longer needed at all; still set up the project library, for parts below that
KiCad doesn't have (e.g. the light sensor).
*Check:* the ERC warning `lib_symbol_issues` disappears.

---

## Group 1: Power

The board takes 5 V from USB. Two supplies come from it: **5 V for the LED drivers** (high current,
pulsed) and **3.3 V for the logic** (MCU, RTC, EEPROM, sensor; well under 100 mA).

**1.1 Rename the raw USB net and create a fused 5 V net.**
*Why:* the net called `+5V` today is raw VBUS, *before* the reverse-protection FET and fuse
F1. Anything that connects to "+5V" would bypass the fuse. Clear names prevent that mistake when the
LED drivers move to 5 V.
*How:* rename the net at the connector, ESD chip and Q1 drain to `VBUS`. After F1, add a power
label `+5V` (use the `power:+5V` symbol on the F1 output). FB1 then feeds only the 3.3 V regulator.
*Check:* `+5V` connects to F1's output; `VBUS` connects to P1, U6 pin 5, Q1 drain (and D501 if kept).

**1.2 Replace the buck converter with an LDO.**
*Why:* a **buck converter** (switching regulator) chops the input on and off and smooths it with an
inductor: efficient at high current, but it needs the right inductor, diode and layout, and today's
has two faults (inductors swapped, Issue #13; catch diode missing, Issue #15). An **LDO** (linear
regulator) simply drops the extra voltage as heat. With the LED drivers on 5 V, the 3.3 V rail needs
about 50–100 mA: (5 V − 3.3 V) × 0.1 A ≈ 0.17 W of heat, which a small SOT-23-5 part handles. It's
simpler, quieter (no switching noise near the clock and the light sensor) and fixes both faults.
*How:*
- Delete U7, L2, C16, C17, R5, R6, R9, R10 (the buck, its inductor, bootstrap capacitor, feed-forward
  capacitor, enable divider and feedback divider).
- Place `Regulator_Linear:AP2112K-3.3` (SOT-23-5). Connect: VIN ← FB1 output (net `BUCK_IN`, rename
  it `LDO_IN`); EN → VIN (always on); GND; VOUT → `+3.3V`.
- Capacitors: keep C13 (10 µF) on the input; add 1 µF ceramic close to VIN and 1 µF close to VOUT
  (the AP2112 needs ≥1 µF ceramic on both *(verify)*). Replace C18 (68 µF 0603: not a real part,
  Issue R10 in the review) with 10 µF 0805 on `+3.3V`.
*Check:* nothing remains on `BUCK_SW`, `BUCK_BS`, `BUCK_FB`, `BUCK_EN`; `+3.3V` has one source (the
LDO).

**1.3 Fix the VDDA filter part.**
*Why:* the MCU's analog supply (VDDA) is fed through L1 to keep digital noise out. L1 is 39 nH but
sits in a large power-inductor footprint (the values were swapped with L2). A small ferrite bead or
inductor is the right part here.
*How:* change L1's footprint to 0603 (`Inductor_SMD:L_0603_1608Metric`), or replace it with a
ferrite bead (`Device:FerriteBead_Small`, e.g. 600 Ω @ 100 MHz, 0603). Keep C4 (1 µF) and C6 (10 nF).

**1.4 Simplify reverse-polarity protection (optional).**
*Why:* Q1 (P-channel MOSFET) protects against a reversed supply: its built-in body diode lets
current through the right way at first, which turns the FET fully on; a reversed supply keeps it off.
D501, a Schottky diode in parallel, does nothing extra. A USB-C supply can't be reversed anyway.
*How:* delete D501. Keep Q1 (cheap insurance against a bad cable or bench supply).

**1.5 Bulk capacitance on the LED supply.**
*Why:* the four MAX7219s switch up to ≈1.3 A in short pulses as they scan rows. A large capacitor
on the 5 V rail supplies those pulses so the voltage doesn't sag and the USB supply sees a smoother
load.
*How:* add a 100 µF capacitor (electrolytic or polymer, ≥10 V rated) on `+5V`. During layout it goes
near the MAX7219s.

**Group 1 check:** ERC clean for this area; `+5V` (fused) and `+3.3V` each have one source.

---

## Group 2: LED drivers (MAX7219)

**2.1 Move the MAX7219 supply to 5 V** (Issue #8).
*Why:* the MAX7219 is specified for 4.0–5.5 V. On 3.3 V it's out of spec, and LEDs light from the
difference between the supply and the LED's forward voltage. A white LED needs ≈3 V, leaving
almost nothing from 3.3 V.
*How:* on each MAX7219 (U1–U4, LED-array sheet), connect V+ (pin 19) to `+5V` instead of `+3.3V`.
**Also move the ISET resistors** (R13–R16): each goes from ISET (pin 18) to V+, so their top end must
follow to `+5V`. They set the LED current: 9.53 kΩ ≈ 40 mA peak (re-check after the brightness test).
*Check:* no MAX7219 pin on `+3.3V`.

**2.2 Decoupling per MAX7219** (Issue #17).
*Why:* see "decoupling capacitor" above. The datasheet asks for 10 µF plus 100 nF at each chip's V+
*(verify)*; today each has 100 nF only (C19–C22).
*How:* add a 10 µF (0805, ≥10 V) next to each existing 100 nF, V+ to GND.

**2.3 Add a level shifter between the MCU and the MAX7219s.**
*Why:* a logic input reads "high" only above a threshold. The MAX7219 on 5 V needs ≥3.5 V for a high
*(verify)*; the STM32 outputs 3.3 V, which is below that. It might work on the bench and fail with
temperature or a different batch. A **74AHCT125** runs on 5 V, accepts anything above 2.0 V as high
(that's what the "T", for TTL thresholds, means) and outputs a full 5 V.
*How:* place `74xx:74AHCT125` (or the `74HC125` symbol with its value changed; same pin-out
*(verify)*), SOIC-14 or TSSOP-14.
- VCC → `+5V`, GND, plus a 100 nF decoupling capacitor.
- Three of its four buffers: input A ← MCU, output Y → MAX7219s:
  PB13 (`SPI2_CLK`) → CLK of U1–U4; PB15 (`SPI2_MOSI`) → DIN of U1; PB12 (`SPI2_LOAD`) → LOAD of U1–U4.
  Rename the nets on the MAX7219 side (e.g. `LED_CLK`, `LED_DIN`, `LED_LOAD`).
- Each buffer's /OE pin → GND (always enabled; the bar means active-low).
- The unused fourth buffer: input → GND, output unconnected (floating CMOS inputs can oscillate and
  draw current).
*Check:* the MCU's SPI pins connect only to the 74AHCT125; the MAX7219 inputs only to its outputs.

**2.4 Remove the MISO connection.**
*Why:* U4's DOUT (the end of the daisy chain) goes back to PB14. Nothing reads it, and after 2.1 it
swings to 5 V into a 3.3 V chip.
*How:* delete the wire; put a no-connect flag (X) on U4 pin 24 and on PB14.

**2.5 Change the matrix LED footprint.**
*Why:* the decided LED is a neutral-white (4000 K) 2835 mid-power lighting LED, sold in tight colour
bins so all letters match (`FEATURES.md` B5). The current footprint is a 2010 (5025 metric) part.
*How:* pick the exact LED first (parts shortlist, `hardware-requirements.md` §9). Then Tools → Assign
Footprints, select all 256 matrix LEDs and assign the matching footprint; check its pad layout and
polarity against the LED's datasheet (2835 LEDs often have a large anode or cathode pad).
*Check:* all 256 LEDs show the same new footprint.
*Status (2026-12-13):* ✅ done with 7.2. LED chosen: OSRAM DURIS E 2835 `GW JTLMS1.EM-GWH4-XX55-1`
(LCSC C5210950; 4000 K, CRI 80 min; JLCPCB stock 21,320, $0.0135 at 1500+). Footprint
`wordclock:LED_OSRAM_DURIS_E2835_HandSolder`, pad 1 = cathode (large pad). Value `4000K`, `LCSC` field set.
The minute-dot LEDs D257–D260 use the same LED and footprint (≈20 mA from 5 V through 100 Ω).

---

## Group 3: USB-C

**3.1 Replace the connector symbol** (Issue #9).
*Why:* P1 uses the `USB_C_Plug` symbol (the cable end) on a receptacle footprint (the socket). The
plug symbol has only one CC pin and one pair of data pins, so half the receptacle's pads have no
connection.
*How:* replace P1 with `Connector:USB_C_Receptacle_USB2.0_16P`, footprint
`Connector_USB:USB_C_Receptacle_HRO_TYPE-C-31-M-12` (a receptacle JLCPCB stocks; chosen 2026-12-13
with JLCPCB as the assembler). Check the pin names match the footprint's pads.

**3.2 Add the CC resistors.**
*Why:* a USB-C charger keeps its 5 V **off** until it detects a device. The device announces itself
with a 5.1 kΩ resistor to ground on the CC pin (called **Rd**). The cable connects only one of the
two CC pins, depending on which way up it's plugged in, so each CC pin needs its own resistor. Don't
share one resistor between CC1 and CC2: tied together they look like a different kind of accessory.
*How:* CC1 → 5.1 kΩ → GND; CC2 → 5.1 kΩ → GND.

**3.3 Join the data pins from both sides.**
*Why:* the receptacle has D+ and D− on both rows (A6/A7 and B6/B7) so the plug works either way up.
Only one side is connected today, so USB data would work with the cable one way up only.
*How:* connect A6 and B6 to `USB_CONN_D+`, A7 and B7 to `USB_CONN_D−` (to the USBLC6 as now). In
layout, keep the join right at the connector.

**3.4 Connect the shield.**
*Why:* the metal shell should be grounded for ESD and noise; today it's unconnected.
*How:* SHIELD → GND. (Some designs use 1 MΩ in parallel with 4.7 nF instead of a direct connection;
direct is fine for this clock.) The unused pins (SBU1/SBU2) get no-connect flags.

**3.5 Add the D+ pull-up** (Issue #14).
*Why:* when a USB device is plugged in, the computer detects it, and its speed, from a pull-up
resistor on one data line: 1.5 kΩ to 3.3 V on D+ means "full-speed device". Many microcontrollers
have it built in; the STM32F303x**C** doesn't *(verify: RM0316, USB section)*, and the board has none,
so USB would never be detected.
*How:* 1.5 kΩ from `USB_D+` (MCU side, PA12) to `+3.3V`.
*Option:* connect the resistor's top to a spare GPIO instead of 3.3 V. Driving that pin high
"plugs in" the device in software, which lets the firmware re-enumerate without unplugging. A fixed
connection to 3.3 V is simpler; choose that unless you want the option.

**Group 3 check:** CC1 and CC2 each reach GND through their own 5.1 kΩ; A6+B6 and A7+B7 are joined;
D+ has 1.5 kΩ to 3.3 V; no USB pin without a connection or no-connect flag.

---

## Group 4: MCU support, pins and existing chips

**4.1 Reset capacitor** (Issue #16).
*Why:* NRST resets the MCU when pulled low. It has an internal pull-up, but a long trace picks up
noise (256 LEDs switching nearby), and a short glitch resets the clock. ST recommends 100 nF from
NRST to GND.
*How:* 100 nF from `NRST` to GND (the Tag-Connect can still pull it low).

**4.2 Remove the unused 32.768 kHz crystal.**
*Why:* that crystal would let the STM32 keep time itself; the DS3231 does that job, so the parts are
unused (and its 242 kΩ series resistor is an unusual value).
*How:* delete Y2, C2, C9, R3; no-connect flags on PC14 and PC15.

**4.3 Tie the EEPROM address pins.**
*Why:* A0–A2 choose the EEPROM's I2C address. Floating pins rely on internal pull-downs; tying them
makes the address (0x50) certain.
*How:* U9 pins 1–3 → GND.

**4.4 DS3231 1 Hz output to the MCU.**
*Why:* the DS3231 can output a square wave exactly once a second on INT/SQW. Wired to an interrupt
pin, it lets the minute dots blink exactly on the second instead of polling (`FEATURES.md` K4). The
pin is open-drain, so it needs a pull-up.
*How:* U8 pin 3 → PC10 *(verify PC10 in CubeMX)*, with 10 kΩ from that net to `+3.3V`.

**4.5 Three buttons.**
*Why:* SET, hour/− and minute/+ (`FEATURES.md` S1, S2, S6). Each pulls its pin to ground when
pressed. The STM32 has internal pull-ups (≈40 kΩ), but the buttons sit near the bottom edge,
≈150 mm from the MCU: a long trace picks up noise. An external 10 kΩ pull-up is stiffer, and a
100 nF capacitor filters contact bounce and spikes (the firmware also debounces).
*How:* for each button: pin → button → GND; pin → 10 kΩ → `+3.3V`; pin → 100 nF → GND.
Pins: **PA0** hour/−, **PC4** minute/+, **PC5** SET. The minute button moves off **PB3**, which is the
debug trace pin (SWO) on the Tag-Connect (Issue #4). Use `Switch:SW_Push`; footprint chosen with the
enclosure (tall-actuator 6 × 6 mm tactile, e.g. Omron B3F).

**4.6 Status LEDs on the back.**
*Why:* decided in `FEATURES.md` B6/D9: no face opening; useful at bring-up. PA2 is needed for a
minute dot (4.7).
*How:* move D500's anode from PA2 to **PA4**. Optionally add a power LED (`+3.3V` → 1.5 kΩ → LED →
GND) and a second status LED on a spare pin. Placing them on the back is a layout step.

**4.7 Pin changes the firmware must follow** (no schematic action; for the firmware update):
I2C1 SCL is **PB8** (firmware uses PB6); buttons PA0/PC4/PC5; minute dots PA5/PA1/PA2/PA3
(TIM2 CH1–CH4); status PA4; SQW PC10; the 8 MHz crystal (HSE) for USB.
*Status (2026-12-13):* ✅ firmware follows the pins (SCL PB8, minute button PC4/EXTI4, SET PC5 read but
unused, dots PA5/PA1/PA2/PA3 as plain outputs, status PA4 off, PB14 pulled down). Not yet used: SQW
on PC10, PWM dimming of the dots, HSE and USB.

---

## Group 5: Minute dots (4 white LEDs in the corners)

**5.1 Four low-side MOSFET switches.**
*Why:* a white LED needs ≈3 V, too close to the STM32's 3.3 V output to light reliably or evenly.
Instead, each LED runs from 5 V, and a small N-channel MOSFET between the LED and ground acts as the
switch ("low-side"). The MCU drives the MOSFET's gate with a PWM signal (switching on and off
thousands of times a second), and the on-time sets the brightness, so the dots can dim at night like
the letters.
*How:* for each dot:
- `+5V` → resistor → LED anode; LED cathode → MOSFET drain; source → GND.
- **Resistor ≈100 Ω:** (5 V − ≈3 V LED) ÷ 0.02 A = 100 Ω, i.e. ≈20 mA at full on. Finalise with the
  chosen LED's forward voltage.
- Gate ← MCU pin, plus **100 kΩ from gate to GND**. *Why:* during reset the MCU pins float; the
  pull-down keeps the MOSFET, and so the LED, off.
- MOSFET: `Transistor_FET:AO3400A` (SOT-23): fully on with a 2.5 V gate, so 3.3 V is plenty.
- Pins and positions: **+1 top-left ← PA5**, **+2 top-right ← PA1**, **+3 bottom-right ← PA2**,
  **+4 bottom-left ← PA3** (TIM2 channels 1–4 *(verify in CubeMX)*).
- LED: the same 4000 K part as the matrix.

**Group 5 check:** four identical channels; each gate has its pull-down; no LED pin on an MCU pin.

---

## Group 6: Light sensor

**6.1 Add the VEML7700.** *Done 2026-12-13 (U11, C31 on the Clock & memory sheet).* Order the **VEML7700-TT** (top view); the -TR looks sideways. Footprint `wordclock:VEML7700-TT` (project library) uses the datasheet's top-view pads (4 × 0.7 × 1.6 mm, 1.27 mm pitch), pin 1 on the left with the leads toward you; its origin is the centre of the sensing area, so in layout it goes directly under the face hole. The datasheet doesn't dimension pad-to-body for the -TT: check against a real part before ordering boards. The optional 10 Ω + 10 µF supply filter from the application circuit is left out (the 3.3 V rail is clean).
*Why:* automatic brightness (`FEATURES.md` B3). It talks over the existing I2C bus, which is a
shared two-wire bus: each chip has its own address (EEPROM 0x50, RTC 0x68, VEML7700 0x10
*(verify)*), so it needs no extra MCU pin.
*How:* if KiCad has no symbol, make one in the project library (Group 0): 4 pins, per the datasheet.
- VDD → `+3.3V`, plus 100 nF next to it; GND.
- SDA → `I2C1_SDA`, SCL → `I2C1_SCL` (the existing 4.7 kΩ pull-ups serve the whole bus).
- Layout later: **front** of the board at (175, 342.5) mm, behind the 3 mm face hole.
*Check:* the I2C nets now have four chips (MCU, RTC, EEPROM, sensor) and one pair of pull-ups.

---

## Group 7: Ready for hand soldering and JLCPCB assembly

Added 2026-12-13, when JLCPCB was chosen as the assembler and the first boards may be hand-soldered.

**7.1 No passives smaller than 0603.**
*Why:* 0402 parts (1.0 × 0.5 mm) are hard to solder by hand; 0603 is easy and costs nothing extra
in assembly. Eighteen parts are 0402 today.
*How:* Tools → Assign Footprints; change every `C_0402_1005Metric` to `C_0603_1608Metric` and every
`R_0402_1005Metric` to `R_0603_1608Metric`.
*Check:* no footprint name contains `0402`.

**7.2 Matrix LED footprint for both methods** (with 2.5).
*Why:* an iron needs pads that stick out past the LED body; reflow works either way.
*How:* start from the chosen LED's recommended land pattern and lengthen the pads outward by
≈0.5 mm, as KiCad's `_HandSolder` footprints do. Saved in the project footprint library.
*Status (2026-12-13):* ✅ done: OSRAM datasheet v1.10 recommended pad, outer ends +0.5 mm; paste
apertures kept at the datasheet stencil size so reflow gets the intended solder volume.

**7.3 Record the LCSC part number of every part.**
*Why:* JLCPCB's assembly order is generated from the BOM; with an `LCSC` field on each symbol the BOM
is ready, and the stock check is done once.
*How:* add a field named `LCSC` (e.g. `C165948`) to each symbol; Claude can look the numbers up.
*Status (2026-12-13):* 🚧 35 of 37 BOM lines done (BT1 hand-soldered), from two JLCPCB BOM Tool passes (2026-12-13). Matrix and minute-dot LEDs: C5210950 (see 2.5).
MAX7219: the GR copy `MAX7219WS24ARAE` (C49443603), accepted by the owner for now. Second BOM Tool pass (2026-12-13): R2 C23182, U5 C65361 (STM32F303RCT6, only 36 in stock at
JLCPCB, $9.94), L1 C1002 (Sunlord GZ1608D601TF), F1 C2442489 (Eaton PTS12066V100, 1 A hold, 6 V),
Y1 C524714 (SJK 7U08000E10UCG, 8 MHz, 10 pF load, ±10 ppm), SW1 C221841 (C&K PCM12SMTR).
Owner decisions: U7 C23380830 and U6 C2827654 (TECH PUBLIC AP2112K-3.3 / USBLC6-2SC6) accepted;
C23 C970685 (DMBJ RVT1E101M0607, 100 µF 25 V, 6.3 × 7.7 mm, 2800 h at 105 °C; JLCPCB stock 20,113;
Würth and Panasonic 16 V parts were pre-order only; in-stock fallbacks KNSCHA C5250962, Lelon C249768); BT1 Keystone 3002 hand-soldered by the owner (not at LCSC), so it stays in the
BOM but is left out of the placement file. Still open: SW2–SW4 (footprint waits on the enclosure).

---

## After the schematic

1. Full ERC: everything left is either fixed or deliberately excluded (e.g. off-grid warnings from
   KiCad 7).
   ✅ 2026-12-13: no errors. Left: `endpoint_off_grid` (cosmetic, old wiring) and
   `lib_symbol_mismatch` for U5 and U6 (embedded symbols kept: the library versions move the pins
   off their wires, so don't accept "Update Symbols from Library" for those two).
2. Claude re-exports the netlist and checks every group against this list.
   ✅ 2026-12-13: all 65 checks pass (groups 1–7: power sources and nets, MAX7219 on 5 V with
   decoupling, level shifter wiring, USB-C CC/data/shield/D+ pull-up, NRST cap, EEPROM address,
   SQW, buttons, status LED, minute-dot channels, four chips and one pull-up pair on I2C, no 0402).
   U4 DOUT stays on the shared sheet's `MISO` label: in the last block it connects to nothing, which
   is correct (a no-connect flag would break the chain in blocks 1–3).
3. Update `schematics.ioc` (CubeMX) with the final pin map to confirm the alternate functions.
   2026-12-13: Claude rewrote the pin section by hand to the r1 netlist: SPI2 transmit-only
   (PB13 SCK, PB15 MOSI) + PB12 LOAD output; I2C1 PB7 SDA / PB8 SCL; TIM2 CH1–CH4 PWM on PA5/PA1/PA2/
   PA3 (dots 1–4); EXTI falling on PA0/PC4/PC5 (buttons, pull-ups) and PC10 (SQW); PA4 status output;
   USB PA11/PA12; HSE on PF0/PF1 (LSE removed); SWD + SWO on PB3. ✅ Confirmed with STM32CubeMX 6.8
   in script mode (`config load` + `config saveas`): it keeps every pin setting unchanged, so there
   are no conflicts. Still open (optional, owner in the GUI): the clock tree (HSE 8 MHz → PLL ×9 =
   72 MHz, USB /1.5 = 48 MHz); the file's clock section is still the old HSI default.
4. Then the board layout list: USB receptacle near the MCU, buttons and status LEDs on the back toward
   the bottom, minute dots in the corners, sensor at the bottom centre, mounting holes moved
   (Issue #10), the unconnected LED rows fixed (D242–D245), and the 5 V LED supply routed wide.
