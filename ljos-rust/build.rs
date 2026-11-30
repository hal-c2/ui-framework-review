//! Packs `qml/` against `ljostypes.json` (the native types' dump, written
//! by `LJOS_TYPES=write cargo test --test types`) into `$OUT_DIR/qml.pack`,
//! and compiles its bindings and handlers to Rust in `$OUT_DIR/qml.rs`, so
//! the program links no QML parser.

fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets it"));
    if let Err(e) = ljos::build::compile_dirs_with_types_to_rust(&["qml".as_ref()], "ljostypes.json".as_ref(), &out.join("qml.pack")) {
        panic!("{e}");
    }
}
