//! Library operations the CLI and the MCP server share. Each takes parsed input and answers
//! with a view from `view`.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use refhaven_core::{
    CanvasItem, CanvasItemKind, CanvasOp, CollectionId, CollectionRecord, Command, CommandOutcome,
    CoreError, ItemId, Library, MAX_IMAGE_BYTES, NoteColor, PlacedItem, Radians, RefFilter, RefId,
    RefRecord, WorldPt,
};
use refhaven_scene::interaction::NOTE_SIZE_PX;
use refhaven_scene::{PLACEMENT_GAP, Size, WorldRect, item_aabb, key_after, place_beside_layout};

use crate::Error;
use crate::view::{
    AddedImage, BoardItem, BoardView, CollectionView, LibrarySummary, PurImportView, RefDetailView,
    RefView, TagsView,
};

/// Finds a collection by id, or by its name compared without regard to case.
pub fn resolve_collection(library: &Library, key: &str) -> Result<CollectionRecord, Error> {
    let key = key.trim();
    if let Ok(id) = key.parse::<CollectionId>() {
        return Ok(library.get_collection(id)?);
    }
    let wanted = key.to_lowercase();
    let mut named: Vec<_> = library
        .list_collections()?
        .into_iter()
        .filter(|collection| collection.name.to_lowercase() == wanted)
        .collect();
    match named.len() {
        0 => Err(Error::NoSuchCollection(key.to_owned())),
        1 => Ok(named.remove(0)),
        count => Err(Error::AmbiguousCollection {
            name: key.to_owned(),
            count,
            ids: named
                .iter()
                .map(|collection| collection.id.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        }),
    }
}

pub fn list_collections(library: &Library) -> Result<Vec<CollectionView>, Error> {
    Ok(library
        .list_collections()?
        .into_iter()
        .map(CollectionView::from)
        .collect())
}

pub fn create_collection(library: &mut Library, name: &str) -> Result<CollectionView, Error> {
    let name = name.to_owned();
    apply_collection(library, Command::CreateCollection { name })
}

pub fn rename_collection(
    library: &mut Library,
    key: &str,
    name: &str,
) -> Result<CollectionView, Error> {
    let id = resolve_collection(library, key)?.id;
    let name = name.to_owned();
    apply_collection(library, Command::RenameCollection { id, name })
}

pub fn delete_collection(library: &mut Library, key: &str) -> Result<CollectionView, Error> {
    let collection = resolve_collection(library, key)?;
    library.apply(Command::DeleteCollection { id: collection.id })?;
    Ok(collection.into())
}

/// What every image in one add shares. Building it resolves the collection and checks the
/// tags, so a bad one turns the whole add away before any image is saved.
pub struct ImageOptions {
    collection_id: Option<CollectionId>,
    tags: Vec<String>,
    note: Option<String>,
    source_url: Option<String>,
}

impl ImageOptions {
    pub fn resolve(
        library: &Library,
        collection: Option<&str>,
        tags: Vec<String>,
        note: Option<String>,
        source_url: Option<String>,
    ) -> Result<Self, Error> {
        let collection_id = collection
            .map(|key| resolve_collection(library, key).map(|collection| collection.id))
            .transpose()?;
        check_tags(library, &tags)?;
        Ok(Self {
            collection_id,
            tags,
            note,
            source_url,
        })
    }
}

/// Turns away a tag the library would refuse, so a run of tag commands applies all or none.
fn check_tags(library: &Library, tags: &[String]) -> Result<(), Error> {
    for tag in tags {
        // Filtering by a tag runs it through the same check that adding it does.
        library.list_refs(RefFilter {
            tag: Some(tag.clone()),
            ..RefFilter::default()
        })?;
    }
    Ok(())
}

/// Saves the image at `path`, named after its file unless `name` is given, then tags it.
pub fn add_image(
    library: &mut Library,
    path: &Path,
    name: Option<String>,
    options: &ImageOptions,
) -> Result<AddedImage, Error> {
    let bytes = read_image_file(path)?;
    let name = name.unwrap_or_else(|| {
        path.file_name()
            .map_or_else(|| "Image".to_owned(), |n| n.to_string_lossy().into_owned())
    });
    let outcome = library.apply(Command::SaveImage {
        bytes,
        name,
        note: options.note.clone(),
        source_url: options.source_url.clone(),
        collection_id: options.collection_id,
    })?;
    let CommandOutcome::ImageSaved {
        record,
        deduplicated,
        placed,
    } = outcome
    else {
        unreachable!("saving an image answers ImageSaved, not {outcome:?}");
    };
    for tag in &options.tags {
        apply_tags(
            library,
            Command::AddTag {
                ref_id: record.id,
                tag: tag.clone(),
            },
        )?;
    }
    Ok(AddedImage {
        detail: library.get_ref(record.id)?.into(),
        deduplicated,
        placed,
    })
}

/// Reads an image file, turning one over the library's size limit away before reading it and
/// bounding the read so a file that grows meanwhile cannot exceed the limit in memory.
fn read_image_file(path: &Path) -> Result<Vec<u8>, CoreError> {
    let too_large = |byte_size| CoreError::ImageTooLarge {
        byte_size,
        max_bytes: MAX_IMAGE_BYTES,
    };
    let file = File::open(path)?;
    let byte_size = file.metadata()?.len();
    if byte_size > MAX_IMAGE_BYTES as u64 {
        return Err(too_large(usize::try_from(byte_size).unwrap_or(usize::MAX)));
    }
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(too_large(bytes.len()));
    }
    Ok(bytes)
}

/// Imports the PureRef board at `path` into a new collection, named `name` or else after the
/// file.
pub fn import_pur(
    library: &mut Library,
    path: &Path,
    name: Option<String>,
) -> Result<PurImportView, Error> {
    Ok(library.import_pur_file(path, name)?.into())
}

#[derive(Debug, Default)]
pub struct RefQuery<'a> {
    pub collection: Option<&'a str>,
    pub tag: Option<String>,
    pub query: Option<String>,
    pub include_trashed: bool,
}

/// Refs matching every filter given, by relevance for a query and newest first otherwise.
pub fn list_refs(library: &Library, query: RefQuery<'_>) -> Result<Vec<RefView>, Error> {
    let collection_id = query
        .collection
        .map(|key| resolve_collection(library, key).map(|collection| collection.id))
        .transpose()?;
    let refs = library.list_refs(RefFilter {
        collection_id,
        tag: query.tag,
        query: query.query,
        include_trashed: query.include_trashed,
    })?;
    Ok(refs.into_iter().map(RefView::from).collect())
}

/// Like `list_refs`, but a query is required and must hold a word.
pub fn search_refs(library: &Library, query: RefQuery<'_>) -> Result<Vec<RefView>, Error> {
    if query
        .query
        .as_deref()
        .is_none_or(|text| text.trim().is_empty())
    {
        return Err(Error::Invalid("search query is empty"));
    }
    list_refs(library, query)
}

pub fn get_ref(library: &Library, id: RefId) -> Result<RefDetailView, Error> {
    Ok(library.get_ref(id)?.into())
}

/// `None` leaves a field as it is. `Some(None)` clears `note` or `source_url`.
pub fn update_ref(
    library: &mut Library,
    id: RefId,
    name: Option<String>,
    note: Option<Option<String>>,
    source_url: Option<Option<String>>,
) -> Result<RefView, Error> {
    let command = Command::UpdateRef {
        id,
        name,
        note,
        source_url,
    };
    apply_ref(library, command).map(RefView::from)
}

pub fn tag_ref(library: &mut Library, ref_id: RefId, tags: &[String]) -> Result<TagsView, Error> {
    change_tags(library, ref_id, tags, |ref_id, tag| Command::AddTag {
        ref_id,
        tag,
    })
}

pub fn untag_ref(library: &mut Library, ref_id: RefId, tags: &[String]) -> Result<TagsView, Error> {
    change_tags(library, ref_id, tags, |ref_id, tag| Command::RemoveTag {
        ref_id,
        tag,
    })
}

fn change_tags(
    library: &mut Library,
    ref_id: RefId,
    tags: &[String],
    command: fn(RefId, String) -> Command,
) -> Result<TagsView, Error> {
    if tags.is_empty() {
        return Err(Error::Invalid("give at least one tag"));
    }
    check_tags(library, tags)?;
    let mut current = Vec::new();
    for tag in tags {
        current = apply_tags(library, command(ref_id, tag.clone()))?;
    }
    Ok(TagsView {
        ref_id,
        tags: current,
    })
}

pub fn trash_ref(library: &mut Library, id: RefId) -> Result<RefView, Error> {
    apply_ref(library, Command::TrashRef { id }).map(RefView::from)
}

pub fn restore_ref(library: &mut Library, id: RefId) -> Result<RefView, Error> {
    apply_ref(library, Command::RestoreRef { id }).map(RefView::from)
}

pub fn board(library: &Library, key: &str) -> Result<BoardView, Error> {
    let id = resolve_collection(library, key)?.id;
    board_by_id(library, id)
}

pub fn board_by_id(library: &Library, id: CollectionId) -> Result<BoardView, Error> {
    let snapshot = library.load_canvas(id)?;
    let items = snapshot
        .items
        .into_iter()
        .map(|item| {
            let ref_name = match &item.kind {
                CanvasItemKind::Image { ref_id, .. } => {
                    snapshot.refs.get(ref_id).map(|record| record.name.clone())
                }
                CanvasItemKind::Note { .. } | CanvasItemKind::Group { .. } => None,
            };
            BoardItem { item, ref_name }
        })
        .collect();
    Ok(BoardView {
        collection: snapshot.collection.into(),
        items,
    })
}

/// Puts a note on a board above every item. It is centered on `at` when given, and beside the
/// board's items otherwise. Its size matches a note the app adds at the board's saved zoom.
pub fn add_note(
    library: &mut Library,
    key: &str,
    text: &str,
    color: NoteColor,
    at: Option<WorldPt>,
) -> Result<PlacedItem, Error> {
    if text.trim().is_empty() {
        return Err(Error::Invalid("note text is empty"));
    }
    let collection_id = resolve_collection(library, key)?.id;
    let snapshot = library.load_canvas(collection_id)?;
    let zoom = snapshot.collection.camera.zoom;
    let size = Size::new(NOTE_SIZE_PX.width / zoom, NOTE_SIZE_PX.height / zoom);
    let center = at.unwrap_or_else(|| {
        let board = WorldRect::union_all(
            snapshot
                .items
                .iter()
                .filter(|item| !item.is_group())
                .map(item_aabb),
        );
        place_beside_layout(board, &[size], PLACEMENT_GAP)[0]
    });
    let item = CanvasItem {
        id: ItemId::new(),
        parent: None,
        center,
        width: size.width,
        height: size.height,
        rotation: Radians::ZERO,
        z: key_after(snapshot.items.last().map(|item| item.z.as_str()))?,
        kind: CanvasItemKind::Note {
            text: text.to_owned(),
            color,
        },
    };
    library.apply(Command::ApplyCanvas {
        collection_id,
        ops: vec![CanvasOp::Upsert(item.clone())],
    })?;
    Ok(PlacedItem {
        collection_id,
        item,
    })
}

pub fn library_summary(library: &Library) -> Result<LibrarySummary, Error> {
    let live = library.list_refs(RefFilter::default())?.len();
    let all = library
        .list_refs(RefFilter {
            include_trashed: true,
            ..RefFilter::default()
        })?
        .len();
    Ok(LibrarySummary {
        data_dir: library.data_dir().to_path_buf(),
        collections: library.list_collections()?.len(),
        refs: live,
        trashed_refs: all - live,
    })
}

fn apply_ref(library: &mut Library, command: Command) -> Result<RefRecord, Error> {
    match library.apply(command)? {
        CommandOutcome::Ref(record) => Ok(record),
        outcome => unreachable!("a ref command answers Ref, not {outcome:?}"),
    }
}

fn apply_tags(library: &mut Library, command: Command) -> Result<Vec<String>, Error> {
    match library.apply(command)? {
        CommandOutcome::Tags { tags, .. } => Ok(tags),
        outcome => unreachable!("a tag command answers Tags, not {outcome:?}"),
    }
}

fn apply_collection(library: &mut Library, command: Command) -> Result<CollectionView, Error> {
    match library.apply(command)? {
        CommandOutcome::Collection(record) => Ok(record.into()),
        outcome => unreachable!("a collection command answers Collection, not {outcome:?}"),
    }
}
