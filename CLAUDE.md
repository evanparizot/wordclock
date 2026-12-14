# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A DIY word clock that spells out the time using words (e.g., "IT IS FIVE PAST THREE IN THE AFTERNOON"). The repo contains:
- **`firmware/`** — Rust embedded firmware for the STM32F303 microcontroller
- **`layouts/`** — Clock-face layout files (letter grid + word positions); single source of truth for LED bitmasks
- **`tools/layout/`** — Host-side Rust library that parses layout files and generates Rust constants
- **`schematics/`** — KiCad PCB schematics (two revisions: `wordclock-proto-r1` and `wordclock-r1`) and `hardware-requirements.md` (what the board must provide, proposed pin map, open hardware decisions); `r1-change-list.md` (step-by-step KiCad schematic changes, with reasons); `schematics/enclosure/requirements.md` lists what the enclosure must do
- **`graphics/`** — `face-construction.md` (how to build the physical face: vinyl, acrylic, diffuser, baffle) and early letter-grid drafts; the face SVGs themselves are generated from `layouts/` by every build
- **`datasheets/`** — Reference PDFs for components (STM32F303, DS3231, MAX7219)

## Firmware Build & Flash

All commands run from `firmware/`:

```bash
# Build (layouts/default.toml)
cargo build

# Build a different layout (any layouts/<name>.toml)
WORDCLOCK_LAYOUT=am cargo build

# Flash to device (requires OpenOCD running in a separate terminal)
./ocd.sh          # terminal 1: start OpenOCD with ST-Link v2-1
cargo run         # terminal 2: builds, flashes via gdb-multiarch + openocd.gdb
```

Every build also writes, per layout, to `firmware/target/thumbv7em-none-eabihf/<profile>/layouts/`:
- `<name>.txt` — readable report: face usage, printed face, every time from midnight, events;
- `<name>.svg` / `<name>-mirrored.svg` — the printed face at real size (mm); the mirrored copy is for vinyl applied to the back of clear acrylic. Inkscape layers: "Face (print)" (black with letters knocked out), "Letters" (hidden; text to convert to paths for cutting), "Guides" (hidden; outline, cell grid, LED centres).

Without building the firmware, from `tools/layout/`: `cargo run --bin layout-report -- ../../layouts/<name>.toml [--svg out.svg] [--mirrored-svg out.svg]`.

The `.cargo/config.toml` sets the build target to `thumbv7em-none-eabihf`, the runner to `gdb-multiarch -q -x openocd.gdb`, and the default `WORDCLOCK_LAYOUT` (a value set in the shell overrides it). An unknown layout name fails the build and lists the available ones. Firmware tests are disabled in `Cargo.toml`; host-side tests for the layout tool run with `cargo test` from `tools/layout/`.

## Architecture

### Hardware
Pins follow the `wordclock-r1` board (`schematics/schematics.ioc`, `schematics/r1-change-list.md` 4.7). A breadboard must be wired the same way.
- **MCU**: STM32F303xC at 64 MHz (HSI; the board's 8 MHz crystal is for USB later)
- **RTC**: DS3231 over I2C1 (SCL PB8, SDA PB7); the AT24CS02 EEPROM and VEML7700 light sensor share the bus
- **LED matrix driver**: 4× MAX7219 over SPI2 (SCK PB13, MOSI PB15, LOAD PB12) through a 74AHCT125 level shifter; PB14 (MISO) is unused, pulled down
- **Minute dots**: 4 white LEDs in the corners via MOSFETs, high = on: +1 PA5, +2 PA1, +3 PA2, +4 PA3 (TIM2 CH1–4, for PWM later)
- **Status LED**: PA4 (back of the board)
- **Buttons**: Hour (PA0/EXTI0), Minute (PC4/EXTI4), SET (PC5, read but unused yet); active-low, external 10 kΩ pull-ups plus internal ones
- **Not used by the firmware yet**: DS3231 1 Hz SQW on PC10, USB on PA11/PA12, SWO on PB3

### Firmware Structure

The firmware uses **RTIC v2** (Real-Time Interrupt-driven Concurrency) with a systick monotonic timer.

| File | Purpose |
|------|---------|
| `main.rs` | RTIC app — shared state, tasks, button ISRs, render loop |
| `clock.rs` | `Clock` struct wrapping MAX7219 display + DS3231 RTC |
| `setup.rs` | Hardware init (clocks, GPIO, SPI, I2C) |
| `times.rs` | `Phrase` type (`[[u8;8];4]` — 4 MAX7219 modules × 8 rows), `FrameTable`, `Event` |
| `layout.rs` | Includes the generated face for `WORDCLOCK_LAYOUT`: word constants and `TABLE` |
| `config.rs` | Brightness defaults: `DAY_INTENSITY`, `NIGHT_INTENSITY`, `NIGHT_START_HOUR`, `NIGHT_END_HOUR` (device behavior, deliberately not in layout files) |

There is no heap and no `alloc`.

### Display Model

A `Phrase` is `[[u8; 8]; 4]`: 4 MAX7219 modules, each with 8 rows of 8 bits. Each bit maps to one LED on the clock face. Frames are precomputed at build time from the layout file (see below).

`Clock::update_display_time()` reads the full date and time from the DS3231, calls `layout::TABLE.frame(month, day, hour, minutes)`, then writes all 4 modules via SPI.

### Layouts (`layouts/*.toml`)

Each layout file is the single source of truth for a clock face:
- `grid` — the 16×16 letters; uppercase = face letter, `.` = placeholder. `[words]` — named words located by searching the grid (`FIVE_MIN = { text = "FIVE", row = 3 }`); ambiguous or missing words fail the build.
- Placeholders get generated filler letters for the printed face (`Layout::face`, shown in the report): weighted by English letter frequency, never equal to any of the 8 neighbours, never spelling one of the layout's words. Deterministic; `filler_seed = <n>` picks a different set.
- `[face]` — physical face for the SVG: `size_mm`, `pitch_mm`, `font`, `font_size_mm`, `font_weight`, and the corner minute dots (`minute_dots`, `minute_dot_diameter_mm`, `minute_dot_inset_mm`; +1 at top-left, then clockwise) and the light-sensor hole (`light_sensor`, `light_sensor_diameter_mm`, `light_sensor_inset_mm`; centred in the bottom border). Defaults match the wordclock-r1 PCB (16×16 LEDs, 20 mm pitch, centred on a 350 mm board; first LED centre 25 mm from the edge). Set in `default.toml`, inherited by `am`.
- Grid design rule: read top-to-bottom, left-to-right, the lit words must form the correct sentence at every time (the `every_time_reads_correctly_on_every_face` test checks all 288 times against an independent English sentence builder). Keep a gap between words on a row.
- `[[event]]` — `name`, `date = "MM-DD"`, `words`: lit all day on that date on top of the time. Event words may not share a letter with any time word (build error).
- `extends = "other"` — start from `layouts/other.toml`; tables (`[words]`, `[time]`) merge key by key, everything else (`grid`, lists, `[[event]]`) replaces. Words are located after merging, so a special configuration can swap the grid (it must then override the `row`/`col` of repeated words, as `am.toml` does).
- `[time]` — which words light for each time: `always`, a `minutes` table (one entry per slot; 12 = 5-minute steps), `next_hour_from` (slot where "TO" phrases start naming the next hour), `hours` (indexed by hour % 12), and `[[time.period]]` hour ranges (may wrap midnight).

`firmware/build.rs` uses `tools/layout` to check every layout and write its report, then turns the one named by `WORDCLOCK_LAYOUT` into `$OUT_DIR/layout.rs`: one `pub const WORD: Phrase` per word plus `pub static TABLE: FrameTable<N>` with every frame precomputed (`frames[hour][minute / step]`, each commented with its sentence) plus event overlays. `src/layout.rs` `include!`s it.

The time logic lives only in `tools/layout` (`TimeRules::words_at`), so firmware, tests and future previews agree. Grid→LED mapping lives only in `tools/layout::led_position` (module = `(row/8)*2 + col/8`, leftmost letter = MSB). To change what the clock says, edit the TOML — don't hand-write bitmasks or time logic in Rust. Don't grow the format into a programming language: if a future face needs logic it can't express, reintroduce a small Rust trait for hand-written modes (removed 2026-12-13 because nothing used it).

### Adding a New Layout

Create `layouts/<name>.toml` (grid, words, `[time]`, or `extends = "default"` plus additions) and build with `WORDCLOCK_LAYOUT=<name> cargo build`. No Rust changes are needed.

### RTIC Tasks

| Task | Trigger | Role |
|------|---------|------|
| `render_tick` | Async loop, 100 ms | Re-renders and rechecks brightness when the hour or minute changes; blinks the newest minute LED with the RTC's seconds (1 s on, 1 s off). No heartbeat on the face (removed 2026-12-13) |
| `update_hour` | EXTI0 ISR | Debounced hour increment, spawns `hour_hold_repeat` on long press |
| `update_minutes` | EXTI4 ISR | Debounced minute increment, spawns `minute_hold_repeat` on long press |
| `hour_hold_repeat` | Async task | Repeats hour increment every 120 ms after 700 ms hold |
| `minute_hold_repeat` | Async task | Repeats minute increment every 120 ms after 700 ms hold |

### Key Constants (main.rs)
- `DEBOUNCE_MS = 200` — button debounce window
- `HOLD_MS = 700` — hold duration before auto-repeat
- `REPEAT_MS = 120` — auto-repeat interval
- `RENDER_PERIOD_MS = 100` — render loop tick (bounds how late a blink edge shows)

## Progress Tracking

`FEATURES.md` at the repo root lists every capability with its status and open decisions (D1–D9). It is the source for `schematics/hardware-requirements.md`; update both when a feature decision is made.


`PROGRESS.md` at the repo root tracks development status, known issues, open questions, and a session log. Update it when starting or finishing a piece of work.
