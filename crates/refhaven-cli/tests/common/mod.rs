#![allow(dead_code)]

use std::fs::{self, File};
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use refhaven_core::MAX_IMAGE_BYTES;
use serde_json::Value;

pub const BIN: &str = env!("CARGO_BIN_EXE_refhaven");

/// An 8x6 PNG whose pixels, and so whose bytes, differ by `seed`.
pub fn png(seed: u8) -> Vec<u8> {
    let image = RgbaImage::from_fn(8, 6, |x, y| Rgba([seed, x as u8, y as u8, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

pub fn write_png(dir: &Path, name: &str, seed: u8) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, png(seed)).unwrap();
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

/// The names of a list's entries, in order.
pub fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect()
}

/// What an import reports besides its collection.
pub fn import_counts(import: &Value) -> Value {
    let mut counts = import.clone();
    counts.as_object_mut().unwrap().remove("collection");
    counts
}

/// What each of a board's items shows, bottom first: an image's ref name or a note's text.
pub fn shown(board: &Value) -> Vec<&str> {
    board["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let label = match item["kind"]["kind"].as_str().unwrap() {
                "image" => &item["ref_name"],
                _ => &item["kind"]["text"],
            };
            label.as_str().unwrap()
        })
        .collect()
}

/// A PureRef 1.x board, laid out as `FyorDev/PureRef-format` documents the format. From the
/// bottom of the stack up it holds the image items "Alpha" and "Beta", showing `png(1)` and
/// `png(2)`, a third image item showing a duplicate of "Alpha", and the texts "Warm light" and
/// "Cool shade".
pub fn write_pur_board(dir: &Path, name: &str) -> PathBuf {
    let mut out = Vec::new();
    qstring(&mut out, "1.10");
    out.extend(5u16.to_be_bytes());
    out.extend(3u16.to_be_bytes());
    let table_address = out.len()..out.len() + 8;
    out.extend([0; 8]);
    qstring(&mut out, "1.11.1");
    // The checksum and the view's bounds, zoom, and pan.
    unread(&mut out, 184);

    let duplicate_of_alpha = 0u32.to_be_bytes().to_vec();
    let mut slots = Vec::new();
    for image in [png(1), png(2), duplicate_of_alpha] {
        let start = out.len() as u64;
        out.extend(image);
        slots.push((start, out.len() as u64));
    }

    for (id, name) in (0u32..).zip(["Alpha", "Beta", "Alpha copy"]) {
        let mut fields = Vec::new();
        qstring(&mut fields, "GraphicsImageItem");
        qstring(&mut fields, &format!("C:/refs/{name}.png"));
        qstring(&mut fields, name);
        unread(&mut fields, 8);
        translation(&mut fields, 20.0 * f64::from(id), 0.0);
        fields.extend(id.to_be_bytes());
        fields.extend(f64::from(id).to_be_bytes());
        // The 8x6 pixmap is centered on the item's origin, and the crop outlines all of it.
        translation(&mut fields, -4.0, -3.0);
        let outline = [
            (-4.0, -3.0),
            (4.0, -3.0),
            (4.0, 3.0),
            (-4.0, 3.0),
            (-4.0, -3.0),
        ];
        fields.extend((outline.len() as u32).to_be_bytes());
        for (corner, (x, y)) in outline.into_iter().enumerate() {
            fields.extend(u32::from(corner > 0).to_be_bytes());
            fields.extend(f64::to_be_bytes(x));
            fields.extend(f64::to_be_bytes(y));
        }
        unread(&mut fields, 21);
        item(&mut out, &fields);
    }
    for (id, text) in (3u32..).zip(["Warm light", "Cool shade"]) {
        let mut fields = Vec::new();
        qstring(&mut fields, "GraphicsTextItem");
        qstring(&mut fields, text);
        translation(&mut fields, 0.0, 20.0 * f64::from(id));
        fields.extend(id.to_be_bytes());
        fields.extend(f64::from(id).to_be_bytes());
        // The text's color and its background, each a `QColor` left unset.
        fields.extend([0; 22]);
        item(&mut out, &fields);
    }

    qstring(&mut out, "C:/refs");
    let table_at = out.len() as u64;
    out[table_address].copy_from_slice(&table_at.to_be_bytes());
    for (id, (start, end)) in (0u32..).zip(slots) {
        out.extend(id.to_be_bytes());
        out.extend(start.to_be_bytes());
        out.extend(end.to_be_bytes());
    }

    let path = dir.join(name);
    fs::write(&path, out).unwrap();
    path
}

/// A `QString`: its length in bytes, then UTF-16.
fn qstring(out: &mut Vec<u8>, text: &str) {
    let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    out.extend((units.len() as u32).to_be_bytes());
    out.extend(units);
}

/// A `QTransform` that moves by `(x, y)`.
fn translation(out: &mut Vec<u8>, x: f64, y: f64) {
    for value in [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 1.0] {
        out.extend(value.to_be_bytes());
    }
}

/// Zeroes for `len` bytes that an import does not read.
fn unread(out: &mut Vec<u8>, len: usize) {
    out.resize(out.len() + len, 0);
}

/// An item with no children: the address its fields end at, then the fields, the last of them
/// a child count of zero.
fn item(out: &mut Vec<u8>, fields: &[u8]) {
    let end = out.len() + 8 + fields.len() + 4;
    out.extend((end as u64).to_be_bytes());
    out.extend(fields);
    out.extend(0u32.to_be_bytes());
}
