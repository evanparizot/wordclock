# Features

The clock's capabilities: what it does, what is planned, and what is still to be decided. This is
the source for the other documents: `schematics/hardware-requirements.md` turns these features into
board requirements and a pin map, and `PROGRESS.md` tracks the work. When a decision is made here,
update those two.

**Status:** ✅ Have (firmware works on the breadboard; nothing is fabricated yet) · 🔶 Partial ·
📋 Planned · ❓ Decide · ⛔ Won't do (for now)

**Impact columns:** what the feature needs from the **board** (PCB), the **firmware**, and the
**enclosure / face**.

## 1. Telling the time

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| T1 | Time in words, 5-minute steps ("IT IS TWENTY PAST THREE") | ✅ | 4× MAX7219, 256 LEDs | Frames generated from `layouts/` | Letter face, 20 mm pitch | |
| T2 | Time of day: IN THE MORNING / AFTERNOON / EVENING / AT NIGHT | ✅ | — | `[[time.period]]` in the layout | — | Morning 5–11, afternoon 12–16, evening 17–20, night 21–4 |
| T3 | Minutes between the fives (+1 to +4) | 🔶 | 4 **white** LEDs in the **four corners** (decided 2026-12-13), driven from 5 V through MOSFETs with PWM (white LEDs need ≈3 V, too close to the 3.3 V GPIO); **not on the board yet** (Issue #4). DS3231 1 Hz SQW to an EXTI pin for exact edges (K4) | Done: the LEDs for the minutes past light; the newest one blinks 1 s on / 1 s off with the RTC's seconds. To do: PWM brightness that follows day/night dimming, so the dots match the letters | 4 mm dot holes in the face corners, centred 7.5 mm from each edge: **generated in the face SVG** (`[face]` `minute_dots…`); frame must not cover them | Order proposed clockwise from top-left: +1 TL, +2 TR, +3 BR, +4 BL |
| T4 | Face chosen at build time (`default`, `am`) | ✅ | — | `WORDCLOCK_LAYOUT` | One printed face per layout | |
| T5 | Date events: messages lit all day on set dates (`am`: birthdays, anniversary) | 🔶 | — | Implemented | — | Waiting on the real dates; needs the RTC date set (S3) |
| T6 | Daylight saving time | 📋 | — | Automatic, from the timezone rule (S5) | — | Decided 2026-12-13 (D2) |

## 2. Keeping time

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| K1 | Accurate timekeeping (DS3231MZ: ±5 ppm, ≈2.6 min/year; corrected over USB or the buttons) | ✅ | DS3231 RTC | Reads the time every 100 ms | — | |
| K2 | Keeps time through power loss | ✅ | CR2032 holder | — | Battery reachable for replacement? | |
| K4 | Exact 1 Hz tick from the RTC | 📋 | **Add:** DS3231 INT/SQW (U8 pin 3, open-drain, unconnected now) to an EXTI pin with a pull-up | Drive the blink from the interrupt instead of polling | — | Gives second-exact blink edges (T3) |
| K5 | RTC keeps UTC; the clock shows local time | 📋 | — | Convert UTC → local with the timezone rule before choosing words and date events | — | Needed for S5: changing timezone or DST never touches the RTC |
| K3 | Network time sync (Wi-Fi) | ⛔ | Would need an extra chip (e.g. ESP32) | Large | Antenna clearance | Assumed not needed; see D7 |

## 3. Setting the clock

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| S1 | Set hour with a button (hold to repeat) | ✅ | Button on PA0 (r1 board, 4.5 in the change list) | EXTI, debounce, hold-repeat | Button access (**position ❓**) | |
| S2 | Set minutes with a button (hold to repeat) | ✅ | Button on PC4 (r1 board; moved off PB3/SWO, firmware follows since 2026-12-13) | As S1 | As S1 | |
| S3 | Set the date | 📋 | Buttons (S6) and USB (S4) | Not implemented (Issue #7) | — | Decided 2026-12-13 (D1) |
| S4 | Set time, date and timezone from a computer over USB | 📋 | USB data lines are wired | USB serial (CDC) with simple text commands; needs the 8 MHz crystal | USB port reachable | Decided 2026-12-13 (D1) |
| S5 | Set the timezone, with automatic DST | 📋 | EEPROM (on the board) to save it | Store a POSIX-style rule (e.g. `PST8PDT,M3.2.0,M11.1.0`: offset plus DST start/end). Buttons choose from a short preset list; USB can set any rule | — | Decided 2026-12-13 |
| S6 | Settings menu on the buttons (date, timezone, brightness) | 📋 | **3 buttons for r1** (decided 2026-12-13): SET, hour/−, minute/+ | SET steps through the menu; hour/minute change the value. Values drawn on the grid: month and hour as the words ONE–TWELVE, the day as pixel digits, the timezone from a short numbered preset list | Button access (D8) | A rotary encoder with push is the candidate for a later revision |

## 4. Brightness and display

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| B1 | Night dimming at fixed hours (9 PM–4:59 AM) | ✅ | — | `config.rs` | — | |
| B2 | Brightness and night hours adjustable on the clock, saved | 📋 | EEPROM (on the board) | Settings struct, menu, EEPROM storage | — | Plan in `PROGRESS.md`; needs a way to set (D1) |
| B3 | Automatic brightness from room light | 📋 | **I2C ambient-light sensor** (e.g. VEML7700, OPT3001, BH1750) on the existing I2C1 bus, on the front of the PCB at the bottom centre of the border (175, 342.5 mm) | Read about once a second; smooth over 10–30 s; logarithmic light → brightness curve between user min/max (EEPROM settings); hysteresis; minute dots follow via PWM. Fixed night hours (B1) stay as a fallback | 3 mm hole in the face, **generated in the face SVG** (`[face]` `light_sensor…`); diffuser cut away in front of it; own sealed baffle chamber so the clock's LEDs don't reach it | Decided 2026-12-13 (D4) |
| B4 | ~~Heartbeat letter blinking each second~~ | ⛔ | — | **Removed 2026-12-13**: a flickering letter looks like a fault, and the minute dots already blink with the seconds. A heartbeat can go on a back status LED instead (B6) | — | |
| B5 | LED colour | 📋 | **Neutral white (≈4000 K)** for all 256 letters and the 4 corner dots: one part, one bin (one reel), ≈120° viewing angle. MAX7219 on 5 V (Issue #8). Consider a common package (3528 or 1206) instead of the current 2010 (5025 metric) footprint | — | Face and diffuser tested together | Decided 2026-12-13 (D5). Current (ISET) still to confirm on the breadboard |
| B6 | Status LED(s) | 📋 | On the **back** of the PCB; more than one if useful (e.g. power, MCU running, USB). Board has one, D500 on PA4 (firmware sets it up, off) | Planned: heartbeat while running, error codes, USB activity. Mainly for bring-up and servicing | **No face opening.** Covered by the back plate; seen with it off (a small window or light pipe is optional) | Decided 2026-12-13 (D9) |

## 5. Power, updates and reliability

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| P1 | USB-C power | 🔶 | On the board; **CC resistors missing** (Issue #9), **MAX7219 on 3.3 V** (Issue #8) | — | Port position and cable path | See D8 |
| P2 | Battery operation | ⛔ | — | — | — | The display would drain a battery in hours; see D6 |
| P3 | Firmware update over USB (no debug probe) | 📋 | BOOT0 switch SW1 (on the board) | Built-in STM32 bootloader | Switch reachable | Check DFU support in AN2606 |
| P4 | Debug and programming | ✅ | Tag-Connect TC2030 | — | Access with the back open | |
| P5 | Keeps running after an SPI/I2C error | 📋 | — | Replace `.unwrap()`; panic handler that resets | — | Issues #1, #2 |

## 6. Physical

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| M1 | 350 × 350 mm face, 16 × 16 letters | ✅ | r1 board size | — | Face SVGs generated | |
| M2 | Face: blackout vinyl on acrylic, diffuser, baffle grid | 📋 | Mounting holes clear the baffle | — | `graphics/face-construction.md` | |
| M3 | Wall hanging **and** desk stand | 📋 | Mounting holes (currently asymmetric, Issue #10) | — | **French cleat** on the wall, with a keyhole in the cleat for an optional **single nail**; bottom spacers as thick as the cleat; **easel** stand (proposed: a leg hooking onto the same cleat). Enclosure E14–E15 | Decided 2026-12-13 |
| M4 | Controls and ports position | 📋 | **Buttons** (3) and SW1 (BOOT0) on the back toward the **bottom**, hidden when the clock hangs; tilting the bottom of the clock out reaches them. **USB-C:** the board keeps an ordinary horizontal receptacle wherever routing is easiest (near the MCU); the user-facing port is panel-mounted in the enclosure (M5) | Button labels on the back (silkscreen or case) | Buttons reachable through or under the back panel | Decided 2026-12-13 (D8) |
| M5 | USB-C port for wall or stand | 📋 | — (the board receptacle is joined by a short internal USB-C extension) | — | **Panel-mount USB-C** facing backwards in a **pocket** near the bottom of the back panel (≈10–12 mm deep), with a **channel** to the bottom edge. On a stand: straight cable out the back. On a wall: 90° cable turns down into the channel and exits at the bottom, clock hangs flush. The enclosure takes the plugging force, not the PCB. Buy the 90° cable before final dimensions (plug bodies vary ≈6–8 mm thick, 15–20 mm long) | Decided 2026-12-13 |

## Decisions

| # | Question | Options | Leaning / notes |
|---|---|---|---|
| D1 | How the clock is set (time, date, settings) | ~~Two buttons · third button · USB · buttons + USB~~ | **Decided 2026-12-13: buttons + USB**, setting time, date and timezone. **r1 has 3 buttons** (SET, hour/−, minute/+); a joystick was considered and rejected (hard to use from behind, mechanical load); a rotary encoder is the option for a later revision |
| D2 | Daylight saving time | ~~Manual · automatic~~ | **Decided 2026-12-13: automatic**, from the timezone setting (S5); the RTC keeps UTC (K5) |
| D3 | Minute LEDs | ~~Keep · drop~~ | **Decided 2026-12-13: keep, white, in the four corners.** Moves the PCB mounting holes (they sit in the corners now) |
| D4 | Light sensor | ~~Add · footprint only · none~~ | **Decided 2026-12-13: add** an I2C ambient-light sensor behind a hole at the bottom centre of the border; fixed night hours kept as a fallback |
| D5 | Letter LED colour | ~~White · warm · cool · a colour~~ | **Decided 2026-12-13: neutral white (≈4000 K)** for r1. RGB is for a later revision (see below) |
| D6 | Power | USB only · USB + battery | USB only assumed |
| D7 | Network time | None · add Wi-Fi module | None assumed |
| D8 | Physical layout | ~~back centre · an edge · the side of the case~~ | **Decided 2026-12-13:** buttons on the back toward the bottom (hidden); USB-C as a panel-mount port in a back pocket with a channel to the bottom edge (M5), so the clock works on a wall or a stand. Replaces an earlier same-day choice of a downward-facing board-edge port. Hanging/stand method still open (M3) |
| D9 | Status LED | ~~Keep hidden · back · face hole · drop~~ | **Decided 2026-12-13:** on the back of the board, several if useful, no face opening; the face heartbeat letter is removed |

## Later revisions: RGB

r1 is white only. An RGB version can't use the MAX7219s; it would be a new board, most likely with
addressable LEDs (SK6812/WS2812-type, possibly RGBW). To let that board drop into the same
enclosure, treat these as a fixed interface from r1 on:

- Board outline 350 × 350 mm; LED grid 16 × 16 at 20 mm pitch, first LED centre 25 mm from each edge.
- Minute dots (7.5 mm from each corner edge) and the light sensor (bottom centre of the border).
- Mounting-hole positions (fixed when r1 is re-laid out, Issue #10).
- Positions of the buttons, the internal USB-C extension's receptacle and the back-side status LEDs.

The layout files, face SVG, baffle and enclosure carry over; only the firmware's output stage changes
(the layout tool would generate per-LED data instead of MAX7219 bitmasks).

### Later revisions: other LED drivers

Noted 2026-12-13; r1 keeps the MAX7219 (owner decision). For a later white board, an I²C matrix
driver with per-LED PWM, e.g. Lumissil **IS31FL3733** or **IS31FL3741**, would replace all four
MAX7219s: words could fade, per-LED brightness could be evened out, and it would share the RTC's I²C
bus at 3.3 V (no 74AHCT125, no SPI). Costs: the LED-array sheet is rewired to the chip's own matrix,
the display firmware and the layout tool's output change, and the packages are probably QFN (hard to
hand-solder). Package, stock and price not yet checked. An RGB board would change the driver anyway
(see above), so decide this together with RGB.

