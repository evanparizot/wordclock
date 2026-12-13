# Hardware requirements (draft)

What the PCB must provide so the firmware's feature set can be built on it. This fixes the
**hardware interface**: inputs, outputs, sensors, power and mechanical constraints. Purely
software features (menus, layouts, events, dimming rules) can keep changing after fabrication.

Status of each item: **Have** = in the `wordclock-r1` schematic now · **Fix** = present but
needs changing · **Add** = missing · **Decide** = owner decision needed.

Sources: `wordclock-r1` schematic and PCB, `schematics.ioc`, firmware `setup.rs` / `main.rs`
(as of 2026-12-13). Connectivity was read from the KiCad files without a netlist export
(no `kicad-cli` here), so items marked "confirm" should be checked in KiCad.

## 1. Feature → hardware

| Firmware feature | Hardware it needs | Status |
|---|---|---|
| Show the time (16×16 word matrix) | 4× MAX7219, 256 LEDs, 20 mm pitch | Have (supply voltage: **Fix**, see §3) |
| Keep time without power | DS3231MZ RTC + CR2032 holder (BT1) | Have |
| Set hour / minute | 2 buttons on EXTI-capable pins | **Add** (not on the board; Issue #4) |
| Set the **date** (needed for events; Issue #7) and settings (brightness, night hours) | A third "set/mode" button, **or** USB serial from a computer | **Decide** (§6) |
| Store settings | AT24CS02 EEPROM on I2C1 (addr 0x50; DS3231 is 0x68) | Have |
| Minute indicators (+1 to +4 past the five) | 4 LEDs on GPIO, holes in the face | **Add** / **Decide** position and drive (§4) |
| Automatic brightness | Light sensor on an ADC pin, hole in the face | **Decide** (recommended: add footprint, fitting optional) |
| Heartbeat / status | Status LED (`LED_STATUS`) | Have. Covered by the face unless it gets a hole (**Decide**) |
| Set time/date/settings from a computer | USB device (D+/D−, 1.5 kΩ D+ pull-up, ESD) | Have (CubeMX configures USB CDC). Firmware must use the 8 MHz HSE crystal for the 48 MHz USB clock |
| Programming and debug | Tag-Connect TC2030 (SWDIO, SWCLK, NRST, SWO) | Have |

## 2. Proposed STM32F303RCT6 pin map

Kept where the firmware already uses a pin; changed only to resolve conflicts. Validate the
final map in STM32CubeMX (`schematics.ioc` is currently incomplete: it lacks I2C1 and
LOAD) before updating the schematic.

| Function | Pin | Peripheral | Firmware today | Change |
|---|---|---|---|---|
| MAX7219 CLK | PB13 | SPI2_SCK (AF5) | PB13 | — |
| MAX7219 DIN | PB15 | SPI2_MOSI (AF5) | PB15 | — |
| MAX7219 LOAD | PB12 | GPIO out | PB12 | — |
| (SPI2 MISO) | PB14 | — | configured, unused | Free it: the MAX7219 chain needs no MISO |
| RTC + EEPROM SCL / SDA | PB6 / PB7 | I2C1 (AF4) | PB6 / PB7 | — |
| USB D− / D+ | PA11 / PA12 | USB FS | — | — |
| SWDIO / SWCLK / SWO | PA13 / PA14 / PB3 | SYS | — | **PB3 stays SWO** (it's wired to the Tag-Connect) |
| Button: hour / up | PA0 | EXTI0 | PA0 | — |
| Button: minute / down | PC4 | EXTI4 | **PB3** | **Move off PB3** (SWO conflict, Issue #4) |
| Button: set / mode | PC5 | EXTI9_5 | — | New (if chosen, §6) |
| Minute LEDs 1–4 | PA1–PA4 | GPIO out | PA1–PA4 | — (drive circuit depends on LED colour, §4) |
| Light sensor | PC0 | ADC (verify channel in CubeMX) | — | New (if chosen) |
| Status LED | `LED_STATUS` net | GPIO out | — | Confirm which pin it is on |
| HSE 8 MHz / LSE 32.768 kHz | PF0–PF1 / PC14–PC15 | RCC | firmware uses HSI | Use HSE if USB is used. LSE is unused (the DS3231 keeps time) |

Firmware notes for this map: RTIC currently uses **EXTI1** as its software-task dispatcher,
so no button should use EXTI line 1 (or the dispatcher must move). Buttons on EXTI lines that share an interrupt
(5–9, 10–15) are fine; the handler checks which line fired.

## 3. Power

| Item | Status | Notes |
|---|---|---|
| USB-C receptacle (GCT USB4115-03-C), 1 A polyfuse, USBLC6 ESD | Have | |
| CC1/CC2 5.1 kΩ pull-downs | **Fix (confirm)** | Not found in the schematic. Without them USB-C-to-C chargers supply no power |
| 3.3 V buck (MP2359, ≈1.2 A max) for MCU, RTC, EEPROM | Have | |
| **MAX7219 supply** | **Fix (confirm)** | The LED-array sheet ties the MAX7219 `V+` to +3.3 V. The datasheet requires **4.0–5.5 V**. Recommended: power the MAX7219s from 5 V (VBUS after the fuse), not from the buck |
| Logic levels 3.3 V → MAX7219 at 5 V | **Add** | At 5 V the MAX7219 needs ≥ 3.5 V for a logic high. Add a 5 V-powered buffer such as a 74AHCT125 on CLK, DIN and LOAD (MAX7219 DOUT→DIN between chips is already 5 V) |
| Power budget | Check | ISET = 9.53 kΩ (≈ 40 mA segment current). All 256 LEDs at full intensity could approach ~1.3 A; normal clock use is far lower. Firmware should cap intensity and never light every LED |
| SW1 (slide switch, SPDT) and Q (AO3401A P-FET) | Confirm | Purpose not clear from the files (power switch / reverse protection / USB pull-up control?). Document it |

## 4. LEDs and optics

| Item | Status | Notes |
|---|---|---|
| Matrix LED colour | **Decide** | Footprint is 2010 (5025 metric). White/blue LEDs (≈3 V forward) need the MAX7219 on 5 V. Pick colour after testing brightness through the real vinyl + diffuser stack |
| ISET resistor (9.53 kΩ) | Check | Re-select after the brightness test |
| Minute LEDs | **Decide** | Where (e.g. the four corners, inside the 25 mm margin) and how to drive them: 3.3 V GPIO + resistor works for red; white needs a transistor to 5 V |
| Status LED | **Decide** | Currently near the board centre, between letter cells; hidden behind the face. Move to the back, or give it a hole |
| Light sensor | **Decide** | Phototransistor + load resistor to an ADC pin; needs a small hole or a thin spot in the face |

## 5. Mechanical (enclosure interface)

| Item | Status | Notes |
|---|---|---|
| Board 350 × 350 × 1.6 mm; LED grid centred, first LED centre 25 mm from each edge | Have | Matches the face SVG (`graphics/face-construction.md`) |
| 4× M4 mounting holes | **Fix** | At (9.3, 9.0), (344.6, 6.5), (9.1, 340.8), (342.1, 341.8) mm from the top-left corner: not symmetric (up to 3.6 mm off). Put them on a regular pattern so the enclosure and baffle can be designed around them |
| USB-C receptacle at the board centre on the back, horizontal | **Decide** | The plug enters parallel to the board in the middle of the back: the enclosure needs clearance and a cable path. Moving it to an edge is usually easier for a wall clock |
| Buttons, slide switch | **Decide** | Where the user reaches them: back, top or side edge. SW1 is currently at the board centre on the back |
| Stack depth (front to back) | Estimate | 3 mm acrylic + vinyl + 3 mm diffuser + 10–15 mm baffle + 1.6 mm PCB + back-side parts (tallest: CR2032 holder, USB plug) + back panel: roughly 30–40 mm |
| Baffle grid | Later | 16 × 16 cells at 20 mm, must clear the LEDs and the mounting holes |

## 6. Decisions needed

1. **Third button** for date and settings, or rely on **USB serial** from a computer (or both)?
2. **Matrix LED colour** (this sets the MAX7219 supply and ISET).
3. **Minute LEDs:** keep? Position and colour.
4. **Light sensor:** add it (recommended, at least the footprint)?
5. **Status LED:** keep, move to the back, or give it a hole in the face?
6. **USB-C and button placement:** centre back as now, or at an edge?
7. **Build order:** fabricate the 160 mm `wordclock-proto-r1` (one 8 × 8 module plus the full controller) first to
   check the electronics before the 350 mm board. It needs the same fixes from §3.

## 7. Suggested order

1. Answer §6.
2. Breadboard: MAX7219 at 5 V with a level shifter and the chosen LEDs, behind the real vinyl and
   diffuser; light sensor if wanted.
3. Update the CubeMX file, then the schematic, then the firmware pin map (firmware follows the board).
4. Lay out and fabricate the proto board; bring it up.
5. Enclosure concept → r1 placement → r1 fabrication → enclosure details and baffle.
