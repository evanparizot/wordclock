# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A DIY word clock that spells out the time using words (e.g., "IT IS FIVE PAST THREE IN THE AFTERNOON"). The repo contains:
- **`firmware/`** — Rust embedded firmware for the STM32F303 microcontroller
- **`layouts/`** — Clock-face layout files (letter grid + word positions); single source of truth for LED bitmasks
- **`tools/layout/`** — Host-side Rust library that parses layout files and generates Rust constants
- **`schematics/`** — KiCad PCB schematics (two revisions: `wordclock-proto-r1` and `wordclock-r1`)
- **`graphics/`** — SVG layout for the clock face
- **`datasheets/`** — Reference PDFs for components (STM32F303, DS3231, MAX7219)

## Firmware Build & Flash

All commands run from `firmware/`:

```bash
# Build (default mode)
cargo build

# Build with a specific display mode
cargo build --no-default-features --features mode-am

# Select mode at runtime via env var
WORDCLOCK_MODE=am cargo build --features mode-default,mode-am

# Flash to device (requires OpenOCD running in a separate terminal)
./ocd.sh          # terminal 1: start OpenOCD with ST-Link v2-1
cargo run         # terminal 2: builds, flashes via gdb-multiarch + openocd.gdb
```

Every build also writes a readable report per layout — face usage, every time from midnight, events — to `firmware/target/thumbv7em-none-eabihf/<profile>/layouts/<name>.txt`. To see it without building the firmware: `cargo run --bin layout-report -- ../../layouts/<name>.toml` from `tools/layout/`.

The `.cargo/config.toml` sets the build target to `thumbv7em-none-eabihf` and the runner to `gdb-multiarch -q -x openocd.gdb`. Firmware tests are disabled in `Cargo.toml`; host-side tests for the layout tool run with `cargo test` from `tools/layout/`.

## Architecture

### Hardware
- **MCU**: STM32F303xC at 64 MHz
- **RTC**: DS3231 over I2C (PB6/PB7, I2C1)
- **LED matrix driver**: 4× MAX7219 over SPI (PB12–PB15, SPI2)
- **Minute LEDs**: 4 discrete LEDs on PA1–PA4 (sub-5-minute indicators)
- **Buttons**: Hour (PA0/EXTI0), Minute (PB3/EXTI3), active-low with internal pull-ups

### Firmware Structure

The firmware uses **RTIC v2** (Real-Time Interrupt-driven Concurrency) with a systick monotonic timer.

| File | Purpose |
|------|---------|
| `main.rs` | RTIC app — shared state, tasks, button ISRs, render loop |
| `clock.rs` | `Clock` struct wrapping MAX7219 display + DS3231 RTC + active `TimeMode` |
| `setup.rs` | Hardware init (clocks, GPIO, SPI, I2C, heap allocator) |
| `times.rs` | `TimeMode` trait, `Phrase` type (`[[u8;8];4]` — 4 MAX7219 modules × 8 rows), generic `FrameTable` |
| `modes.rs` | `REGISTRY` of named `TimeMode` factories; `make_by_name()` |
| `config/mod.rs` | Brightness constants: `DAY_INTENSITY`, `NIGHT_INTENSITY`, `NIGHT_START_HOUR`, `NIGHT_END_HOUR` |
| `config/default.rs` | `DefaultMode` — thin wrapper that looks up the generated frame table from `layouts/default.toml` |
| `config/am.rs` | `AdrianMorgan` — frame table from `layouts/am.toml` (extends default, adds event words) |

### Display Model

A `Phrase` is `[[u8; 8]; 4]`: 4 MAX7219 modules, each with 8 rows of 8 bits. Each bit maps to one LED on the clock face. Frames are precomputed at build time from the layout file (see below).

`Clock::update_display_time()` reads the full date and time from the DS3231, calls `mode.get_time_arrays(month, day, hour, minutes)`, then writes all 4 modules via SPI.

### Layouts (`layouts/*.toml`)

Each layout file is the single source of truth for a clock face:
- `grid` — the 16×16 letters; `[words]` — named words located by searching the grid (`FIVE_MIN = { text = "FIVE", row = 2 }`); ambiguous or missing words fail the build.
- `[[event]]` — `name`, `date = "MM-DD"`, `words`: lit all day on that date on top of the time. Event words may not share a letter with any time word (build error).
- `extends = "other"` — start from `layouts/other.toml`; tables (`[words]`, `[time]`) merge key by key, everything else (`grid`, lists, `[[event]]`) replaces. Words are located after merging, so a special configuration can swap the grid.
- `[time]` — which words light for each time: `always`, a `minutes` table (one entry per slot; 12 = 5-minute steps), `next_hour_from` (slot where "TO" phrases start naming the next hour), `hours` (indexed by hour % 12), and `[[time.period]]` hour ranges (may wrap midnight).

`firmware/build.rs` uses `tools/layout` to turn every `layouts/<name>.toml` into `$OUT_DIR/layout_<name>.rs`: one `pub const WORD: Phrase` per word plus `pub static TABLE: FrameTable<N>` with every frame precomputed (`frames[hour][minute / step]`, each commented with its sentence) plus event overlays. A mode pulls it in via `include!` and calls `TABLE.frame(month, day, h, m)`.

The time logic lives only in `tools/layout` (`TimeRules::words_at`), so firmware, tests and future previews agree. Grid→LED mapping lives only in `tools/layout::led_position` (module = `(row/8)*2 + col/8`, leftmost letter = MSB). To change what the clock says, edit the TOML — don't hand-write bitmasks or time logic in Rust. Logic the format can't express belongs in a hand-written `TimeMode`, not in new format features.

### Adding a New Display Mode

1. Create `layouts/your_mode.toml` (grid, words, `[time]`), then `firmware/src/config/your_mode.rs` with a `TimeMode` that includes `layout_your_mode.rs` and calls `TABLE.frame()` (copy `default.rs`).
2. Add `pub mod your_mode;` in `config/mod.rs`.
3. Add a `mode-your-mode` feature in `Cargo.toml`.
4. Register it in `modes.rs` `REGISTRY`.

### RTIC Tasks

| Task | Trigger | Role |
|------|---------|------|
| `render_tick` | Async loop, 500 ms | Adjusts brightness, re-renders on minute change, blinks heartbeat pixel and minute LEDs |
| `update_hour` | EXTI0 ISR | Debounced hour increment, spawns `hour_hold_repeat` on long press |
| `update_minutes` | EXTI3 ISR | Debounced minute increment, spawns `minute_hold_repeat` on long press |
| `hour_hold_repeat` | Async task | Repeats hour increment every 120 ms after 700 ms hold |
| `minute_hold_repeat` | Async task | Repeats minute increment every 120 ms after 700 ms hold |

### Key Constants (main.rs)
- `DEBOUNCE_MS = 200` — button debounce window
- `HOLD_MS = 700` — hold duration before auto-repeat
- `REPEAT_MS = 120` — auto-repeat interval
- `RENDER_PERIOD_MS = 500` — render loop tick

### Feature Flags
- `mode-default` (default) — enables `DefaultMode`
- `mode-am` — enables `AdrianMorgan` alternate mode

Each `config/<mode>.rs` module is compiled only when its feature is enabled.

At least one `mode-*` feature must be enabled or the build will `compile_error!`.

## Progress Tracking

`PROGRESS.md` at the repo root tracks development status, known issues, open questions, and a session log. Update it when starting or finishing a piece of work.
