//! Wordclock layout files: one TOML file describes a clock face (the letter grid and
//! where each word sits) and is the single source of truth for both the firmware's
//! LED bitmasks and the face artwork.
//!
//! # File format
//!
//! ```toml
//! name = "default"
//!
//! # 16 lines of 16 characters. Whitespace inside a line is ignored, so the
//! # boundary between MAX7219 modules can be shown with a space.
//! # Uppercase letters are face letters; anything else (e.g. `x`) is filler
//! # and never matches a word.
//! grid = """
//! ITxISxHA LFxTENxx
//! ...
//! """
//!
//! [words]
//! QUARTER  = {}                             # text = the key, found by searching
//! FIVE_MIN = { text = "FIVE", row = 2 }     # disambiguate repeated words by row...
//! IN       = { text = "IN", row = 13, col = 0 }  # ...and/or starting column
//! ```
//!
//! Words are horizontal runs of letters. A word that is not found, or that matches
//! more than one place after applying `row`/`col`, is an error.
//!
//! An optional `[time]` section says which words light up for each time; see
//! [`TimeRules`] and `layouts/default.toml` for a commented example.
//!
//! # LED mapping
//!
//! The face is 16×16 LEDs driven by 4 chained MAX7219s, each an 8×8 block:
//! module 0 = top-left, 1 = top-right, 2 = bottom-left, 3 = bottom-right.
//! Within a module, grid line → register row, and the leftmost letter is the most
//! significant bit. See [`led_position`].

use std::collections::BTreeMap;
use std::fmt::Write as _;

pub const GRID_SIZE: usize = 16;
pub const MODULES: usize = 4;
pub const MODULE_SIZE: usize = 8;

/// Same shape as the firmware's `times::Phrase`: `[module][row]` → 8 LED bits.
pub type Phrase = [[u8; MODULE_SIZE]; MODULES];

/// Where the letter at grid (`row`, `col`) lives on the MAX7219 chain:
/// `(module, register_row, bit)`.
///
/// This is the only place that knows how the grid is wired to the LED drivers.
/// If a PCB revision wires it differently, change it here.
pub fn led_position(row: usize, col: usize) -> (usize, usize, u8) {
    assert!(row < GRID_SIZE && col < GRID_SIZE, "cell ({row}, {col}) is off the grid");
    let module = (row / MODULE_SIZE) * 2 + col / MODULE_SIZE;
    let register_row = row % MODULE_SIZE;
    let bit = (MODULE_SIZE - 1 - col % MODULE_SIZE) as u8;
    (module, register_row, bit)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Identifier used in generated code, e.g. `FIVE_MIN`.
    pub name: String,
    /// Letters as they appear on the face, e.g. `FIVE`.
    pub text: String,
    pub row: usize,
    pub col: usize,
}

impl Word {
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.text.len()).map(move |i| (self.row, self.col + i))
    }

    pub fn phrase(&self) -> Phrase {
        let mut p = [[0u8; MODULE_SIZE]; MODULES];
        for (r, c) in self.cells() {
            let (m, rr, bit) = led_position(r, c);
            p[m][rr] |= 1 << bit;
        }
        p
    }
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub name: String,
    /// `grid[row][col]`, always `GRID_SIZE` × `GRID_SIZE`.
    pub grid: Vec<Vec<char>>,
    /// In file order.
    pub words: Vec<Word>,
    /// Which words to light for each time. `None` if the file has no `[time]` section.
    pub time: Option<TimeRules>,
}

/// The `[time]` section: which words are lit for a given hour and minute.
/// Word references are indices into [`Layout::words`].
///
/// For a time `hh:mm`, the lit words are:
/// `always` + `minutes[mm / step]` + `hours[shown_hour % 12]` + the period containing `hh`,
/// where `shown_hour` is `hh + 1` once the minute slot reaches `next_hour_from`
/// (so "TWENTY FIVE TO EIGHT" names the coming hour) and `hh` otherwise.
#[derive(Debug, Clone)]
pub struct TimeRules {
    pub always: Vec<usize>,
    /// One entry per slot; the slot length is `60 / minutes.len()` minutes.
    pub minutes: Vec<Vec<usize>>,
    /// First minute slot whose phrase refers to the next hour.
    pub next_hour_from: usize,
    /// Indexed by `hour % 12`; entry 0 is twelve o'clock.
    pub hours: Vec<usize>,
    pub periods: Vec<Period>,
}

/// An inclusive range of hours (0–23) that may wrap past midnight, e.g. 21..=6.
#[derive(Debug, Clone)]
pub struct Period {
    pub start: u32,
    pub end: u32,
    pub words: Vec<usize>,
}

impl Period {
    pub fn contains(&self, hour: u32) -> bool {
        if self.start <= self.end {
            (self.start..=self.end).contains(&hour)
        } else {
            hour >= self.start || hour <= self.end
        }
    }
}

impl TimeRules {
    /// Minutes per slot of the `minutes` table.
    pub fn minute_step(&self) -> u32 {
        60 / self.minutes.len() as u32
    }

    /// Word indices lit at `hour:minute` (24-hour clock), in sentence order.
    pub fn words_at(&self, hour: u32, minute: u32) -> Vec<usize> {
        let (hour, minute) = (hour % 24, minute % 60);
        let slot = (minute / self.minute_step()) as usize;
        let shown_hour = (hour as usize + usize::from(slot >= self.next_hour_from)) % 12;
        let period = self
            .periods
            .iter()
            .find(|p| p.contains(hour))
            .expect("validated: every hour has exactly one period");

        let mut out = self.always.clone();
        out.extend(&self.minutes[slot]);
        out.push(self.hours[shown_hour]);
        out.extend(&period.words);
        out
    }
}

impl Layout {
    pub fn parse(source: &str) -> Result<Layout, String> {
        let doc: toml::Table = source.parse().map_err(|e| format!("invalid TOML: {e}"))?;

        for key in doc.keys() {
            if !matches!(key.as_str(), "name" | "grid" | "words" | "time") {
                return Err(format!("unknown top-level key `{key}`"));
            }
        }

        let name = doc
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or("missing `name = \"...\"`")?
            .to_string();

        let grid_src = doc
            .get("grid")
            .and_then(|v| v.as_str())
            .ok_or("missing `grid = \"\"\"...\"\"\"`")?;
        let grid = parse_grid(grid_src)?;

        let words_table = doc
            .get("words")
            .and_then(|v| v.as_table())
            .ok_or("missing `[words]` table")?;

        let mut words = Vec::new();
        let mut errors = Vec::new();
        for (key, spec) in words_table {
            match resolve_word(&grid, key, spec) {
                Ok(w) => words.push(w),
                Err(e) => errors.push(format!("word `{key}`: {e}")),
            }
        }
        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }

        let time = match doc.get("time") {
            None => None,
            Some(v) => Some(
                parse_time(&words, v.as_table().ok_or("`time` must be a table")?)
                    .map_err(|e| format!("[time]: {e}"))?,
            ),
        };

        Ok(Layout { name, grid, words, time })
    }

    pub fn word(&self, name: &str) -> Option<&Word> {
        self.words.iter().find(|w| w.name == name)
    }

    /// Names of the words lit at `hour:minute`, or `None` without a `[time]` section.
    pub fn words_at(&self, hour: u32, minute: u32) -> Option<Vec<&str>> {
        let time = self.time.as_ref()?;
        Some(time.words_at(hour, minute).into_iter().map(|i| self.words[i].name.as_str()).collect())
    }

    /// The LED frame shown at `hour:minute`, or `None` without a `[time]` section.
    pub fn frame(&self, hour: u32, minute: u32) -> Option<Phrase> {
        let time = self.time.as_ref()?;
        let mut out = [[0u8; MODULE_SIZE]; MODULES];
        for i in time.words_at(hour, minute) {
            let p = self.words[i].phrase();
            for m in 0..MODULES {
                for r in 0..MODULE_SIZE {
                    out[m][r] |= p[m][r];
                }
            }
        }
        Some(out)
    }

    /// Rust source for this layout:
    /// - one `pub const WORD: Phrase` per word, and
    /// - if there is a `[time]` section, `pub static TABLE: FrameTable<N>` holding the
    ///   frame for every hour and minute slot.
    ///
    /// `times_mod` is the module path providing `Phrase` and `FrameTable` (e.g. `crate::times`).
    pub fn to_rust(&self, times_mod: &str) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "// @generated from layouts/{}.toml — do not edit.", self.name);
        let _ = writeln!(out, "//");
        for line in &self.grid {
            let left: String = line[..MODULE_SIZE].iter().collect();
            let right: String = line[MODULE_SIZE..].iter().collect();
            let _ = writeln!(out, "// {left} {right}");
        }
        for w in &self.words {
            let _ = writeln!(out);
            let _ = writeln!(out, "/// `{}` at row {}, col {}", w.text, w.row, w.col);
            let _ = writeln!(out, "pub const {}: {times_mod}::Phrase = {};", w.name, fmt_phrase(&w.phrase()));
        }

        if let Some(time) = &self.time {
            let slots = time.minutes.len();
            let step = time.minute_step();
            let _ = writeln!(out);
            let _ = writeln!(out, "/// Frame for every hour and {step}-minute slot: `frames[hour][minute / {step}]`.");
            let _ = writeln!(
                out,
                "pub static TABLE: {times_mod}::FrameTable<{slots}> = {times_mod}::FrameTable {{\n    step: {step},\n    frames: ["
            );
            for hour in 0..24 {
                let _ = writeln!(out, "        [");
                for slot in 0..slots as u32 {
                    let minute = slot * step;
                    let text: Vec<&str> = time
                        .words_at(hour, minute)
                        .into_iter()
                        .map(|i| self.words[i].text.as_str())
                        .collect();
                    let frame = self.frame(hour, minute).expect("has time section");
                    let _ = writeln!(out, "            // {hour:02}:{minute:02} {}", text.join(" "));
                    let _ = writeln!(out, "            {},", fmt_phrase(&frame));
                }
                let _ = writeln!(out, "        ],");
            }
            let _ = writeln!(out, "    ],\n}};");
        }
        out
    }
}

fn fmt_phrase(p: &Phrase) -> String {
    let modules: Vec<String> = p
        .iter()
        .map(|module| {
            let rows: Vec<String> = module
                .iter()
                .map(|&r| if r == 0 { "0".into() } else { format!("0b{r:08b}") })
                .collect();
            format!("[{}]", rows.join(", "))
        })
        .collect();
    format!("[{}]", modules.join(", "))
}

fn parse_time(words: &[Word], t: &toml::Table) -> Result<TimeRules, String> {
    for key in t.keys() {
        if !matches!(key.as_str(), "always" | "minutes" | "next_hour_from" | "hours" | "period") {
            return Err(format!(
                "unknown key `{key}` (expected always, minutes, next_hour_from, hours, period)"
            ));
        }
    }

    let lookup = |v: &toml::Value, ctx: &str| -> Result<Vec<usize>, String> {
        let arr = v.as_array().ok_or_else(|| format!("{ctx} must be a list of word names"))?;
        arr.iter()
            .map(|n| {
                let n = n.as_str().ok_or_else(|| format!("{ctx}: word names must be strings"))?;
                words
                    .iter()
                    .position(|w| w.name == n)
                    .ok_or_else(|| format!("{ctx}: unknown word `{n}` (not defined in [words])"))
            })
            .collect()
    };

    let always = match t.get("always") {
        Some(v) => lookup(v, "`always`")?,
        None => Vec::new(),
    };

    let minutes_arr = t
        .get("minutes")
        .and_then(|v| v.as_array())
        .ok_or("missing `minutes = [[...], ...]`")?;
    if minutes_arr.is_empty() || 60 % minutes_arr.len() != 0 {
        return Err(format!(
            "`minutes` has {} entries; it must evenly divide 60 (e.g. 12 for 5-minute steps)",
            minutes_arr.len()
        ));
    }
    let minutes = minutes_arr
        .iter()
        .enumerate()
        .map(|(i, v)| lookup(v, &format!("`minutes[{i}]`")))
        .collect::<Result<Vec<_>, _>>()?;

    let next_hour_from = t
        .get("next_hour_from")
        .and_then(|v| v.as_integer())
        .filter(|&n| n >= 0 && n as usize <= minutes.len())
        .ok_or_else(|| {
            format!("`next_hour_from` must be a minute slot index 0–{}", minutes.len())
        })? as usize;

    let hours = lookup(t.get("hours").ok_or("missing `hours = [...]`")?, "`hours`")?;
    if hours.len() != 12 {
        return Err(format!("`hours` has {} entries, expected 12 (twelve, one, …, eleven)", hours.len()));
    }

    let periods = t
        .get("period")
        .and_then(|v| v.as_array())
        .ok_or("missing `[[time.period]]` entries")?
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let ctx = format!("`period[{i}]`");
            let p = v.as_table().ok_or_else(|| format!("{ctx} must be a table"))?;
            let range: Vec<u32> = p
                .get("hours")
                .and_then(|h| h.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_integer()).filter(|&x| (0..24).contains(&x)).map(|x| x as u32).collect())
                .filter(|a: &Vec<u32>| a.len() == 2)
                .ok_or_else(|| format!("{ctx}: `hours` must be [start, end] with hours 0–23"))?;
            let words = lookup(p.get("words").ok_or_else(|| format!("{ctx}: missing `words`"))?, &ctx)?;
            Ok(Period { start: range[0], end: range[1], words })
        })
        .collect::<Result<Vec<_>, String>>()?;

    for hour in 0..24 {
        let n = periods.iter().filter(|p| p.contains(hour)).count();
        if n != 1 {
            return Err(format!("hour {hour} is covered by {n} periods; every hour needs exactly one"));
        }
    }

    Ok(TimeRules { always, minutes, next_hour_from, hours, periods })
}

fn parse_grid(src: &str) -> Result<Vec<Vec<char>>, String> {
    let lines: Vec<Vec<char>> = src
        .lines()
        .map(|l| l.chars().filter(|c| !c.is_whitespace()).collect::<Vec<_>>())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() != GRID_SIZE {
        return Err(format!("grid has {} lines, expected {GRID_SIZE}", lines.len()));
    }
    for (i, l) in lines.iter().enumerate() {
        if l.len() != GRID_SIZE {
            return Err(format!(
                "grid line {i} has {} characters, expected {GRID_SIZE}: `{}`",
                l.len(),
                l.iter().collect::<String>()
            ));
        }
    }
    Ok(lines)
}

fn resolve_word(grid: &[Vec<char>], key: &str, spec: &toml::Value) -> Result<Word, String> {
    if !is_identifier(key) {
        return Err("name must be an UPPER_SNAKE_CASE identifier".into());
    }
    let spec = spec.as_table().ok_or("expected a table, e.g. `{}` or `{ text = \"...\" }`")?;

    let mut text = key.to_string();
    let mut want_row = None;
    let mut want_col = None;
    for (k, v) in spec {
        match k.as_str() {
            "text" => text = v.as_str().ok_or("`text` must be a string")?.to_string(),
            "row" => want_row = Some(as_index(v, "row")?),
            "col" => want_col = Some(as_index(v, "col")?),
            other => return Err(format!("unknown field `{other}` (expected text, row, col)")),
        }
    }
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(format!("text `{text}` must be uppercase letters A–Z"));
    }

    let mut matches = BTreeMap::new();
    let needle: Vec<char> = text.chars().collect();
    for (r, line) in grid.iter().enumerate() {
        for c in 0..=GRID_SIZE.saturating_sub(needle.len()) {
            if line[c..c + needle.len()] == needle[..] {
                matches.insert((r, c), ());
            }
        }
    }
    let all: Vec<(usize, usize)> = matches.into_keys().collect();
    let filtered: Vec<(usize, usize)> = all
        .iter()
        .copied()
        .filter(|&(r, c)| want_row.map_or(true, |w| w == r) && want_col.map_or(true, |w| w == c))
        .collect();

    match filtered.as_slice() {
        [(row, col)] => Ok(Word { name: key.to_string(), text, row: *row, col: *col }),
        [] if all.is_empty() => Err(format!("`{text}` does not appear in the grid")),
        [] => Err(format!(
            "`{text}` appears at {} but not at the given row/col",
            fmt_positions(&all)
        )),
        many => Err(format!(
            "`{text}` is ambiguous: appears at {}; add `row` and/or `col`",
            fmt_positions(many)
        )),
    }
}

fn as_index(v: &toml::Value, field: &str) -> Result<usize, String> {
    v.as_integer()
        .filter(|&n| (0..GRID_SIZE as i64).contains(&n))
        .map(|n| n as usize)
        .ok_or_else(|| format!("`{field}` must be an integer 0–{}", GRID_SIZE - 1))
}

fn fmt_positions(ps: &[(usize, usize)]) -> String {
    ps.iter().map(|(r, c)| format!("(row {r}, col {c})")).collect::<Vec<_>>().join(", ")
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: &str = include_str!("../../../layouts/default.toml");

    fn default_layout() -> Layout {
        Layout::parse(DEFAULT).expect("layouts/default.toml should parse")
    }

    fn w(name: &str) -> Phrase {
        default_layout().word(name).unwrap_or_else(|| panic!("no word {name}")).phrase()
    }

    const E: [u8; 8] = [0; 8];

    #[test]
    fn led_position_corners() {
        assert_eq!(led_position(0, 0), (0, 0, 7));
        assert_eq!(led_position(0, 15), (1, 0, 0));
        assert_eq!(led_position(15, 0), (2, 7, 7));
        assert_eq!(led_position(15, 15), (3, 7, 0));
    }

    // Golden values copied from the hand-written constants in
    // firmware/src/config/default.rs before it switched to generated words.
    #[test]
    fn matches_hand_written_hours() {
        assert_eq!(w("ONE"), [E, [0, 0, 0, 0, 0, 0, 0, 0b00000111], E, E]);
        assert_eq!(w("THREE"), [[0, 0, 0, 0, 0, 0, 0, 0b11111000], E, E, E]);
        assert_eq!(w("FIVE_HOUR"), [E, E, E, [0, 0b00001111, 0, 0, 0, 0, 0, 0]]);
        assert_eq!(w("TEN_HOUR"), [E, E, E, [0, 0, 0, 0b00011100, 0, 0, 0, 0]]);
        assert_eq!(
            w("TWELVE"),
            [E, E, [0, 0b00000011, 0, 0, 0, 0, 0, 0], [0, 0b11110000, 0, 0, 0, 0, 0, 0]]
        );
    }

    #[test]
    fn matches_hand_written_minutes_and_modifiers() {
        assert_eq!(w("O_CLOCK"), [E, E, E, [0, 0, 0, 0, 0b0011_1111, 0, 0, 0]]);
        assert_eq!(
            w("AFTERNOON"),
            [E, E, [0, 0, 0, 0, 0, 0, 0b11111111, 0], [0, 0, 0, 0, 0, 0, 0b10000000, 0]]
        );
        assert_eq!(
            w("FIVE_MIN"),
            [[0, 0, 0b00000001, 0, 0, 0, 0, 0], [0, 0, 0b11100000, 0, 0, 0, 0, 0], E, E]
        );
    }

    #[test]
    fn ambiguous_word_is_rejected() {
        let src = DEFAULT.replace("FIVE_HOUR = { text = \"FIVE\", row = 9 }", "FIVE = {}");
        let err = Layout::parse(&src).unwrap_err();
        assert!(err.contains("ambiguous"), "{err}");
    }

    #[test]
    fn missing_word_is_rejected() {
        let src = DEFAULT.replace("QUARTER  = {}", "QUARTER  = {}\nZEBRA = {}");
        let err = Layout::parse(&src).unwrap_err();
        assert!(err.contains("does not appear"), "{err}");
    }

    #[test]
    fn filler_never_matches() {
        // `x` is filler, so a word spanning it can't be found.
        assert!(Layout::parse(&DEFAULT.replace("QUARTER  = {}", "QUARTER  = {}\nITXIS = {}")).is_err());
    }

    fn says(hour: u32, minute: u32) -> String {
        let layout = default_layout();
        layout
            .words_at(hour, minute)
            .unwrap()
            .iter()
            .map(|n| layout.word(n).unwrap().text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn sentences() {
        assert_eq!(says(0, 0), "IT IS OCLOCK TWELVE AT NIGHT");
        assert_eq!(says(7, 5), "IT IS FIVE PAST SEVEN IN THE MORNING");
        assert_eq!(says(12, 15), "IT IS A QUARTER PAST TWELVE IN THE AFTERNOON");
        assert_eq!(says(15, 59), "IT IS FIVE TO FOUR IN THE AFTERNOON");
        assert_eq!(says(18, 45), "IT IS A QUARTER TO SEVEN IN THE EVENING");
        assert_eq!(says(23, 40), "IT IS TWENTY TO TWELVE AT NIGHT");
    }

    #[test]
    fn half_past_names_the_current_hour() {
        // Regression: the hand-written DefaultMode showed "HALF PAST EIGHT" at 7:31–7:34.
        for m in 30..35 {
            assert_eq!(says(7, m), "IT IS HALF PAST SEVEN IN THE MORNING", "7:{m}");
        }
        assert_eq!(says(7, 35), "IT IS TWENTY FIVE TO EIGHT IN THE MORNING");
    }

    #[test]
    fn period_follows_actual_hour() {
        assert_eq!(says(6, 40), "IT IS TWENTY TO SEVEN AT NIGHT");
        assert_eq!(says(11, 55), "IT IS FIVE TO TWELVE IN THE MORNING");
    }

    #[test]
    fn every_minute_has_exactly_one_hour_and_period() {
        let layout = default_layout();
        let time = layout.time.as_ref().unwrap();
        for h in 0..24 {
            for m in 0..60 {
                let lit = time.words_at(h, m);
                assert_eq!(lit.iter().filter(|i| time.hours.contains(i)).count(), 1, "{h}:{m}");
                assert_eq!(lit.len(), lit.iter().collect::<std::collections::BTreeSet<_>>().len(), "{h}:{m} repeats a word");
            }
        }
    }

    #[test]
    fn generated_rust_has_a_frame_per_slot() {
        let rust = default_layout().to_rust("crate::times");
        assert!(rust.contains("pub static TABLE: crate::times::FrameTable<12>"));
        assert_eq!(rust.matches("            // ").count(), 24 * 12);
        assert!(rust.contains("// 07:30 IT IS HALF PAST SEVEN IN THE MORNING"));
    }

    #[test]
    fn time_section_errors() {
        let bad_word = DEFAULT.replace(r#"always = ["IT", "IS"]"#, r#"always = ["IT", "ISS"]"#);
        assert!(Layout::parse(&bad_word).unwrap_err().contains("unknown word `ISS`"));

        let gap = DEFAULT.replace("hours = [21, 6]", "hours = [22, 6]");
        assert!(Layout::parse(&gap).unwrap_err().contains("hour 21 is covered by 0 periods"));

        let overlap = DEFAULT.replace("hours = [12, 15]", "hours = [11, 15]");
        assert!(Layout::parse(&overlap).unwrap_err().contains("hour 11 is covered by 2 periods"));

        let uneven = DEFAULT.replace("  [\"FIVE_MIN\", \"TO\"],              # :55\n", "");
        assert!(Layout::parse(&uneven).unwrap_err().contains("evenly divide 60"));
    }
}
