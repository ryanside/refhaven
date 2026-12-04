#![allow(dead_code)]

use std::fs::{self, File};
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use refhaven_core::MAX_IMAGE_BYTES;

pub const BIN: &str = env!("CARGO_BIN_EXE_refhaven");

/// An 8x6 PNG whose pixels, and so whose bytes, differ by `seed`.
pub fn write_png(dir: &Path, name: &str, seed: u8) -> PathBuf {
    let image = RgbaImage::from_fn(8, 6, |x, y| Rgba([seed, x as u8, y as u8, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let path = dir.join(name);
    fs::write(&path, bytes.into_inner()).unwrap();
    path
}

/// A sparse file one byte over the library's limit.
pub fn write_oversized(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    File::create(&path)
        .unwrap()
        .set_len(MAX_IMAGE_BYTES as u64 + 1)
        .unwrap();
    path
}

pub fn path_str(path: &Path) -> &str {
    path.to_str().unwrap()
}
