pub type Phrase = [[u8; 8]; 4];

/// Every frame a layout can show, generated at build time from its `[time]` section
/// (see `build.rs` and `layouts/*.toml`): `frames[hour][minute / step]`, plus the
/// layout's `[[event]]` overlays.
pub struct FrameTable<const SLOTS: usize> {
    pub step: u32,
    pub frames: [[Phrase; SLOTS]; 24],
    pub events: &'static [Event],
}

/// Extra LEDs lit all day on `month`-`day` (every year), on top of the time.
pub struct Event {
    pub month: u32,
    pub day: u32,
    pub overlay: Phrase,
}

impl<const SLOTS: usize> FrameTable<SLOTS> {
    pub fn frame(&self, month: u32, day: u32, hours: u32, minutes: u32) -> Phrase {
        let slot = (minutes % 60) / self.step;
        let mut frame = self.frames[(hours % 24) as usize][slot as usize];
        for event in self.events.iter().filter(|e| e.month == month && e.day == day) {
            for (module, overlay) in frame.iter_mut().zip(event.overlay.iter()) {
                for (row, bits) in module.iter_mut().zip(overlay.iter()) {
                    *row |= bits;
                }
            }
        }
        frame
    }
}
