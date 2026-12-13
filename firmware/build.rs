//! Generates LED bitmask constants from the layout files in `../layouts/`.
//!
//! Each `layouts/<name>.toml` becomes `$OUT_DIR/layout_<name>.rs`, containing one
//! `pub const WORD: crate::times::Phrase` per word and, if the file has a `[time]`
//! section, a `pub static TABLE: crate::times::FrameTable<N>`. A display mode pulls it in
//! with `include!(concat!(env!("OUT_DIR"), "/layout_<name>.rs"))`.

use std::{env, fs, path::PathBuf};

use wordclock_layout::Layout;

fn main() {
    let layouts_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../layouts");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    println!("cargo:rerun-if-changed={}", layouts_dir.display());

    let mut entries: Vec<_> = fs::read_dir(&layouts_dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", layouts_dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    entries.sort();

    for path in entries {
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(&path).unwrap();
        let layout = Layout::parse(&source).unwrap_or_else(|e| {
            panic!("\n\nlayout error in {}:\n{e}\n\n", path.display());
        });

        let stem = path.file_stem().unwrap().to_str().unwrap();
        if layout.name != stem {
            panic!(
                "{}: `name = \"{}\"` must match the file name `{stem}`",
                path.display(),
                layout.name
            );
        }

        let out = out_dir.join(format!("layout_{stem}.rs"));
        fs::write(&out, layout.to_rust("crate::times")).unwrap();
    }
}
