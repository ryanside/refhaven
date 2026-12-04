//! The texels of a board image's texture: its mip levels, averaged in linear light, and the part
//! of them a crop keeps.

use std::sync::LazyLock;

use refhaven_scene::NormalizedRect;
use rune::color::{srgb_decode, srgb_encode};

/// How many steps of linear light `ENCODE` holds.
const ENCODE_STEPS: usize = 4096;
/// A crop's edge this close to a texel's, in texels, is on it. An `f32` places an edge on an
/// 8192 px image no closer than this.
const TEXEL_SNAP: f64 = 1e-3;

/// sRGB bytes as linear light.
static DECODE: LazyLock<[f32; 256]> =
    LazyLock::new(|| std::array::from_fn(|byte| srgb_decode(byte as f32 / 255.0)));
/// Linear light in `ENCODE_STEPS` steps as sRGB bytes. Fine enough that every byte `DECODE` takes
/// comes back as itself, so a flat color keeps its exact value down the mip chain.
static ENCODE: LazyLock<Vec<u8>> = LazyLock::new(|| {
    (0..=ENCODE_STEPS)
        .map(|step| (srgb_encode(step as f32 / ENCODE_STEPS as f32) * 255.0).round() as u8)
        .collect()
});

/// Linear light, from 0 to 1, as an sRGB byte.
fn encoded(encode: &[u8], light: f32) -> u8 {
    encode[(light * ENCODE_STEPS as f32 + 0.5) as usize]
}

/// One mip level: RGBA texels premultiplied in linear light and then sRGB-encoded, which is what
/// an `Rgba8UnormSrgb` texture filters correctly.
#[derive(Clone)]
pub(crate) struct Level {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) texels: Vec<u8>,
}

impl Level {
    /// A level from straight-alpha sRGB texels.
    pub(crate) fn premultiplied(width: u32, height: u32, mut texels: Vec<u8>) -> Self {
        let (decode, encode) = (&*DECODE, &*ENCODE);
        for [red, green, blue, alpha] in texels.as_chunks_mut::<4>().0 {
            if *alpha == u8::MAX {
                continue;
            }
            let coverage = f32::from(*alpha) / 255.0;
            for channel in [red, green, blue] {
                *channel = encoded(encode, decode[usize::from(*channel)] * coverage);
            }
        }
        Self {
            width,
            height,
            texels,
        }
    }

    /// The next level down: each texel the average, in linear light, of the texels above that it
    /// covers. Every texel above counts, an odd last column or row included.
    pub(crate) fn halved(&self) -> Self {
        let (decode, encode) = (&*DECODE, &*ENCODE);
        let (columns, rows) = (Taps::along(self.width), Taps::along(self.height));
        let whole = u64::from(columns.whole) * u64::from(rows.whole);
        let stride = self.width as usize * 4;
        let mut texels = Vec::with_capacity(columns.each.len() * rows.each.len() * 4);
        for row in &rows.each {
            for column in &columns.each {
                let mut light = [0.0f64; 3];
                let mut alpha = 0u64;
                for (down, share_down) in row.shares() {
                    for (across, share_across) in column.shares() {
                        let at = down * stride + across * 4;
                        let share = u64::from(share_down) * u64::from(share_across);
                        for (sum, byte) in light.iter_mut().zip(&self.texels[at..at + 3]) {
                            *sum += f64::from(decode[usize::from(*byte)]) * share as f64;
                        }
                        alpha += u64::from(self.texels[at + 3]) * share;
                    }
                }
                // Whole numbers of shares keep a flat color's light exact, so it encodes to the
                // byte it came from.
                texels.extend(light.map(|sum| encoded(encode, (sum / whole as f64) as f32)));
                texels.push(((alpha + whole / 2) / whole) as u8);
            }
        }
        Self {
            width: columns.each.len() as u32,
            height: rows.each.len() as u32,
            texels,
        }
    }

    /// The texels of `part`, `[x0, y0, x1, y1]` in this level's texels.
    pub(crate) fn part(&self, [x0, y0, x1, y1]: [u32; 4]) -> Self {
        let stride = self.width as usize * 4;
        let (from, to) = (x0 as usize * 4, x1 as usize * 4);
        let texels = self
            .texels
            .chunks_exact(stride)
            .take(y1 as usize)
            .skip(y0 as usize)
            .flat_map(|row| &row[from..to])
            .copied()
            .collect();
        Self {
            width: x1 - x0,
            height: y1 - y0,
            texels,
        }
    }
}

/// How each texel along a halved axis is made from the axis above.
struct Taps {
    each: Vec<Tap>,
    /// What the shares of one tap add up to.
    whole: u32,
}

/// The texels above that one halved texel averages: up to three from `first`, by these shares.
struct Tap {
    first: usize,
    shares: [u32; 3],
}

impl Taps {
    /// The taps along an axis `len` texels long, halved to `len / 2`. An even axis averages its
    /// texels in pairs. An odd one, of `2n + 1`, has each texel cover the `2 + 1/n` above it: all
    /// of the middle one, and of the two beside it the parts that reach under.
    fn along(len: u32) -> Self {
        let half = (len / 2).max(1);
        let shares = |at: u32| match len {
            1 => [1, 0, 0],
            _ if len.is_multiple_of(2) => [1, 1, 0],
            _ => [half - at, half, at + 1],
        };
        Self {
            each: (0..half)
                .map(|at| Tap {
                    first: at as usize * 2,
                    shares: shares(at),
                })
                .collect(),
            whole: shares(0).iter().sum(),
        }
    }
}

impl Tap {
    /// The texels this tap reads, each with its share.
    fn shares(&self) -> impl Iterator<Item = (usize, u32)> {
        (self.first..)
            .zip(self.shares)
            .filter(|(_, share)| *share > 0)
    }
}

/// The texels of an image that a crop keeps, to make a texture of them alone.
pub(crate) struct Part {
    /// `[x0, y0, x1, y1]`, in the image's texels: every texel the crop reaches into.
    pub(crate) texels: [u32; 4],
    /// The crop's corners in those texels' own UVs: all of them, but for an edge that ends
    /// inside a texel.
    pub(crate) shows: [f32; 4],
}

impl Part {
    pub(crate) fn of(crop: NormalizedRect, width: u32, height: u32) -> Self {
        let (x0, x1, u0, u1) = kept(crop.x, crop.w, width);
        let (y0, y1, v0, v1) = kept(crop.y, crop.h, height);
        Self {
            texels: [x0, y0, x1, y1],
            shows: [u0, v0, u1, v1],
        }
    }
}

/// The texels a crop keeps along an axis `size` long, as the first and the one past the last,
/// and where among them the crop starts and ends, from 0 to 1.
fn kept(start: f32, len: f32, size: u32) -> (u32, u32, f32, f32) {
    let from = f64::from(start) * f64::from(size);
    let to = (f64::from(start) + f64::from(len)) * f64::from(size);
    let first = ((from + TEXEL_SNAP).floor() as u32).min(size - 1);
    let end = ((to - TEXEL_SNAP).ceil() as u32).clamp(first + 1, size);
    let among = |at: f64| ((at - f64::from(first)) / f64::from(end - first)).clamp(0.0, 1.0) as f32;
    (first, end, among(from), among(to))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    fn level(width: u32, height: u32, texels: &[[u8; 4]]) -> Level {
        Level::premultiplied(width, height, texels.concat())
    }

    /// Shares of linear light, each of a full channel, as the sRGB byte they add up to.
    fn byte(light: f32) -> u8 {
        (srgb_encode(light) * 255.0).round() as u8
    }

    #[test]
    fn every_srgb_byte_survives_the_trip_through_linear_light() {
        for byte in 0..=u8::MAX {
            assert_eq!(encoded(&ENCODE, DECODE[usize::from(byte)]), byte);
        }
    }

    #[test]
    fn halving_averages_two_by_two_in_linear_light() {
        // Black beside white averages to half the light, which is brighter than half the bytes.
        let checker = level(2, 1, &[[0, 0, 0, 255], [255, 255, 255, 255]]);
        assert_eq!(checker.halved().texels, [188, 188, 188, 255]);
    }

    #[test]
    fn halving_an_odd_width_counts_its_last_column() {
        let half = level(3, 1, &[RED, RED, BLUE]).halved();
        assert_eq!((half.width, half.height), (1, 1));
        assert_eq!(
            half.texels,
            [byte(2.0 / 3.0), 0, byte(1.0 / 3.0), 255],
            "a third of the light is the blue column's"
        );
    }

    #[test]
    fn halving_an_odd_height_counts_its_last_row() {
        let half = level(1, 3, &[RED, RED, BLUE]).halved();
        assert_eq!((half.width, half.height), (1, 1));
        assert_eq!(half.texels, [213, 0, 156, 255]);
    }

    #[test]
    fn halving_an_odd_width_shares_each_column_by_how_much_a_texel_covers() {
        // Five columns halve to two, each covering two and a half: the middle column is split
        // between them, and the outer four go whole to their own side.
        let half = level(5, 1, &[RED, RED, BLUE, RED, RED]).halved();
        assert_eq!((half.width, half.height), (2, 1));
        let both = [byte(0.8), 0, byte(0.2), 255];
        assert_eq!(half.texels, [both, both].concat());

        let half = level(5, 1, &[BLUE, RED, RED, RED, RED]).halved();
        let (left, right) = ([byte(0.6), 0, byte(0.4), 255], RED);
        assert_eq!(half.texels, [left, right].concat());
    }

    #[test]
    fn halving_keeps_a_flat_color_exact_at_any_size() {
        for (width, height) in [(5, 3), (3, 3), (7, 5), (6, 4), (1, 9), (2, 1)] {
            for gray in 0..=u8::MAX {
                let texel = [gray, gray.wrapping_mul(7), 255 - gray, 255];
                let flat =
                    Level::premultiplied(width, height, texel.repeat((width * height) as usize));
                let half = flat.halved();
                assert_eq!(
                    (half.width, half.height),
                    ((width / 2).max(1), (height / 2).max(1))
                );
                assert!(
                    half.texels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|got| *got == texel),
                    "{width}x{height} of {texel:?} halves to {:?}",
                    &half.texels[..4]
                );
            }
        }
    }

    #[test]
    fn a_translucent_texel_is_premultiplied_in_linear_light() {
        let level = level(2, 1, &[[255, 255, 255, 128], [200, 100, 50, 0]]);
        assert_eq!(level.texels, [188, 188, 188, 128, 0, 0, 0, 0]);
    }

    #[test]
    fn a_crop_on_texel_edges_keeps_exactly_its_texels() {
        let left = NormalizedRect::new(0.0, 0.0, 0.5, 1.0).expect("a crop");
        let part = Part::of(left, 640, 480);
        assert_eq!(part.texels, [0, 0, 320, 480]);
        assert_eq!(part.shows, [0.0, 0.0, 1.0, 1.0]);

        let middle = NormalizedRect::new(0.25, 0.25, 0.5, 0.5).expect("a crop");
        assert_eq!(Part::of(middle, 640, 480).texels, [160, 120, 480, 360]);
    }

    #[test]
    fn a_crop_that_ends_inside_a_texel_keeps_it_and_shows_its_share() {
        // From 1.5 to 6.25 of 8 texels across: texels 1 to 6, starting half a texel in.
        let crop = NormalizedRect::new(1.5 / 8.0, 0.0, 4.75 / 8.0, 1.0).expect("a crop");
        let part = Part::of(crop, 8, 4);
        assert_eq!(part.texels, [1, 0, 7, 4]);
        assert_eq!(part.shows, [0.5 / 6.0, 0.0, 5.25 / 6.0, 1.0]);
    }

    #[test]
    fn a_crop_edge_an_f32_misses_a_texel_edge_by_is_on_it() {
        // A third of 960 is 320, but not in an f32.
        let third = NormalizedRect::new(1.0 / 3.0, 0.0, 1.0 / 3.0, 1.0).expect("a crop");
        let part = Part::of(third, 960, 1);
        assert_eq!(part.texels, [320, 0, 640, 1]);
    }

    #[test]
    fn a_part_is_its_own_rows_of_texels() {
        let green = [0, 255, 0, 255];
        let whole = level(3, 2, &[RED, BLUE, green, BLUE, green, RED]);
        let part = whole.part([1, 0, 3, 2]);
        assert_eq!((part.width, part.height), (2, 2));
        assert_eq!(part.texels, [BLUE, green, green, RED].concat());
    }
}
