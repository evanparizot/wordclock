use crate::times::{Phrase, TimeMode};

/// Words, frames and events generated from `layouts/am.toml` (which extends
/// `default.toml`) by `build.rs`. To change what the clock says, edit that file.
#[allow(dead_code)] // not every word is referenced outside the frame table
pub mod layout {
    include!(concat!(env!("OUT_DIR"), "/layout_am.rs"));
}

pub struct AdrianMorgan {}

impl TimeMode for AdrianMorgan {
    fn get_time_arrays(&self, month: u32, day: u32, hour: u32, minutes: u32) -> Phrase {
        layout::TABLE.frame(month, day, hour, minutes)
    }
}
