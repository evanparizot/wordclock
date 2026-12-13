#[cfg(feature = "mode-default")]
pub mod default;
#[cfg(feature = "mode-am")]
pub mod am;

pub const DAY_INTENSITY: u8 = 7;
pub const NIGHT_INTENSITY: u8 = 2;

pub const NIGHT_START_HOUR: u8 = 22;
pub const NIGHT_END_HOUR: u8 = 6;