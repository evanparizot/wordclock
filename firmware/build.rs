//! Generates the clock face from the layout files in `../layouts/`.
//!
//! `WORDCLOCK_LAYOUT` (default `default`, set in `.cargo/config.toml`) names the layout
//! to build into the firmware: `layouts/<name>.toml` becomes `$OUT_DIR/layout.rs`,
//! containing one `pub const WORD: crate::times::Phrase` per word and, if the file has a
//! `[time]` section, `pub static TABLE: crate::times::FrameTable<N>` (see `src/layout.rs`).
//!
//! Every layout is checked on every build, even the ones not selected, so a broken
//! layout is caught early. Each also gets a readable report of every time it can show
//! (from midnight), its events, and which letters it uses, next to the firmware binary:
//! `target/<triple>/<profile>/layouts/<name>.txt`, plus the printed face at real size,
//! `<name>.svg`, and a left-to-right flipped copy for vinyl applied to the back of
//! acrylic, `<name>-mirrored.svg`.

use std::{env, fs, path::PathBuf};

use wordclock_layout::Layout;

fn main() {
    let layouts_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../layouts");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    // OUT_DIR is target/<triple>/<profile>/build/<pkg>-<hash>/out; put reports beside the binary.
    let report_dir = out_dir.ancestors().nth(3).unwrap().join("layouts");
    fs::create_dir_all(&report_dir).unwrap();

    println!("cargo:rerun-if-env-changed=WORDCLOCK_LAYOUT");
    println!("cargo:rerun-if-changed={}", layouts_dir.display());
    let selected = env::var("WORDCLOCK_LAYOUT").unwrap_or_else(|_| "default".into());

    let mut paths: Vec<_> = fs::read_dir(&layouts_dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", layouts_dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();

    let mut names = Vec::new();
    let mut selected_rust = None;
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let layout = Layout::load(&path).unwrap_or_else(|e| {
            panic!("\n\nlayout error in {}:\n{e}\n\n", path.display());
        });

        let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
        if layout.name != stem {
            panic!(
                "{}: `name = \"{}\"` must match the file name `{stem}`",
                path.display(),
                layout.name
            );
        }

        fs::write(report_dir.join(format!("{stem}.txt")), layout.report()).unwrap();
        fs::write(report_dir.join(format!("{stem}.svg")), layout.face_svg(false)).unwrap();
        fs::write(report_dir.join(format!("{stem}-mirrored.svg")), layout.face_svg(true)).unwrap();
        if stem == selected {
            if layout.time.is_none() {
                panic!("\n\nWORDCLOCK_LAYOUT={}: layouts/{}.toml has no [time] section\n\n", selected, stem);
            }
            selected_rust = Some(layout.to_rust("crate::times"));
        }
        names.push(stem);
    }

    let rust = selected_rust.unwrap_or_else(|| {
        panic!(
            "\n\nWORDCLOCK_LAYOUT={selected}: no layouts/{selected}.toml. Available: {}\n\n",
            names.join(", ")
        )
    });
    fs::write(out_dir.join("layout.rs"), rust).unwrap();
}
