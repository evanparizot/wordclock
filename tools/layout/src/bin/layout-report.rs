//! Print a layout's report (face usage, every time from midnight, events) without
//! building the firmware, and optionally write its printed face as an SVG.
//! Handy while fitting words into a grid.
//!
//!     cargo run --bin layout-report -- ../../layouts/am.toml
//!     cargo run --bin layout-report -- ../../layouts/am.toml --svg am-face.svg

use std::{path::PathBuf, process::ExitCode};

use wordclock_layout::Layout;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (path, svg) = match args.as_slice() {
        [path] => (PathBuf::from(path), None),
        [path, flag, out] if flag == "--svg" => (PathBuf::from(path), Some(PathBuf::from(out))),
        _ => {
            eprintln!("usage: layout-report <layouts/NAME.toml> [--svg <out.svg>]");
            return ExitCode::from(2);
        }
    };
    let layout = match Layout::load(&path) {
        Ok(layout) => layout,
        Err(e) => {
            eprintln!("{}:\n{e}", path.display());
            return ExitCode::FAILURE;
        }
    };
    print!("{}", layout.report());
    if let Some(out) = svg {
        if let Err(e) = std::fs::write(&out, layout.face_svg()) {
            eprintln!("{}: {e}", out.display());
            return ExitCode::FAILURE;
        }
        eprintln!("wrote {}", out.display());
    }
    ExitCode::SUCCESS
}
