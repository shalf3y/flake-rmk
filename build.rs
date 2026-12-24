//! Embeds the Vial definition and sets up the linker scripts.

use std::io::Read;
use std::path::PathBuf;
use std::{env, fs};

use const_gen::*;
use xz2::read::XzEncoder;

/// Identifies this keyboard model to Vial. Must be unique, so do not reuse it for other keyboards.
const VIAL_KEYBOARD_ID: [u8; 8] = [0xF0, 0x05, 0x3B, 0x91, 0x5F, 0x60, 0xC0, 0x0C];

fn main() {
    for file in ["keyboard.toml", "vial.json", "memory.x"] {
        println!("cargo:rerun-if-changed={file}");
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // Included by the code that the rmk macros generate.
    fs::write(out_dir.join("config_generated.rs"), vial_config()).unwrap();

    fs::copy("memory.x", out_dir.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out_dir.display());

    // `--nmagic` is required because FLASH and RAM are not aligned to 0x10000.
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}

/// Minifies and compresses `vial.json` into the constants that rmk expects.
fn vial_config() -> String {
    let definition = fs::read_to_string("vial.json").expect("cannot read vial.json");
    let definition = json::parse(&definition)
        .expect("vial.json is not valid JSON")
        .dump();

    let mut compressed = Vec::new();
    XzEncoder::new(definition.as_bytes(), 6)
        .read_to_end(&mut compressed)
        .unwrap();

    [
        const_declaration!(pub VIAL_KEYBOARD_DEF = compressed),
        const_declaration!(pub VIAL_KEYBOARD_ID = VIAL_KEYBOARD_ID.to_vec()),
    ]
    .join("\n")
}
