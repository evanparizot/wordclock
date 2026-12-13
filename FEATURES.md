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
| T3 | Minutes between the fives (+1 to +4) | 🔶 | 4 LEDs + GPIO (**not on the board**, Issue #4) | Shows the LEDs for the minutes past; the newest one blinks at 1 Hz | 4 holes in the face (**position ❓**) | See D3 |
| T4 | Face chosen at build time (`default`, `am`) | ✅ | — | `WORDCLOCK_LAYOUT` | One printed face per layout | |
| T5 | Date events: messages lit all day on set dates (`am`: birthdays, anniversary) | 🔶 | — | Implemented | — | Waiting on the real dates; needs the RTC date set (S3) |
| T6 | Daylight saving time | ❓ | — | Automatic needs the date (S3) and a DST rule | — | See D2 |

## 2. Keeping time

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| K1 | Accurate timekeeping (±2 ppm) | ✅ | DS3231 RTC | Reads the time every 500 ms | — | |
| K2 | Keeps time through power loss | ✅ | CR2032 holder | — | Battery reachable for replacement? | |
| K3 | Network time sync (Wi-Fi) | ⛔ | Would need an extra chip (e.g. ESP32) | Large | Antenna clearance | Assumed not needed; see D7 |

## 3. Setting the clock

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| S1 | Set hour with a button (hold to repeat) | ✅ | Button (**not on the board**, Issue #4) | EXTI, debounce, hold-repeat | Button access (**position ❓**) | |
| S2 | Set minutes with a button (hold to repeat) | ✅ | Button (**not on the board**; firmware pin PB3 conflicts with SWO) | As S1 | As S1 | |
| S3 | Set the date | ❓ | Third button and/or USB | Not implemented (Issue #7) | — | See D1 |
| S4 | Set from a computer over USB | ❓ | USB data lines are wired | USB serial (CDC) not implemented; needs the 8 MHz crystal | USB port reachable | See D1 |

## 4. Brightness and display

| # | Feature | Status | Board | Firmware | Enclosure / face | Notes |
|---|---|---|---|---|---|---|
| B1 | Night dimming at fixed hours (9 PM–4:59 AM) | ✅ | — | `config.rs` | — | |
| B2 | Brightness and night hours adjustable on the clock, saved | 📋 | EEPROM (on the board) | Settings struct, menu, EEPROM storage | — | Plan in `PROGRESS.md`; needs a way to set (D1) |
| B3 | Automatic brightness from room light | ❓ | Light sensor on an ADC pin | Read and smooth the sensor | Small hole in the face | See D4 |
| B4 | Heartbeat dot blinking each second | ✅ | — | One matrix LED | — | Position under the new grids unchecked (Issue #5) |
| B5 | LED colour | ❓ | Sets the MAX7219 supply and ISET resistor | — | Face and diffuser tested together | See D5 |
| B6 | Status LED | ❓ | On the board (PA2) | Not used | Hidden behind the face unless given a hole | See D9 |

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
| M3 | Wall hanging | ❓ | Mounting holes (currently asymmetric, Issue #10) | — | Hanger or keyhole slots, depth ≈30–40 mm | See D8 |
| M4 | Controls and ports position | ❓ | Placement of buttons, USB-C, SW1 | — | Openings in the case | See D8 |

## Decisions

| # | Question | Options | Leaning / notes |
|---|---|---|---|
| D1 | How the clock is set (time, date, settings) | Two buttons with long-press menus · a third "set" button · USB from a computer · buttons + USB | — |
| D2 | Daylight saving time | Manual (press hour twice a year) · automatic with a fixed rule (e.g. US) | Automatic needs D1 to support setting the date |
| D3 | Minute LEDs | Keep (where? colour?) · drop | Corners within the 25 mm margin is one option |
| D4 | Light sensor | Add · footprint only · none | Footprint only costs nothing |
| D5 | Letter LED colour | White · warm white · a colour | Test through the real vinyl and diffuser first |
| D6 | Power | USB only · USB + battery | USB only assumed |
| D7 | Network time | None · add Wi-Fi module | None assumed |
| D8 | Physical layout | USB-C, buttons and SW1 on the back centre · an edge · the side of the case; hanging method | — |
| D9 | Status LED | Keep hidden · move to the back · hole in the face · drop | — |
