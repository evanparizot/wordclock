pub type Phrase = [[u8; 8]; 4];

pub const EMPTY: [u8; 8] = [u8::MIN; 8];
pub const FULL: [u8; 8] = [u8::MAX; 8];
pub const BLANK: Phrase = [EMPTY, EMPTY, EMPTY, EMPTY];
pub const ALL: Phrase = [FULL, FULL, FULL, FULL];

/// Every frame a layout can show, generated at build time from its `[time]` section
/// (see `build.rs` and `layouts/*.toml`): `frames[hour][minute / step]`.
pub struct FrameTable<const SLOTS: usize> {
    pub step: u32,
    pub frames: [[Phrase; SLOTS]; 24],
}

impl<const SLOTS: usize> FrameTable<SLOTS> {
    pub fn frame(&self, hours: u32, minutes: u32) -> Phrase {
        let slot = (minutes % 60) / self.step;
        self.frames[(hours % 24) as usize][slot as usize]
    }
}

pub trait TimeMode {
    fn get_time_arrays(&self, hours: u32, minutes: u32) -> Phrase;
}
