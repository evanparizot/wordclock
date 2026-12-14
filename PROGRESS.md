# Development Progress

Living tracker for wordclock development. Update it when work starts, lands, or gets blocked.
Last updated: 2026-12-13

**Legend:** ✅ done · 🚧 in progress · ⬜ not started · ❓ needs decision/confirmation

> Statuses were reconstructed from git history (2019-09 → 2025-10), then corrected with the
> owner's answers on 2026-12-13.

---


Feature list and open feature decisions: [`FEATURES.md`](FEATURES.md).

## Current Focus

_What's actively being worked on right now. Keep this short (1–3 items)._

- 🚧 **r1 schematic changes:** owner works through `schematics/r1-change-list.md` in KiCad, one group at a time; Claude re-checks the netlist after each group. Fixes Issues #8, #9, #12–#17.
- 🚧 **Face LEDs:** owner to check stock and price for the Lumileds LUXEON 2835 Commercial 4000 K 80 CRI (fallback: Cree JB2835).

---

## Project Timeline

| Phase | Dates | Summary |
|---|---|---|
| 0. Repo setup | 2019-09 | Initial commit, MIT license (#1) |
| 1. Altium era | 2020-03 | Imported Altium designs (`WordClockV1`, `WordClockV2`), first `text_layout.svg`, BOM spreadsheet, empty Arduino stubs (`TimeKeeper`, `TimeKeeperRGB`) |
| 2. Rust firmware start | 2021-05 | Rust chosen over Arduino; briefly targeted AVR ATmega328p, then switched to STM32. OpenOCD/gdb flashing set up. GitHub Pages site (`docs/`) created |
| 3. Move to KiCad | 2021-05 → 2022-10 | Altium files and old BOM removed; new KiCad project with LED array and main processor circuit. Datasheets added (MAX7219, STM32F303) |
| 4. Firmware bring-up | 2023-02 → 2023-04 | SPI/GPIO init, DS3231 over I2C, display init fixed, time matrices + OR-combine (#2), move to RTIC and per-layout configs `default`/`am` (#3) |
| 5. PCB layout | 2023-04 → 2023-11 | 16×16 face layout; split into `wordclock-proto-r1` and `wordclock-r1` boards, both routed; STM32CubeMX pin config (`schematics.ioc`); enclosure placeholder (#4) |
| 6. User input | 2023-12 | Hour/minute buttons on EXTI0/EXTI3 (#5) |
| 7. Feature polish | 2025-10 | RTIC v2 interrupt handling, smarter re-rendering, heartbeat pixel, time-based auto-dimming, feature-flag mode registry, sub-5-minute LEDs with blink, hold-to-repeat (#6) |
| — | 2026-12 | `CLAUDE.md` and this tracker added |

---

## Status by Area

### Firmware (`firmware/`)

| Status | Item | Ref |
|---|---|---|
| ✅ | Project scaffold: `thumbv7em-none-eabihf` target, OpenOCD + gdb runner, `ocd.sh` | `0b4e3a8`, `4e11f5b` |
| ✅ | GPIO / SPI2 init for 4× MAX7219 chain | `1c28ceb` |
| ✅ | I2C1 init for DS3231 RTC | `d82c71b` |
| ✅ | Display initialization fix | `4e11f5b` |
| ✅ | Time matrices, `combine_phrases()` OR logic, hour/minute match logic | #2 |
| ✅ | Migrate from `library/` crate into single crate; adopt RTIC | #3 |
| ✅ | `DefaultMode` English layout (`config/default.rs`) | #3, #6 |
| ✅ | `AdrianMorgan` alternate layout (`config/am.rs`) | #3 |
| ✅ | Hour / minute buttons with debounce (EXTI0 / EXTI3) | #5 |
| ✅ | RTIC v2 + `rtic-monotonics` systick | #6 |
| ✅ | Render loop: re-render only on minute change | #6 |
| ✅ | Heartbeat pixel blink | #6 |
| ✅ | Day/night auto-dimming (`config/mod.rs` constants) | #6 |
| ✅ | ~~Mode registry + `WORDCLOCK_MODE` compile-time selection (`modes.rs`)~~ | #6. Replaced 2026-12-13 by `WORDCLOCK_LAYOUT` |
| ✅ | Sub-5-minute indicator LEDs (PA1–PA4) with blink | #6 |
| ✅ | Hold-to-repeat for hour/minute buttons | #6 |
| ✅ | `build.rs` generates word constants from `layouts/*.toml` | 2026-12-13 |
| ✅ | Time logic moved into the layout's `[time]` section; `build.rs` precomputes all 288 frames; `DefaultMode` is a table lookup | 2026-12-13. Compared with the original code for all 1,440 minutes: only the 96 :31–:34 bug-fix minutes differ. About 9 KB of flash |
| ✅ | `am` is now `layouts/am.toml` (`extends = "default"` + HAPPY, BIRTHDAY, ANNIVERSARY, ADRIAN, AND, MORGAN); `mode-am` builds again | 2026-12-13 |
| ✅ | Date events: the clock reads month/day; `FrameTable` ORs in event overlays | 2026-12-13. Checked with a temporary event: bits match the old hand-written `am.rs` constants |
| ✅ | Layout chosen by `WORDCLOCK_LAYOUT` (default in `.cargo/config.toml`); removed `config/default.rs`, `config/am.rs`, `modes.rs`, the `mode-*` features, `TimeMode`, and the heap allocator | 2026-12-13. Generated tables byte-identical to before; RAM 8,376 → 148 bytes, flash 44,920 → 40,732 bytes. Unknown layout names now fail the build (they used to fall back to default silently) |
| ⬜ | Real dates for `am` events | Commented out in `layouts/am.toml` until the dates are known |
| ⬜ | Way to set the date (button combo? set on flash?) | Issue #7 |
| ✅ | Night dimming moved to 9 PM – 4:59 AM (was 10 PM – 5:59 AM), the same hours as the default face's "AT NIGHT" | 2026-12-13, `config/mod.rs` |
| ⬜ | Runtime settings: brightness and night hours adjustable on the clock | Plan: (1) group the `config.rs` constants into a `Settings` struct with `Settings::DEFAULT` as the factory defaults; (2) keep the active settings in RTIC shared state and have the render loop read them; (3) save to the AT24CS02 EEPROM already on the r1 board (I2C1, address 0x50). Corrected 2026-12-13: an earlier version of this plan said a flash page was needed; (4) settings menu with the two buttons. Choose one convention for hour ranges a user edits: dimming's end hour is exclusive, layout periods' is inclusive |
| ⬜ | Replace `.unwrap()` on SPI/I2C writes with error handling / recovery | `clock.rs` — a bus glitch currently panics |
| ⬜ | Standalone panic handler (e.g. `panic-halt` / reset) for builds without a debugger | `panic-semihosting` faults when no debugger is attached |
| ⬜ | Reset seconds when setting time via buttons | Confirm desired behavior |
| ✅ | Reconcile firmware pin map with the KiCad boards | 2026-12-13: firmware follows wordclock-r1 (Issue #11). Rewire the breadboard to match (see the session log) |
| ⬜ | Update crate to edition 2021 | Housekeeping |
| ⬜ | Remove stale bits (`volatile` dep, commented-out code in `main.rs`) | Housekeeping |

### Hardware (`schematics/`)

| Status | Item | Ref |
|---|---|---|
| ✅ | ~~Altium `WordClockV1` / `WordClockV2`~~ — retired, removed | `5f933bd` |
| ✅ | KiCad LED array + main processor schematic | `541ff88`, #3 |
| ✅ | STM32CubeMX pin configuration (`schematics.ioc`) | #4 |
| 🚧 | Breadboard prototype | The only hardware built so far; firmware #5/#6 was developed against it |
| ✅ | `wordclock-proto-r1` schematic + routed PCB | #4. **Not fabricated** |
| ✅ | `wordclock-r1` schematic + routed PCB | #4. **Not fabricated** |
| ⬜ | Add hour/minute buttons + minute LEDs to the board schematics before fab | Issue #4 |
| 🚧 | Hardware requirements (inputs, outputs, sensors, power, mechanical; proposed pin map) | Draft: `schematics/hardware-requirements.md`, 2026-12-13. Waiting on the decisions in its §6 |
| ⬜ | Fabricate `wordclock-proto-r1` first to check the electronics | Cheaper than the 350 mm board; needs the same power fixes |
| ⬜ | Fabricate and bring up a board | No board has been made yet |
| ⬜ | Gerbers / fab outputs | `out/` is gitignored — nothing committed |
| 🚧 | Enclosure design | Requirements drafted in `schematics/enclosure/requirements.md` (2026-12-13): wall + stand, panel-mount USB-C in a back pocket with a channel, buttons on the back. `wordclock.FCStd` is still a ~1 KB placeholder |
| ⬜ | BOM for KiCad boards | Old Altium BOM removed in `5f933bd`; none since |

### Graphics (`graphics/`)

| Status | Item | Ref |
|---|---|---|
| ✅ | Initial face layout `text_layout.svg` | `eb261c8` (2020), touched `a47238f` (2022) |
| ✅ | Letter-grid drafts (`layouts/scratch.txt`, several 16×16 variants) | `0bbfe9a`, #2, #3 |
| ⬜ | Python layout generator | Stubbed in `0bbfe9a`, removed in #3 |
| 🚧 | Settle on the final letter grids | Redesigned 2026-12-13: default spreads its words over all 16 rows; am packs the time into 12 rows and puts the messages in the bottom 4 so they read after the time. No words touch. Approved by owner 2026-12-13 |
| ✅ | Generated filler letters for placeholders (no repeats among 8 neighbours, never spells a face word, seedable) | 2026-12-13. Shown as PRINTED FACE in each report |
| ✅ | Layout file format + parser/validator, `[time]` rules, `[[event]]`, `extends` (`tools/layout`, 23 host tests, incl. all 288 sentences on every face) | 2026-12-13 |
| ✅ | Per-layout report: face usage map (lit / defined / free), all 288 times from midnight, events. Written by every firmware build; also `layout-report` command | 2026-12-13 |
| ⬜ | `layoutgen`: SVG face + lit-word preview images from the layout file | Next |
| ✅ | Printed face SVG generated from each layout (`<name>.svg` next to the firmware; `layout-report --svg`) | 2026-12-13. Real size from the wordclock-r1 PCB (350 mm, 20 mm pitch, LED grid centred); letters checked against LED centres. Not yet opened in a viewer: no SVG renderer is installed here |
| ✅ | Face construction options documented (`graphics/face-construction.md`) | 2026-12-13. Plan: cut vinyl letters on acrylic. Recommended: clear acrylic, blackout vinyl on the back (mirrored cut), diffuser, baffle grid |
| ✅ | Mirrored face SVG (`<name>-mirrored.svg`; `layout-report --mirrored-svg`) | 2026-12-13. For vinyl applied to the back of the acrylic |
| ⬜ | Decide front vs back vinyl and font | See `graphics/face-construction.md`, "Open decisions". Status LED: decided, no face hole (2026-12-13) |
| ⬜ | Check cutter width: face 350 mm, letters about 310 mm | Most hobby cutters take 12–13 in material |
| ⬜ | Baffle grid file (laser-cut interlocking strips at the 20 mm pitch) | Could be generated from `[face]` |
| ✅ | Retire `graphics/text_layout.svg` | Removed 2026-12-13; superseded by the generated face SVG (still in git history) |
| ✅ | ~~Hole or marker for the status LED on the face?~~ | No: status LEDs go on the back of the board (2026-12-13) |

### Docs

| Status | Item | Ref |
|---|---|---|
| ✅ | Root `README.MD` project overview | `fd88475`, `a47238f` |
| ✅ | GitHub Pages site (`docs/`, jekyll-theme-midnight) | `0c3d8fd`, `5f933bd` |
| ✅ | `firmware/README.md` build/flash notes | ongoing |
| ✅ | `CLAUDE.md` build + architecture overview | `714d216` |
| ⬜ | Build guide (assembly, flashing, setting the time) | |
| ⬜ | Clean up `firmware/README.md` (Windows-specific OpenOCD paths, duplicated steps) | |
| ⬜ | Refresh `docs/index.md` (last touched 2022) | |

---

## Known Issues / Bugs

| # | Description | Area | Status |
|---|---|---|---|
| 1 | SPI/I2C errors `.unwrap()` → panic stops the clock | Firmware | ⬜ Open |
| 2 | `panic-semihosting` HardFaults on panic when no debugger is attached | Firmware | ⬜ Open |
| 3 | ~~`mode-am` build fails: `modes.rs:16` says `create::config::am`~~ | Firmware | ✅ Fixed 2026-12-13 |
| 4 | Neither KiCad board has the hour/minute buttons or the 4 minute LEDs the firmware drives; PB3 is wired as `TRACESWO` on both, but the firmware uses it as the minute button | Hardware/Firmware | 🚧 r1 schematic fixed 2026-12-13 (buttons on PA0/PC4/PC5, minute dots on PA5/PA1/PA2/PA3; PB3 stays SWO). Firmware follows since 2026-12-13 (Issue #11); proto-r1 not updated |
| 6 | ~~7:31–7:34 (every hour) showed "HALF PAST *next hour*"~~: the hour match switched at :31 while HALF PAST ran to :34 | Firmware | ✅ Fixed 2026-12-13 (`next_hour_from`; regression test) |
| 7 | Nothing sets the RTC **date**: buttons only change hour/minute, and after a battery loss the DS3231 resets to 2000-01-01, so events won't fire on the right day | Firmware | ⬜ Open |
| 8 | MAX7219 `V+` is tied to +3.3 V on all four chips (confirmed by netlist); datasheet requires 4.0–5.5 V. Fix: 5 V supply + 3.3→5 V level shifter (e.g. 74AHCT125) | Hardware | ✅ Fixed in schematic 2026-12-13 (MAX7219 V+ and ISET on +5V; level shifter pending in change list 2.3) |
| 9 | USB-C CC is unconnected (confirmed): the schematic uses the `USB_C_Plug` symbol with a receptacle footprint. Swap to a receptacle symbol, 5.1 kΩ on CC1 and CC2; otherwise USB-C-to-C chargers won't power the board | Hardware | ✅ Fixed in schematic 2026-12-13 (USB2.0 16P receptacle symbol, HRO TYPE-C-31-M-12; 5.1 kΩ on CC1 and CC2; D+/D− joined from both sides; shield grounded) |
| 10 | r1 mounting holes are not symmetric (up to 3.6 mm off) and sit in the corners where the minute LEDs will go; proposed new positions on baffle-wall intersections, e.g. (35, 35) mm. USB-C and SW1 are at the board centre on the back | Hardware/Mechanical | ⬜ Open |
| 11 | Firmware and r1 board disagree on pins: I2C1 SCL is PB8 on the board (firmware PB6); PA2 is the board's status LED (firmware uses it for minute LED 2). Firmware should follow the board | Firmware | ✅ Fixed 2026-12-13: firmware uses the r1 pins (SCL PB8, minute button PC4/EXTI4, SET PC5, dots PA5/PA1/PA2/PA3, status PA4, MISO PB14 pulled down). The breadboard must be rewired to match |
| 12 | KiCad 10 can't find the custom `Evan` library (U7, MP2359 buck). Move it into the repo as a project library, or replace the buck with an LDO (parts shortlist) | Hardware | ✅ Fixed in schematic 2026-12-13 (project library; buck replaced by LDO) |
| 13 | Buck inductors look swapped: L2 (3.3 µH, the power inductor) is in an 0402 footprint, L1 (39 nH) in the larger Sunlord footprint | Hardware | ✅ Fixed in schematic 2026-12-13 (buck removed; L1 is now a 0603 ferrite bead) |
| 14 | No 1.5 kΩ pull-up on USB D+: the STM32F303xC has none built in, so USB can't enumerate. Also D+/D− wired on one side of the USB-C connector only (see #9) | Hardware | ✅ Fixed in schematic 2026-12-13 (1.5 kΩ R9 from USB_D+ to +3.3V) |
| 15 | MP2359 buck has no Schottky catch diode (SW → GND); C17 value unset. Moot if the buck becomes an LDO | Hardware | ✅ Fixed in schematic 2026-12-13 (buck removed) |
| 16 | NRST has no 100 nF capacitor | Hardware | ✅ Fixed in schematic 2026-12-13 (C29 100 nF on NRST) |
| 17 | MAX7219s have 100 nF only; need 10 µF each plus 5 V bulk. LED 5 V must come after the fuse and not through FB1 | Hardware | ✅ Fixed in schematic 2026-12-13 (10 µF added per MAX7219) |
| 5 | ~~Heartbeat (`clock.rs`: module 3, row 7, bit 7) is probably the **N** of NIGHT~~: the face heartbeat was removed (2026-12-13) | Firmware | ✅ Resolved |

---

## Open Questions / Decisions Needed

- ❓ Fix issue #4 on the boards (add buttons and minute LEDs, move the minute button off PB3), or change the firmware pins to match the boards?

---

## Decision Log

_Notable design decisions so the reasoning isn't lost._

| Date | Decision | Notes |
|---|---|---|
| 2021-05 | Firmware in Rust instead of Arduino C++ | Arduino `TimeKeeper` stubs were never filled in |
| 2021-05 | Target STM32 instead of AVR ATmega328p | AVR target JSON added then removed within a week |
| 2021-05 → 2022-10 | Move from Altium Designer to KiCad | All Altium files removed in `5f933bd` |
| 2023-04 | Adopt RTIC; fold `library/` crate into the main crate | #3 |
| 2023-04 | Display layouts as swappable `TimeMode` configs | #3 |
| 2023-11 | Split hardware into a prototype board and a final board | #4 |
| 2025-10 | Upgrade to RTIC v2 with systick monotonic | #6 — async render loop and hold-repeat |
| 2025-10 | Mode chosen via Cargo features + `WORDCLOCK_MODE` registry | #6 — keeps unused layouts out of the binary |
| 2026-12-13 | Display mode stays a build-time choice; no runtime switching | Owner decision |
| 2026-12-13 | One build-time switch (`WORDCLOCK_LAYOUT`) picks a layout file; no per-mode Rust files, features, registry, trait or heap | Every mode was the same boilerplate around a generated table. Adding a layout is now just a TOML file. If a face ever needs hand-written logic, bring back a small trait then |
| 2026-12-13 | Work on `DefaultMode` first; `am` is deferred, not dropped | Owner decision |
| 2026-12-13 | The `am.rs` 16×16 grid is the working base layout | Closest to final |
| 2026-12-13 | One TOML file per layout feeds both firmware (via `build.rs`) and artwork (via `layoutgen`) | Face and firmware can't drift |
| 2026-12-13 | Time→word rules live in the layout file (`[time]`), with a small fixed format; frames are precomputed at build time | The logic was really just tables. Keeping it in one place (`tools/layout`) means firmware, tests and previews always agree. Anything the format can't express goes in a hand-written Rust `TimeMode`, so the format doesn't grow into a programming language |
| 2026-12-13 | Time of day follows the actual hour, not the shown hour | 4:40 → "TWENTY TO FIVE AT NIGHT" |
| 2026-12-13 | Time-of-day ranges: morning 5–11, afternoon 12–16, evening 17–20, night 21–4 | Everyday usage; previously 7–11 / 12–15 / 16–20 / 21–6, so 6 AM said "AT NIGHT" and 4 PM said "IN THE EVENING" |
| 2026-12-13 | Special configurations are layout files with `extends` + `[[event]]` (date → extra words, lit all day) | Still plain data, so it fits the format; the face can't drift between base and special layouts |
| 2026-12-13 | Dimming settings stay in firmware (`config/mod.rs`), not in layout files | Brightness depends on hardware and the room, not on the face. Once settings are adjustable on the clock, these are only factory defaults, and the `Settings` struct is where they're defined |
| 2026-12-13 | Default night dimming 21:00–4:59, matching "AT NIGHT" | Owner decision. They're still separate settings, so dimming can change later without changing the wording |
| 2026-12-13 | Event words may not share letters with time words | Otherwise the sentence is garbled; the build reports the clash so you can move a word |

---

## Session Log

_Newest first. One short entry per working session: what changed, what's next._

### 2026-12-13
- Created this progress tracker and filled it in from the full git history.
- Recorded answers: no board fabricated (breadboard only), `am.rs` grid is the closest to final, `DefaultMode` first, build-time mode selection.
- Found: `mode-am` build is broken (issue #3); boards are missing the buttons and minute LEDs (issue #4).
- Built steps 1–2 of the layout pipeline: `layouts/default.toml`, `tools/layout` parser (6 tests), `firmware/build.rs`; `DefaultMode` now uses generated words. Same output as before for all 1,440 minutes.
- The checker found that `AFTERNOONEVENING` contains a second `ONE`, so `ONE` is pinned to row 7 in the layout file.
- Moved the time logic into `layouts/default.toml` `[time]`; `build.rs` precomputes all frames; `DefaultMode` is now 6 lines; `am` delegates to it. This fixed the :31–:34 "HALF PAST next hour" bug (issue #6), confirmed by a full-day comparison and a regression test.
- **Next:** `layoutgen` (SVG + previews); decide where the heartbeat pixel should go (issue #5); check the new firmware on the breadboard.

### 2026-12-13 (later)
- Added `[[event]]`, `extends`, the per-layout report (written by every build) and the `layout-report` command. `am` is now `layouts/am.toml`; `mode-am` builds again.
- Found: nothing ever sets the RTC date (issue #7).
- **Next:** real event dates; decide how to set the date.

### 2026-12-13 (cleanup)
- Replaced Cargo-feature mode selection with `WORDCLOCK_LAYOUT`; removed per-mode Rust files, the mode registry, `TimeMode` and the heap. Generated output unchanged; frees 8 KB of RAM.
- Moved the original grid to `am.toml` and removed HAPPY / BIRTHDAY / ANNIVERSARY / ADRIAN / AND / MORGAN from `default.toml`. Default frames unchanged; `am` output byte-identical.

### 2026-12-13 (layouts)
- Redesigned both grids (approved): every row used, no touching words, am's messages read after the time. All 288 sentences unchanged on both faces.
- Added generated filler letters (no repeats among 8 neighbours, never spells a face word, `filler_seed` to change them).
- **Next:** real event dates for `am`; a way to set the date (issue #7); `layoutgen` SVG from the printed face.

### 2026-12-13 (face SVG)
- Every build now writes `<name>.svg`, the printed face at real size, with print / letters / guides layers. Sizes come from the r1 PCB (measured: 16×16 LEDs at 20 mm, centred on a 350 mm board).
- **Next:** open the SVGs and check the look; choose a manufacturing method and font.
- Documented face construction (vinyl on acrylic) in `graphics/face-construction.md`; added mirrored SVG output.

### 2026-12-13 (hardware)
- Drafted `schematics/hardware-requirements.md`: feature → hardware table, proposed pin map, power, LEDs, mechanical, decisions.
- Found from the r1 files: MAX7219 on 3.3 V (issue #8), missing USB-C CC resistors (issue #9), asymmetric mounting holes and centre-mounted USB-C (issue #10). The board already has an EEPROM for settings, and USB is set up for serial (CDC).
- **Next:** owner answers the decisions in §6; breadboard test of the MAX7219 at 5 V with a level shifter.
- Owner upgraded to KiCad 10 and opened r1 (schematics and board converted, committed separately as a format-only change). Netlist identical before and after. With `kicad-cli` 10 confirmed issues #8 and #9, found #11 and #12, identified SW1 as the BOOT0 switch; ERC summary in `hardware-requirements.md` §8. Ignored KiCad's `.history/` and lock files; KiCad files get LF line endings via `.gitattributes`.
- Created `FEATURES.md`: every capability with status, board / firmware / enclosure impact, and decisions D1–D9.
- Decisions: clock is set with **buttons + USB** (time, date, timezone); **DST automatic** from the timezone, RTC to keep UTC. Recorded in `FEATURES.md` (S3–S6, K4, K5).
- Minute LEDs and heartbeat now blink 1 s on / 1 s off in step with the RTC's seconds (was: toggled each 500 ms tick, not synced). Render loop polls every 100 ms with one RTC read; LEDs and brightness are written only when they change. Not yet tested on hardware. Board needs DS3231 INT/SQW wired to an EXTI pin for exact edges.
- Decision: **3 buttons for r1** (SET, hour/−, minute/+). Joystick rejected; rotary encoder with push kept as an option for a later revision. Button placement (edge vs back) still open (D8).
- Decision (D8): buttons on the back toward the bottom (hidden; reached by tilting the clock out), USB-C on the bottom edge opening downward. Hanging method still open.
- Revised D8: USB-C is a **panel-mount port** in a back pocket with a channel to the bottom edge (straight cable on a stand, 90° cable on a wall); internal extension to the board's receptacle. The clock must work on a wall and on a stand (M3, M5).
- Started `schematics/enclosure/requirements.md` (E1–E16 plus a depth budget).
- Decided mounting: **French cleat** (wall), **nail** option via a keyhole in the cleat, **easel** stand (proposed as a leg hooking onto the cleat). USB pocket to go off-centre, clear of the easel leg. Enclosure E14–E15a.
- Decision (D3): keep the minute LEDs, **white**, one in each **corner**. Consequences: drive from 5 V via MOSFETs with PWM (TIM2 CH1–4 on PA5/PA1/PA2/PA3, status LED to PA4); mounting holes must leave the corners (proposed: baffle-wall intersections); face SVG needs the corner dots.
- Face SVG now cuts the four minute dots (4 mm, 7.5 mm from the edges, +1 top-left then clockwise), configurable in `[face]`. Mounting holes left on the r1 board for now as placeholders; they move when the board is re-laid out (Issue #10).
- Decision (D4): add an **I2C ambient-light sensor** at the bottom centre of the border, fixed night hours as fallback. Face SVG now cuts its 3 mm hole (`[face]` `light_sensor…`).
- Decision (D9): status LED(s) on the **back** of the board, several if useful, covered by a back plate; no face opening. **Removed the heartbeat letter** from the firmware (resolves Issue #5).
- Decision (D5): **neutral white (≈4000 K)** for r1, letters and corner dots from one bin. RGB deferred to a later revision; `FEATURES.md` lists the mechanical interface r1 should keep fixed so an RGB board fits the same enclosure.
- Drafted the r1 parts shortlist (`schematics/hardware-requirements.md` §9): 2835 4000 K lighting LEDs, 74AHCT125, AO3400A, VEML7700, LDO instead of the buck, USB-C receptacle + panel extension. Found swapped buck inductors (Issue #13). Corrected the RTC accuracy: the DS3231**M** is ±5 ppm.
- Circuit review of the r1 schematic (`hardware-requirements.md` §10): five board-stopping problems (MAX7219 3.3 V, USB-C symbol/CC/one-sided D+/D−, no USB D+ pull-up, buck inductor swap, buck catch diode) and five should-fix items; Issues #14–#17. Corrected the earlier claim that the D+ pull-up existed.
- Wrote `schematics/r1-change-list.md`: the KiCad schematic changes in 7 groups (project library, power, LED drivers, USB-C, MCU support/pins, minute dots, light sensor), each with the reason and a check. **Next:** owner works through it group by group; Claude re-checks the netlist after each.
- LED choice: Samsung LM281B+ ruled out (discontinued). Shortlist: Lumileds LUXEON 2835 Commercial 4000 K 80 CRI (`L128-4080SA35A00…`), alternative Cree J Series JB2835 4000 K 80 CRI. Stock/price to be checked by the owner.
- Change list groups 0–1 done in KiCad (owner), each checked against the netlist: project symbol library; raw USB net renamed `VBUS`, fused `+5V` after F1; buck replaced by AP2112K-3.3 LDO; L1 a 0603 ferrite bead; D501 removed; 100 µF on `+5V`. Gotchas: **Change Symbol** keeps the old Value (a power symbol's net name), and much of the old power wiring sits half a grid step off the 1.27 mm connection grid. **Next:** Group 2 (MAX7219 to 5 V, level shifter).
- Decided: **JLCPCB** for assembly (its standard assembly takes the 350 mm board; PCBWay's limit is 250 × 500 mm). First boards may be hand-soldered: change list gains Group 7 (no 0402, hand-solderable LED pads, LCSC numbers). USB-C receptacle now the HRO TYPE-C-31-M-12. Groups 2.1–2.4 done and checked; 2.5 waits for the LED choice.
- Split the r1 schematic into sheets: Power & USB, MCU, Clock & memory, User I/O (plus the four LED-array sheets); the main sheet keeps the level shifter and mounting holes. Moved by script, owner reviewed User I/O in KiCad; netlist identical (same pins on the same nets, same references), ERC unchanged. Groups 0–5 of the change list done (2.5 waits for the LED). **Next:** Group 6 (light sensor, on the Clock & memory sheet), Group 7 (0603, LED pads, LCSC numbers).
- Group 6: added the VEML7700-TT light sensor (U11, 100 nF C31) to the Clock & memory sheet on I2C1, with a project symbol and footprint (`wordclock.pretty`, origin at the sensing centre) from Vishay datasheet 84286. Netlist checked. Pad-to-body offset for the top-view part is not dimensioned in the datasheet: check against a real part. Owner rearranged the main sheet (committed separately).
- Group 7.1 done: no passives below 0603 (15 changed), values unified for BOM grouping. LED/part stock at JLCPCB could not be checked automatically (its parts search loads results in the browser only); exported a JLCPCB-format BOM to `schematics/circuit/wordclock-r1/out/` (gitignored) for the owner to upload and read stock from. **Next:** owner checks stock, then LCSC numbers go into an `LCSC` field (7.3) and the LED is chosen (2.5, 7.2).
- 7.3 in progress: LCSC numbers on 24 BOM lines from the JLCPCB BOM Tool; R2 value 47, U5 value STM32F303RCT6, H1–H4 out of BOM. Netlist and ERC unchanged. 15 lines left (see change list 7.3).
- Matrix LED chosen: OSRAM GW JTLMS1.EM-GWH4-XX55-1 (C5210950, JLCPCB stock 21k). New project footprint `LED_OSRAM_DURIS_E2835_HandSolder` (datasheet pads + 0.5 mm for the iron, datasheet paste). All 256 matrix LEDs set; netlist and ERC unchanged. Change list 2.5 and 7.2 done. D257–D260 still to decide.
- Minute-dot LEDs D257–D260: same OSRAM LED and footprint as the matrix (owner decision). One BOM line, 260 × C5210950. Netlist and ERC unchanged.
- MAX7219 U1–U4: LCSC C49443603 (GR MAX7219WS24ARAE copy), accepted by the owner for now.
- LED driver alternatives (IS31FL3733/IS31FL3741, per-LED PWM over I²C) recorded in FEATURES.md as an option for a later revision, to decide together with RGB. r1 keeps the MAX7219.
- 7.3: six more LCSC numbers (R2, U5, L1, F1, Y1, SW1). 32 of 37 BOM lines done. Open: U7, U6, C23, BT1, SW2–SW4. U5 has only 36 in stock at JLCPCB.
- 7.3: U7/U6 TECH PUBLIC copies accepted, C23 Würth 865230345005 (C2163590), BT1 hand-soldered (out of the placement file). Only SW2–SW4 left; they wait on the enclosure.
- C23 changed to DMBJ RVT1E101M0607 (C970685, 20k in stock); the Würth part was pre-order only.
- Symbols updated from the KiCad library (owner ran Tools → Update Symbols from Library). U5 (STM32F303RCTx) and U6 (USBLC6-2SC6) keep their embedded symbols: the library versions move the pins off the wires. Y1: the library crystal has both GND pins at the bottom, so the wire loop to the old top pin was removed. The update filled 168 empty, visible Description fields (e.g. "Power symbol creates a global label…"); all hidden again. Netlist unchanged; ERC lib_symbol_mismatch 91 → 2 (U5, U6).
- ERC cleanup: LED-array sheet trimmed (16 row wires shortened to their labels, 8 column stubs above the labels shortened, 8 column tails below the last LED removed with their junctions); PWR_FLAG on +3.3VA (MCU), GND and +BATT (Clock & memory). Netlist unchanged. ERC now: 87 endpoint_off_grid (cosmetic, pre-KiCad-10 wiring) + 2 lib_symbol_mismatch (U5, U6, deliberate); no errors.
- Final netlist check of every change-list group: all pass. `schematics.ioc` rewritten to the r1 pin map; STM32CubeMX (script mode) loads and re-saves it unchanged, so no pin conflicts. Clock tree in the .ioc still the old default (set HSE/PLL/USB in the GUI if wanted).
- Firmware follows the r1 pins (Issue #11): I2C1 SCL PB6 → PB8; minute button PB3/EXTI3 → PC4/EXTI4; SET PC5 configured (unused); minute dots +1..+4 on PA5/PA1/PA2/PA3; PA4 is the status LED (off); PB14 (MISO, unconnected) pulled down. Debug, release and `am` builds pass. **Breadboard rewiring to match:** RTC SCL PB6 → PB8; minute button PB3 → PC4; minute LEDs 1–4 from PA1/PA2/PA3/PA4 to PA5/PA1/PA2/PA3; PA4 becomes the status LED. Not flashed or tested on hardware yet.
