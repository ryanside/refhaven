//! PureRef 1.x files, as `FyorDev/PureRef-format`'s `pur.hexpat` lays them out: a big-endian
//! `QDataStream` of a header, the embedded images, the graphics items that place them, and a
//! table from each image item to its image's bytes.

use std::collections::HashMap;
use std::ops::Range;

use refhaven_scene::{WorldPt, WorldRect};

use super::embedded;

/// How deep items may nest inside one another.
const MAX_DEPTH: usize = 32;
const IMAGE_ITEM: &str = "GraphicsImageItem";
const TEXT_ITEM: &str = "GraphicsTextItem";
/// A serialized `QTransform`: nine doubles.
const TRANSFORM_BYTES: usize = 9 * 8;
/// The fewest bytes an image item holds after its source and name.
const IMAGE_TAIL_BYTES: usize = 8 + TRANSFORM_BYTES + 4 + 8 + TRANSFORM_BYTES + 4 + 21 + 4;
/// The header's checksum string, the view's bounds, zoom, and pan, none of which an import uses.
const HEADER_TAIL_BYTES: usize = (4 + 64) + 4 + 4 * 8 + (8 + 24) + (8 + 24) + 8 + 2 * 4;

/// A PureRef 1.x board.
pub(super) struct PurFile<'a> {
    /// The embedded images, each stored once.
    pub images: Vec<PurImage<'a>>,
    /// Every item in paint order, each child right above its parent.
    pub items: Vec<PurItem>,
}

/// An embedded image, with the name and source of the item that holds it rather than one that
/// shows a duplicate of it.
pub(super) struct PurImage<'a> {
    pub bytes: &'a [u8],
    pub name: Option<String>,
    pub source: Option<String>,
}

pub(super) struct PurItem {
    /// From the item's own frame to the world: an image's pixels, or a text's box from its
    /// top-left corner.
    pub to_world: Affine,
    pub kind: PurKind,
}

pub(super) enum PurKind {
    Image {
        /// An index into `PurFile::images`, `None` for an image the file only links to.
        image: Option<usize>,
        /// The pixels the crop shows, unclamped. `None` shows them all.
        crop: Option<WorldRect>,
    },
    Text {
        text: String,
        background: Option<Color>,
    },
}

/// A color with every channel in `[0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Color {
    pub rgb: [f64; 3],
    pub alpha: f64,
}

/// A `QTransform` without perspective: `x' = a x + c y + tx`, `y' = b x + d y + ty`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Affine {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
}

/// How an affine turns, scales, and mirrors, for a box that turns and flips but never shears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pose {
    pub rotation: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Affine {
    const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    pub(super) fn apply(self, p: WorldPt) -> WorldPt {
        WorldPt::new(
            self.a * p.x + self.c * p.y + self.tx,
            self.b * p.x + self.d * p.y + self.ty,
        )
    }

    /// This transform, then `outer`.
    fn then(self, outer: Self) -> Self {
        Self {
            a: outer.a * self.a + outer.c * self.b,
            b: outer.b * self.a + outer.d * self.b,
            c: outer.a * self.c + outer.c * self.d,
            d: outer.b * self.c + outer.d * self.d,
            tx: outer.a * self.tx + outer.c * self.ty + outer.tx,
            ty: outer.b * self.tx + outer.d * self.ty + outer.ty,
        }
    }

    fn inverse(self) -> Option<Self> {
        let det = self.a * self.d - self.b * self.c;
        if !det.is_normal() {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Self {
            a,
            b,
            c,
            d,
            tx: -(a * self.tx + c * self.ty),
            ty: -(b * self.tx + d * self.ty),
        })
    }

    /// The turn of the frame's x axis, the two axes' scales, and a mirror as a flip of whichever
    /// axis leaves the smaller turn. A shear keeps the area. `None` for a transform that is not
    /// finite or collapses an axis.
    pub(super) fn pose(self) -> Option<Pose> {
        let entries = [self.a, self.b, self.c, self.d, self.tx, self.ty];
        let scale_x = self.a.hypot(self.b);
        let det = self.a * self.d - self.b * self.c;
        let scale_y = det.abs() / scale_x;
        if !entries.iter().all(|v| v.is_finite()) || !scale_x.is_normal() || !scale_y.is_normal() {
            return None;
        }
        let turn = self.b.atan2(self.a);
        let pose = Pose {
            rotation: turn,
            scale_x,
            scale_y,
            flip_x: false,
            flip_y: false,
        };
        if det > 0.0 {
            return Some(pose);
        }
        let turn_if_x_flips = (-self.b).atan2(-self.a);
        Some(if turn_if_x_flips.abs() < turn.abs() {
            Pose {
                rotation: turn_if_x_flips,
                flip_x: true,
                ..pose
            }
        } else {
            Pose {
                flip_y: true,
                ..pose
            }
        })
    }
}

/// Reads a PureRef 1.x file. `None` for anything else, or a file this cannot follow to its end.
pub(super) fn parse(bytes: &[u8]) -> Option<PurFile<'_>> {
    let mut r = Reader { bytes, at: 0 };
    let header = header(&mut r)?;
    let mut images = Vec::new();
    let mut entries = Vec::with_capacity(usize::from(header.images));
    for _ in 0..header.images {
        let start = r.at;
        let entry = match embedded::image_len(&bytes[start..]) {
            Some(len) => {
                images.push(PurImage {
                    bytes: r.take(len)?,
                    name: None,
                    source: None,
                });
                Entry::Pixels(images.len() - 1)
            }
            None => match r.u32()? {
                u32::MAX => Entry::Linked,
                original => Entry::Duplicate(original),
            },
        };
        entries.push((start..r.at, entry));
    }
    let mut nodes = Vec::with_capacity(usize::from(header.items));
    for _ in 0..header.items {
        nodes.push(item(&mut r, 0)?);
    }
    let table = ImageTable::new(bytes, header.file_length, entries, &nodes);
    let mut items = Vec::new();
    flatten(nodes, Affine::IDENTITY, &table, &mut images, &mut items);
    Some(PurFile { images, items })
}

struct Header {
    items: u16,
    images: u16,
    file_length: u64,
}

fn header(r: &mut Reader<'_>) -> Option<Header> {
    if !r.qstring()??.starts_with("1.") {
        return None;
    }
    let items = r.u16()?;
    let images = r.u16()?;
    let file_length = r.u64()?;
    // The required marker opens a 12-byte string: the version of PureRef that wrote the file.
    if r.u32()? != 12 {
        return None;
    }
    r.take(12)?;
    r.take(HEADER_TAIL_BYTES)?;
    Some(Header {
        items,
        images,
        file_length,
    })
}

/// One slot of the file's image list.
#[derive(Debug, Clone, Copy)]
enum Entry {
    /// An index into `PurFile::images`.
    Pixels(usize),
    /// The same image as the image item with this id shows.
    Duplicate(u32),
    /// An image the file links to and does not hold.
    Linked,
}

/// An item as the file nests it, its transform relative to its parent's frame.
struct Node {
    to_parent: Affine,
    z: f64,
    kind: NodeKind,
    children: Vec<Node>,
}

enum NodeKind {
    Image {
        id: u32,
        name: Option<String>,
        source: Option<String>,
        /// From the image's pixels to the item's own frame.
        pixels: Affine,
        crop: Option<WorldRect>,
    },
    Text {
        text: String,
        background: Option<Color>,
    },
}

/// One item and its children. Its fields end at the address it opens with, and its children
/// follow. An address that is not past the item's start, or is past the file's end, fails the
/// parse, so every item moves forward.
fn item(r: &mut Reader<'_>, depth: usize) -> Option<Node> {
    if depth > MAX_DEPTH {
        return None;
    }
    let end = usize::try_from(r.u64()?).ok()?;
    if end <= r.at || end > r.bytes.len() {
        return None;
    }
    let mut fields = Reader {
        bytes: &r.bytes[..end],
        at: r.at,
    };
    let (mut node, children) = match fields.qstring()??.as_str() {
        IMAGE_ITEM => image_item(&mut fields)?,
        TEXT_ITEM => text_item(&mut fields)?,
        _ => return None,
    };
    r.at = end;
    for _ in 0..children {
        node.children.push(item(r, depth + 1)?);
    }
    Some(node)
}

fn image_item(f: &mut Reader<'_>) -> Option<(Node, u32)> {
    // An image PureRef loaded without a file opens with an empty string.
    let brute_force = f.clone().u32()? == 0;
    if brute_force {
        f.take(4)?;
    }
    let source = f.qstring()?;
    let name = if brute_force {
        brute_force_name(f)
    } else {
        f.qstring()?
    };
    f.take(8)?;
    let to_parent = f.transform()?;
    let id = f.u32()?;
    let z = f.f64()?;
    let pixels = f.transform()?;
    let mut outline = Vec::new();
    for _ in 0..f.u32()? {
        f.take(4)?;
        outline.push(WorldPt::new(f.f64()?, f.f64()?));
    }
    f.take(21)?;
    let children = f.u32()?;
    let crop = pixels.inverse().and_then(|to_pixels| {
        WorldRect::union_all(outline.into_iter().map(|corner| {
            let corner = to_pixels.apply(corner);
            WorldRect::from_corners(corner, corner)
        }))
    });
    let kind = NodeKind::Image {
        id,
        name,
        source,
        pixels,
        crop,
    };
    Some((node(to_parent, z, kind), children))
}

/// The name a brute-force-loaded image may carry. Writers disagree on whether it is there, so
/// it is read only when it parses and leaves room for the rest of the item.
fn brute_force_name(f: &mut Reader<'_>) -> Option<String> {
    let mut ahead = f.clone();
    let name = ahead.qstring()?;
    if ahead.bytes.len() - ahead.at < IMAGE_TAIL_BYTES {
        return None;
    }
    *f = ahead;
    name
}

fn text_item(f: &mut Reader<'_>) -> Option<(Node, u32)> {
    let text = f.qstring()?.unwrap_or_default();
    let to_parent = f.transform()?;
    let _id = f.u32()?;
    let z = f.f64()?;
    let _foreground = f.color()?;
    let background = f.color()?;
    let children = f.u32()?;
    Some((
        node(to_parent, z, NodeKind::Text { text, background }),
        children,
    ))
}

const fn node(to_parent: Affine, z: f64, kind: NodeKind) -> Node {
    Node {
        to_parent,
        z,
        kind,
        children: Vec::new(),
    }
}

/// Which image each image item shows: by the table after the items, which pairs item ids with
/// their image's bytes, or else by order, the nth image item showing the nth image.
struct ImageTable {
    entries: Vec<Entry>,
    by_item: HashMap<u32, usize>,
}

impl ImageTable {
    fn new(bytes: &[u8], table_at: u64, slots: Vec<(Range<usize>, Entry)>, nodes: &[Node]) -> Self {
        let by_range: HashMap<Range<usize>, usize> = slots
            .iter()
            .enumerate()
            .map(|(index, (range, _))| (range.clone(), index))
            .collect();
        let mut by_item = HashMap::new();
        if let Ok(at) = usize::try_from(table_at) {
            let mut r = Reader { bytes, at };
            while let (Some(id), Some(start), Some(end)) = (r.u32(), r.u64(), r.u64()) {
                if let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end))
                    && let Some(&index) = by_range.get(&(start..end))
                {
                    by_item.insert(id, index);
                }
            }
        }
        let mut ids = Vec::new();
        image_ids(nodes, &mut ids);
        for (index, id) in ids.into_iter().take(slots.len()).enumerate() {
            by_item.entry(id).or_insert(index);
        }
        Self {
            entries: slots.into_iter().map(|(_, entry)| entry).collect(),
            by_item,
        }
    }

    /// The image item `id` shows, and whether the item holds it rather than a duplicate of it.
    /// A chain of duplicates longer than the list of entries loops, and shows nothing.
    fn image(&self, mut id: u32) -> Option<(usize, bool)> {
        for hop in 0..=self.entries.len() {
            match self.entries[*self.by_item.get(&id)?] {
                Entry::Pixels(image) => return Some((image, hop == 0)),
                Entry::Duplicate(original) => id = original,
                Entry::Linked => return None,
            }
        }
        None
    }
}

/// The ids of the image items in file order, parents before their children.
fn image_ids(nodes: &[Node], ids: &mut Vec<u32>) {
    for node in nodes {
        if let NodeKind::Image { id, .. } = node.kind {
            ids.push(id);
        }
        image_ids(&node.children, ids);
    }
}

/// Appends the items in paint order: siblings by ascending `z`, ties in file order, each with its
/// children right above it. Each image takes the name and source of the item that holds it.
fn flatten(
    mut nodes: Vec<Node>,
    parent: Affine,
    table: &ImageTable,
    images: &mut [PurImage<'_>],
    out: &mut Vec<PurItem>,
) {
    nodes.sort_by(|a, b| a.z.total_cmp(&b.z));
    for node in nodes {
        let frame = node.to_parent.then(parent);
        out.push(match node.kind {
            NodeKind::Image {
                id,
                name,
                source,
                pixels,
                crop,
            } => {
                let shown = table.image(id);
                if let Some((index, true)) = shown {
                    images[index].name = name;
                    images[index].source = source;
                }
                PurItem {
                    to_world: pixels.then(frame),
                    kind: PurKind::Image {
                        image: shown.map(|(index, _)| index),
                        crop,
                    },
                }
            }
            NodeKind::Text { text, background } => PurItem {
                to_world: frame,
                kind: PurKind::Text { text, background },
            },
        });
        flatten(node.children, frame, table, images, out);
    }
}

/// A big-endian `QDataStream` over `bytes`. Every read past the end is `None`.
#[derive(Clone)]
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(len)?;
        let taken = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(taken)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_be_bytes)
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_be_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_be_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_be_bytes)
    }

    fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_be_bytes)
    }

    /// A `QString`: a byte length, all ones for a null string, then UTF-16.
    fn qstring(&mut self) -> Option<Option<String>> {
        let len = self.u32()?;
        if len == u32::MAX {
            return Some(None);
        }
        let (pairs, []) = self.take(usize::try_from(len).ok()?)?.as_chunks::<2>() else {
            return None;
        };
        let units = pairs.iter().map(|pair| u16::from_be_bytes(*pair));
        Some(Some(
            char::decode_utf16(units)
                .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
                .collect(),
        ))
    }

    /// A `QTransform`: its 3x3 matrix by rows, the third row the translation. A projective
    /// third column is dropped, keeping the affine part as Qt scales it.
    fn transform(&mut self) -> Option<Affine> {
        let mut m = [0.0; 9];
        for value in &mut m {
            *value = self.f64()?;
        }
        let [a, b, _, c, d, _, tx, ty, w] = m;
        let w = if w.is_normal() { w } else { 1.0 };
        Some(Affine {
            a: a / w,
            b: b / w,
            c: c / w,
            d: d / w,
            tx: tx / w,
            ty: ty / w,
        })
    }

    /// A `QColor`: its spec, alpha, and four 16-bit components. `None` inside for a spec other
    /// than RGB or HSV.
    fn color(&mut self) -> Option<Option<Color>> {
        let spec = self.u8()?;
        let alpha = self.u16()?;
        let channels = [self.u16()?, self.u16()?, self.u16()?, self.u16()?];
        let unit = |value: u16| f64::from(value) / f64::from(u16::MAX);
        let rgb = match spec {
            1 => [unit(channels[0]), unit(channels[1]), unit(channels[2])],
            2 => hsv_to_rgb(channels[0], unit(channels[1]), unit(channels[2])),
            _ => return Some(None),
        };
        Some(Some(Color {
            rgb,
            alpha: unit(alpha),
        }))
    }
}

/// `hue` in hundredths of a degree, all ones for no hue.
fn hsv_to_rgb(hue: u16, saturation: f64, value: f64) -> [f64; 3] {
    if hue == u16::MAX {
        return [value; 3];
    }
    let sector = f64::from(hue) / 6000.0;
    let chroma = value * saturation;
    let rising = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, rising, 0.0),
        1 => (rising, chroma, 0.0),
        2 => (0.0, chroma, rising),
        3 => (0.0, rising, chroma),
        4 => (rising, 0.0, chroma),
        _ => (chroma, 0.0, rising),
    };
    let base = value - chroma;
    [r + base, g + base, b + base]
}
