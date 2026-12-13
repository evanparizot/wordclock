//! Print a layout's report (face usage, every time from midnight, events) without
//! building the firmware. Handy while fitting words into a grid.
//!
//!     cargo run --bin layout-report -- ../../layouts/am.toml

use std::{path::PathBuf, process::ExitCode};

use wordclock_layout::Layout;

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: layout-report <layouts/NAME.toml>");
        return ExitCode::from(2);
    };
    match Layout::load(&path) {
        Ok(layout) => {
            print!("{}", layout.report());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}:\n{e}", path.display());
            ExitCode::FAILURE
        }
    }
}
