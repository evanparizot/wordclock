//! Print a layout's report (face usage, every time from midnight, events) without
//! building the firmware, and optionally write its printed face as SVG.
//! Handy while fitting words into a grid.
//!
//!     cargo run --bin layout-report -- ../../layouts/am.toml
//!     cargo run --bin layout-report -- ../../layouts/am.toml --svg am.svg --mirrored-svg am-mirrored.svg
//!
//! `--mirrored-svg` is flipped left-to-right, for vinyl applied to the back of acrylic.

use std::{path::PathBuf, process::ExitCode};

use wordclock_layout::Layout;

const USAGE: &str = "usage: layout-report <layouts/NAME.toml> [--svg <out.svg>] [--mirrored-svg <out.svg>]";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next().map(PathBuf::from) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let mut outputs = Vec::new();
    while let Some(flag) = args.next() {
        let mirrored = match flag.as_str() {
            "--svg" => false,
            "--mirrored-svg" => true,
            _ => {
                eprintln!("unknown option `{flag}`\n{USAGE}");
                return ExitCode::from(2);
            }
        };
        let Some(out) = args.next() else {
            eprintln!("`{flag}` needs a file name\n{USAGE}");
            return ExitCode::from(2);
        };
        outputs.push((PathBuf::from(out), mirrored));
    }

    let layout = match Layout::load(&path) {
        Ok(layout) => layout,
        Err(e) => {
            eprintln!("{}:\n{e}", path.display());
            return ExitCode::FAILURE;
        }
    };
    print!("{}", layout.report());
    for (out, mirrored) in outputs {
        if let Err(e) = std::fs::write(&out, layout.face_svg(mirrored)) {
            eprintln!("{}: {e}", out.display());
            return ExitCode::FAILURE;
        }
        eprintln!("wrote {}", out.display());
    }
    ExitCode::SUCCESS
}
