//! The gallery: a grid of the images in a collection, the whole library or the trash, narrowed
//! as the search field and the tag chips say.
//!
//! The list comes from the library on every change of filter, so it is always what SQLite
//! holds. Only the cards near the viewport keep a decoded thumbnail.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

use refhaven_core::{BlobHash, CoreError, Library, RefFilter, RefId, RefRecord};
use rune::{
    Color, Cursor, El, Image, ImageCache, Key, KeyEvent, Mods, ScrollSpec, SurfaceFit, TextEdit,
    Tx, col, el, row, text,
};

use crate::app::{AppState, GalleryScope, decode_scaled};
use crate::chrome::{self, button, field};
use crate::theme;

/// The gallery element, the window's root while a gallery shows.
pub const GALLERY: &str = "gallery";
/// The search field.
pub const GALLERY_SEARCH: &str = "gallery-search";

/// A thumbnail's longest side in points, and the pixels a point it decodes for.
const THUMBNAIL_PT: f32 = 256.0;
const THUMBNAIL_SCALE: f32 = 2.0;
const CARD_W: f32 = 216.0;
const THUMBNAIL_H: f32 = 162.0;
const CARD_H: f32 = THUMBNAIL_H + 42.0;
const CARD_GAP: f32 = 12.0;
/// How many tags the filter row offers, the most used first.
const MAX_TAG_CHIPS: usize = 16;

/// A tag and how many of the listed refs carry it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub refs: usize,
}

/// What a gallery lists and how it is narrowed.
#[derive(Default)]
pub struct Gallery {
    pub search: TextEdit,
    tag: Option<String>,
    refs: Vec<RefRecord>,
    tags: Vec<TagCount>,
    thumbnails: HashMap<BlobHash, Image>,
}

impl Gallery {
    /// The refs the grid shows, in its order.
    pub fn refs(&self) -> &[RefRecord] {
        &self.refs
    }

    /// The tag the list is narrowed to.
    pub fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    /// The tags on the refs the scope and the search give, the most used first.
    pub fn tags(&self) -> &[TagCount] {
        &self.tags
    }

    /// The thumbnails held for the cards near the viewport.
    pub fn thumbnails(&self) -> impl Iterator<Item = &Image> {
        self.thumbnails.values()
    }

    fn filtered(&self) -> bool {
        self.tag.is_some() || !self.search.text.trim().is_empty()
    }

    pub(crate) fn clear_filters(&mut self) {
        self.search = TextEdit::new("");
        self.tag = None;
    }

    pub(crate) fn toggle_tag(&mut self, tag: &str) {
        self.tag = (self.tag.as_deref() != Some(tag)).then(|| tag.to_owned());
    }

    pub(crate) fn show_only_tag(&mut self, tag: &str) {
        self.search = TextEdit::new("");
        self.tag = Some(tag.to_owned());
    }

    /// Lists `scope` again as the search and the tag narrow it, and counts the tags the search
    /// leaves to pick from. Thumbnails of refs no longer listed go.
    pub(crate) fn refresh(
        &mut self,
        library: &Library,
        scope: GalleryScope,
    ) -> Result<(), CoreError> {
        let list = |tag: Option<String>| -> Result<Vec<RefRecord>, CoreError> {
            let mut refs = library.list_refs(RefFilter {
                collection_id: match scope {
                    GalleryScope::Collection(id) => Some(id),
                    GalleryScope::Library | GalleryScope::Trash => None,
                },
                tag,
                query: Some(self.search.text.clone()),
                include_trashed: scope == GalleryScope::Trash,
            })?;
            if scope == GalleryScope::Trash {
                refs.retain(|record| record.deleted_at_ms.is_some());
            }
            Ok(refs)
        };
        let any_tag = list(None)?;
        let refs = match &self.tag {
            Some(tag) => list(Some(tag.clone()))?,
            None => any_tag.clone(),
        };
        let searched: HashSet<RefId> = any_tag.iter().map(|record| record.id).collect();
        let mut tags: Vec<TagCount> = Vec::new();
        for (ref_id, name) in library.list_ref_tags()? {
            if !searched.contains(&ref_id) {
                continue;
            }
            match tags.last_mut() {
                Some(last) if last.name == name => last.refs += 1,
                _ => tags.push(TagCount { name, refs: 1 }),
            }
        }
        tags.sort_by(|a, b| b.refs.cmp(&a.refs).then_with(|| a.name.cmp(&b.name)));
        self.tags = tags;
        self.refs = refs;
        let listed: HashSet<BlobHash> = self.refs.iter().map(|record| record.blob.hash).collect();
        self.thumbnails.retain(|hash, _| listed.contains(hash));
        Ok(())
    }

    /// Keeps a thumbnail for each card in `visible` and a screenful either side, starting the
    /// missing decodes and dropping the rest. Returns whether the set changed.
    pub(crate) fn show_thumbnails(&mut self, images: &ImageCache, visible: Range<usize>) -> bool {
        let screenful = visible.len();
        let start = visible.start.saturating_sub(screenful).min(self.refs.len());
        let end = (visible.end + screenful).min(self.refs.len());
        let near: HashMap<BlobHash, &RefRecord> = self.refs[start..end]
            .iter()
            .map(|record| (record.blob.hash, record))
            .collect();
        let held = self.thumbnails.len();
        self.thumbnails.retain(|hash, _| near.contains_key(hash));
        let mut changed = self.thumbnails.len() != held;
        for (hash, record) in near {
            self.thumbnails.entry(hash).or_insert_with(|| {
                changed = true;
                decode_scaled(images, record, THUMBNAIL_PT, THUMBNAIL_SCALE)
            });
        }
        changed
    }

    pub(crate) fn drop_thumbnails(&mut self) {
        self.thumbnails.clear();
    }
}

/// The gallery of `scope`. The chrome joins it as more children.
pub fn gallery(s: &AppState, scope: GalleryScope) -> El {
    let gallery = s.gallery();
    let root = col()
        .key(GALLERY)
        .w_full()
        .h_full()
        .fill(theme::backdrop().alpha(s.window.background_alpha))
        .pt(chrome::CONTENT_TOP)
        .px(24.0)
        .gap(12.0)
        .on_drop_files(drop_files)
        .on_drop_hover(move |s: &mut AppState, over, _| {
            s.ui.drop_hover = over && scope != GalleryScope::Trash;
        })
        .child(header(s, scope))
        .children(tag_row(gallery));
    if gallery.refs().is_empty() {
        return root.child(empty_hint(scope, gallery.filtered()));
    }
    root.child(
        col()
            .key("gallery-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(
                col()
                    .key("gallery-grid")
                    .w_full()
                    .pb(24.0)
                    .gap(CARD_GAP)
                    .virtual_grid(
                        gallery.refs().len(),
                        (CARD_W, CARD_H),
                        |s: &AppState, index| match s.gallery().refs().get(index) {
                            Some(record) => card_key(record.id).into(),
                            None => "".into(),
                        },
                        move |s: &AppState, index| match s.gallery().refs().get(index) {
                            Some(record) => card(s.gallery(), scope, record),
                            None => el(),
                        },
                    )
                    .on_visible_rows(|s: &mut AppState, visible| s.show_thumbnails(visible)),
            ),
    )
}

/// The key of the card that shows a ref.
pub fn card_key(id: RefId) -> String {
    format!("card-{id}")
}

fn header(s: &AppState, scope: GalleryScope) -> El {
    let gallery = s.gallery();
    let title = match scope {
        GalleryScope::Collection(_) => s.active_collection_name(),
        GalleryScope::Library => "Library",
        GalleryScope::Trash => "Trash",
    };
    let count = gallery.refs().len();
    let mut header = row()
        .key("gallery-header")
        .w_full()
        .h(32.0)
        .gap(10.0)
        .items_center()
        .child(text(title).font(theme::TITLE).color(theme::text()))
        .child(
            text(format!(
                "{count} image{}",
                if count == 1 { "" } else { "s" }
            ))
            .key("gallery-count")
            .font(theme::LABEL)
            .color(theme::text_muted()),
        )
        .child(el().grow(1.0));
    if gallery.filtered() {
        header = header.child(button("gallery-clear", "Clear", |s, tx| {
            s.clear_gallery_filters();
            tx.instant();
        }));
    }
    header.child(
        field(&gallery.search, GALLERY_SEARCH, "Search images")
            .single_line()
            .w(280.0)
            .placeholder("Search names, notes, tags and links", theme::text_muted())
            .on_edit(|s: &mut AppState| &mut s.gallery_mut().search)
            .on_input_change(|s: &mut AppState, tx| {
                s.refresh_gallery();
                tx.instant();
            })
            .on_input_key(chrome::blur_on_escape),
    )
}

/// The tags to narrow by, the one in force first. None when the listed refs carry no tags.
fn tag_row(gallery: &Gallery) -> Option<El> {
    let active = gallery.tag();
    let offered = gallery
        .tags()
        .iter()
        .filter(|tag| Some(tag.name.as_str()) != active)
        .take(MAX_TAG_CHIPS);
    let mut chips = row().key("gallery-tags").w_full().gap(6.0).flex_wrap();
    if let Some(active) = active {
        chips = chips.child(tag_chip(active, None, true));
    }
    let mut any = active.is_some();
    for tag in offered {
        chips = chips.child(tag_chip(&tag.name, Some(tag.refs), false));
        any = true;
    }
    any.then_some(chips)
}

fn tag_chip(name: &str, refs: Option<usize>, active: bool) -> El {
    let (fill, ink) = if active {
        (theme::accent().alpha(0.24), theme::text())
    } else {
        (Color::WHITE.alpha(0.06), theme::text_muted())
    };
    let tag = name.to_owned();
    let mut chip = row()
        .key(format!("tag-{name}"))
        .role("button")
        .label(format!("Tag {name}"))
        .h(24.0)
        .px(9.0)
        .gap(6.0)
        .items_center()
        .radius(12.0)
        .fill(fill)
        .hover(theme::CHROME_PRESS)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut AppState, tx| {
            s.toggle_gallery_tag(&tag);
            tx.instant();
        })
        .child(text(name).font(theme::LABEL).color(ink));
    if let Some(refs) = refs {
        chip = chip.child(
            text(refs.to_string())
                .font(theme::LABEL)
                .color(theme::text_muted().alpha(0.7)),
        );
    }
    chip
}

fn card(gallery: &Gallery, scope: GalleryScope, record: &RefRecord) -> El {
    let id = record.id;
    let frame = el()
        .w_full()
        .h(THUMBNAIL_H)
        .padding(6.0)
        .center()
        .radius(8.0)
        .fill(theme::card())
        .border(1.0, theme::card_border());
    let thumbnail = match gallery.thumbnails.get(&record.blob.hash) {
        Some(image) if image.error().is_none() => frame.child(
            el().w_full()
                .h_full()
                .radius(4.0)
                .pixels_fit(image.pixels(), SurfaceFit::Fit),
        ),
        Some(_) => frame.child(
            text("Can't decode image")
                .font(theme::LABEL)
                .color(theme::text_muted()),
        ),
        None => frame,
    };
    let mut caption = row().w_full().h(24.0).gap(6.0).items_center().child(
        text(record.name.clone())
            .font(theme::LABEL)
            .color(theme::text())
            .truncate()
            .grow(1.0),
    );
    if scope == GalleryScope::Trash {
        caption = caption.child(button(format!("restore-{id}"), "Restore", move |s, tx| {
            s.restore_ref(id);
            tx.instant();
        }));
    }
    col()
        .role("button")
        .label(record.name.clone())
        .size(CARD_W, CARD_H)
        .padding(6.0)
        .gap(4.0)
        .radius(12.0)
        .hover(theme::CHROME_HOVER)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut AppState, tx| {
            s.open_viewer(id);
            tx.instant();
        })
        .child(thumbnail)
        .child(caption)
}

fn empty_hint(scope: GalleryScope, filtered: bool) -> El {
    let (line, more) = match (filtered, scope) {
        (true, _) => ("No images match", "Clear the search or pick another tag"),
        (false, GalleryScope::Trash) => {
            ("The trash is empty", "Images moved to the trash wait here")
        }
        (false, GalleryScope::Library) => ("The library is empty", "Drop images here to add them"),
        (false, GalleryScope::Collection(_)) => (
            "This collection has no images",
            "Drop images here to add them to its board",
        ),
    };
    col()
        .key("gallery-empty")
        .w_full()
        .grow(1.0)
        .center()
        .gap(6.0)
        .child(text(line).font(theme::HINT).color(theme::text()))
        .child(text(more).font(theme::LABEL).color(theme::text_muted()))
}

fn drop_files(s: &mut AppState, files: &[PathBuf], tx: &mut Tx) {
    s.ui.drop_hover = false;
    s.import_into_gallery(files);
    tx.instant();
}

/// Gallery shortcuts, for keys no focused control took.
pub(crate) fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.mods != Mods::default() {
        return false;
    }
    match ev.key {
        Key::Tab => s.toggle_gallery(),
        Key::Escape => return chrome::dismiss_menu(s),
        _ => return false,
    }
    tx.instant();
    true
}
