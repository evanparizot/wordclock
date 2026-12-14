# Hardware requirements (draft)

What the PCB must provide so the firmware's feature set can be built on it. This fixes the
**hardware interface**: inputs, outputs, sensors, power and mechanical constraints. Purely
software features (menus, layouts, events, dimming rules) can keep changing after fabrication.

Status of each item: **Have** = in the `wordclock-r1` schematic now · **Fix** = present but
needs changing · **Add** = missing · **Decide** = owner decision needed.

Sources: `wordclock-r1` schematic and PCB, `schematics.ioc`, firmware `setup.rs` / `main.rs`
(as of 2026-12-13). Schematic facts were confirmed from a netlist exported with `kicad-cli` 10.0.8,
and an ERC was run (§8).

## 1. Feature → hardware

The full feature list, with status and decisions, is in [`FEATURES.md`](../FEATURES.md). This table covers
only the features that need something from the board; keep it in step with that file.

| Firmware feature | Hardware it needs | Status |
|---|---|---|
| Show the time (16×16 word matrix) | 4× MAX7219, 256 LEDs, 20 mm pitch | Have (supply voltage: **Fix**, see §3) |
| Keep time without power | DS3231MZ RTC + CR2032 holder (BT1) | Have |
| Set hour / minute | 2 buttons on EXTI-capable pins | **Add** (not on the board; Issue #4) |
| Set time, **date** (Issue #7) and **timezone**, and settings | Buttons **and** USB serial (decided 2026-12-13). 3 buttons for r1 (SET, hour/−, minute/+) | **Add** buttons; USB: Have |
| Second-exact minute-LED blink | DS3231 INT/SQW → MCU EXTI pin | **Add** |
| Store settings | AT24CS02 EEPROM on I2C1 (addr 0x50; DS3231 is 0x68) | Have |
| Minute indicators (+1 to +4 past the five) | 4 LEDs on GPIO, holes in the face | **Add** / **Decide** position and drive (§4) |
| Automatic brightness | I2C ambient-light sensor on I2C1, hole in the face | **Add** (decided 2026-12-13) |
| Status / bring-up | Status LED(s) on the **back** of the board (decided 2026-12-13); one now (`LED_STATUS`, PA2); more if useful (e.g. power, USB) | **Fix**: move to the back side |
| Set time/date/settings from a computer | USB device (D+/D−, 1.5 kΩ D+ pull-up, ESD) | **Fix**: D+/D− and ESD are there, but there is **no D+ pull-up** (R4, the only 1.5 kΩ, is the status LED's resistor; corrected 2026-12-13) and D+/D− are wired on one side of the connector only (§10). CubeMX configures USB CDC. Firmware must use the 8 MHz HSE crystal for the 48 MHz USB clock |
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
| (SPI2 MISO) | PB14 | SPI2_MISO | configured, unused | On the board it's wired to the last MAX7219's DOUT. Harmless; firmware can ignore it |
| RTC + EEPROM SCL / SDA | **PB8** / PB7 | I2C1 (AF4) | **PB6** / PB7 | **Firmware moves SCL to PB8**: the board wires SCL to PB8 (both are valid I2C1_SCL pins) |
| USB D− / D+ | PA11 / PA12 | USB FS | — | — |
| SWDIO / SWCLK / SWO | PA13 / PA14 / PB3 | SYS | — | **PB3 stays SWO** (it's wired to the Tag-Connect) |
| Button: hour / up | PA0 | EXTI0 | PA0 | — |
| Button: minute / down | PC4 | EXTI4 | **PB3** | **Move off PB3** (SWO conflict, Issue #4) |
| Button: set / mode | PC5 | EXTI9_5 | — | **New, required** (3 buttons for r1, decided 2026-12-13) |
| DS3231 INT/SQW (1 Hz) | PC10 (verify in CubeMX) | EXTI15_10, pull-up | — | **New:** U8 pin 3 is unconnected on the board. Open-drain, needs a pull-up (10 kΩ to 3.3 V). Gives the exact 1 Hz tick for the minute-LED blink (FEATURES K4) |
| Minute LEDs 1–4 (white, corners) | PA5, PA1, PA2, PA3 = TIM2 CH1–CH4 (verify in CubeMX) | TIM2 PWM | PA1–PA4 | **Changed 2026-12-13:** white LEDs get PWM for brightness, so use the four TIM2 channels. Each drives an N-MOSFET (e.g. 2N7002) switching the LED + resistor from 5 V |
| Status LED(s) | PA4 (+ spare GPIOs if more are added) | GPIO out | — | Moves off PA2 to free TIM2 CH3. On the back of the board |
| Light sensor | — (I2C1, shared with the RTC and EEPROM) | I2C1 | — | **New**, no extra pin. Check its address doesn't clash with 0x50 (EEPROM) or 0x68 (RTC): VEML7700 0x10, BH1750 0x23/0x5C, OPT3001 0x44–0x47 are all fine |
| HSE 8 MHz / LSE 32.768 kHz | PF0–PF1 / PC14–PC15 | RCC | firmware uses HSI | Use HSE if USB is used. LSE is unused (the DS3231 keeps time) |

Firmware notes for this map: RTIC currently uses **EXTI1** as its software-task dispatcher,
so no button should use EXTI line 1 (or the dispatcher must move). Buttons on EXTI lines that share an interrupt
(5–9, 10–15) are fine; the handler checks which line fired.

## 3. Power

| Item | Status | Notes |
|---|---|---|
| USB-C receptacle (GCT USB4115-03-C), 1 A polyfuse, USBLC6 ESD | Have | |
| CC1/CC2 5.1 kΩ pull-downs | **Fix (confirmed)** | The schematic uses the `USB_C_Plug` symbol (one CC pin plus VCONN) with the receptacle footprint, and CC is unconnected. Swap to a receptacle symbol (e.g. `USB_C_Receptacle_USB2.0_16P`) and put 5.1 kΩ to GND on CC1 and on CC2. Without them USB-C-to-C chargers supply no power |
| 3.3 V buck (MP2359, ≈1.2 A max) for MCU, RTC, EEPROM | Have | |
| **MAX7219 supply** | **Fix (confirmed)** | All four MAX7219s (U1–U4) have the MAX7219 `V+` to +3.3 V. The datasheet requires **4.0–5.5 V**. Recommended: power the MAX7219s from 5 V (VBUS after the fuse), not from the buck |
| Logic levels 3.3 V → MAX7219 at 5 V | **Add** | At 5 V the MAX7219 needs ≥ 3.5 V for a logic high. Add a 5 V-powered buffer such as a 74AHCT125 on CLK, DIN and LOAD (MAX7219 DOUT→DIN between chips is already 5 V) |
| Power budget | Check | ISET = 9.53 kΩ (≈ 40 mA segment current). All 256 LEDs at full intensity could approach ~1.3 A; normal clock use is far lower. Firmware should cap intensity and never light every LED |
| SW1 (slide switch) | Have | **BOOT0 select**: switches BOOT0 (through R1) between 3.3 V and GND. In the BOOT0=1 position the STM32's built-in bootloader starts, which on the F303xC can load firmware over USB (DFU) without a debug probe; check AN2606. Must be reachable, or at least documented, once the clock is closed up |
| Q1 (AO3401A P-FET) + D501 | Have | Reverse-polarity protection on the 5 V input |

## 4. LEDs and optics

| Item | Status | Notes |
|---|---|---|
| Matrix LED colour | **Decided** (2026-12-13) | **Neutral white, ≈4000 K**, letters and corner dots alike. All from one bin/reel (white tint varies between bins), ≈120° viewing angle, pulse rating good for the MAX7219's peak current. Needs the MAX7219 on 5 V. Consider replacing the 2010 (5025 metric) footprint with a common package (3528 or 1206) |
| ISET resistor (9.53 kΩ) | Check | ≈40 mA peak per segment, ≈5 mA average at the MAX7219's 1/8 duty. Confirm brightness through the real vinyl and diffuser in daylight, then re-select |
| Minute LEDs | **Add** (decided 2026-12-13) | White, one in each corner, centred ≈7.5 mm from the edges (the corner squares outside the letter cells are 15 × 15 mm). White LEDs (V<sub>f</sub> ≈ 2.8–3.2 V) can't run reliably from a 3.3 V GPIO: drive each from 5 V through an N-MOSFET and a resistor, PWM on TIM2 so their brightness can follow the matrix's day/night intensity. Each needs a small light shield so it doesn't glow into the neighbouring letters. Same LED part as the matrix if that's white too (D5) |
| Status LED(s) | **Fix** (decided 2026-12-13) | Move from the front (near the board centre, between letter cells) to the **back** of the board; no face opening. Add more if useful for bring-up (e.g. a power LED on 3.3 V, USB activity). Covered by the back plate |
| Light sensor | **Add** (decided 2026-12-13) | Digital ambient-light sensor (lux, eye-matched response, wide range; e.g. VEML7700, OPT3001, BH1750) plus a 100 nF decoupling capacitor, on the **front** of the PCB at (175, 342.5) mm, centred in the bottom border behind the 3 mm face hole. It must not see the matrix LEDs: keep it away from the letter cells, give it a sealed baffle chamber, and cut the diffuser away in front of it. Firmware also compensates for the display's own known brightness |

## 5. Mechanical (enclosure interface)

| Item | Status | Notes |
|---|---|---|
| Board 350 × 350 × 1.6 mm; LED grid centred, first LED centre 25 mm from each edge | Have | Matches the face SVG (`graphics/face-construction.md`) |
| 4× mounting holes | **Fix** | Now at (9.3, 9.0), (344.6, 6.5), (9.1, 340.8), (342.1, 341.8) mm from the top-left: irregular, **and in the corners where the minute LEDs go**. Proposed: move them onto baffle-wall intersections (the cell corners at 15 + 20k mm), e.g. (35, 35), (315, 35), (35, 315), (315, 315). There the standoff hides inside the baffle's grid, and only the dark corners of four letter cells are touched. M3 may fit better than M4 there |
| USB-C receptacle | **Have** (decided 2026-12-13) | The user-facing port is a panel-mount USB-C in the enclosure (FEATURES M5), joined by a short internal USB-C extension. The board receptacle can stay a standard horizontal part placed where routing is easiest (near the MCU); keep the ESD (USBLC6), fuse and the CC resistors (Issue #9) on the board. Leave room around it for the extension's plug |
| Buttons, slide switch | **Fix** (decided 2026-12-13) | On the back, toward the **bottom**, so tilting the bottom of the hanging clock out reaches them. Label them (silkscreen and/or case). SW1 (BOOT0) can sit with them |
| Stack depth (front to back) | Estimate | 3 mm acrylic + vinyl + 3 mm diffuser + 10–15 mm baffle + 1.6 mm PCB + back-side parts (tallest: CR2032 holder, USB plug) + back panel: roughly 30–40 mm |
| Baffle grid | Later | 16 × 16 cells at 20 mm, must clear the LEDs and the mounting holes |

## 6. Decisions needed

Tracked as D1–D9 in [`FEATURES.md`](../FEATURES.md); this list is the board-specific view.

1. ~~Third button or USB serial~~: decided 2026-12-13, buttons **and** USB; **3 buttons** on r1 (SET, hour/−, minute/+). Their position on the enclosure is still open (item 6).
2. ~~Matrix LED colour~~: decided 2026-12-13, neutral white (≈4000 K); ISET still to confirm on the breadboard.
3. ~~Minute LEDs~~: decided 2026-12-13, keep, white, four corners.
4. ~~Light sensor~~: decided 2026-12-13, an I2C ambient-light sensor at the bottom centre of the border.
5. ~~Status LED~~: decided 2026-12-13, on the back (several if useful), no face opening.
6. ~~USB-C and button placement~~: decided 2026-12-13, buttons on the back toward the bottom; USB-C panel-mounted in the enclosure (back pocket + channel), board receptacle near the MCU. Still open: how the clock hangs or stands.
7. **Build order:** fabricate the 160 mm `wordclock-proto-r1` (one 8 × 8 module plus the full controller) first to
   check the electronics before the 350 mm board. It needs the same fixes from §3.

## 7. Suggested order

1. Answer §6.
2. Breadboard: MAX7219 at 5 V with a level shifter and the chosen LEDs, behind the real vinyl and
   diffuser; the light sensor's readings behind its hole with the display lit.
3. Update the CubeMX file, then the schematic, then the firmware pin map (firmware follows the board).
4. Lay out and fabricate the proto board; bring it up.
5. Enclosure concept → r1 placement → r1 fabrication → enclosure details and baffle.

## 8. KiCad check results (2026-12-13, `wordclock-r1` schematic, KiCad 10.0.8)

The KiCad 7 → 10 conversion changed nothing electrically: same 320 parts, 164 nets, identical
connectivity (one net name re-escaped). The ERC reports 368 items, mostly from older files:

| Count | ERC item | Meaning |
|---|---|---|
| 237 | `endpoint_off_grid` | Drawn on a different grid in KiCad 7. Cosmetic |
| 92 | `lib_symbol_mismatch` | The library symbols changed since KiCad 7. Review "Update symbols from library" separately |
| 32 | `unconnected_wire_endpoint` | Dangling wire ends: check each, one could be a missing connection |
| 5 + 1 | `power_pin_not_driven` / `pin_not_driven` | Usually just missing `PWR_FLAG` symbols |
| 1 | `lib_symbol_issues` | Library `Evan` (U7, the MP2359 buck) isn't in KiCad 10's library table. Move it into the repo as a project library |

Board (`wordclock.kicad_pcb`, DRC with KiCad 10.0.8): placement and routing unchanged by the conversion
(same 320 footprints in the same places, same tracks, 370 vias). 317 DRC items, of which:

| Count | DRC item | Meaning |
|---|---|---|
| 199 | `lib_footprint_mismatch` | Library footprints changed since KiCad 7. Don't bulk-update during the upgrade |
| 57 + 51 | `clearance` / `hole_clearance` | Mostly GND vias inside the +3.3 V plane on In1.Cu with 0 mm clearance: probably a stale zone fill. Refill zones (B) and re-run before trusting these |
| 7 | `unconnected_items` | **Real:** rows 1–4 of LED array 4 (D242–D245) aren't connected to their tracks; the USB-C shield pads aren't connected to anything (tie them to GND) |
| 5 + 4 | `track_dangling` / `via_dangling` | Leftover track and via stubs |

## 9. Parts shortlist (draft BOM, 2026-12-13)

Proposed parts for the r1 board, from the decisions in `FEATURES.md`. **Keep** = already in the r1
schematic; **Change** / **New** = to do. Part numbers are starting points: check the current
datasheet, stock and price at an authorized distributor (Digi-Key, Mouser, LCSC) before committing,
and buy each LED type from **one reel** so the colour bin matches.

**Assembly: JLCPCB** (decided 2026-12-13). Its standard assembly takes boards up to 460 × 500 mm, so the
350 mm r1 fits (PCBWay's limit is 250 × 500 mm). Prefer parts in LCSC stock, which JLCPCB places
without shipping them in; record each part's LCSC number in the schematic. The first boards may be
hand-soldered, so passives are 0603 or larger. Confirm the size limit with the instant quote.

### Display

| Function | Qty | Recommended | Alternatives | Why / notes | Status |
|---|---|---|---|---|---|
| Letter + corner LEDs, neutral white | 256 + 4 (buy ≈300 from one lot) | **Chosen 2026-12-13: OSRAM DURIS E 2835 `GW JTLMS1.EM-GWH4-XX55-1`** (LCSC/JLCPCB C5210950, Extended): 4000 K, CRI 80 min / 85 typ, 27–34.5 lm at 60 mA, Vf 2.95 V typ, 10–150 mA (do not use below 10 mA), 120°. JLCPCB stock 21,320, $0.0135 at 1500+ (2026-12-13). Chosen over the candidates below because JLCPCB stocks it, so the same part serves hand-soldered and assembled boards. Earlier candidates: **Lumileds LUXEON 2835 Commercial, 4000 K, 80 CRI, 3 V: `L128-4080SA35A00…`** (suffix = flux/voltage bin; e.g. `L128-4080SA35A00E1`, listed as new at DigiKey). Datasheet DS383: 35 lm typical at 65 mA | **Cree J Series 2835, 4000 K, 80 CRI: `JB2835BWT-G-H40EA0000-N0000001`** (55 mA; `H` = 80 CRI min) or `JB2835AWT-W-H40GA0000-N0000001` (60 mA) | Lighting LEDs come in tight colour bins, which indicator LEDs don't: every letter has the same tint. Both are rated far above the MAX7219's 40 mA peak (≈5 mA average). **Samsung LM281B/LM281B+ ruled out (2026-12-13): Samsung discontinued its lighting LEDs (last shipments Dec 2025).** The footprint must come from the chosen part's datasheet: Lumileds and Cree 2835 pads differ. Stock and price not verified (DigiKey blocks automated reads) | **Change** |
| LED drivers | 4 | **MAX7219CWG+** (SOIC-24W), from an authorized distributor | — | Already in the design. Counterfeits are common on marketplaces. Per datasheet: 10 µF + 100 nF at each chip's V+ | Keep |
| ISET resistors | 4 | 9.53 kΩ (≈40 mA peak) for now | — | Re-select after the brightness test through the real face | Keep / check |
| 3.3 V → 5 V level shifter (CLK, DIN, LOAD) | 1 | **74AHCT125** (SOIC-14 or TSSOP-14), powered from 5 V | 3× 74AHCT1G125 (SOT-23-5); 74HCT245 | TTL-level inputs accept the STM32's 3.3 V as high; outputs are 5 V for the MAX7219 (V<sub>IH</sub> 3.5 V) | **New** |
| Minute-dot LED switches | 4 | **AO3400A** N-MOSFET (SOT-23) | 2N7002 (higher threshold; marginal at 3.3 V gate drive) | Fully on at a 2.5 V gate, so 3.3 V GPIO drive is comfortable. Same family as the AO3401A already on the board. Add a 100 kΩ gate pull-down so the dots stay off during reset | **New** |
| Minute-dot LED resistors | 4 | ≈100 Ω from 5 V (≈20 mA max) | — | PWM on TIM2 sets the actual brightness to match the letters. Finalise with the LED's forward voltage | **New** |

### Control, timekeeping, sensing

| Function | Qty | Recommended | Alternatives | Why / notes | Status |
|---|---|---|---|---|---|
| MCU | 1 | **STM32F303RCT6** (LQFP-64) | — | Already in the design and the firmware; plenty of pins and timers. Keep the 8 MHz crystal (Y1) for USB | Keep |
| RTC | 1 | **DS3231MZ** (SOIC-8) | DS3231SN (SOIC-16W) | The **M** variant is a MEMS oscillator, ±5 ppm (≈2.6 min/year); the SN is ±2 ppm (≈1 min/year) but larger. Either is fine; drift is corrected over USB. Wire INT/SQW to PC10 (10 kΩ pull-up) | Keep |
| 32.768 kHz crystal for the STM32 (Y2) | 1 | — | — | Unused: the DS3231 keeps time. Can be removed (or left unpopulated) | Optional remove |
| Settings EEPROM | 1 | **AT24CS02** (SOIC-8, 0x50) | 24LC02B | Already in the design; also has a unique serial number | Keep |
| Ambient-light sensor | 1 | **VEML7700-TT** (Vishay, I2C 0x10; **-TT = top view**, window faces up. The -TR is side-looking: wrong part) | VEML6030 (same sensor, 2 × 2 mm, harder to hand-solder); OPT3001 (0x44–0x47, excellent eye matching, USON-6) | Lux output, wide range (dark room to daylight), leaded package that's easy to hand-solder, 3.3 V. Front of the board at (175, 342.5) mm with 100 nF | **New** |
| Buttons (SET, hour/−, minute/+) | 3 | 6 × 6 mm through-hole tactile switch with a tall actuator, e.g. Omron B3F series | SMD 6 × 6 mm with an extension cap | Actuator height chosen so it reaches through the back plate (depends on the PCB-to-plate gap). Back of the board, toward the bottom | **New** |
| Status LEDs | 1–3 | 0603 LED + resistor, on the **back** | — | E.g. MCU heartbeat (PA4), 3.3 V power, USB activity | Change (move to back) |
| BOOT0 switch (SW1) | 1 | Keep the PCM12 slide switch | — | Back of the board, with the buttons | Keep |
| Debug | 1 | Tag-Connect TC2030 pads | — | Back of the board | Keep |

### Power and USB

| Function | Qty | Recommended | Alternatives | Why / notes | Status |
|---|---|---|---|---|---|
| USB-C receptacle (board) | 1 | **HRO TYPE-C-31-M-12** (16-pin USB 2.0; LCSC C165948 *(verify)*; KiCad footprint `USB_C_Receptacle_HRO_TYPE-C-31-M-12`) | GCT USB4105-GF-A | Fix the symbol (receptacle, not plug) and add **5.1 kΩ on CC1 and CC2** (Issue #9). Place it near the MCU; leave room for the extension's plug | **Change** |
| Panel-mount USB-C extension | 1 | USB-C male (to the board) → female panel-mount with screw flange, 15–30 cm | — | Must carry **USB 2.0 data and CC**, not power only. Check before buying; some panel extensions are charge-only | **New** (enclosure) |
| 90° USB-C cable (user side) | 1 | Any right-angle USB-C cable | — | Measure the plug before sizing the pocket (E10) | **New** (accessory) |
| USB ESD protection | 1 | **USBLC6-2SC6** | — | Already in the design | Keep |
| Input fuse | 1 | 1 A polyfuse (1206) | 1.5–2 A | 1 A suits normal use, but all LEDs at full intensity could draw ≈1.3 A. Firmware caps intensity; re-check after the brightness test | Keep / check |
| Reverse-polarity protection | 1 | AO3401A + D501 | — | Already in the design | Keep |
| 3.3 V supply (MCU, RTC, EEPROM, sensor, logic) | 1 | **LDO, e.g. AP2112K-3.3** (600 mA, SOT-23-5) | Keep the MP2359 buck | With the MAX7219s on 5 V, the 3.3 V rail needs well under 100 mA, so a buck converter is unnecessary. An LDO is quieter, needs no inductor, and **removes the custom `Evan` symbol** (Issue #12). Also: the buck's 3.3 µH power inductor (L2) is in an **0402** footprint, too small for its current, and the larger Sunlord footprint holds the 39 nH part (L1): the values look swapped | **Change** (recommended) |
| 5 V bulk capacitance | 1+ | 100 µF electrolytic or polymer near the MAX7219s, plus the existing 68 µF | — | The MAX7219s switch up to ≈1.3 A in short pulses | **New** |
| Power supply (user) | 1 | 5 V USB-C supply, ≥2 A | — | The board's CC resistors only ask for default USB power; most USB-C chargers supply 5 V at up to 3 A anyway | Accessory |

### Still to measure before ordering

1. LED brightness and ISET through the real vinyl + diffuser (use the chosen 4000 K LED on the breadboard).
2. The 90° cable and panel-mount extension dimensions (enclosure E10–E11).
3. Button actuator height, once the back-plate gap is known.

## 10. Circuit review of the r1 schematic (2026-12-13)

The fixes, step by step with explanations, are in [`r1-change-list.md`](r1-change-list.md).

Read from the netlist exported with KiCad 10. Datasheet facts marked *(verify)* are from memory and
should be checked against the current datasheet before the fix is drawn.

### Will stop the board working

| # | Problem | Effect | Fix |
|---|---|---|---|
| R1 | MAX7219 V+ on 3.3 V (spec 4.0–5.5 V) | Out of spec; white LEDs (≈3 V) barely light | MAX7219s on fused 5 V, 74AHCT125 level shifter (Issue #8) |
| R2 | USB-C uses the **plug** symbol on a **receptacle** footprint | (a) only one CC pin and it's unconnected: USB-C-to-C chargers supply no power; (b) D+/D− are wired on the A side only (A6/A7), so B6/B7 have no net and **USB data works with the cable one way up only**; (c) shield unconnected | Receptacle symbol (e.g. `USB_C_Receptacle_USB2.0_16P`): 5.1 kΩ to GND on CC1 and CC2; join A6–B6 (D+) and A7–B7 (D−) at the connector; shield to GND (directly or through 1 MΩ ∥ 4.7 nF) (Issue #9) |
| R3 | **No 1.5 kΩ pull-up on USB D+** | The STM32F303x**C** has no built-in USB pull-up *(verify: the F303xD/E do)*, so the PC never sees the device: **USB serial can't work** | 1.5 kΩ from D+ (PA12) to 3.3 V; optionally switched by a GPIO so firmware controls connect/disconnect (Issue #14) |
| R4 | 3.3 V buck converter (MP2359): power inductor 3.3 µH in an **0402** footprint, 39 nH in the large power-inductor footprint | The 0402 part can't carry the regulator's current: the 3.3 V rail fails | Swap them, or replace the buck with an LDO (Issue #13) |
| R5 | MP2359 has **no catch diode** from SW to GND | The MP2359 is non-synchronous and needs an external Schottky (SW → GND) *(verify)*; without it the regulator doesn't work and can be damaged. D501 (a Schottky, currently in parallel with Q1) may have been meant for this | Add the diode, or replace the buck with an LDO (Issue #15) |

Replacing the buck with an LDO (AP2112K-3.3, parts shortlist §9) removes R4, R5, the unset
feed-forward capacitor C17 ("?") and the custom `Evan` symbol (Issue #12) in one change.

### Should fix

| # | Problem | Effect | Fix |
|---|---|---|---|
| R6 | NRST has no capacitor | Noise (e.g. from the LED switching) can reset the MCU | 100 nF from NRST to GND, as ST recommends (Issue #16) |
| R7 | MAX7219 decoupling is 100 nF per chip only | Datasheet asks for 10 µF + 100 nF at each V+; the drivers switch up to ≈1.3 A in pulses | Add 10 µF per chip and ≈100 µF bulk on the 5 V LED rail (Issue #17) |
| R8 | The only 5 V after the fuse passes through FB1 (600 Ω ferrite, 0805) into the buck | Moving the MAX7219s to 5 V must not route ≈1.3 A through that bead; the net named `+5V` is **raw VBUS, before the fuse** | Take the LED 5 V after F1 (not through FB1, or use a bead rated for the current); rename nets so "+5V" means fused 5 V |
| R9 | SPI2 MISO (PB14) is wired to the last MAX7219's DOUT | Once the MAX7219s run on 5 V, DOUT swings to 5 V into the STM32; the firmware never reads it | Remove the connection (or confirm PB14 is 5 V-tolerant) |
| R10 | C18 is 68 µF in an **0603** package | Unlikely to exist as a real part; ceramics also lose most of their capacitance at DC bias | Use a 22–47 µF 0805/1206 ceramic or a polymer capacitor |

### Minor

| # | Item | Fix |
|---|---|---|
| R11 | 32.768 kHz crystal for the STM32 (Y2, C2, C9) plus a 242 kΩ series resistor (R3, unusual) | Unused: the DS3231 keeps time. Remove them |
| R12 | EEPROM address pins A0–A2 unconnected | Tie to GND (address 0x50) rather than relying on internal pull-downs |
| R13 | D501 in parallel with Q1 (reverse-polarity protection) | Redundant: a USB-C supply can't be reversed. Keep Q1 or simplify both away |
| R14 | Status LED through 1.5 kΩ from 3.3 V | ≈1 mA, dim but visible on the back. Fine |

### Checked and fine

MCU supply pins and their 100 nF capacitors; VDDA filter (inductor + 1 µF + 10 nF); VBAT tied to
3.3 V; BOOT0 switch with 10 kΩ; 8 MHz crystal with 12 pF loads; SWD/Tag-Connect with 22 Ω series
resistors; I2C1 on PB8/PB7 with 4.7 kΩ pull-ups; DS3231 pin-out, battery holder and VBAT; EEPROM
WP to GND; USB ESD (USBLC6) wiring; MAX7219 daisy chain, shared CLK/LOAD and ISET to V+; MP2359
pin-out, feedback divider (≈3.34 V) and enable divider.

