//! Where an embedded PNG, JPEG, WebP, or GIF ends, read from its own structure, and a scan that
//! finds every whole one in a container this crate cannot otherwise read.

use crate::MAX_IMAGE_BYTES;

/// How many image headers that lead to no whole image a scan gives up after. With each walk
/// capped at `MAX_IMAGE_BYTES`, this bounds the scan's work on any input.
const MAX_SCAN_MISSES: usize = 64;

/// Reads how long the image at the head of some bytes is, or `None` when it is cut short.
type Walk = fn(&[u8]) -> Option<usize>;

/// The length of the whole image at the head of `bytes`, or `None` when no supported image
/// starts there or it is cut short.
pub(super) fn image_len(bytes: &[u8]) -> Option<usize> {
    walker(bytes)?(bytes)
}

/// The walk for the image format whose signature starts `bytes`.
fn walker(bytes: &[u8]) -> Option<Walk> {
    match bytes {
        [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, ..] => Some(png_len),
        [0xFF, 0xD8, 0xFF, ..] => Some(jpeg_len),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some(webp_len),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some(gif_len),
        _ => None,
    }
}

/// Every whole image in `bytes`, in order, skipping any nested inside another, such as a JPEG's
/// thumbnail.
pub(super) fn scan(bytes: &[u8]) -> Vec<&[u8]> {
    let mut found = Vec::new();
    let (mut at, mut misses) = (0, 0);
    while at < bytes.len() && misses < MAX_SCAN_MISSES {
        let window = &bytes[at..bytes.len().min(at + MAX_IMAGE_BYTES)];
        let Some(walk) = walker(window) else {
            at += 1;
            continue;
        };
        match walk(window) {
            Some(len) => {
                found.push(&window[..len]);
                at += len;
            }
            None => {
                misses += 1;
                at += 1;
            }
        }
    }
    found
}

/// Chunks from `IHDR` to an `IEND` with its fixed checksum.
fn png_len(bytes: &[u8]) -> Option<usize> {
    const IEND_CRC: [u8; 4] = [0xAE, 0x42, 0x60, 0x82];
    let mut at = 8;
    loop {
        let len = usize::try_from(be_u32(bytes, at)?).ok()?;
        let kind = bytes.get(at + 4..at + 8)?;
        let ihdr_only_first = (at == 8) == (kind == b"IHDR");
        if !ihdr_only_first || !kind.iter().all(u8::is_ascii_alphabetic) {
            return None;
        }
        let end = at.checked_add(12)?.checked_add(len)?;
        let crc = bytes.get(end - 4..end)?;
        if kind == b"IEND" {
            return (len == 0 && crc == IEND_CRC).then_some(end);
        }
        at = end;
    }
}

/// Marker segments from SOI to EOI, with each scan's entropy-coded data running to the next
/// marker that is neither a stuffed zero nor a restart.
fn jpeg_len(bytes: &[u8]) -> Option<usize> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        while bytes.get(at + 1) == Some(&0xFF) {
            at += 1;
        }
        let marker = *bytes.get(at + 1)?;
        at += 2;
        match marker {
            0xD9 => return Some(at),
            0x01 | 0xD0..=0xD7 => {}
            0x00 | 0xD8 => return None,
            _ => {
                let len = usize::from(be_u16(bytes, at)?);
                if len < 2 {
                    return None;
                }
                at = at.checked_add(len)?;
                if marker == 0xDA {
                    at = entropy_end(bytes, at)?;
                }
            }
        }
    }
}

fn entropy_end(bytes: &[u8], mut at: usize) -> Option<usize> {
    loop {
        let ff = at + bytes.get(at..)?.iter().position(|&b| b == 0xFF)?;
        match *bytes.get(ff + 1)? {
            0x00 | 0xD0..=0xD7 | 0xFF => at = ff + 1,
            _ => return Some(ff),
        }
    }
}

/// A RIFF container as long as its header says, holding a WebP bitstream.
fn webp_len(bytes: &[u8]) -> Option<usize> {
    let size = usize::try_from(u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?)).ok()?;
    let len = size.checked_add(8)?;
    let first = bytes.get(12..16)?;
    (size >= 8 && len <= bytes.len() && matches!(first, b"VP8 " | b"VP8L" | b"VP8X")).then_some(len)
}

/// The screen descriptor and its color table, then extensions and images until the trailer.
fn gif_len(bytes: &[u8]) -> Option<usize> {
    let mut at = 13 + color_table_len(*bytes.get(10)?);
    loop {
        match *bytes.get(at)? {
            0x3B => return Some(at + 1),
            0x21 => at = sub_blocks_end(bytes, at + 2)?,
            0x2C => {
                let descriptor_end = at + 10 + color_table_len(*bytes.get(at + 9)?);
                at = sub_blocks_end(bytes, descriptor_end + 1)?;
            }
            _ => return None,
        }
    }
}

const fn color_table_len(packed: u8) -> usize {
    if packed & 0x80 == 0 {
        0
    } else {
        3 << ((packed & 0x07) + 1)
    }
}

/// The end of a run of length-prefixed sub-blocks closed by an empty one.
fn sub_blocks_end(bytes: &[u8], mut at: usize) -> Option<usize> {
    loop {
        let len = usize::from(*bytes.get(at)?);
        at += 1 + len;
        if len == 0 {
            return Some(at);
        }
    }
}

fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SOI, a quantization table, a scan header, then entropy-coded data with a stuffed zero and
    /// two restart markers, and EOI.
    const RESTARTS: &[u8] = &[
        0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x04, 0x01, 0x02, 0xFF, 0xDA, 0x00, 0x03, 0x00, 0x12, 0xFF,
        0x00, 0x34, 0xFF, 0xD0, 0x56, 0xFF, 0xD1, 0x78, 0xFF, 0xD9,
    ];

    #[test]
    fn a_jpeg_runs_through_its_restart_markers_to_its_end() {
        let mut bytes = RESTARTS.to_vec();
        bytes.extend(b"trailing");
        assert_eq!(image_len(&bytes), Some(RESTARTS.len()));
        assert_eq!(image_len(&RESTARTS[..RESTARTS.len() - 1]), None);
    }

    #[test]
    fn a_jpeg_holding_a_thumbnail_is_found_whole_and_once() {
        let mut outer = vec![0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x02 + RESTARTS.len() as u8];
        outer.extend(RESTARTS);
        outer.extend(&RESTARTS[2..]);
        let mut container = b"head".to_vec();
        container.extend(&outer);
        container.extend(b"tail");

        assert_eq!(scan(&container), [&outer[..]]);
    }
}
