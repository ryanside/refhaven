use std::f64::consts::FRAC_PI_6;
use std::fs::{self, File};
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbImage};
use refhaven_core::{
    CanvasItem, CanvasItemKind, CoreError, DEFAULT_COLLECTION_NAME, DEFAULT_PUR_COLLECTION_NAME,
    Library, MAX_PUR_BYTES, NoteColor, Op, PurImportReport, RefFilter, RefId,
};
use tempfile::TempDir;

const EPS: f64 = 1e-6;

fn encode(format: ImageFormat, width: u32, height: u32, seed: u8) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([seed, (x * 7) as u8, (y * 5) as u8])
    });
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, format)
        .unwrap();
    bytes.into_inner()
}

/// `png` with the pixel data of its first `IDAT` chunk zeroed. Its header and its chunks still
/// read as a PNG, and no decoder accepts the pixels.
fn damage_pixels(mut png: Vec<u8>) -> Vec<u8> {
    let kind = png.windows(4).position(|kind| kind == b"IDAT").unwrap();
    let len = u32::from_be_bytes(png[kind - 4..kind].try_into().unwrap()) as usize;
    png[kind + 4..kind + 4 + len].fill(0);
    png
}

fn open() -> (TempDir, Library) {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    (dir, library)
}

/// Writes PureRef 1.x files the way `FyorDev/PureRef-format` documents them.
mod pur {
    pub fn u32(out: &mut Vec<u8>, value: u32) {
        out.extend(value.to_be_bytes());
    }

    pub fn f64(out: &mut Vec<u8>, value: f64) {
        out.extend(value.to_be_bytes());
    }

    pub fn qstring(out: &mut Vec<u8>, text: Option<&str>) {
        let Some(text) = text else {
            return u32(out, u32::MAX);
        };
        let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        u32(out, units.len() as u32);
        out.extend(units);
    }

    /// A `QTransform` from its 2x2 part `[m11, m12, m21, m22]` and translation.
    pub fn transform(out: &mut Vec<u8>, [a, b, c, d, tx, ty]: [f64; 6]) {
        for value in [a, b, 0.0, c, d, 0.0, tx, ty, 1.0] {
            f64(out, value);
        }
    }

    /// A `QColor` in RGB, each channel 0 to 255.
    pub fn color(out: &mut Vec<u8>, [r, g, b, a]: [u8; 4]) {
        out.push(1);
        for channel in [a, r, g, b] {
            out.extend((u16::from(channel) * 257).to_be_bytes());
        }
        out.extend([0, 0]);
    }

    pub fn header(total_items: u16, num_images: u16) -> Vec<u8> {
        let mut out = Vec::new();
        qstring(&mut out, Some("1.10"));
        out.extend(total_items.to_be_bytes());
        out.extend(num_images.to_be_bytes());
        out.extend(0u64.to_be_bytes());
        qstring(&mut out, Some("1.11.1"));
        qstring(&mut out, Some(&"0".repeat(32)));
        u32(&mut out, 0);
        for value in [-1e4, -1e4, 1e4, 1e4, 1.0] {
            f64(&mut out, value);
        }
        out.extend([0; 24]);
        f64(&mut out, 1.0);
        out.extend([0; 24]);
        f64(&mut out, 1.0);
        out.extend([0; 8]);
        assert_eq!(out.len(), 224);
        out
    }

    pub enum Head<'a> {
        /// The usual source and name, each possibly null.
        Named(Option<&'a str>, Option<&'a str>),
        /// Loaded without a file: an empty string, then the source, and no name.
        BruteForce(&'a str),
    }

    pub struct ImageItem<'a> {
        pub id: u32,
        pub head: Head<'a>,
        pub transform: [f64; 6],
        pub z: f64,
        /// The pixmap's size: PureRef centers it on the item's origin.
        pub pixmap: (f64, f64),
        /// The crop's corners in the item's frame.
        pub crop: [(f64, f64); 2],
        pub children: Vec<Vec<u8>>,
    }

    pub struct TextItem<'a> {
        pub id: u32,
        pub text: &'a str,
        pub transform: [f64; 6],
        pub z: f64,
        pub background: [u8; 4],
        pub children: Vec<Vec<u8>>,
    }

    /// An item starts with the absolute address its fields end at, so items are written in
    /// place, at `at`.
    fn item(at: usize, fields: Vec<u8>, children: &[Vec<u8>]) -> Vec<u8> {
        let mut out = ((at + 8 + fields.len()) as u64).to_be_bytes().to_vec();
        out.extend(fields);
        for child in children {
            out.extend(child);
        }
        out
    }

    impl ImageItem<'_> {
        pub fn write(&self, at: usize) -> Vec<u8> {
            let mut f = Vec::new();
            qstring(&mut f, Some("GraphicsImageItem"));
            match self.head {
                Head::Named(source, name) => {
                    qstring(&mut f, source);
                    qstring(&mut f, name);
                }
                Head::BruteForce(source) => {
                    u32(&mut f, 0);
                    qstring(&mut f, Some(source));
                }
            }
            f64(&mut f, 1.0);
            transform(&mut f, self.transform);
            u32(&mut f, self.id);
            f64(&mut f, self.z);
            let (w, h) = self.pixmap;
            transform(&mut f, [1.0, 0.0, 0.0, 1.0, -w / 2.0, -h / 2.0]);
            let [(x0, y0), (x1, y1)] = self.crop;
            let outline = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
            u32(&mut f, outline.len() as u32);
            for (i, (x, y)) in outline.into_iter().enumerate() {
                u32(&mut f, u32::from(i > 0));
                f64(&mut f, x);
                f64(&mut f, y);
            }
            f64(&mut f, 0.0);
            u32(&mut f, 1);
            f.push(0);
            f.extend((-1i64).to_be_bytes());
            u32(&mut f, self.children.len() as u32);
            item(at, f, &self.children)
        }
    }

    impl TextItem<'_> {
        pub fn write(&self, at: usize) -> Vec<u8> {
            let mut f = Vec::new();
            qstring(&mut f, Some("GraphicsTextItem"));
            qstring(&mut f, Some(self.text));
            transform(&mut f, self.transform);
            u32(&mut f, self.id);
            f64(&mut f, self.z);
            color(&mut f, [255, 255, 255, 255]);
            color(&mut f, self.background);
            u32(&mut f, self.children.len() as u32);
            item(at, f, &self.children)
        }
    }

    /// A whole file: the header, the image list, the items, the folder, and the table pairing
    /// each image item with its image's bytes.
    pub struct File {
        pub bytes: Vec<u8>,
        /// Where the table starts.
        pub table_at: usize,
    }

    pub fn file(
        total_items: u16,
        images: &[Vec<u8>],
        items: impl FnOnce(usize) -> Vec<u8>,
        table: &[(u32, usize)],
    ) -> File {
        let mut out = header(total_items, images.len() as u16);
        let mut ranges = Vec::new();
        for image in images {
            ranges.push((out.len(), out.len() + image.len()));
            out.extend(image);
        }
        let items = items(out.len());
        out.extend(items);
        qstring(&mut out, Some("C:/refs"));
        let table_at = out.len();
        out[16..24].copy_from_slice(&(table_at as u64).to_be_bytes());
        for &(id, slot) in table {
            u32(&mut out, id);
            out.extend((ranges[slot].0 as u64).to_be_bytes());
            out.extend((ranges[slot].1 as u64).to_be_bytes());
        }
        File {
            bytes: out,
            table_at,
        }
    }
}

/// A 40 by 20 PNG, a 30 by 30 JPEG, and a duplicate of the PNG, shown by:
/// - "Alpha", the PNG turned 30 degrees at twice its size, from a web source, z 3;
/// - the JPEG loaded without a file, mirrored left to right, z 1, holding a text "child"
///   offset (10, 20) in its frame, with PureRef's default translucent black background;
/// - the PNG again, cropped to its right three quarters, z 2;
/// - the text "Hello\nPureRef" on a sand background at (50, 500), z 0.5.
fn fixture() -> (pur::File, Vec<u8>, Vec<u8>) {
    let png = encode(ImageFormat::Png, 40, 20, 1);
    let jpeg = encode(ImageFormat::Jpeg, 30, 30, 2);
    let duplicate_of_alpha = 0u32.to_be_bytes().to_vec();
    let (cos, sin) = (FRAC_PI_6.cos(), FRAC_PI_6.sin());
    let file = pur::file(
        4,
        &[png.clone(), jpeg.clone(), duplicate_of_alpha],
        |at| {
            let mut items = pur::ImageItem {
                id: 0,
                head: pur::Head::Named(Some("https://example.com/alpha.png"), Some("Alpha")),
                transform: [2.0 * cos, 2.0 * sin, -2.0 * sin, 2.0 * cos, 100.0, 50.0],
                z: 3.0,
                pixmap: (40.0, 20.0),
                crop: [(-20.0, -10.0), (20.0, 10.0)],
                children: vec![],
            }
            .write(at);
            let child_at = at + items.len();
            let mut beta = pur::ImageItem {
                id: 1,
                head: pur::Head::BruteForce("C:\\refs\\beta.jpg"),
                transform: [-1.0, 0.0, 0.0, 1.0, 400.0, 0.0],
                z: 1.0,
                pixmap: (30.0, 30.0),
                crop: [(-15.0, -15.0), (15.0, 15.0)],
                children: vec![],
            };
            let beta_len = beta.write(child_at).len();
            beta.children = vec![
                pur::TextItem {
                    id: 4,
                    text: "child",
                    transform: [1.0, 0.0, 0.0, 1.0, 10.0, 20.0],
                    z: 0.0,
                    background: [0, 0, 0, 19],
                    children: vec![],
                }
                .write(child_at + beta_len),
            ];
            items.extend(beta.write(child_at));
            let next = at + items.len();
            items.extend(
                pur::ImageItem {
                    id: 2,
                    head: pur::Head::Named(None, Some("Alpha copy")),
                    transform: [1.0, 0.0, 0.0, 1.0, 0.0, 300.0],
                    z: 2.0,
                    pixmap: (40.0, 20.0),
                    crop: [(-10.0, -10.0), (20.0, 10.0)],
                    children: vec![],
                }
                .write(next),
            );
            let next = at + items.len();
            items.extend(
                pur::TextItem {
                    id: 3,
                    text: "Hello\nPureRef",
                    transform: [1.0, 0.0, 0.0, 1.0, 50.0, 500.0],
                    z: 0.5,
                    background: [0xf0, 0xe0, 0xb0, 255],
                    children: vec![],
                }
                .write(next),
            );
            items
        },
        &[(0, 0), (1, 1), (2, 2)],
    );
    (file, png, jpeg)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

/// The board's items from the bottom of the stack up.
fn stacked(library: &Library, report: &PurImportReport) -> Vec<CanvasItem> {
    let mut items = library.load_canvas(report.collection.id).unwrap().items;
    items.sort_by(|a, b| a.z.cmp(&b.z));
    items
}

fn assert_box(item: &CanvasItem, center: (f64, f64), size: (f64, f64), rotation: f64) {
    assert!(
        close(item.center.x, center.0) && close(item.center.y, center.1),
        "center {:?} != {center:?}",
        item.center
    );
    assert!(
        close(item.width, size.0) && close(item.height, size.1),
        "size {}x{} != {size:?}",
        item.width,
        item.height
    );
    assert!(
        close(item.rotation.0, rotation),
        "rotation {:?}",
        item.rotation
    );
}

/// A crop as `(x, y, w, h)`.
type Crop = (f32, f32, f32, f32);

fn image_parts(item: &CanvasItem) -> (RefId, Option<Crop>, bool, bool) {
    match item.kind {
        CanvasItemKind::Image {
            ref_id,
            crop,
            flip_x,
            flip_y,
            ..
        } => (ref_id, crop.map(|c| (c.x, c.y, c.w, c.h)), flip_x, flip_y),
        _ => panic!("not an image: {item:?}"),
    }
}

fn note_parts(item: &CanvasItem) -> (&str, NoteColor) {
    match &item.kind {
        CanvasItemKind::Note { text, color } => (text, *color),
        _ => panic!("not a note: {item:?}"),
    }
}

fn collection_names(library: &Library) -> Vec<String> {
    library
        .list_collections()
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect()
}

/// Checks the fixture's board item by item, from the bottom of the stack up.
fn assert_fixture_board(library: &Library, report: &PurImportReport, png: &[u8], jpeg: &[u8]) {
    let items = stacked(library, report);
    let [hello, beta, child, alpha_copy, alpha] = items.as_slice() else {
        panic!("expected five items, got {items:?}");
    };

    assert_eq!(note_parts(hello), ("Hello\nPureRef", NoteColor::Sand));
    assert!(close(hello.center.x - hello.width / 2.0, 50.0));
    assert!(close(hello.center.y - hello.height / 2.0, 500.0));

    let (beta_ref, beta_crop, flip_x, flip_y) = image_parts(beta);
    assert_box(beta, (400.0, 0.0), (30.0, 30.0), 0.0);
    assert_eq!((beta_crop, flip_x, flip_y), (None, true, false));

    // The child's top-left sits at (10, 20) in the mirrored frame, so its box runs leftward
    // from x = 390.
    assert_eq!(note_parts(child), ("child", NoteColor::Ink));
    assert!(close(child.center.x + child.width / 2.0, 390.0));
    assert!(close(child.center.y - child.height / 2.0, 20.0));

    let (copy_ref, copy_crop, flip_x, flip_y) = image_parts(alpha_copy);
    assert_box(alpha_copy, (5.0, 300.0), (30.0, 20.0), 0.0);
    assert_eq!(
        (copy_crop, flip_x, flip_y),
        (Some((0.25, 0.0, 0.75, 1.0)), false, false)
    );

    let (alpha_ref, alpha_crop, flip_x, flip_y) = image_parts(alpha);
    assert_box(alpha, (100.0, 50.0), (80.0, 40.0), FRAC_PI_6);
    assert_eq!((alpha_crop, flip_x, flip_y), (None, false, false));
    assert_eq!(alpha_ref, copy_ref, "a duplicate shares its original's ref");

    let canvas = library.load_canvas(report.collection.id).unwrap();
    let alpha_record = &canvas.refs[&alpha_ref];
    assert_eq!(alpha_record.name, "Alpha");
    assert_eq!(
        alpha_record.source_url.as_deref(),
        Some("https://example.com/alpha.png")
    );
    assert_eq!(library.read_blob(alpha_record.blob.hash).unwrap(), png);
    let beta_record = &canvas.refs[&beta_ref];
    assert_eq!(beta_record.name, "beta.jpg");
    assert_eq!(
        beta_record.source_url, None,
        "a file path is not a source URL"
    );
    assert_eq!(library.read_blob(beta_record.blob.hash).unwrap(), jpeg);

    let mut members: Vec<_> = library
        .list_refs(RefFilter {
            collection_id: Some(report.collection.id),
            ..RefFilter::default()
        })
        .unwrap()
        .into_iter()
        .map(|record| record.id)
        .collect();
    members.sort();
    let mut expected = vec![alpha_ref, beta_ref];
    expected.sort();
    assert_eq!(members, expected);
}

#[test]
fn a_pureref_board_imports_as_laid_out_and_survives_a_reopen() {
    let (file, png, jpeg) = fixture();
    let (dir, mut library) = open();
    let seq = library.recent_ops(0, 100).unwrap().last().unwrap().seq;

    let report = library.import_pur(&file.bytes, None).unwrap();

    assert_eq!(report.collection.name, DEFAULT_PUR_COLLECTION_NAME);
    assert_eq!(
        (
            report.images,
            report.notes,
            report.refs,
            report.skipped,
            report.used_fallback
        ),
        (3, 2, 2, 0, false)
    );
    assert_fixture_board(&library, &report, &png, &jpeg);
    let kinds: Vec<&str> = library
        .recent_ops(seq, 100)
        .unwrap()
        .iter()
        .map(|record| record.op.kind())
        .collect();
    assert_eq!(
        kinds,
        [
            "create_collection",
            "save_image",
            "save_image",
            "apply_canvas"
        ]
    );

    let before = library.load_canvas(report.collection.id).unwrap();
    drop(library);
    let library = Library::open(dir.path()).unwrap();
    assert_eq!(library.load_canvas(report.collection.id).unwrap(), before);
    assert_fixture_board(&library, &report, &png, &jpeg);
}

#[test]
fn without_its_image_table_a_board_pairs_items_and_images_in_order() {
    let (file, png, jpeg) = fixture();
    let (_dir, mut library) = open();

    let report = library
        .import_pur(&file.bytes[..file.table_at], Some("No table".to_owned()))
        .unwrap();

    assert_eq!(report.collection.name, "No table");
    assert!(!report.used_fallback);
    assert_fixture_board(&library, &report, &png, &jpeg);
}

#[test]
fn a_file_imports_into_a_collection_named_after_it() {
    let (file, png, jpeg) = fixture();
    let (dir, mut library) = open();
    let path = dir.path().join("Mood Board.pur");
    fs::write(&path, &file.bytes).unwrap();

    let report = library.import_pur_file(&path, None).unwrap();
    assert_eq!(report.collection.name, "Mood Board");
    assert_fixture_board(&library, &report, &png, &jpeg);

    let named = library
        .import_pur_file(&path, Some("Picked".to_owned()))
        .unwrap();
    assert_eq!(named.collection.name, "Picked");
}

#[test]
fn a_file_over_the_limit_is_refused_before_it_is_read() {
    let (dir, mut library) = open();
    let path = dir.path().join("huge.pur");
    File::create(&path)
        .unwrap()
        .set_len(MAX_PUR_BYTES + 1)
        .unwrap();

    let result = library.import_pur_file(&path, None);

    assert!(matches!(
        result,
        Err(CoreError::InvalidField {
            field: "pur file",
            ..
        })
    ));
    assert_eq!(collection_names(&library), [DEFAULT_COLLECTION_NAME]);
}

#[test]
fn an_unreadable_container_gives_up_its_whole_embedded_images() {
    let png = encode(ImageFormat::Png, 40, 20, 3);
    let jpeg = encode(ImageFormat::Jpeg, 30, 60, 4);
    let webp = encode(ImageFormat::WebP, 20, 20, 5);
    let gif = encode(ImageFormat::Gif, 10, 40, 6);
    // Chunks that walk from IHDR to IEND but hold no image a decoder accepts.
    let mut broken_png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    broken_png.extend([0; 17]);
    broken_png.extend(b"\0\0\0\0IEND\xae\x42\x60\x82");
    let mut blob = b"PUREREF2\0\x01\x02".to_vec();
    for part in [
        &png,
        &b"junk"[..],
        &jpeg,
        &png,
        &broken_png,
        &png[..20],
        &webp,
        &gif,
    ] {
        blob.extend(part);
        blob.extend([0x13, 0x37]);
    }
    let (_dir, mut library) = open();

    let report = library.import_pur(&blob, None).unwrap();

    assert!(report.used_fallback);
    assert_eq!(
        (report.images, report.notes, report.refs, report.skipped),
        (4, 0, 4, 1)
    );
    // Fit to a 400-unit long edge, in rows of two from the origin, 40 apart.
    let items = stacked(&library, &report);
    let boxes: Vec<_> = items
        .iter()
        .map(|item| (item.center.x, item.center.y, item.width, item.height))
        .collect();
    let expected = [
        (200.0, 100.0, 400.0, 200.0),
        (540.0, 200.0, 200.0, 400.0),
        (200.0, 640.0, 400.0, 400.0),
        (490.0, 640.0, 100.0, 400.0),
    ];
    let near = |a: &(f64, f64, f64, f64), b: &(f64, f64, f64, f64)| {
        close(a.0, b.0) && close(a.1, b.1) && close(a.2, b.2) && close(a.3, b.3)
    };
    assert!(
        boxes.len() == expected.len() && boxes.iter().zip(&expected).all(|(a, b)| near(a, b)),
        "{boxes:?}"
    );
    let canvas = library.load_canvas(report.collection.id).unwrap();
    let blobs: Vec<Vec<u8>> = items
        .iter()
        .map(|item| {
            let hash = canvas.refs[&image_parts(item).0].blob.hash;
            library.read_blob(hash).unwrap()
        })
        .collect();
    assert_eq!(blobs, [png, jpeg, webp, gif]);
}

#[test]
fn an_image_whose_pixels_do_not_decode_is_skipped_and_not_saved() {
    let intact = encode(ImageFormat::Png, 40, 20, 1);
    let damaged = damage_pixels(encode(ImageFormat::Png, 40, 20, 2));
    let image_item = |id: u32| pur::ImageItem {
        id,
        head: pur::Head::Named(None, None),
        transform: [1.0, 0.0, 0.0, 1.0, 100.0 * f64::from(id), 0.0],
        z: f64::from(id),
        pixmap: (40.0, 20.0),
        crop: [(-20.0, -10.0), (20.0, 10.0)],
        children: vec![],
    };
    let board = pur::file(
        2,
        &[damaged.clone(), intact.clone()],
        |at| {
            let mut items = image_item(0).write(at);
            items.extend(image_item(1).write(at + items.len()));
            items
        },
        &[(0, 0), (1, 1)],
    );
    let mut container = b"PUREREF2\0".to_vec();
    container.extend(&damaged);
    container.extend(&intact);

    for (bytes, used_fallback) in [(board.bytes, false), (container, true)] {
        let (_dir, mut library) = open();

        let report = library.import_pur(&bytes, None).unwrap();

        assert_eq!(
            (
                report.images,
                report.refs,
                report.skipped,
                report.used_fallback
            ),
            (1, 1, 1, used_fallback)
        );
        let refs = library.list_refs(RefFilter::default()).unwrap();
        let blobs: Vec<Vec<u8>> = refs
            .iter()
            .map(|record| library.read_blob(record.blob.hash).unwrap())
            .collect();
        assert_eq!(blobs, [intact.as_slice()], "fallback: {used_fallback}");
        let shown = stacked(&library, &report);
        assert_eq!(shown.len(), 1);
        assert_eq!(image_parts(&shown[0]).0, refs[0].id);
    }
}

#[test]
fn a_backwards_or_overlong_item_address_falls_back_without_hanging() {
    let (file, png, jpeg) = fixture();
    let first_item = 224 + png.len() + jpeg.len() + 4;
    for address in [0u64, first_item as u64, u64::MAX] {
        let mut bytes = file.bytes.clone();
        bytes[first_item..first_item + 8].copy_from_slice(&address.to_be_bytes());
        let (_dir, mut library) = open();

        let report = library.import_pur(&bytes, None).unwrap();

        assert!(report.used_fallback, "address {address}");
        assert_eq!((report.images, report.refs, report.notes), (2, 2, 0));
    }
}

#[test]
fn a_file_with_nothing_to_show_fails_and_leaves_no_collection() {
    let (file, png, _) = fixture();
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("garbage", b"definitely not a board".repeat(50)),
        ("cut in the header", file.bytes[..100].to_vec()),
        (
            "cut in the first image",
            file.bytes[..224 + png.len() / 2].to_vec(),
        ),
    ];
    for (case, bytes) in cases {
        let (_dir, mut library) = open();
        let ops = library.recent_ops(0, 100).unwrap().len();

        let result = library.import_pur(&bytes, Some("Never".to_owned()));

        assert!(
            matches!(
                result,
                Err(CoreError::InvalidField {
                    field: "pur file",
                    ..
                })
            ),
            "{case}: {result:?}"
        );
        assert_eq!(
            collection_names(&library),
            [DEFAULT_COLLECTION_NAME],
            "{case}"
        );
        assert!(
            library.list_refs(RefFilter::default()).unwrap().is_empty(),
            "{case}"
        );
        assert_eq!(library.recent_ops(0, 100).unwrap().len(), ops, "{case}");
    }
}

#[test]
fn a_failed_import_writes_nothing() {
    let (file, ..) = fixture();
    let (_dir, mut library) = open();
    let ops = library.recent_ops(0, 100).unwrap().len();

    let result = library.import_pur(&file.bytes, Some("   ".to_owned()));

    assert!(matches!(
        result,
        Err(CoreError::InvalidField {
            field: "collection name",
            ..
        })
    ));
    assert_eq!(collection_names(&library), [DEFAULT_COLLECTION_NAME]);
    assert!(library.list_refs(RefFilter::default()).unwrap().is_empty());
    assert_eq!(library.recent_ops(0, 100).unwrap().len(), ops);
    assert!(
        library
            .recent_ops(0, 100)
            .unwrap()
            .iter()
            .all(|record| !matches!(record.op, Op::SaveImage { .. }))
    );
}
