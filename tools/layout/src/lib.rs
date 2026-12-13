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
//! # Uppercase letters are face letters; anything else (e.g. `.`) is a placeholder
//! # that never matches a word and gets a generated filler letter (see below).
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
//! Optional `[[event]]` entries light extra words all day on a date, on top of the time:
//!
//! ```toml
//! [[event]]
//! name  = "Adrian's birthday"
//! date  = "03-14"                    # MM-DD, every year
//! words = ["HAPPY", "BIRTHDAY", "ADRIAN"]
//! ```
//!
//! Event words may not share a letter with any time word, or the sentence would be garbled.
//!
//! # Filler letters
//!
//! Every placeholder gets a generated letter for the printed face ([`Layout::face`]):
//! weighted by English letter frequency, never the same as any of its 8 neighbours,
//! and never spelling one of the layout's words (so the face can't show a stray "ONE").
//! Generation is deterministic; set `filler_seed = <n>` to get a different set of letters.
//!
//! # Physical face: `[face]`
//!
//! ```toml
//! [face]
//! size_mm      = 350.0   # square face; the LED grid is centred on it
//! pitch_mm     = 20.0    # LED spacing
//! font         = "DejaVu Sans, Arial, Helvetica, sans-serif"
//! font_size_mm = 14.0
//! font_weight  = "bold"
//! ```
//!
//! All optional; the defaults above match the wordclock-r1 PCB. [`Layout::face_svg`]
//! draws the printed face at real size from these.
//!
//! # Special configurations: `extends`
//!
//! `extends = "default"` starts from `layouts/default.toml` and applies this file on top:
//! tables (like `[words]` and `[time]`) merge key by key, and any other value (`grid`,
//! lists, `[[event]]`) replaces the base's. Words are located after merging, so a special
//! configuration can replace the `grid` to squeeze in a name and keep everything else.
//!
//! # LED mapping
//!
//! The face is 16×16 LEDs driven by 4 chained MAX7219s, each an 8×8 block:
//! module 0 = top-left, 1 = top-right, 2 = bottom-left, 3 = bottom-right.
//! Within a module, grid line → register row, and the leftmost letter is the most
//! significant bit. See [`led_position`].

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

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
    /// Extra words lit all day on particular dates.
    pub events: Vec<Event>,
    /// The printed face: `grid` with every placeholder replaced by a generated letter.
    pub face: Vec<Vec<char>>,
    /// Physical size and lettering of the printed face.
    pub style: FaceStyle,
}

/// The `[face]` section: physical size and lettering of the printed face.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceStyle {
    pub size_mm: f64,
    pub pitch_mm: f64,
    pub font: String,
    pub font_size_mm: f64,
    pub font_weight: String,
    /// Draw the four minute dots (+1 to +4 past the five) in the corners.
    pub minute_dots: bool,
    pub minute_dot_diameter_mm: f64,
    /// Distance of each dot's centre from both edges of its corner.
    pub minute_dot_inset_mm: f64,
    /// Hole for the ambient-light sensor, centred left-to-right in the bottom border.
    pub light_sensor: bool,
    pub light_sensor_diameter_mm: f64,
    /// Distance of the sensor hole's centre from the bottom edge.
    pub light_sensor_inset_mm: f64,
}

impl Default for FaceStyle {
    /// Matches the wordclock-r1 PCB: 16×16 LEDs at a 20 mm pitch, centred on a 350 mm board.
    fn default() -> Self {
        FaceStyle {
            size_mm: 350.0,
            pitch_mm: 20.0,
            font: "DejaVu Sans, Arial, Helvetica, sans-serif".into(),
            font_size_mm: 14.0,
            font_weight: "bold".into(),
            minute_dots: true,
            minute_dot_diameter_mm: 4.0,
            // Middle of the 15 × 15 mm corner square outside the letter cells.
            minute_dot_inset_mm: 7.5,
            light_sensor: true,
            light_sensor_diameter_mm: 3.0,
            light_sensor_inset_mm: 7.5,
        }
    }
}

impl FaceStyle {
    /// Centre of the LED (and letter) at grid `index` along either axis, in mm from the face edge.
    pub fn centre_mm(&self, index: usize) -> f64 {
        let margin = (self.size_mm - (GRID_SIZE - 1) as f64 * self.pitch_mm) / 2.0;
        margin + index as f64 * self.pitch_mm
    }

    /// Width of the border between the face edge and the outer letter cells.
    pub fn border_mm(&self) -> f64 {
        self.centre_mm(0) - self.pitch_mm / 2.0
    }

    /// Centres of the minute dots, as seen from the front, in order +1 to +4:
    /// clockwise from the top-left corner. Empty when `minute_dots` is off.
    pub fn minute_dot_centres(&self) -> Vec<(f64, f64)> {
        if !self.minute_dots {
            return Vec::new();
        }
        let (a, b) = (self.minute_dot_inset_mm, self.size_mm - self.minute_dot_inset_mm);
        vec![(a, a), (b, a), (b, b), (a, b)]
    }

    /// Centre of the light-sensor hole, or `None` when `light_sensor` is off.
    pub fn light_sensor_centre(&self) -> Option<(f64, f64)> {
        self.light_sensor.then(|| (self.size_mm / 2.0, self.size_mm - self.light_sensor_inset_mm))
    }

    /// Every round hole in the face besides the letters: (x, y, radius, guide label).
    pub fn holes(&self) -> Vec<(f64, f64, f64, String)> {
        let r = self.minute_dot_diameter_mm / 2.0;
        let mut out: Vec<_> =
            self.minute_dot_centres().into_iter().enumerate().map(|(n, (x, y))| (x, y, r, format!("+{}", n + 1))).collect();
        if let Some((x, y)) = self.light_sensor_centre() {
            out.push((x, y, self.light_sensor_diameter_mm / 2.0, "light".into()));
        }
        out
    }
}

/// An `[[event]]`: extra words lit all day on `month`-`day`, every year.
#[derive(Debug, Clone)]
pub struct Event {
    pub name: String,
    pub month: u32,
    pub day: u32,
    pub words: Vec<usize>,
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
    /// Every word index the time rules can light.
    pub fn all_words(&self) -> Vec<usize> {
        let mut v = self.always.clone();
        v.extend(self.minutes.iter().flatten());
        v.extend(&self.hours);
        v.extend(self.periods.iter().flat_map(|p| p.words.iter()));
        v.sort_unstable();
        v.dedup();
        v
    }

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
    /// Parse a layout file that does not use `extends`.
    pub fn parse(source: &str) -> Result<Layout, String> {
        Layout::parse_with(source, &|name: &str| {
            Err(format!("`extends = \"{name}\"` needs Layout::load or Layout::parse_with"))
        })
    }

    /// Load `path`, resolving `extends = "name"` to `name.toml` in the same directory.
    pub fn load(path: &Path) -> Result<Layout, String> {
        let dir = path.parent().unwrap_or(Path::new("."));
        let source = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Layout::parse_with(&source, &|name: &str| {
            let p = dir.join(format!("{name}.toml"));
            std::fs::read_to_string(&p).map_err(|e| format!("extends: {}: {e}", p.display()))
        })
    }

    /// Parse, using `resolve` to fetch the source of any layout named by `extends`.
    pub fn parse_with(
        source: &str,
        resolve: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Layout, String> {
        Layout::from_table(load_table(source, resolve, 0)?)
    }

    fn from_table(doc: toml::Table) -> Result<Layout, String> {
        for key in doc.keys() {
            if !matches!(key.as_str(), "name" | "grid" | "words" | "time" | "event" | "filler_seed" | "face") {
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

        let events = match doc.get("event") {
            None => Vec::new(),
            Some(v) => {
                let time = time.as_ref().ok_or("`[[event]]` needs a `[time]` section")?;
                parse_events(&words, time, v)?
            }
        };

        let seed = match doc.get("filler_seed") {
            None => 0,
            Some(v) => v
                .as_integer()
                .filter(|n| *n >= 0)
                .ok_or("`filler_seed` must be a non-negative integer")? as u64,
        };
        let face = generate_face(&grid, &words, seed)?;
        let style = match doc.get("face") {
            None => FaceStyle::default(),
            Some(v) => parse_face_style(v.as_table().ok_or("`face` must be a table")?)
                .map_err(|e| format!("[face]: {e}"))?,
        };

        Ok(Layout { name, grid, words, time, events, face, style })
    }

    /// Word texts in reading order (top to bottom, left to right), the way the face reads.
    pub fn sentence(&self, word_indices: &[usize]) -> String {
        let mut ws: Vec<&Word> = word_indices.iter().map(|&i| &self.words[i]).collect();
        ws.sort_by_key(|w| (w.row, w.col));
        ws.dedup_by_key(|w| (w.row, w.col));
        ws.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
    }

    /// Indices of event words lit on `month`-`day` (possibly from several events).
    pub fn event_words_on(&self, month: u32, day: u32) -> Vec<usize> {
        self.events
            .iter()
            .filter(|e| e.month == month && e.day == day)
            .flat_map(|e| e.words.iter().copied())
            .collect()
    }

    /// The LED frame shown on `month`-`day` at `hour:minute`, events included.
    pub fn frame_on(&self, month: u32, day: u32, hour: u32, minute: u32) -> Option<Phrase> {
        let mut out = self.frame(hour, minute)?;
        for i in self.event_words_on(month, day) {
            or_into(&mut out, &self.words[i].phrase());
        }
        Some(out)
    }

    /// The printed face as an SVG at real size (mm), in three Inkscape layers:
    /// - "Face (print)": a black square with the letters knocked out, so LED light shows
    ///   through the letters (e.g. print on transparency film);
    /// - "Letters" (hidden): the letters as plain text, to convert to paths for cutting;
    /// - "Guides" (hidden): outline, cell grid and LED centres, for checking alignment.
    ///
    /// `mirrored` flips every layer left-to-right, for vinyl applied to the *back* of
    /// clear acrylic (it reads correctly from the front once applied).
    pub fn face_svg(&self, mirrored: bool) -> String {
        let st = &self.style;
        let size = st.size_mm;
        // Capital letters are about 0.72 em tall; put their middle on the LED centre.
        let baseline_offset = st.font_size_mm * 0.36;
        let font = format!(
            "font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" text-anchor=\"middle\"",
            xml_escape(&st.font),
            st.font_size_mm,
            xml_escape(&st.font_weight)
        );
        let letters = |indent: &str| {
            let mut out = String::new();
            for (r, row) in self.face.iter().enumerate() {
                for (c, ch) in row.iter().enumerate() {
                    let _ = writeln!(
                        out,
                        "{indent}<text x=\"{:.2}\" y=\"{:.2}\">{ch}</text>",
                        st.centre_mm(c),
                        st.centre_mm(r) + baseline_offset
                    );
                }
            }
            out
        };

        // Minute dots and the light-sensor hole: holes in the face, like the letters.
        let dots = |indent: &str| {
            let mut out = String::new();
            for (x, y, r, _) in st.holes() {
                let _ = writeln!(out, "{indent}<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{r:.2}\"/>");
            }
            out
        };

        // Flip left-to-right about the face's vertical centre line.
        let flip = if mirrored { format!(r#" transform="matrix(-1 0 0 1 {size} 0)""#) } else { String::new() };
        let variant = if mirrored { " (MIRRORED: for vinyl applied to the back of the acrylic)" } else { "" };

        let mut out = String::new();
        let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        let _ = writeln!(
            out,
            "<!-- Word clock face \"{}\"{variant}, generated from layouts/{}.toml. Do not edit; edit the layout file instead. -->",
            self.name, self.name
        );
        let _ = writeln!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">"#
        );
        let _ = writeln!(out, "  <title>Word clock face: {}{variant}</title>", xml_escape(&self.name));
        let _ = writeln!(out, "  <defs>");
        let _ = writeln!(
            out,
            r#"    <mask id="letter-holes" maskUnits="userSpaceOnUse" x="0" y="0" width="{size}" height="{size}">"#
        );
        let _ = writeln!(out, r#"      <rect width="{size}" height="{size}" fill="white"/>"#);
        let _ = writeln!(out, r#"      <g fill="black" {font}>"#);
        out.push_str(&letters("        "));
        out.push_str(&dots("        "));
        let _ = writeln!(out, "      </g>\n    </mask>\n  </defs>");

        let _ = writeln!(out, r#"  <g id="face" inkscape:groupmode="layer" inkscape:label="Face (print)"{flip}>"#);
        let _ = writeln!(out, r#"    <rect width="{size}" height="{size}" fill="black" mask="url(#letter-holes)"/>"#);
        let _ = writeln!(out, "  </g>");

        let _ = writeln!(
            out,
            r#"  <g id="letters" inkscape:groupmode="layer" inkscape:label="Letters" style="display:none" fill="black" {font}{flip}>"#
        );
        out.push_str(&letters("    "));
        out.push_str(&dots("    "));
        let _ = writeln!(out, "  </g>");

        let _ = writeln!(
            out,
            r#"  <g id="guides" inkscape:groupmode="layer" inkscape:label="Guides" style="display:none" fill="none" stroke="red" stroke-width="0.2"{flip}>"#
        );
        let _ = writeln!(out, r#"    <rect width="{size}" height="{size}"/>"#);
        let half = st.pitch_mm / 2.0;
        for i in 0..=GRID_SIZE {
            let edge = st.centre_mm(0) - half + i as f64 * st.pitch_mm;
            let (a, b) = (st.centre_mm(0) - half, st.centre_mm(GRID_SIZE - 1) + half);
            let _ = writeln!(out, r#"    <line x1="{edge:.2}" y1="{a:.2}" x2="{edge:.2}" y2="{b:.2}"/>"#);
            let _ = writeln!(out, r#"    <line x1="{a:.2}" y1="{edge:.2}" x2="{b:.2}" y2="{edge:.2}"/>"#);
        }
        for r in 0..GRID_SIZE {
            for c in 0..GRID_SIZE {
                let _ = writeln!(out, r#"    <circle cx="{:.2}" cy="{:.2}" r="1"/>"#, st.centre_mm(c), st.centre_mm(r));
            }
        }
        // Hole outlines, labelled: minute dots +1..+4 (clockwise from top-left as seen
        // from the front) and the light sensor.
        for (x, y, r, label) in st.holes() {
            let _ = writeln!(out, r#"    <circle cx="{x:.2}" cy="{y:.2}" r="{r:.2}"/>"#);
            let ty = if y < size / 2.0 { y + r + 3.0 } else { y - r - 1.0 };
            let _ = writeln!(
                out,
                r#"    <text x="{x:.2}" y="{ty:.2}" fill="red" stroke="none" font-size="3" text-anchor="middle">{label}</text>"#
            );
        }
        let _ = writeln!(out, "  </g>\n</svg>");
        out
    }

    /// Human-readable listing of everything this layout can show: face usage, every
    /// time from midnight, and events. Written next to the firmware by `build.rs`.
    pub fn report(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "LAYOUT: {}  (layouts/{}.toml)", self.name, self.name);
        let _ = writeln!(out, "Generated at build time. Do not edit; edit the layout file instead.");

        // Face usage
        let mut used = vec![vec![false; GRID_SIZE]; GRID_SIZE];
        let mut mark = |i: usize| {
            for (r, c) in self.words[i].cells() {
                used[r][c] = true;
            }
        };
        if let Some(t) = &self.time {
            t.all_words().into_iter().for_each(&mut mark);
        }
        self.events.iter().flat_map(|e| e.words.iter().copied()).for_each(&mut mark);
        let mut defined = vec![vec![false; GRID_SIZE]; GRID_SIZE];
        for w in &self.words {
            for (r, c) in w.cells() {
                defined[r][c] = true;
            }
        }
        let free = (0..GRID_SIZE * GRID_SIZE)
            .filter(|i| !defined[i / GRID_SIZE][i % GRID_SIZE])
            .count();
        let _ = writeln!(out, "\nFACE  (UPPERCASE = can be lit, lowercase = defined word never lit, `·` = free)\n");
        for (r, line) in self.grid.iter().enumerate() {
            let cells: Vec<char> = line
                .iter()
                .enumerate()
                .map(|(c, ch)| match (used[r][c], defined[r][c]) {
                    (true, _) => *ch,
                    (false, true) => ch.to_ascii_lowercase(),
                    (false, false) => '·',
                })
                .collect();
            let left: String = cells[..MODULE_SIZE].iter().collect();
            let right: String = cells[MODULE_SIZE..].iter().collect();
            let _ = writeln!(out, "    {left} {right}");
            if r == MODULE_SIZE - 1 {
                let _ = writeln!(out);
            }
        }
        let _ = writeln!(out, "\n    {free} of {} cells free (not part of any word)", GRID_SIZE * GRID_SIZE);

        let _ = writeln!(out, "\nPRINTED FACE  (placeholders filled with generated letters)\n");
        for (r, line) in self.face.iter().enumerate() {
            let left: String = line[..MODULE_SIZE].iter().collect();
            let right: String = line[MODULE_SIZE..].iter().collect();
            let _ = writeln!(out, "    {left} {right}");
            if r == MODULE_SIZE - 1 {
                let _ = writeln!(out);
            }
        }

        // Times
        match &self.time {
            None => {
                let _ = writeln!(out, "\nTIMES\n\n    (no [time] section)");
            }
            Some(t) => {
                let step = t.minute_step();
                let _ = writeln!(out, "\nTIMES  ({} per day, {step}-minute steps, from midnight)\n", 24 * t.minutes.len());
                for hour in 0..24 {
                    for slot in 0..t.minutes.len() as u32 {
                        let m = slot * step;
                        let range = if step == 1 {
                            format!("{hour:02}:{m:02}      ")
                        } else {
                            format!("{hour:02}:{m:02}–{hour:02}:{:02}", m + step - 1)
                        };
                        let _ = writeln!(out, "    {range}  {}", self.sentence(&t.words_at(hour, m)));
                    }
                }
            }
        }

        // Events
        let _ = writeln!(out, "\nEVENTS  (lit all day on top of the time)\n");
        if self.events.is_empty() {
            let _ = writeln!(out, "    (none)");
        }
        let mut events: Vec<&Event> = self.events.iter().collect();
        events.sort_by_key(|e| (e.month, e.day));
        for e in events {
            let _ = writeln!(out, "    {:02}-{:02}  {}  →  + {}", e.month, e.day, e.name, self.sentence(&e.words));
            if let Some(t) = &self.time {
                let mut all = t.words_at(12, 0);
                all.extend(&e.words);
                let _ = writeln!(out, "           e.g. 12:00  {}", self.sentence(&all));
            }
        }
        out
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
            or_into(&mut out, &self.words[i].phrase());
        }
        Some(out)
    }

    /// Rust source for this layout:
    /// - one `pub const WORD: Phrase` per word, and
    /// - if there is a `[time]` section, `pub static TABLE: FrameTable<N>` holding the
    ///   frame for every hour and minute slot.
    ///
    /// `times_mod` is the module path providing `Phrase`, `FrameTable` and `Event`
    /// (e.g. `crate::times`).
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
                    let frame = self.frame(hour, minute).expect("has time section");
                    let _ = writeln!(out, "            // {hour:02}:{minute:02} {}", self.sentence(&time.words_at(hour, minute)));
                    let _ = writeln!(out, "            {},", fmt_phrase(&frame));
                }
                let _ = writeln!(out, "        ],");
            }
            let _ = writeln!(out, "    ],\n    events: &[");
            for e in &self.events {
                let mut overlay = [[0u8; MODULE_SIZE]; MODULES];
                for &i in &e.words {
                    or_into(&mut overlay, &self.words[i].phrase());
                }
                let _ = writeln!(out, "        // {}: {}", e.name, self.sentence(&e.words));
                let _ = writeln!(
                    out,
                    "        {times_mod}::Event {{ month: {}, day: {}, overlay: {} }},",
                    e.month, e.day, fmt_phrase(&overlay)
                );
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

/// English letter frequencies (per 10,000), so filler looks like ordinary text.
const LETTER_WEIGHTS: [(char, u32); 26] = [
    ('E', 1270), ('T', 906), ('A', 817), ('O', 751), ('I', 697), ('N', 675), ('S', 633),
    ('H', 609), ('R', 599), ('D', 425), ('L', 403), ('C', 278), ('U', 276), ('M', 241),
    ('W', 236), ('F', 223), ('G', 202), ('Y', 197), ('P', 193), ('B', 149), ('V', 98),
    ('K', 77), ('J', 15), ('X', 15), ('Q', 10), ('Z', 7),
];

/// splitmix64: tiny, deterministic on every platform.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Fill every placeholder (non-uppercase cell) with a letter that differs from all 8
/// neighbours and doesn't complete any of the layout's words horizontally.
fn generate_face(grid: &[Vec<char>], words: &[Word], seed: u64) -> Result<Vec<Vec<char>>, String> {
    let is_placeholder = |c: char| !c.is_ascii_uppercase();
    // Single letters (like "A") are excluded, or filler could never use them.
    let mut vocab: Vec<Vec<char>> = words
        .iter()
        .filter(|w| w.text.len() > 1)
        .map(|w| w.text.chars().collect())
        .collect();
    vocab.sort();
    vocab.dedup();

    let mut face: Vec<Vec<Option<char>>> = grid
        .iter()
        .map(|row| row.iter().map(|&c| (!is_placeholder(c)).then_some(c)).collect())
        .collect();
    let mut rng = Rng(seed ^ 0x5745_4F52_4443_4C4B); // "WEORDCLK"

    for r in 0..GRID_SIZE {
        for c in 0..GRID_SIZE {
            if face[r][c].is_some() {
                continue;
            }
            let mut neighbours = Vec::new();
            for dr in -1i32..=1 {
                for dc in -1i32..=1 {
                    let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                    if (dr, dc) != (0, 0) && (0..GRID_SIZE as i32).contains(&nr) && (0..GRID_SIZE as i32).contains(&nc) {
                        if let Some(ch) = face[nr as usize][nc as usize] {
                            neighbours.push(ch);
                        }
                    }
                }
            }
            let spells_word = |face: &Vec<Vec<Option<char>>>, ch: char| {
                vocab.iter().any(|w| {
                    let len = w.len();
                    (c.saturating_sub(len - 1)..=c.min(GRID_SIZE - len)).any(|start| {
                        (0..len).all(|i| {
                            let cell = if start + i == c { Some(ch) } else { face[r][start + i] };
                            cell == Some(w[i])
                        })
                    })
                })
            };
            let allowed: Vec<(char, u32)> = LETTER_WEIGHTS
                .iter()
                .copied()
                .filter(|(ch, _)| !neighbours.contains(ch) && !spells_word(&face, *ch))
                .collect();
            let total: u32 = allowed.iter().map(|(_, w)| w).sum();
            if total == 0 {
                return Err(format!("no filler letter fits at (row {r}, col {c})"));
            }
            let mut pick = (rng.next() % total as u64) as u32;
            let ch = allowed
                .iter()
                .find(|(_, w)| {
                    if pick < *w {
                        true
                    } else {
                        pick -= w;
                        false
                    }
                })
                .unwrap()
                .0;
            face[r][c] = Some(ch);
        }
    }
    Ok(face.into_iter().map(|row| row.into_iter().map(Option::unwrap).collect()).collect())
}

fn parse_face_style(t: &toml::Table) -> Result<FaceStyle, String> {
    let mut style = FaceStyle::default();
    let mut inset = None;
    let mut sensor_inset = None;
    for (k, v) in t {
        let num = || {
            v.as_float()
                .or_else(|| v.as_integer().map(|i| i as f64))
                .filter(|n| *n > 0.0)
                .ok_or_else(|| format!("`{k}` must be a positive number (mm)"))
        };
        let text = || v.as_str().map(str::to_string).ok_or_else(|| format!("`{k}` must be a string"));
        match k.as_str() {
            "size_mm" => style.size_mm = num()?,
            "pitch_mm" => style.pitch_mm = num()?,
            "font_size_mm" => style.font_size_mm = num()?,
            "font" => style.font = text()?,
            "font_weight" => style.font_weight = text()?,
            "minute_dots" => {
                style.minute_dots = v.as_bool().ok_or_else(|| format!("`{k}` must be true or false"))?
            }
            "minute_dot_diameter_mm" => style.minute_dot_diameter_mm = num()?,
            "minute_dot_inset_mm" => inset = Some(num()?),
            "light_sensor" => {
                style.light_sensor = v.as_bool().ok_or_else(|| format!("`{k}` must be true or false"))?
            }
            "light_sensor_diameter_mm" => style.light_sensor_diameter_mm = num()?,
            "light_sensor_inset_mm" => sensor_inset = Some(num()?),
            other => {
                return Err(format!(
                    "unknown key `{other}` (expected size_mm, pitch_mm, font, font_size_mm, font_weight, \
                     minute_dots, minute_dot_diameter_mm, minute_dot_inset_mm, \
                     light_sensor, light_sensor_diameter_mm, light_sensor_inset_mm)"
                ))
            }
        }
    }
    if style.pitch_mm * GRID_SIZE as f64 > style.size_mm {
        return Err(format!(
            "{GRID_SIZE} cells at pitch_mm = {} don't fit in size_mm = {}",
            style.pitch_mm, style.size_mm
        ));
    }
    if style.font_size_mm > style.pitch_mm {
        return Err(format!("font_size_mm = {} is larger than a cell (pitch_mm = {})", style.font_size_mm, style.pitch_mm));
    }
    // Default: the middle of the corner square outside the letter cells.
    style.minute_dot_inset_mm = inset.unwrap_or(style.border_mm() / 2.0);
    if style.minute_dots {
        let (r, i, border) = (style.minute_dot_diameter_mm / 2.0, style.minute_dot_inset_mm, style.border_mm());
        if i - r < 0.0 || i + r > border {
            return Err(format!(
                "minute dots (diameter {} mm, inset {i} mm) must fit in the {border} mm border outside the letter cells",
                style.minute_dot_diameter_mm
            ));
        }
    }
    style.light_sensor_inset_mm = sensor_inset.unwrap_or(style.border_mm() / 2.0);
    if style.light_sensor {
        let (r, i, border) = (style.light_sensor_diameter_mm / 2.0, style.light_sensor_inset_mm, style.border_mm());
        if i - r < 0.0 || i + r > border {
            return Err(format!(
                "light sensor hole (diameter {} mm, inset {i} mm) must fit in the {border} mm border outside the letter cells",
                style.light_sensor_diameter_mm
            ));
        }
    }
    Ok(style)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn or_into(out: &mut Phrase, p: &Phrase) {
    for m in 0..MODULES {
        for r in 0..MODULE_SIZE {
            out[m][r] |= p[m][r];
        }
    }
}

/// Parse `source`, then (recursively) apply it on top of the layout it `extends`.
fn load_table(
    source: &str,
    resolve: &dyn Fn(&str) -> Result<String, String>,
    depth: usize,
) -> Result<toml::Table, String> {
    let mut doc: toml::Table = source.parse().map_err(|e| format!("invalid TOML: {e}"))?;
    let Some(ext) = doc.remove("extends") else {
        return Ok(doc);
    };
    let name = ext.as_str().ok_or("`extends` must be a layout name, e.g. \"default\"")?;
    if depth >= 8 {
        return Err(format!("`extends` chain too deep at `{name}` (is there a cycle?)"));
    }
    let mut base = load_table(&resolve(name)?, resolve, depth + 1)
        .map_err(|e| format!("in `{name}` (extended): {e}"))?;
    merge(&mut base, doc);
    Ok(base)
}

/// Tables merge key by key; any other value replaces the base's.
fn merge(base: &mut toml::Table, over: toml::Table) {
    for (k, v) in over {
        match (base.get_mut(&k), v) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, v) => {
                base.insert(k, v);
            }
        }
    }
}

fn word_list(words: &[Word], v: &toml::Value, ctx: &str) -> Result<Vec<usize>, String> {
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
}

fn parse_events(words: &[Word], time: &TimeRules, v: &toml::Value) -> Result<Vec<Event>, String> {
    const DAYS: [u32; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let time_words = time.all_words();
    let arr = v.as_array().ok_or("`event` must be written as [[event]] entries")?;
    let mut events = Vec::new();
    for (i, e) in arr.iter().enumerate() {
        let e = e.as_table().ok_or_else(|| format!("event {i} must be a table"))?;
        let name = e
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| format!("event {i}: missing `name = \"...\"`"))?
            .to_string();
        let ctx = format!("event `{name}`");
        for key in e.keys() {
            if !matches!(key.as_str(), "name" | "date" | "words") {
                return Err(format!("{ctx}: unknown field `{key}` (expected name, date, words)"));
            }
        }
        let date = e.get("date").and_then(|d| d.as_str()).unwrap_or("");
        let (month, day) = date
            .split_once('-')
            .and_then(|(m, d)| Some((m.parse::<u32>().ok()?, d.parse::<u32>().ok()?)))
            .filter(|&(m, d)| (1..=12).contains(&m) && d >= 1 && d <= DAYS[m as usize - 1])
            .ok_or_else(|| format!("{ctx}: `date` must be a real \"MM-DD\" date, got \"{date}\""))?;
        let ev_words = word_list(words, e.get("words").ok_or_else(|| format!("{ctx}: missing `words`"))?, &ctx)?;
        if ev_words.is_empty() {
            return Err(format!("{ctx}: `words` is empty"));
        }

        // Does it fit? Event words must not share a letter with any time word.
        for &ei in &ev_words {
            for cell in words[ei].cells() {
                if let Some(&ti) = time_words.iter().find(|&&ti| words[ti].cells().any(|c| c == cell)) {
                    return Err(format!(
                        "{ctx}: `{}` shares the letter at (row {}, col {}) with time word `{}`; \
                         move one of them in the grid",
                        words[ei].name, cell.0, cell.1, words[ti].name
                    ));
                }
            }
        }
        events.push(Event { name, month, day, words: ev_words });
    }
    Ok(events)
}

fn parse_time(words: &[Word], t: &toml::Table) -> Result<TimeRules, String> {
    for key in t.keys() {
        if !matches!(key.as_str(), "always" | "minutes" | "next_hour_from" | "hours" | "period") {
            return Err(format!(
                "unknown key `{key}` (expected always, minutes, next_hour_from, hours, period)"
            ));
        }
    }

    let lookup = |v: &toml::Value, ctx: &str| word_list(words, v, ctx);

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

    #[test]
    fn ambiguous_word_is_rejected() {
        let src = DEFAULT.replace("FIVE_HOUR = { text = \"FIVE\", row = 6 }", "FIVE = {}");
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
        layout.sentence(&layout.time.as_ref().unwrap().words_at(hour, minute))
    }

    #[test]
    fn sentences() {
        assert_eq!(says(0, 0), "IT IS TWELVE OCLOCK AT NIGHT");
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
        assert_eq!(says(4, 40), "IT IS TWENTY TO FIVE AT NIGHT");
        assert_eq!(says(5, 0), "IT IS FIVE OCLOCK IN THE MORNING");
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

        let gap = DEFAULT.replace("hours = [21, 4]", "hours = [22, 4]");
        assert!(Layout::parse(&gap).unwrap_err().contains("hour 21 is covered by 0 periods"));

        let overlap = DEFAULT.replace("hours = [12, 16]", "hours = [11, 16]");
        assert!(Layout::parse(&overlap).unwrap_err().contains("hour 11 is covered by 2 periods"));

        let uneven = DEFAULT.replace("  [\"FIVE_MIN\", \"TO\"],              # :55\n", "");
        assert!(Layout::parse(&uneven).unwrap_err().contains("evenly divide 60"));
    }
    const AM: &str = include_str!("../../../layouts/am.toml");

    /// The real layouts/am.toml (which extends default), plus `extra` appended.
    fn special(extra: &str) -> Result<Layout, String> {
        let src = format!("{AM}\n{extra}");
        Layout::parse_with(&src, &|name: &str| {
            assert_eq!(name, "default");
            Ok(DEFAULT.to_string())
        })
    }

    const BIRTHDAY: &str = "\n[[event]]\nname = \"Adrian's birthday\"\ndate = \"03-14\"\nwords = [\"HAPPY\", \"BIRTHDAY\", \"ADRIAN\"]\n";

    #[test]
    fn extends_inherits_and_adds() {
        let l = special("").unwrap();
        assert_eq!(l.name, "am");
        assert!(l.word("QUARTER").is_some(), "inherits base words");
        assert!(l.word("HAPPY").is_some(), "adds its own words");
        assert!(l.time.is_some(), "inherits [time]");
        let d = default_layout();
        let read = |l: &Layout| l.sentence(&l.time.as_ref().unwrap().words_at(7, 30));
        assert_eq!(read(&l), read(&d), "same sentence, different grid");
    }

    #[test]
    fn default_has_no_personal_words() {
        for word in ["HAPPY", "BIRTHDAY", "ANNIVERSARY", "ADRIAN", "MORGAN"] {
            let src = DEFAULT.replace("QUARTER  = {}", &format!("QUARTER  = {{}}\n{word} = {{}}"));
            let err = Layout::parse(&src).unwrap_err();
            assert!(err.contains("does not appear"), "{word}: {err}");
        }
    }

    #[test]
    fn extends_needs_a_resolver() {
        let err = Layout::parse("extends = \"default\"\nname = \"x\"").unwrap_err();
        assert!(err.contains("extends"), "{err}");
    }

    #[test]
    fn event_lights_words_only_on_its_date() {
        let l = special(BIRTHDAY).unwrap();
        let happy = l.word("HAPPY").unwrap().phrase();
        let lit = |p: Phrase| (0..4).all(|m| (0..8).all(|r| p[m][r] & happy[m][r] == happy[m][r]));
        assert!(lit(l.frame_on(3, 14, 9, 0).unwrap()));
        assert!(!lit(l.frame_on(3, 15, 9, 0).unwrap()));
        assert_eq!(l.frame_on(3, 15, 9, 0), l.frame(9, 0));
        assert_eq!(l.sentence(&l.event_words_on(3, 14)), "HAPPY BIRTHDAY ADRIAN");
    }

    #[test]
    fn event_errors() {
        let bad_date = BIRTHDAY.replace("03-14", "02-30");
        assert!(special(&bad_date).unwrap_err().contains("real \"MM-DD\" date"));

        let unknown = BIRTHDAY.replace("\"ADRIAN\"]", "\"ADRIAN\", \"CAKE\"]");
        assert!(special(&unknown).unwrap_err().contains("unknown word `CAKE`"));

        // NIGHT is a time word, so an event can't reuse its letters.
        let clash = BIRTHDAY.replace("\"ADRIAN\"]", "\"ADRIAN\", \"NIGHT\"]");
        assert!(special(&clash).unwrap_err().contains("shares the letter"), "{:?}", special(&clash));
    }

    #[test]
    fn event_codegen_and_report() {
        let l = special(BIRTHDAY).unwrap();
        let rust = l.to_rust("crate::times");
        assert!(rust.contains("// Adrian's birthday: HAPPY BIRTHDAY ADRIAN"));
        assert!(rust.contains("crate::times::Event { month: 3, day: 14, overlay: "));

        let report = l.report();
        let first_time = report.lines().find(|x| x.trim_start().starts_with("00:")).unwrap();
        assert_eq!(first_time.trim(), "00:00–00:04  IT IS TWELVE OCLOCK AT NIGHT");
        assert_eq!(report.lines().filter(|x| x.trim_start().starts_with(|c: char| c.is_ascii_digit()) && x.contains('–')).count(), 288);
        assert!(report.contains("03-14  Adrian's birthday  →  + HAPPY BIRTHDAY ADRIAN"));
        assert!(report.contains("e.g. 12:00  IT IS TWELVE OCLOCK IN THE AFTERNOON HAPPY BIRTHDAY ADRIAN"));
    }

    /// What the clock should say, worked out independently of any layout file.
    fn expected_sentence(hour: u32, minute: u32) -> String {
        const HOURS: [&str; 12] = [
            "TWELVE", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN", "ELEVEN",
        ];
        const MINUTES: [&str; 12] = [
            "", "FIVE PAST", "TEN PAST", "A QUARTER PAST", "TWENTY PAST", "TWENTY FIVE PAST",
            "HALF PAST", "TWENTY FIVE TO", "TWENTY TO", "A QUARTER TO", "TEN TO", "FIVE TO",
        ];
        let slot = (minute / 5) as usize;
        let shown = HOURS[(hour as usize + usize::from(slot >= 7)) % 12];
        let period = match hour {
            5..=11 => "IN THE MORNING",
            12..=16 => "IN THE AFTERNOON",
            17..=20 => "IN THE EVENING",
            _ => "AT NIGHT",
        };
        if slot == 0 {
            format!("IT IS {shown} OCLOCK {period}")
        } else {
            format!("IT IS {} {shown} {period}", MINUTES[slot])
        }
    }

    /// Reading each face top-to-bottom, left-to-right must give the right sentence at every time.
    #[test]
    fn every_time_reads_correctly_on_every_face() {
        for layout in [default_layout(), special("").unwrap()] {
            let time = layout.time.as_ref().unwrap();
            for h in 0..24 {
                for m in (0..60).step_by(5) {
                    assert_eq!(
                        layout.sentence(&time.words_at(h, m)),
                        expected_sentence(h, m),
                        "{} at {h:02}:{m:02}",
                        layout.name
                    );
                }
            }
        }
    }

    #[test]
    fn am_messages_read_after_the_time() {
        let l = special(BIRTHDAY).unwrap();
        let mut lit = l.time.as_ref().unwrap().words_at(19, 10);
        lit.extend(l.event_words_on(3, 14));
        assert_eq!(l.sentence(&lit), "IT IS TEN PAST SEVEN IN THE EVENING HAPPY BIRTHDAY ADRIAN");

        let all = ["HAPPY", "ANNIVERSARY", "ADRIAN", "AND", "MORGAN"]
            .map(|n| l.words.iter().position(|w| w.name == n).unwrap());
        assert_eq!(l.sentence(&all), "HAPPY ANNIVERSARY ADRIAN AND MORGAN");
    }

    fn check_face(l: &Layout) {
        for r in 0..GRID_SIZE {
            for c in 0..GRID_SIZE {
                let template = l.grid[r][c];
                let ch = l.face[r][c];
                assert!(ch.is_ascii_uppercase(), "{}: ({r},{c}) not a letter", l.name);
                if template.is_ascii_uppercase() {
                    assert_eq!(ch, template, "{}: word letters are kept", l.name);
                    continue;
                }
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                        if (dr, dc) != (0, 0) && (0..16).contains(&nr) && (0..16).contains(&nc) {
                            assert_ne!(
                                l.face[nr as usize][nc as usize], ch,
                                "{}: filler at ({r},{c}) repeats neighbour ({nr},{nc})", l.name
                            );
                        }
                    }
                }
            }
        }
        // Filler never adds another copy of a face word.
        let count = |rows: &[Vec<char>], w: &str| -> usize {
            rows.iter().map(|row| row.iter().collect::<String>().matches(w).count()).sum()
        };
        for w in l.words.iter().filter(|w| w.text.len() > 1) {
            assert_eq!(count(&l.face, &w.text), count(&l.grid, &w.text), "{}: filler spells `{}`", l.name, w.text);
        }
    }

    #[test]
    fn filler_letters_follow_the_rules() {
        check_face(&default_layout());
        check_face(&special("").unwrap());
        for seed in 1..50 {
            let src = DEFAULT.replace("filler_seed = 0", &format!("filler_seed = {seed}"));
            check_face(&Layout::parse(&src).unwrap());
        }
    }

    #[test]
    fn filler_is_deterministic_and_seedable() {
        assert_eq!(default_layout().face, default_layout().face);
        let other = Layout::parse(&DEFAULT.replace("filler_seed = 0", "filler_seed = 7")).unwrap();
        assert_ne!(other.face, default_layout().face);
    }

    #[test]
    fn face_svg_puts_each_letter_on_its_led() {
        for l in [default_layout(), special("").unwrap()] {
            let svg = l.face_svg(false);
            assert!(svg.contains(r#"width="350mm" height="350mm" viewBox="0 0 350 350""#));
            assert_eq!(svg.matches("<text ").count(), 2 * 256 + 5, "mask + Letters layer, + 5 hole labels in Guides");
            for (r, c) in [(0, 0), (0, 15), (15, 0), (7, 8), (15, 15)] {
                // PCB: first LED centre 25 mm from the edge, 20 mm pitch.
                let (x, y) = (25.0 + 20.0 * c as f64, 25.0 + 20.0 * r as f64 + 14.0 * 0.36);
                let text = format!(r#"<text x="{x:.2}" y="{y:.2}">{}</text>"#, l.face[r][c]);
                assert_eq!(svg.matches(&text).count(), 2, "{}: {text}", l.name);
            }
            // Minute dots: a hole in the mask and a cut shape in the Letters layer, at 7.5 mm
            // from each edge, 4 mm across, clockwise from top-left.
            for (x, y) in [(7.5, 7.5), (342.5, 7.5), (342.5, 342.5), (7.5, 342.5)] {
                let dot = format!(r#"<circle cx="{x:.2}" cy="{y:.2}" r="2.00"/>"#);
                assert_eq!(svg.matches(&dot).count(), 3, "{}: mask, Letters, Guides: {dot}", l.name);
            }
            assert!(svg.contains(">+1</text>") && svg.contains(">+4</text>"));
            // Light sensor: 3 mm hole centred in the bottom border.
            let sensor = r#"<circle cx="175.00" cy="342.50" r="1.50"/>"#;
            assert_eq!(svg.matches(sensor).count(), 3, "{}: mask, Letters, Guides", l.name);
            assert!(svg.contains(">light</text>"));
            assert!(svg.contains(r#"inkscape:label="Face (print)">"#));
            assert!(svg.contains(r#"inkscape:label="Letters" style="display:none""#));
            assert!(svg.contains(r#"inkscape:label="Guides" style="display:none""#));
        }
    }

    #[test]
    fn face_style_is_inherited_and_checked() {
        assert_eq!(special("").unwrap().style, default_layout().style, "am inherits [face]");
        let bad = |from: &str, to: &str| Layout::parse(&DEFAULT.replace(from, to)).unwrap_err();
        assert!(bad("pitch_mm     = 20.0", "pitch_mm     = 25.0").contains("don't fit"));
        assert!(bad("font_size_mm = 14.0", "font_size_mm = 30.0").contains("larger than a cell"));
        assert!(bad("font_weight  = \"bold\"", "font_weight  = \"bold\"\ncolour = \"red\"").contains("unknown key `colour`"));
        // Dots must stay in the border outside the letter cells.
        assert!(bad("minute_dot_inset_mm    = 7.5", "minute_dot_inset_mm    = 14.0").contains("must fit"));
        assert!(bad("minute_dot_diameter_mm = 4.0", "minute_dot_diameter_mm = 16.0").contains("must fit"));
        assert!(bad("minute_dots            = true", "minute_dots            = 1").contains("true or false"));
        // The inset defaults to the middle of the corner square; dots can be switched off.
        let no_inset = Layout::parse(&DEFAULT.replace("minute_dot_inset_mm    = 7.5\n", "")).unwrap();
        assert_eq!(no_inset.style.minute_dot_inset_mm, 7.5);
        let off = Layout::parse(&DEFAULT.replace("minute_dots            = true", "minute_dots            = false")).unwrap();
        assert!(off.style.minute_dot_centres().is_empty());
        assert!(!off.face_svg(false).contains(r#"r="2.00""#));
        // Same rules for the light-sensor hole.
        assert!(bad("light_sensor_inset_mm    = 7.5", "light_sensor_inset_mm    = 16.0").contains("light sensor hole"));
        let no_sensor =
            Layout::parse(&DEFAULT.replace("light_sensor             = true", "light_sensor             = false")).unwrap();
        assert_eq!(no_sensor.style.light_sensor_centre(), None);
        assert!(!no_sensor.face_svg(false).contains(r#"r="1.50""#));
    }

    #[test]
    fn mirrored_face_flips_every_layer_and_only_that() {
        let l = default_layout();
        let (plain, mirrored) = (l.face_svg(false), l.face_svg(true));
        let flip = r#" transform="matrix(-1 0 0 1 350 0)""#;
        assert!(!plain.contains("transform="));
        assert_eq!(mirrored.matches(flip).count(), 3, "print, letters and guides layers");
        assert!(mirrored.contains("MIRRORED"));
        // Same content otherwise: removing the flips and the label gives the plain file back.
        let unflipped = mirrored
            .replace(flip, "")
            .replace(" (MIRRORED: for vinyl applied to the back of the acrylic)", "");
        assert_eq!(unflipped, plain);
    }
}
