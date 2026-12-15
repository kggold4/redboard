#[path = "src/brand.rs"]
mod brand;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use std::{env, fs::File, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=src/brand.rs");
    println!("cargo:rerun-if-changed=VERSION");
    if env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }

    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("redboard.ico");
    let mut frames = Vec::new();
    for size in [16, 24, 32, 48, 64, 128, 256] {
        frames.push(IcoFrame::as_png(
            &brand::rgba(size),
            size,
            size,
            image::ExtendedColorType::Rgba8,
        )?);
    }
    IcoEncoder::new(File::create(&path)?).encode_images(&frames)?;

    let version = include_str!("VERSION").trim();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().ok_or("Non-UTF8 icon path")?)
        .set("ProductName", "Redboard")
        .set("FileDescription", "Redboard")
        .set("OriginalFilename", "redboard.exe")
        .set("ProductVersion", version)
        .set("FileVersion", version)
        .compile()?;
    Ok(())
}
