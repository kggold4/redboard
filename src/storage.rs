use crate::board::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageReader, RgbaImage};
use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

pub type Result<T> = std::result::Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn image_data(bytes: &[u8]) -> Result<RgbaImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(err)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader.decode().map_err(err)?.to_rgba8())
}
pub fn decode(data: &str) -> Result<RgbaImage> {
    image_data(&STANDARD.decode(data).map_err(err)?)
}
pub fn attach(path: &Path, center: emath::Pos2, zoom: f32) -> Result<Element> {
    let bytes = fs::read(path).map_err(err)?;
    let img = image_data(&bytes)?;
    let natural = emath::vec2(img.width() as f32, img.height() as f32);
    let size = natural * (480. / natural.max_elem()).min(1.) / zoom;
    Ok(Element {
        item: Item::Picture {
            at: center - size / 2.,
            size,
            data: Arc::new(STANDARD.encode(bytes)),
        },
        brush: Brush::new(COLORS[0]),
    })
}

pub fn load(path: &Path) -> Result<Board> {
    let b: Board = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    b.validate()?;
    for layer in &b.layers {
        for element in &layer.elements {
            if let Item::Picture { data, .. } = &element.item {
                decode(data)?;
            }
        }
    }
    Ok(b)
}
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_file_name(format!(
        ".redboard-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(err)?;
    let result = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    let result = result.and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(err)
}
pub fn save(board: &Board, path: &Path) -> Result<()> {
    board.validate()?;
    write(path, &serde_json::to_vec(board).map_err(err)?)
}
fn recents_path() -> Option<PathBuf> {
    Some(
        directories::ProjectDirs::from("", "", "Redboard")?
            .config_dir()
            .join("recent.json"),
    )
}
pub fn recent() -> Vec<PathBuf> {
    recents_path()
        .and_then(|p| fs::read(p).ok())
        .and_then(|v| serde_json::from_slice(&v).ok())
        .unwrap_or_default()
}
pub fn remember(paths: &mut Vec<PathBuf>, path: PathBuf) {
    paths.retain(|p| p != &path);
    paths.insert(0, path);
    paths.truncate(10);
    if let (Some(p), Ok(bytes)) = (recents_path(), serde_json::to_vec(paths)) {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = write(&p, &bytes);
    }
}
