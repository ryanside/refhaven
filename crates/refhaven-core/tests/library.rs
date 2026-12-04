use std::collections::HashSet;
use std::fs;
use std::io::Cursor;

use image::{ImageFormat, Rgba, RgbaImage};
use refhaven_core::{
    BlobHash, Camera, CanvasItem, CanvasItemKind, CanvasOp, CollectionId, Command, CommandOutcome,
    CoreError, DEFAULT_COLLECTION_NAME, Entity, ImageMime, ItemId, Library, MAX_IMAGE_BYTES,
    NormalizedRect, NoteColor, Op, PlacedItem, Radians, RefFilter, RefId, RefRecord, WorldPt,
};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn encode(format: ImageFormat, width: u32, height: u32, seed: u8) -> Vec<u8> {
    let image = RgbaImage::from_fn(width, height, |x, y| Rgba([seed, x as u8, y as u8, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn png(seed: u8) -> Vec<u8> {
    encode(ImageFormat::Png, 8, 6, seed)
}

fn open() -> (TempDir, Library) {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    (dir, library)
}

fn save_image(library: &mut Library, bytes: Vec<u8>, name: &str) -> (RefRecord, bool) {
    save(library, bytes, name, None).0
}

fn save(
    library: &mut Library,
    bytes: Vec<u8>,
    name: &str,
    collection_id: Option<CollectionId>,
) -> ((RefRecord, bool), Option<PlacedItem>) {
    let outcome = library
        .apply(Command::SaveImage {
            bytes,
            name: name.to_owned(),
            note: None,
            source_url: None,
            collection_id,
        })
        .unwrap();
    let CommandOutcome::ImageSaved {
        record,
        deduplicated,
        placed,
    } = outcome
    else {
        panic!("expected ImageSaved, got {outcome:?}");
    };
    ((record, deduplicated), placed)
}

fn create_collection(library: &mut Library, name: &str) -> CollectionId {
    match library
        .apply(Command::CreateCollection {
            name: name.to_owned(),
        })
        .unwrap()
    {
        CommandOutcome::Collection(record) => record.id,
        other => panic!("expected Collection, got {other:?}"),
    }
}

fn image_item(ref_id: RefId, x: f64, z: &str) -> CanvasItem {
    CanvasItem {
        id: ItemId::new(),
        parent: None,
        center: WorldPt::new(x, 20.0),
        width: 160.0,
        height: 120.0,
        rotation: Radians::from_degrees(15.0),
        z: z.to_owned(),
        kind: CanvasItemKind::Image {
            ref_id,
            crop: Some(NormalizedRect::new(0.1, 0.2, 0.5, 0.5).unwrap()),
            flip_x: true,
            flip_y: false,
            grayscale: true,
            opacity: 0.75,
        },
    }
}

fn note_item(text: &str, z: &str) -> CanvasItem {
    CanvasItem {
        id: ItemId::new(),
        parent: None,
        center: WorldPt::new(-300.0, 0.0),
        width: 200.0,
        height: 100.0,
        rotation: Radians::ZERO,
        z: z.to_owned(),
        kind: CanvasItemKind::Note {
            text: text.to_owned(),
            color: NoteColor::Sage,
        },
    }
}

fn apply_canvas(library: &mut Library, collection_id: CollectionId, ops: Vec<CanvasOp>) {
    library
        .apply(Command::ApplyCanvas { collection_id, ops })
        .unwrap();
}

fn ids(records: &[RefRecord]) -> Vec<RefId> {
    records.iter().map(|record| record.id).collect()
}

fn search(library: &Library, query: &str) -> Vec<RefId> {
    ids(&library
        .list_refs(RefFilter {
            query: Some(query.to_owned()),
            ..RefFilter::default()
        })
        .unwrap())
}

fn in_collection(library: &Library, collection_id: CollectionId) -> Vec<RefId> {
    ids(&library
        .list_refs(RefFilter {
            collection_id: Some(collection_id),
            ..RefFilter::default()
        })
        .unwrap())
}

fn op_count(library: &Library) -> usize {
    library.recent_ops(0, usize::MAX).unwrap().len()
}

fn files_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// Makes every later insert into `table` that `condition` holds for fail, as a write the
/// database cannot finish does.
fn refuse_inserts(dir: &std::path::Path, table: &str, condition: &str) {
    rusqlite::Connection::open(dir.join("library.sqlite3"))
        .unwrap()
        .execute_batch(&format!(
            "CREATE TRIGGER refuse_{table} BEFORE INSERT ON {table} WHEN {condition}
             BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .unwrap();
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|&value| value.to_owned()).collect()
}

#[test]
fn saving_the_same_bytes_twice_stores_one_byte_exact_blob() {
    let (dir, mut library) = open();
    let bytes = png(1);
    let expected_hash = BlobHash::from_bytes(Sha256::digest(&bytes).into());

    let (first, first_deduplicated) = save_image(&mut library, bytes.clone(), "first");
    let (second, second_deduplicated) = save_image(&mut library, bytes.clone(), "second");

    assert!(!first_deduplicated);
    assert!(second_deduplicated);
    assert_ne!(first.id, second.id);
    assert_eq!(first.blob.hash, expected_hash);
    assert_eq!(second.blob.hash, expected_hash);
    assert_eq!(
        (first.blob.mime, first.blob.width, first.blob.height),
        (ImageMime::Png, 8, 6)
    );
    assert_eq!(first.blob.byte_size as usize, bytes.len());

    let hex = expected_hash.to_hex();
    let expected_path = dir.path().join("blobs").join(&hex[..2]).join(&hex);
    assert_eq!(first.blob_path, expected_path);
    assert_eq!(library.blob_path(expected_hash), expected_path);
    assert_eq!(fs::read(&expected_path).unwrap(), bytes);
    assert_eq!(library.read_blob(expected_hash).unwrap(), bytes);
    assert_eq!(files_under(&dir.path().join("blobs")), vec![expected_path]);
}

#[test]
fn every_supported_format_is_accepted_with_its_mime_and_size() {
    let (_dir, mut library) = open();
    for (format, mime) in [
        (ImageFormat::Png, ImageMime::Png),
        (ImageFormat::Jpeg, ImageMime::Jpeg),
        (ImageFormat::WebP, ImageMime::Webp),
        (ImageFormat::Gif, ImageMime::Gif),
    ] {
        let bytes = if format == ImageFormat::Jpeg {
            let mut out = Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(RgbaImage::new(30, 20))
                .to_rgb8()
                .write_to(&mut out, format)
                .unwrap();
            out.into_inner()
        } else {
            encode(format, 30, 20, 7)
        };
        let (record, _) = save_image(&mut library, bytes.clone(), "format");
        assert_eq!(
            (record.blob.mime, record.blob.width, record.blob.height),
            (mime, 30, 20),
            "{format:?}"
        );
        assert_eq!(library.read_blob(record.blob.hash).unwrap(), bytes);
    }
}

#[test]
fn invalid_and_oversized_images_are_rejected_without_side_effects() {
    let (dir, mut library) = open();
    let ops_before = op_count(&library);
    let mut oversized = png(2);
    oversized.resize(MAX_IMAGE_BYTES + 1, 0);
    let mut bmp = b"BM".to_vec();
    bmp.resize(64, 0);
    let mut truncated_png = png(3);
    truncated_png.truncate(20);

    let attempts = [
        (b"definitely not an image".to_vec(), "garbage"),
        (Vec::new(), "empty"),
        (bmp, "unsupported format"),
        (truncated_png, "truncated header"),
        (oversized, "oversized"),
    ];
    for (bytes, label) in attempts {
        let error = library
            .apply(Command::SaveImage {
                bytes,
                name: label.to_owned(),
                note: None,
                source_url: None,
                collection_id: None,
            })
            .unwrap_err();
        match label {
            "oversized" => assert!(
                matches!(error, CoreError::ImageTooLarge { max_bytes, .. } if max_bytes == MAX_IMAGE_BYTES),
                "{label}: {error:?}"
            ),
            _ => assert!(
                matches!(error, CoreError::InvalidImage(_)),
                "{label}: {error:?}"
            ),
        }
    }

    let invalid_name = library.apply(Command::SaveImage {
        bytes: png(4),
        name: "   ".to_owned(),
        note: None,
        source_url: None,
        collection_id: None,
    });
    assert!(matches!(
        invalid_name,
        Err(CoreError::InvalidField { field: "name", .. })
    ));

    assert!(library.list_refs(RefFilter::default()).unwrap().is_empty());
    assert_eq!(op_count(&library), ops_before);
    assert!(files_under(&dir.path().join("blobs")).is_empty());
}

#[test]
fn a_write_that_fails_after_storing_a_blob_deletes_only_the_blob_it_stored() {
    let (dir, mut library) = open();
    let (kept, _) = save_image(&mut library, png(1), "kept");
    let inbox = library.ensure_default_collection().unwrap().id;
    let ops_before = op_count(&library);
    // An image is placed on a board only after its blob is on disk.
    refuse_inserts(dir.path(), "canvas_items", "TRUE");

    for (bytes, label) in [(png(2), "new bytes"), (png(1), "bytes already stored")] {
        let saved = library.apply(Command::SaveImage {
            bytes,
            name: label.to_owned(),
            note: None,
            source_url: None,
            collection_id: Some(inbox),
        });
        assert!(
            matches!(saved, Err(CoreError::Sqlite(_))),
            "{label}: {saved:?}"
        );
    }
    // Bytes that are no board are recovered as one embedded image.
    let imported = library.import_pur(&png(3), None);
    assert!(
        matches!(imported, Err(CoreError::Sqlite(_))),
        "{imported:?}"
    );

    assert_eq!(op_count(&library), ops_before);
    assert_eq!(
        files_under(&dir.path().join("blobs")),
        vec![kept.blob_path.clone()]
    );
    assert_eq!(library.read_blob(kept.blob.hash).unwrap(), png(1));
}

#[test]
fn a_missing_blob_file_reads_as_blob_missing() {
    let (_dir, mut library) = open();
    let (record, _) = save_image(&mut library, png(5), "gone");
    fs::remove_file(&record.blob_path).unwrap();
    assert!(matches!(
        library.read_blob(record.blob.hash),
        Err(CoreError::BlobMissing(hash)) if hash == record.blob.hash
    ));

    let (again, deduplicated) = save_image(&mut library, png(5), "restored");
    assert!(deduplicated);
    assert_eq!(library.read_blob(again.blob.hash).unwrap(), png(5));
}

#[test]
fn collections_can_be_created_renamed_moved_and_deleted() {
    let (dir, mut library) = open();
    let inbox = library.list_collections().unwrap();
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].name, DEFAULT_COLLECTION_NAME);
    assert_eq!(inbox[0].camera, Camera::default());

    let moodboard = create_collection(&mut library, "  Moodboard  ");
    let renamed = library
        .apply(Command::RenameCollection {
            id: moodboard,
            name: "Lighting".to_owned(),
        })
        .unwrap();
    let CommandOutcome::Collection(renamed) = renamed else {
        panic!("expected Collection");
    };
    assert_eq!(renamed.name, "Lighting");

    let camera = Camera {
        origin: WorldPt::new(-120.5, 64.25),
        zoom: 2.5,
    };
    library
        .apply(Command::SaveCamera {
            collection_id: moodboard,
            camera,
        })
        .unwrap();
    assert_eq!(library.get_collection(moodboard).unwrap().camera, camera);
    assert_eq!(
        library.load_canvas(moodboard).unwrap().collection.camera,
        camera
    );

    let names: Vec<String> = library
        .list_collections()
        .unwrap()
        .into_iter()
        .map(|collection| collection.name)
        .collect();
    assert_eq!(names, [DEFAULT_COLLECTION_NAME, "Lighting"]);

    for bad_name in ["", "   ", &"x".repeat(256)] {
        let error = library
            .apply(Command::RenameCollection {
                id: moodboard,
                name: bad_name.to_owned(),
            })
            .unwrap_err();
        assert!(matches!(
            error,
            CoreError::InvalidField {
                field: "collection name",
                ..
            }
        ));
    }
    let bad_camera = library.apply(Command::SaveCamera {
        collection_id: moodboard,
        camera: Camera {
            origin: WorldPt::ZERO,
            zoom: 0.0,
        },
    });
    assert!(matches!(
        bad_camera,
        Err(CoreError::InvalidField {
            field: "camera",
            ..
        })
    ));

    drop(library);
    let mut library = Library::open(dir.path()).unwrap();
    assert_eq!(library.get_collection(moodboard).unwrap().camera, camera);
    assert_eq!(library.list_collections().unwrap().len(), 2);

    library
        .apply(Command::DeleteCollection { id: moodboard })
        .unwrap();
    assert!(matches!(
        library.get_collection(moodboard),
        Err(CoreError::NotFound(Entity::Collection(id))) if id == moodboard
    ));
    for command in [
        Command::DeleteCollection { id: moodboard },
        Command::RenameCollection {
            id: moodboard,
            name: "x".to_owned(),
        },
        Command::SaveCamera {
            collection_id: moodboard,
            camera,
        },
        Command::ApplyCanvas {
            collection_id: moodboard,
            ops: Vec::new(),
        },
    ] {
        assert!(matches!(
            library.apply(command),
            Err(CoreError::NotFound(Entity::Collection(_)))
        ));
    }
}

#[test]
fn the_default_collection_comes_back_when_every_collection_is_deleted() {
    let (dir, mut library) = open();
    let inbox = library.ensure_default_collection().unwrap();
    library
        .apply(Command::DeleteCollection { id: inbox.id })
        .unwrap();
    assert!(library.list_collections().unwrap().is_empty());

    drop(library);
    let library = Library::open(dir.path()).unwrap();
    let collections = library.list_collections().unwrap();
    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0].name, DEFAULT_COLLECTION_NAME);
    assert_ne!(collections[0].id, inbox.id);
}

#[test]
fn canvas_items_round_trip_and_drive_collection_membership() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let other_board = create_collection(&mut library, "Other");
    let (photo, _) = save_image(&mut library, png(10), "photo");
    let (sketch, _) = save_image(&mut library, png(11), "sketch");
    assert!(in_collection(&library, board).is_empty());

    let photo_item = image_item(photo.id, 0.0, "a1");
    let photo_copy = image_item(photo.id, 400.0, "a2");
    let note = note_item("palette ideas", "a0");
    apply_canvas(
        &mut library,
        board,
        vec![
            CanvasOp::Upsert(photo_item.clone()),
            CanvasOp::Upsert(photo_copy.clone()),
            CanvasOp::Upsert(note.clone()),
        ],
    );

    let snapshot = library.load_canvas(board).unwrap();
    assert_eq!(snapshot.collection.name, "Board");
    assert_eq!(
        snapshot.items,
        vec![note.clone(), photo_item.clone(), photo_copy.clone()]
    );
    assert_eq!(snapshot.refs.len(), 1);
    let shown = &snapshot.refs[&photo.id];
    assert_eq!(shown.blob_path, photo.blob_path);
    assert_eq!((shown.blob.width, shown.blob.height), (8, 6));
    assert_eq!(in_collection(&library, board), vec![photo.id]);
    assert_eq!(library.get_ref(photo.id).unwrap().collections[0].id, board);

    let mut moved = photo_item.clone();
    moved.center = WorldPt::new(-50.0, 75.0);
    moved.kind = CanvasItemKind::Image {
        ref_id: sketch.id,
        crop: None,
        flip_x: false,
        flip_y: true,
        grayscale: false,
        opacity: 1.0,
    };
    apply_canvas(&mut library, board, vec![CanvasOp::Upsert(moved.clone())]);
    let mut members = in_collection(&library, board);
    members.sort();
    let mut expected = vec![photo.id, sketch.id];
    expected.sort();
    assert_eq!(members, expected, "the copy keeps the photo a member");

    apply_canvas(&mut library, board, vec![CanvasOp::Remove(photo_copy.id)]);
    assert_eq!(in_collection(&library, board), vec![sketch.id]);
    assert!(library.get_ref(photo.id).unwrap().collections.is_empty());

    apply_canvas(
        &mut library,
        board,
        vec![CanvasOp::Remove(moved.id), CanvasOp::Remove(moved.id)],
    );
    assert!(in_collection(&library, board).is_empty());
    assert_eq!(
        library.load_canvas(board).unwrap().items,
        vec![note.clone()]
    );

    let stolen = library.apply(Command::ApplyCanvas {
        collection_id: other_board,
        ops: vec![CanvasOp::Upsert(note.clone())],
    });
    assert!(matches!(
        stolen,
        Err(CoreError::InvalidField {
            field: "canvas item",
            ..
        })
    ));
    apply_canvas(&mut library, other_board, vec![CanvasOp::Remove(note.id)]);
    assert_eq!(library.load_canvas(board).unwrap().items, vec![note]);

    let unknown_ref = RefId::new();
    let missing = library.apply(Command::ApplyCanvas {
        collection_id: board,
        ops: vec![CanvasOp::Upsert(image_item(unknown_ref, 0.0, "a5"))],
    });
    assert!(matches!(
        missing,
        Err(CoreError::NotFound(Entity::Ref(id))) if id == unknown_ref
    ));

    let mut bad_z = image_item(photo.id, 0.0, "a5");
    bad_z.z = "not a key!".to_owned();
    let mut bad_size = image_item(photo.id, 0.0, "a5");
    bad_size.width = 0.0;
    for (item, field) in [(bad_z, "z"), (bad_size, "canvas item")] {
        let error = library
            .apply(Command::ApplyCanvas {
                collection_id: board,
                ops: vec![CanvasOp::Upsert(item)],
            })
            .unwrap_err();
        assert!(
            matches!(error, CoreError::InvalidField { field: f, .. } if f == field),
            "{error:?}"
        );
    }
}

#[test]
fn a_failed_canvas_batch_changes_nothing() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let (photo, _) = save_image(&mut library, png(12), "photo");
    let ops_before = op_count(&library);

    let result = library.apply(Command::ApplyCanvas {
        collection_id: board,
        ops: vec![
            CanvasOp::Upsert(image_item(photo.id, 0.0, "a0")),
            CanvasOp::Upsert(image_item(RefId::new(), 0.0, "a1")),
        ],
    });

    assert!(matches!(result, Err(CoreError::NotFound(Entity::Ref(_)))));
    assert!(library.load_canvas(board).unwrap().items.is_empty());
    assert!(in_collection(&library, board).is_empty());
    assert_eq!(op_count(&library), ops_before);
}

#[test]
fn invalid_crops_are_rejected_and_the_board_stays_readable() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let (photo, _) = save_image(&mut library, png(13), "photo");
    let kept = image_item(photo.id, 0.0, "a0");
    apply_canvas(&mut library, board, vec![CanvasOp::Upsert(kept.clone())]);
    let ops_before = op_count(&library);

    let rect = |x, y, w, h| NormalizedRect { x, y, w, h };
    for crop in [
        rect(f32::NAN, 0.0, 0.5, 0.5),
        rect(0.0, 0.0, f32::INFINITY, 0.5),
        rect(-0.1, 0.0, 0.5, 0.5),
        rect(0.0, 0.0, 0.0, 0.5),
        rect(0.6, 0.0, 0.5, 0.5),
        rect(0.0, 0.7, 0.5, 0.5),
    ] {
        let mut item = image_item(photo.id, 400.0, "a1");
        if let CanvasItemKind::Image { crop: slot, .. } = &mut item.kind {
            *slot = Some(crop);
        }
        let result = library.apply(Command::ApplyCanvas {
            collection_id: board,
            ops: vec![CanvasOp::Upsert(item)],
        });
        assert!(
            matches!(result, Err(CoreError::InvalidField { field: "crop", .. })),
            "{crop:?} gave {result:?}"
        );
        assert_eq!(
            library.load_canvas(board).unwrap().items,
            vec![kept.clone()]
        );
    }
    assert_eq!(op_count(&library), ops_before);
}

#[test]
fn saving_into_a_collection_places_the_image_beside_the_board() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let ((first, _), first_placed) = save(
        &mut library,
        encode(ImageFormat::Png, 800, 400, 1),
        "wide",
        Some(board),
    );
    let ((second, _), second_placed) = save(
        &mut library,
        encode(ImageFormat::Png, 100, 200, 2),
        "tall",
        Some(board),
    );

    let first_placed = first_placed.unwrap();
    let second_placed = second_placed.unwrap();
    assert_eq!(first_placed.collection_id, board);
    assert_eq!(
        (first_placed.item.width, first_placed.item.height),
        (400.0, 200.0)
    );
    assert_eq!(
        (second_placed.item.width, second_placed.item.height),
        (200.0, 400.0)
    );
    let first_right = first_placed.item.center.x + first_placed.item.width / 2.0;
    let second_left = second_placed.item.center.x - second_placed.item.width / 2.0;
    assert!(
        second_left > first_right,
        "the second image clears the first"
    );
    assert!(second_placed.item.z > first_placed.item.z);

    let snapshot = library.load_canvas(board).unwrap();
    assert_eq!(snapshot.items, vec![first_placed.item, second_placed.item]);
    let mut members = in_collection(&library, board);
    members.sort();
    let mut expected = vec![first.id, second.id];
    expected.sort();
    assert_eq!(members, expected);

    let missing = CollectionId::new();
    let result = library.apply(Command::SaveImage {
        bytes: png(3),
        name: "lost".to_owned(),
        note: None,
        source_url: None,
        collection_id: Some(missing),
    });
    assert!(matches!(
        result,
        Err(CoreError::NotFound(Entity::Collection(id))) if id == missing
    ));
}

#[test]
fn trashing_hides_a_ref_everywhere_and_restoring_puts_it_back_in_place() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let (photo, _) = save_image(&mut library, png(20), "photo");
    let (kept, _) = save_image(&mut library, png(21), "kept");
    let photo_item = image_item(photo.id, 10.0, "a0");
    let kept_item = image_item(kept.id, 500.0, "a1");
    apply_canvas(
        &mut library,
        board,
        vec![
            CanvasOp::Upsert(photo_item.clone()),
            CanvasOp::Upsert(kept_item.clone()),
        ],
    );

    let trashed = library.apply(Command::TrashRef { id: photo.id }).unwrap();
    let CommandOutcome::Ref(trashed) = trashed else {
        panic!("expected Ref");
    };
    let deleted_at = trashed
        .deleted_at_ms
        .expect("trashed ref has a deletion time");
    let again = library.apply(Command::TrashRef { id: photo.id }).unwrap();
    assert!(
        matches!(again, CommandOutcome::Ref(record) if record.deleted_at_ms == Some(deleted_at))
    );

    let snapshot = library.load_canvas(board).unwrap();
    assert_eq!(snapshot.items, vec![kept_item.clone()]);
    assert!(!snapshot.refs.contains_key(&photo.id));
    assert_eq!(in_collection(&library, board), vec![kept.id]);
    assert_eq!(
        ids(&library.list_refs(RefFilter::default()).unwrap()),
        vec![kept.id]
    );
    assert!(search(&library, "photo").is_empty());
    let with_trash = library
        .list_refs(RefFilter {
            include_trashed: true,
            ..RefFilter::default()
        })
        .unwrap();
    assert_eq!(ids(&with_trash), vec![kept.id, photo.id]);
    assert_eq!(with_trash[1].deleted_at_ms, Some(deleted_at));
    assert_eq!(library.get_ref(photo.id).unwrap().collections[0].id, board);

    library.apply(Command::RestoreRef { id: photo.id }).unwrap();
    let snapshot = library.load_canvas(board).unwrap();
    assert_eq!(snapshot.items, vec![photo_item, kept_item]);
    assert!(snapshot.refs.contains_key(&photo.id));
    assert_eq!(
        library.get_ref(photo.id).unwrap().record.deleted_at_ms,
        None
    );
    assert_eq!(search(&library, "photo"), vec![photo.id]);

    let missing = RefId::new();
    for command in [
        Command::TrashRef { id: missing },
        Command::RestoreRef { id: missing },
    ] {
        assert!(matches!(
            library.apply(command),
            Err(CoreError::NotFound(Entity::Ref(id))) if id == missing
        ));
    }
}

#[test]
fn tags_normalize_and_feed_search_and_filters() {
    let (_dir, mut library) = open();
    let (sunset, _) = save_image(&mut library, png(30), "Beach sunset");
    let (forest, _) = save_image(&mut library, png(31), "Forest path");

    let added = library
        .apply(Command::AddTag {
            ref_id: sunset.id,
            tag: "  Golden \t  HOUR ".to_owned(),
        })
        .unwrap();
    assert_eq!(
        added,
        CommandOutcome::Tags {
            ref_id: sunset.id,
            tags: vec!["golden hour".to_owned()]
        }
    );
    library
        .apply(Command::AddTag {
            ref_id: sunset.id,
            tag: "golden hour".to_owned(),
        })
        .unwrap();
    library
        .apply(Command::AddTag {
            ref_id: forest.id,
            tag: "Moody".to_owned(),
        })
        .unwrap();
    assert_eq!(library.get_ref(sunset.id).unwrap().tags, ["golden hour"]);

    for bad in ["", "   ", &"x".repeat(51)] {
        let error = library
            .apply(Command::AddTag {
                ref_id: sunset.id,
                tag: bad.to_owned(),
            })
            .unwrap_err();
        assert!(matches!(
            error,
            CoreError::InvalidField { field: "tag", .. }
        ));
    }
    assert!(matches!(
        library.apply(Command::AddTag {
            ref_id: RefId::new(),
            tag: "orphan".to_owned()
        }),
        Err(CoreError::NotFound(Entity::Ref(_)))
    ));

    assert_eq!(search(&library, "gold"), vec![sunset.id]);
    assert_eq!(search(&library, "HOUR beach"), vec![sunset.id]);
    assert_eq!(search(&library, "moo"), vec![forest.id]);
    assert_eq!(search(&library, "for"), vec![forest.id]);
    assert!(search(&library, "golden forest").is_empty());
    assert_eq!(
        search(&library, "   ").len(),
        2,
        "blank text does not filter"
    );
    for hostile in ["\"", "sun\"set", "NEAR(", "a OR", "*", "-beach", "^"] {
        library
            .list_refs(RefFilter {
                query: Some(hostile.to_owned()),
                ..RefFilter::default()
            })
            .unwrap_or_else(|error| panic!("{hostile:?} failed: {error:?}"));
    }

    let tagged = library
        .list_refs(RefFilter {
            tag: Some(" GOLDEN  hour".to_owned()),
            ..RefFilter::default()
        })
        .unwrap();
    assert_eq!(ids(&tagged), vec![sunset.id]);

    let removed = library
        .apply(Command::RemoveTag {
            ref_id: sunset.id,
            tag: "Golden Hour".to_owned(),
        })
        .unwrap();
    assert_eq!(
        removed,
        CommandOutcome::Tags {
            ref_id: sunset.id,
            tags: Vec::new()
        }
    );
    assert!(search(&library, "golden").is_empty());
    assert_eq!(search(&library, "sunset"), vec![sunset.id]);
}

#[test]
fn an_image_saved_with_tags_is_written_and_logged_in_one_write() {
    let (_dir, mut library) = open();
    let inbox = library.ensure_default_collection().unwrap().id;
    let seq = library.recent_ops(0, 100).unwrap().last().unwrap().seq;

    let saved = library
        .save_image_with_tags(
            &png(1),
            "sunset",
            Some("warm".to_owned()),
            Some("https://example.com/sunset"),
            Some(inbox),
            &strings(&["Golden  Hour", "dusk"]),
        )
        .unwrap();

    assert!(!saved.deduplicated);
    let detail = library.get_ref(saved.record.id).unwrap();
    assert_eq!(detail.record, saved.record);
    assert_eq!(detail.record.note.as_deref(), Some("warm"));
    assert_eq!(detail.tags, ["dusk", "golden hour"]);
    let placed = saved.placed.expect("placed on the board");
    assert_eq!(placed.collection_id, inbox);
    assert_eq!(library.load_canvas(inbox).unwrap().items, [placed.item]);
    let kinds: Vec<&str> = library
        .recent_ops(seq, 100)
        .unwrap()
        .iter()
        .map(|record| record.op.kind())
        .collect();
    assert_eq!(kinds, ["save_image", "add_tag", "add_tag"]);
}

#[test]
fn a_failed_second_tag_rolls_back_the_image_its_board_item_and_the_first_tag() {
    let (dir, mut library) = open();
    let inbox = library.ensure_default_collection().unwrap().id;
    let ops_before = op_count(&library);
    refuse_inserts(dir.path(), "tags", "NEW.name = 'unwritable'");

    let refused = library.save_image_with_tags(
        &png(1),
        "refused",
        None,
        None,
        Some(inbox),
        &strings(&["dusk", "   "]),
    );
    assert!(
        matches!(refused, Err(CoreError::InvalidField { field: "tag", .. })),
        "{refused:?}"
    );
    let failed = library.save_image_with_tags(
        &png(2),
        "failed",
        None,
        None,
        Some(inbox),
        &strings(&["dusk", "unwritable"]),
    );
    assert!(matches!(failed, Err(CoreError::Sqlite(_))), "{failed:?}");

    let everything = RefFilter {
        include_trashed: true,
        ..RefFilter::default()
    };
    assert!(library.list_refs(everything).unwrap().is_empty());
    assert!(library.load_canvas(inbox).unwrap().items.is_empty());
    assert!(library.list_ref_tags().unwrap().is_empty());
    assert_eq!(op_count(&library), ops_before);
    assert!(files_under(&dir.path().join("blobs")).is_empty());
}

#[test]
fn commands_applied_together_all_apply_or_none_does() {
    let (_dir, mut library) = open();
    let (record, _) = save_image(&mut library, png(1), "tagged");
    let ref_id = record.id;
    let add = |tag: &str| Command::AddTag {
        ref_id,
        tag: tag.to_owned(),
    };
    let remove = |tag: &str| Command::RemoveTag {
        ref_id,
        tag: tag.to_owned(),
    };

    let outcomes = library.apply_all(vec![add("dusk"), add("sky")]).unwrap();
    assert_eq!(
        outcomes,
        [
            CommandOutcome::Tags {
                ref_id,
                tags: strings(&["dusk"])
            },
            CommandOutcome::Tags {
                ref_id,
                tags: strings(&["dusk", "sky"])
            },
        ]
    );
    let ops_before = op_count(&library);

    for commands in [
        vec![add("dawn"), add("   ")],
        vec![remove("dusk"), remove("   ")],
        vec![remove("sky"), Command::TrashRef { id: RefId::new() }],
    ] {
        assert!(library.apply_all(commands).is_err());
        assert_eq!(library.get_ref(ref_id).unwrap().tags, ["dusk", "sky"]);
        assert_eq!(op_count(&library), ops_before);
    }
}

#[test]
fn listing_ref_tags_pairs_every_tag_with_its_refs_in_tag_order() {
    let (_dir, mut library) = open();
    assert_eq!(library.list_ref_tags().unwrap(), []);
    let (sunset, _) = save_image(&mut library, png(40), "Beach sunset");
    let (forest, _) = save_image(&mut library, png(41), "Forest path");
    for (ref_id, tag) in [
        (sunset.id, "warm"),
        (forest.id, "moody"),
        (forest.id, "warm"),
    ] {
        library
            .apply(Command::AddTag {
                ref_id,
                tag: tag.to_owned(),
            })
            .unwrap();
    }
    library.apply(Command::TrashRef { id: forest.id }).unwrap();

    let mut warm = [sunset.id, forest.id];
    warm.sort();
    assert_eq!(
        library.list_ref_tags().unwrap(),
        [
            (forest.id, "moody".to_owned()),
            (warm[0], "warm".to_owned()),
            (warm[1], "warm".to_owned()),
        ],
        "a trashed ref keeps its tags"
    );

    library
        .apply(Command::RemoveTag {
            ref_id: forest.id,
            tag: "warm".to_owned(),
        })
        .unwrap();
    assert_eq!(
        library.list_ref_tags().unwrap(),
        [
            (forest.id, "moody".to_owned()),
            (sunset.id, "warm".to_owned()),
        ]
    );
}

#[test]
fn updating_a_ref_validates_fields_and_reindexes_search() {
    let (_dir, mut library) = open();
    let (photo, _) = save_image(&mut library, png(40), "untitled");

    let updated = library
        .apply(Command::UpdateRef {
            id: photo.id,
            name: Some("  Harbor at dusk ".to_owned()),
            note: Some(Some("  fishing boats, long exposure ".to_owned())),
            source_url: Some(Some("https://photos.example.com/harbor".to_owned())),
        })
        .unwrap();
    let CommandOutcome::Ref(updated) = updated else {
        panic!("expected Ref");
    };
    assert_eq!(updated.name, "Harbor at dusk");
    assert_eq!(
        updated.note.as_deref(),
        Some("fishing boats, long exposure")
    );
    assert_eq!(
        updated.source_url.as_deref(),
        Some("https://photos.example.com/harbor")
    );
    assert!(updated.updated_at_ms >= photo.updated_at_ms);
    assert!(search(&library, "untitled").is_empty());
    assert_eq!(search(&library, "harb"), vec![photo.id]);
    assert_eq!(search(&library, "exposure"), vec![photo.id]);
    assert_eq!(search(&library, "photos.example"), vec![photo.id]);

    let cleared = library
        .apply(Command::UpdateRef {
            id: photo.id,
            name: None,
            note: Some(None),
            source_url: None,
        })
        .unwrap();
    let CommandOutcome::Ref(cleared) = cleared else {
        panic!("expected Ref");
    };
    assert_eq!(cleared.name, "Harbor at dusk");
    assert_eq!(cleared.note, None);
    assert!(cleared.source_url.is_some());
    assert!(search(&library, "exposure").is_empty());

    let at_limit = "x".repeat(255);
    library
        .apply(Command::UpdateRef {
            id: photo.id,
            name: Some(at_limit.clone()),
            note: None,
            source_url: None,
        })
        .unwrap();
    assert_eq!(library.get_ref(photo.id).unwrap().record.name, at_limit);

    let rejected = [
        (Some("   ".to_owned()), None, "name"),
        (Some("x".repeat(256)), None, "name"),
        (None, Some("ftp://example.com/a.png"), "source_url"),
        (None, Some("javascript:alert(1)"), "source_url"),
        (None, Some("https://"), "source_url"),
    ];
    for (name, url, field) in rejected {
        let error = library
            .apply(Command::UpdateRef {
                id: photo.id,
                name,
                note: None,
                source_url: url.map(|url| Some(url.to_owned())),
            })
            .unwrap_err();
        assert!(
            matches!(error, CoreError::InvalidField { field: f, .. } if f == field),
            "{error:?}"
        );
    }
    assert_eq!(library.get_ref(photo.id).unwrap().record.name, at_limit);

    assert!(matches!(
        library.apply(Command::UpdateRef {
            id: RefId::new(),
            name: Some("ghost".to_owned()),
            note: None,
            source_url: None
        }),
        Err(CoreError::NotFound(Entity::Ref(_)))
    ));
}

#[test]
fn filters_combine_collection_tag_and_query() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let ((on_board, _), _) = save(&mut library, png(50), "red chair", Some(board));
    let ((also_on_board, _), _) = save(&mut library, png(51), "red lamp", Some(board));
    let (off_board, _) = save_image(&mut library, png(52), "red door");
    for ref_id in [on_board.id, off_board.id] {
        library
            .apply(Command::AddTag {
                ref_id,
                tag: "furniture".to_owned(),
            })
            .unwrap();
    }

    let filtered = library
        .list_refs(RefFilter {
            collection_id: Some(board),
            tag: Some("furniture".to_owned()),
            query: Some("red".to_owned()),
            include_trashed: false,
        })
        .unwrap();
    assert_eq!(ids(&filtered), vec![on_board.id]);

    let newest_first = ids(&library.list_refs(RefFilter::default()).unwrap());
    let created: HashSet<RefId> = [on_board.id, also_on_board.id, off_board.id].into();
    assert_eq!(
        newest_first.iter().copied().collect::<HashSet<_>>(),
        created
    );
    let times: Vec<i64> = library
        .list_refs(RefFilter::default())
        .unwrap()
        .iter()
        .map(|record| record.created_at_ms)
        .collect();
    assert!(times.windows(2).all(|pair| pair[0] >= pair[1]));
}

#[test]
fn the_op_log_records_each_write_in_order_with_a_rising_lamport_clock() {
    let (_dir, mut library) = open();
    let board = create_collection(&mut library, "Board");
    let ((photo, _), placed) = save(&mut library, png(60), "photo", Some(board));
    library
        .apply(Command::AddTag {
            ref_id: photo.id,
            tag: "Blue".to_owned(),
        })
        .unwrap();
    library.apply(Command::TrashRef { id: photo.id }).unwrap();
    let rejected = library.apply(Command::AddTag {
        ref_id: photo.id,
        tag: String::new(),
    });
    assert!(rejected.is_err());

    let ops = library.recent_ops(0, 100).unwrap();
    let kinds: Vec<&str> = ops.iter().map(|record| record.op.kind()).collect();
    assert_eq!(
        kinds,
        [
            "create_collection",
            "create_collection",
            "save_image",
            "add_tag",
            "trash_ref"
        ]
    );
    assert!(ops.windows(2).all(|pair| pair[0].seq < pair[1].seq));
    assert!(ops.windows(2).all(|pair| pair[0].lamport < pair[1].lamport));
    assert_eq!(
        ops.iter()
            .map(|record| record.op_id)
            .collect::<HashSet<_>>()
            .len(),
        ops.len()
    );
    assert_eq!(
        ops[2].op,
        Op::SaveImage {
            ref_id: photo.id,
            blob_hash: photo.blob.hash,
            name: "photo".to_owned(),
            note: None,
            source_url: None,
            placed,
        }
    );
    assert_eq!(
        ops[3].op,
        Op::AddTag {
            ref_id: photo.id,
            tag: "blue".to_owned()
        }
    );

    let page = library.recent_ops(ops[1].seq, 2).unwrap();
    assert_eq!(page, ops[2..4].to_vec());
    assert!(library.recent_ops(ops[4].seq, 10).unwrap().is_empty());
}

#[test]
fn reopening_the_library_keeps_everything_and_continues_the_clock() {
    let dir = TempDir::new().unwrap();
    let (board, detail, item, last) = {
        let mut library = Library::open(dir.path()).unwrap();
        let board = create_collection(&mut library, "Board");
        let (photo, _) = save_image(&mut library, png(70), "photo");
        library
            .apply(Command::AddTag {
                ref_id: photo.id,
                tag: "keep".to_owned(),
            })
            .unwrap();
        let item = image_item(photo.id, 1.0, "a0");
        apply_canvas(&mut library, board, vec![CanvasOp::Upsert(item.clone())]);
        let detail = library.get_ref(photo.id).unwrap();
        let last = library.recent_ops(0, 100).unwrap().pop().unwrap();
        (board, detail, item, last)
    };
    let photo = detail.record.id;

    let mut library = Library::open(dir.path()).unwrap();
    assert_eq!(library.list_collections().unwrap().len(), 2);
    assert_eq!(library.get_ref(photo).unwrap(), detail);
    assert_eq!(detail.tags, ["keep"]);
    assert_eq!(detail.collections[0].id, board);
    assert_eq!(library.read_blob(detail.record.blob.hash).unwrap(), png(70));
    assert_eq!(library.load_canvas(board).unwrap().items, vec![item]);
    assert_eq!(search(&library, "keep"), vec![photo]);
    assert_eq!(library.recent_ops(0, 100).unwrap().last(), Some(&last));

    library.apply(Command::TrashRef { id: photo }).unwrap();
    let next = library.recent_ops(last.seq, 10).unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].lamport, last.lamport + 1);
    assert!(next[0].seq > last.seq);
}
