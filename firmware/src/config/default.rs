use crate::times::{Phrase, TimeMode};

/// Words, frames and events generated from `layouts/default.toml` by `build.rs`.
/// To change what the clock says, edit that file, not this one.
#[allow(dead_code)] // not every word is referenced outside the frame table
pub mod layout {
    include!(concat!(env!("OUT_DIR"), "/layout_default.rs"));
}

pub struct DefaultMode {}

impl TimeMode for DefaultMode {
    fn get_time_arrays(&self, month: u32, day: u32, hour: u32, minutes: u32) -> Phrase {
        layout::TABLE.frame(month, day, hour, minutes)
    }
}
