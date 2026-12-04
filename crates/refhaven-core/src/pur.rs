//! PureRef `.pur` import. A PureRef 1.x board comes in as it was laid out. Any other file, such
//! as one from PureRef 2, gives up the whole images embedded in it, placed side by side.

mod embedded;
mod format;

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use refhaven_scene::{
    BlobHash, CanvasItem, CanvasItemKind, ItemId, NormalizedRect, NoteColor, PLACED_EDGE,
    PLACEMENT_GAP, Radians, RefId, Size, WorldPt, WorldRect, fit_size, n_keys_between,
    place_beside_layout,
};

use crate::blob::Image;
use crate::command::{CanvasOp, Command};
use crate::error::invalid;
use crate::records::CollectionRecord;
use crate::validate::{self, MAX_NAME_CHARS};
use crate::{CoreError, Library};
use format::{Affine, Color, PurFile, PurImage, PurKind};

/// The largest `.pur` file `import_pur_file` reads.
pub const MAX_PUR_BYTES: u64 = 512 * 1024 * 1024;
/// The collection an import makes when it is given no name and has no file name to use.
pub const DEFAULT_PUR_COLLECTION_NAME: &str = "PureRef Import";

/// A text's font cannot be measured here, so its box is sized for lines of about this many
/// world units, wrapped at `WRAP_CHARS` characters.
const TEXT_EM: f64 = 16.0;
const WRAP_CHARS: usize = 60;

/// The note fills the app draws, to match a PureRef text's background to.
const NOTE_FILLS: [(NoteColor, [u8; 3]); 6] = [
    (NoteColor::Sand, [0xf3, 0xe3, 0xb5]),
    (NoteColor::Ink, [0x2b, 0x2e, 0x35]),
    (NoteColor::Coral, [0xf6, 0xb8, 0xa8]),
    (NoteColor::Sage, [0xc8, 0xdc, 0xc0]),
    (NoteColor::Sky, [0xbf, 0xd8, 0xf2]),
    (NoteColor::Lavender, [0xd8, 0xcc, 0xf0]),
];
/// PureRef's dark canvas, which shows through a text's translucent background.
const PUREREF_CANVAS: [u8; 3] = [0x28, 0x28, 0x28];

/// What a PureRef import made.
#[derive(Debug, Clone, PartialEq)]
pub struct PurImportReport {
    /// The collection the board was imported into.
    pub collection: CollectionRecord,
    /// Image items placed on the board.
    pub images: usize,
    pub notes: usize,
    /// Distinct images saved as refs. Items showing the same image share one.
    pub refs: usize,
    /// Items, or recovered images, that could not be imported.
    pub skipped: usize,
    /// Whether the file was not a readable PureRef 1.x board, so its embedded images were
    /// recovered and laid out side by side instead.
    pub used_fallback: bool,
}

impl Library {
    /// Imports a PureRef board into a new collection, named `collection_name` or
    /// `DEFAULT_PUR_COLLECTION_NAME`. One transaction writes the collection, a ref for each
    /// distinct image, and every item, or nothing.
    pub fn import_pur(
        &mut self,
        bytes: &[u8],
        collection_name: Option<String>,
    ) -> Result<PurImportReport, CoreError> {
        let board = Board::read(bytes)?;
        let name = collection_name.unwrap_or_else(|| DEFAULT_PUR_COLLECTION_NAME.to_owned());
        let count = |image: bool| {
            board
                .items
                .iter()
                .filter(|item| matches!(item.kind, CanvasItemKind::Image { .. }) == image)
                .count()
        };
        let (images, notes) = (count(true), count(false));
        self.transact_ops(|execution| {
            let (collection, created) = execution.create_collection(&name)?;
            let mut ops = vec![created];
            for new in &board.refs {
                let source_url = new.source_url.as_deref();
                let (_, saved) = execution
                    .save_inspected(new.id, &new.image, &new.name, None, source_url, None)?;
                ops.push(saved);
            }
            let (_, applied) = execution.run(Command::ApplyCanvas {
                collection_id: collection.id,
                ops: board.items.into_iter().map(CanvasOp::Upsert).collect(),
            })?;
            ops.push(applied);
            let report = PurImportReport {
                collection,
                images,
                notes,
                refs: board.refs.len(),
                skipped: board.skipped,
                used_fallback: board.used_fallback,
            };
            Ok((report, ops))
        })
    }

    /// Imports the `.pur` file at `path`, at most `MAX_PUR_BYTES` long, into a new collection
    /// named `collection_name` or else after the file.
    pub fn import_pur_file(
        &mut self,
        path: &Path,
        collection_name: Option<String>,
    ) -> Result<PurImportReport, CoreError> {
        let too_large = || invalid("pur file", "must be at most 512 MiB");
        let file = File::open(path)?;
        if file.metadata()?.len() > MAX_PUR_BYTES {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        file.take(MAX_PUR_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PUR_BYTES {
            return Err(too_large());
        }
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(clip_name);
        self.import_pur(&bytes, collection_name.or(stem))
    }
}

/// What an import writes: a ref for each distinct image, and the items in paint order.
struct Board<'a> {
    refs: Vec<NewRef<'a>>,
    by_hash: HashMap<BlobHash, RefId>,
    items: Vec<CanvasItem>,
    skipped: usize,
    used_fallback: bool,
}

struct NewRef<'a> {
    id: RefId,
    image: Image<'a>,
    name: String,
    source_url: Option<String>,
}

impl<'a> Board<'a> {
    /// The board in `bytes`, its items stacked in paint order. Fails when nothing in it can be
    /// shown.
    fn read(bytes: &'a [u8]) -> Result<Self, CoreError> {
        let mut board = match format::parse(bytes) {
            Some(file) => Self::laid_out(file),
            None => Self::recovered(embedded::scan(bytes)),
        };
        if board.items.is_empty() {
            return Err(invalid("pur file", "holds no images or notes"));
        }
        let keys = n_keys_between(None, None, board.items.len())
            .map_err(|error| CoreError::Parse(error.to_string()))?;
        for (item, z) in board.items.iter_mut().zip(keys) {
            item.z = z;
        }
        Ok(board)
    }

    fn new(used_fallback: bool) -> Self {
        Self {
            refs: Vec::new(),
            by_hash: HashMap::new(),
            items: Vec::new(),
            skipped: 0,
            used_fallback,
        }
    }

    fn laid_out(file: PurFile<'a>) -> Self {
        let inspected: Vec<Option<Image<'a>>> = file
            .images
            .iter()
            .map(|image| Image::inspect(image.bytes).ok())
            .collect();
        let mut board = Self::new(false);
        for item in file.items {
            let placed = match item.kind {
                PurKind::Image { image, crop } => image.and_then(|index| {
                    let PurImage { name, source, .. } = &file.images[index];
                    let (name, source) = (name.as_deref(), source.as_deref());
                    board.image_item(inspected[index]?, item.to_world, crop, name, source)
                }),
                PurKind::Text { text, background } => note_item(text, background, item.to_world),
            };
            match placed {
                Some(placed) => board.items.push(placed),
                None => board.skipped += 1,
            }
        }
        board
    }

    fn recovered(found: Vec<&'a [u8]>) -> Self {
        let mut board = Self::new(true);
        let mut shown = Vec::new();
        for bytes in found {
            let Ok(image) = Image::inspect(bytes) else {
                board.skipped += 1;
                continue;
            };
            if !board.by_hash.contains_key(&image.info().hash) {
                let info = image.info();
                let natural = Size::new(f64::from(info.width), f64::from(info.height));
                shown.push((
                    board.ref_for(image, None, None),
                    fit_size(natural, PLACED_EDGE),
                ));
            }
        }
        let sizes: Vec<Size> = shown.iter().map(|(_, size)| *size).collect();
        let centers = place_beside_layout(None, &sizes, PLACEMENT_GAP);
        board.items = shown
            .into_iter()
            .zip(centers)
            .filter_map(|((ref_id, size), center)| {
                placed(center, size, Radians::ZERO, || {
                    image_kind(ref_id, None, false, false)
                })
            })
            .collect();
        board
    }

    /// An image item showing `crop` of `image`'s pixels, which `to_world` places. `name` and
    /// `source` are the image's own.
    fn image_item(
        &mut self,
        image: Image<'a>,
        to_world: Affine,
        crop: Option<WorldRect>,
        name: Option<&str>,
        source: Option<&str>,
    ) -> Option<CanvasItem> {
        let info = image.info();
        let (width, height) = (f64::from(info.width), f64::from(info.height));
        let whole = WorldRect::from_corners(WorldPt::ZERO, WorldPt::new(width, height));
        let crop = crop
            .and_then(|crop| crop.intersection(&whole))
            .and_then(|crop| {
                NormalizedRect::new(
                    (crop.min.x / width) as f32,
                    (crop.min.y / height) as f32,
                    (crop.width() / width) as f32,
                    (crop.height() / height) as f32,
                )
                .ok()
            })
            .filter(|crop| *crop != NormalizedRect::FULL);
        let shown = crop.map_or(whole, |crop| {
            let corner = |x: f32, y: f32| WorldPt::new(f64::from(x) * width, f64::from(y) * height);
            WorldRect::from_corners(
                corner(crop.x, crop.y),
                corner(crop.x + crop.w, crop.y + crop.h),
            )
        });
        let pose = to_world.pose()?;
        let size = Size::new(shown.width() * pose.scale_x, shown.height() * pose.scale_y);
        placed(
            to_world.apply(shown.center()),
            size,
            Radians(pose.rotation),
            || {
                let ref_id = self.ref_for(image, name, source);
                image_kind(ref_id, crop, pose.flip_x, pose.flip_y)
            },
        )
    }

    /// The ref showing `image`, saved once however many items show it. It takes the image's
    /// name, or else the file name of its source.
    fn ref_for(&mut self, image: Image<'a>, name: Option<&str>, source: Option<&str>) -> RefId {
        let hash = image.info().hash;
        if let Some(&id) = self.by_hash.get(&hash) {
            return id;
        }
        let file_name = source.and_then(|source| source.rsplit(['/', '\\']).next());
        let name = name
            .and_then(clip_name)
            .or_else(|| file_name.and_then(clip_name))
            .unwrap_or_else(|| format!("PureRef image {}", self.refs.len() + 1));
        let id = RefId::new();
        self.refs.push(NewRef {
            id,
            image,
            name,
            source_url: validate::source_url(source).ok().flatten(),
        });
        self.by_hash.insert(hash, id);
        id
    }
}

/// A note for a PureRef text, its box sized for the text's lines and placed by `to_world` from
/// its top-left corner. Notes cannot mirror, so a mirrored text keeps only its turn.
fn note_item(text: String, background: Option<Color>, to_world: Affine) -> Option<CanvasItem> {
    if text.trim().is_empty() {
        return None;
    }
    let (columns, rows) = text.lines().fold((1, 0), |(columns, rows), line| {
        let chars = line.chars().count();
        (
            columns.max(chars.min(WRAP_CHARS)),
            rows + chars.div_ceil(WRAP_CHARS).max(1),
        )
    });
    let local = Size::new(
        columns as f64 * 0.6 * TEXT_EM + TEXT_EM,
        rows.max(1) as f64 * 1.4 * TEXT_EM + TEXT_EM,
    );
    let pose = to_world.pose()?;
    let center = to_world.apply(WorldPt::new(local.width / 2.0, local.height / 2.0));
    let size = Size::new(local.width * pose.scale_x, local.height * pose.scale_y);
    let color = note_color(background);
    placed(center, size, Radians(pose.rotation), || {
        CanvasItemKind::Note { text, color }
    })
}

/// The note fill nearest to what a text's background shows: itself, over PureRef's canvas as
/// far as it is translucent.
fn note_color(background: Option<Color>) -> NoteColor {
    let unit = |channel: u8| f64::from(channel) / 255.0;
    let (rgb, alpha) = background.map_or(([0.0; 3], 0.0), |color| (color.rgb, color.alpha));
    let seen: [f64; 3] =
        std::array::from_fn(|i| rgb[i] * alpha + unit(PUREREF_CANVAS[i]) * (1.0 - alpha));
    let distance =
        |fill: [u8; 3]| -> f64 { (0..3).map(|i| (unit(fill[i]) - seen[i]).powi(2)).sum() };
    NOTE_FILLS
        .into_iter()
        .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))
        .map_or(NoteColor::Ink, |(color, _)| color)
}

const fn image_kind(
    ref_id: RefId,
    crop: Option<NormalizedRect>,
    flip_x: bool,
    flip_y: bool,
) -> CanvasItemKind {
    CanvasItemKind::Image {
        ref_id,
        crop,
        flip_x,
        flip_y,
        grayscale: false,
        opacity: 1.0,
    }
}

/// A new item, or `None` without calling `kind` when its box is not finite with a positive
/// size. Its `z` is set once the board is stacked.
fn placed(
    center: WorldPt,
    size: Size,
    rotation: Radians,
    kind: impl FnOnce() -> CanvasItemKind,
) -> Option<CanvasItem> {
    let geometry = [center.x, center.y, size.width, size.height, rotation.0];
    let valid =
        geometry.iter().all(|value| value.is_finite()) && size.width > 0.0 && size.height > 0.0;
    valid.then(|| CanvasItem {
        id: ItemId::new(),
        parent: None,
        center,
        width: size.width,
        height: size.height,
        rotation,
        z: String::new(),
        kind: kind(),
    })
}

/// A name trimmed and cut to the longest a name may be, or `None` when nothing is left.
fn clip_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    (!name.is_empty()).then(|| name.chars().take(MAX_NAME_CHARS).collect())
}
