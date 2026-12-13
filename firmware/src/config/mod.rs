#[cfg(feature = "mode-default")]
pub mod default;
#[cfg(feature = "mode-am")]
pub mod am;

// Brightness. These are device behavior, not face content, so they stay here rather
// than in layouts/*.toml. They'll become the factory defaults once brightness is
// adjustable on the clock (see PROGRESS.md).

/// MAX7219 intensity, 0 (dimmest) – 15 (brightest).
pub const DAY_INTENSITY: u8 = 7;
pub const NIGHT_INTENSITY: u8 = 2;

/// Dim from NIGHT_START_HOUR:00 up to, but not including, NIGHT_END_HOUR:00
/// (21 and 5 → 9:00 PM – 4:59 AM, the same hours the default face says "AT NIGHT").
pub const NIGHT_START_HOUR: u8 = 21;
pub const NIGHT_END_HOUR: u8 = 5;