//! The viewer: one image whole on a dark stage, with an inspector beside it for its name, note,
//! source, tags, facts and collections, and the trash.
//!
//! The inspector edits the library directly. A field saves when Return submits it, when it
//! loses focus, and when the viewer moves on. What the library refuses stays in its field with
//! the reason in a toast, and holds the viewer open until it is put right.
//!
//! Each field saves only what was typed into it. One left alone follows the library instead, so
//! what another writer stored there while the viewer was open is shown, never written over.

use refhaven_core::{Command, CommandOutcome, CoreError, Library, RefDetail, RefId, RefRecord};
use rune::{
    Color, Cursor, Cx, El, Image, ImageCache, Key, KeyEvent, Mods, ScrollSpec, SurfaceFit,
    TextEdit, Tx, col, el, row, text,
};

use crate::app::{AppState, Step, ViewMode, decode};
use crate::chrome::{self, button, field};
use crate::theme;

/// The viewer element, the window's root while the viewer shows.
pub const VIEWER: &str = "viewer";
/// The inspector's fields.
pub const VIEWER_NAME: &str = "viewer-name";
pub const VIEWER_NOTE: &str = "viewer-note";
pub const VIEWER_SOURCE: &str = "viewer-source";
pub const VIEWER_TAG: &str = "viewer-tag";

const INSPECTOR_W: f32 = 320.0;
const STAGE_PAD: f32 = 24.0;
const HEADER_H: f32 = 32.0;

/// One of the inspector's fields that the library stores on the ref.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Note,
    SourceUrl,
}

impl Field {
    pub(crate) const ALL: [Self; 3] = [Self::Name, Self::Note, Self::SourceUrl];

    /// What to say when the library refuses the field.
    pub(crate) fn failure(self) -> &'static str {
        match self {
            Self::Name => "Couldn't save the name",
            Self::Note => "Couldn't save the note",
            Self::SourceUrl => "Couldn't save the source",
        }
    }

    /// The field's value in `record`. A note or source the ref doesn't have is empty.
    fn held(self, record: &RefRecord) -> &str {
        match self {
            Self::Name => &record.name,
            Self::Note => record.note.as_deref().unwrap_or_default(),
            Self::SourceUrl => record.source_url.as_deref().unwrap_or_default(),
        }
    }
}

/// One of the inspector's saved fields: its text as edited, and the library's value that the
/// text was last loaded from.
#[derive(Default)]
pub(crate) struct Draft {
    pub(crate) edit: TextEdit,
    loaded: String,
}

impl Draft {
    fn of(value: &str) -> Self {
        Self {
            edit: TextEdit::new(value),
            loaded: value.to_owned(),
        }
    }

    /// The text to save, if it was edited since it was loaded.
    fn edited(&self) -> Option<&str> {
        let typed = self.edit.text.trim();
        (typed != self.loaded).then_some(typed)
    }

    /// Takes the library's `value`. Text that already reads as it stays as typed, caret and all.
    fn load(&mut self, value: &str) {
        if self.edit.text.trim() != value {
            self.edit = TextEdit::new(value);
        }
        self.loaded = value.to_owned();
    }
}

/// The ref the viewer shows: its record as the library holds it, and its pixels.
struct Shown {
    detail: RefDetail,
    image: Image,
}

/// The viewer's ref and the inspector's fields. The fields hold that ref's values, as edited,
/// while one is shown.
#[derive(Default)]
pub struct Viewer {
    shown: Option<Shown>,
    /// The saved fields, in `Field::ALL`'s order.
    drafts: [Draft; 3],
    /// The tag being typed, not yet added.
    pub tag: TextEdit,
}

impl Viewer {
    /// The shown ref with its tags and collections, as the library held it at the last read or
    /// write.
    pub fn detail(&self) -> Option<&RefDetail> {
        self.shown.as_ref().map(|shown| &shown.detail)
    }

    /// The shown ref's decode.
    pub fn image(&self) -> Option<&Image> {
        self.shown.as_ref().map(|shown| &shown.image)
    }

    fn draft(&self, field: Field) -> &Draft {
        &self.drafts[field as usize]
    }

    pub(crate) fn draft_mut(&mut self, field: Field) -> &mut Draft {
        &mut self.drafts[field as usize]
    }

    pub(crate) fn open(
        &mut self,
        library: &Library,
        images: &ImageCache,
        ref_id: RefId,
    ) -> Result<(), CoreError> {
        let detail = library.get_ref(ref_id)?;
        let record = &detail.record;
        self.drafts = Field::ALL.map(|field| Draft::of(field.held(record)));
        self.tag = TextEdit::new("");
        self.shown = Some(Shown {
            image: decode(images, record),
            detail,
        });
        Ok(())
    }

    pub(crate) fn close(&mut self) {
        self.shown = None;
    }

    /// Writes `field` to the library if its text, trimmed, was edited since it was loaded. An
    /// empty note or source clears it. What the library refuses stays in the field.
    pub(crate) fn save(&mut self, library: &mut Library, field: Field) -> Result<(), CoreError> {
        let Some(shown) = &self.shown else {
            return Ok(());
        };
        let Some(typed) = self.draft(field).edited() else {
            return Ok(());
        };
        let unless_empty = || (!typed.is_empty()).then(|| typed.to_owned());
        let outcome = library.apply(Command::UpdateRef {
            id: shown.detail.record.id,
            name: (field == Field::Name).then(|| typed.to_owned()),
            note: (field == Field::Note).then(unless_empty),
            source_url: (field == Field::SourceUrl).then(unless_empty),
        })?;
        self.hold(updated(outcome), Some(field));
        Ok(())
    }

    /// Takes the shown ref's record as the library now holds it. The field just `saved` and
    /// every field left alone take its values. A field with an edit of its own keeps it.
    fn hold(&mut self, record: RefRecord, saved: Option<Field>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        for (field, draft) in Field::ALL.into_iter().zip(&mut self.drafts) {
            if saved == Some(field) || draft.edited().is_none() {
                draft.load(field.held(&record));
            }
        }
        shown.detail.record = record;
    }

    /// Adds the typed tag to the shown ref and empties the field. A blank field adds nothing.
    pub(crate) fn add_tag(&mut self, library: &mut Library) -> Result<(), CoreError> {
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        if self.tag.text.trim().is_empty() {
            return Ok(());
        }
        let outcome = library.apply(Command::AddTag {
            ref_id: shown.detail.record.id,
            tag: self.tag.text.clone(),
        })?;
        shown.detail.tags = tagged(outcome);
        self.tag.clear();
        Ok(())
    }

    pub(crate) fn remove_tag(&mut self, library: &mut Library, tag: &str) -> Result<(), CoreError> {
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        let outcome = library.apply(Command::RemoveTag {
            ref_id: shown.detail.record.id,
            tag: tag.to_owned(),
        })?;
        shown.detail.tags = tagged(outcome);
        Ok(())
    }

    pub(crate) fn set_trashed(
        &mut self,
        library: &mut Library,
        trashed: bool,
    ) -> Result<(), CoreError> {
        let Some(shown) = &self.shown else {
            return Ok(());
        };
        let id = shown.detail.record.id;
        let outcome = library.apply(if trashed {
            Command::TrashRef { id }
        } else {
            Command::RestoreRef { id }
        })?;
        self.hold(updated(outcome), None);
        Ok(())
    }
}

fn updated(outcome: CommandOutcome) -> RefRecord {
    let CommandOutcome::Ref(record) = outcome else {
        unreachable!("a write to a ref answers Ref, not {outcome:?}");
    };
    record
}

fn tagged(outcome: CommandOutcome) -> Vec<String> {
    let CommandOutcome::Tags { tags, .. } = outcome else {
        unreachable!("a write to a ref's tags answers Tags, not {outcome:?}");
    };
    tags
}

/// The viewer over the ref in `s.view()`. The chrome joins it as more children.
pub fn viewer(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let root = row()
        .key(VIEWER)
        .w_full()
        .h_full()
        .fill(theme::backdrop().alpha(s.window.background_alpha));
    let (
        ViewMode::Viewer {
            ref_id, siblings, ..
        },
        Some(detail),
        Some(image),
    ) = (s.view(), s.viewer().detail(), s.viewer().image())
    else {
        return root;
    };
    let at = siblings.iter().position(|id| id == ref_id);
    root.child(stage(detail, image, at, siblings.len(), cx.window_size()))
        .child(inspector(s.viewer(), detail))
}

/// The image whole, under a row that names it and steps to its siblings.
fn stage(
    detail: &RefDetail,
    image: &Image,
    at: Option<usize>,
    siblings: usize,
    window: (f32, f32),
) -> El {
    let record = &detail.record;
    let mut header = row()
        .key("viewer-header")
        .w_full()
        .h(HEADER_H)
        .gap(8.0)
        .items_center()
        .child(button("viewer-back", "‹ Back", |s, tx| {
            s.close_viewer();
            tx.instant();
        }))
        .child(
            text(record.name.clone())
                .key("viewer-title")
                .font(theme::TITLE)
                .color(theme::text())
                .truncate()
                .grow(1.0),
        );
    if let Some(at) = at {
        header = header
            .child(
                text(format!("{} of {siblings}", at + 1))
                    .key("viewer-position")
                    .font(theme::LABEL)
                    .color(theme::text_muted()),
            )
            .child(step_button("viewer-previous", "‹", Step::Previous, at > 0))
            .child(step_button(
                "viewer-next",
                "›",
                Step::Next,
                at + 1 < siblings,
            ));
    }
    // The stage is what the window leaves beside the inspector and under the two bars. An
    // image smaller than that shows at its own size, one image pixel a point, not blown up.
    let room = (
        (window.0 - INSPECTOR_W - STAGE_PAD * 2.0).max(1.0),
        (window.1 - chrome::CONTENT_TOP - HEADER_H - STAGE_PAD * 2.0).max(1.0),
    );
    let natural = (record.blob.width as f32, record.blob.height as f32);
    let picture = el()
        .key("viewer-image")
        .role("image")
        .label(record.name.clone())
        .size(room.0.min(natural.0), room.1.min(natural.1));
    let picture = match image.error() {
        None => picture.pixels_fit(image.pixels(), SurfaceFit::Fit),
        Some(_) => picture
            .center()
            .radius(8.0)
            .fill(theme::card())
            .border(1.0, theme::card_border())
            .child(
                text(if image.is_not_found() {
                    "Missing image"
                } else {
                    "Can't decode image"
                })
                .font(theme::LABEL)
                .color(theme::text_muted()),
            ),
    };
    col()
        .key("viewer-stage")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .pt(chrome::CONTENT_TOP)
        .px(STAGE_PAD)
        .child(header)
        .child(
            el().w_full()
                .grow(1.0)
                .min_h(0.0)
                .py(STAGE_PAD)
                .center()
                .child(picture),
        )
}

fn step_button(key: &'static str, label: &'static str, step: Step, enabled: bool) -> El {
    if enabled {
        return button(key, label, move |s, tx| {
            s.step_viewer(step);
            tx.instant();
        });
    }
    el().key(key).h(24.0).px(8.0).center().child(
        text(label)
            .font(theme::LABEL)
            .color(theme::text_muted().alpha(0.4)),
    )
}

fn inspector(viewer: &Viewer, detail: &RefDetail) -> El {
    let record = &detail.record;
    let trashed = record.deleted_at_ms.is_some();
    col()
        .key("viewer-inspector")
        .w(INSPECTOR_W)
        .h_full()
        .fill(theme::chrome())
        .border(1.0, theme::CHROME_BORDER)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .padding(16.0)
                .gap(18.0)
                .child(section(
                    "Name",
                    saved_field(viewer, VIEWER_NAME, "Name", Field::Name).single_line(),
                ))
                .child(section(
                    "Note",
                    saved_field(viewer, VIEWER_NOTE, "Note", Field::Note)
                        .min_h(72.0)
                        .placeholder("Add a note", theme::text_muted()),
                ))
                .child(section(
                    "Source",
                    saved_field(viewer, VIEWER_SOURCE, "Source URL", Field::SourceUrl)
                        .single_line()
                        .placeholder("https://", theme::text_muted()),
                ))
                .child(section("Tags", tags(viewer, detail)))
                .child(section("Info", info(record)))
                .children(collections(detail))
                .child(trash_button(trashed)),
        )
}

/// A titled part of the inspector.
fn section(title: &'static str, body: El) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(text(title).font(theme::SECTION).color(theme::text_muted()))
        .child(body)
}

/// The inspector's field for `saves`, which it saves when Return submits it or focus leaves it.
fn saved_field(viewer: &Viewer, key: &'static str, label: &'static str, saves: Field) -> El {
    field(&viewer.draft(saves).edit, key, label)
        .w_full()
        .on_edit(move |s: &mut AppState| &mut s.viewer_mut().draft_mut(saves).edit)
        .on_submit(move |s: &mut AppState, tx| {
            s.save_viewer_field(saves);
            tx.instant();
        })
        .on_focus_change(move |s: &mut AppState, focused, tx| {
            if !focused {
                s.save_viewer_field(saves);
                tx.instant();
            }
        })
        .on_input_key(chrome::blur_on_escape)
}

fn tags(viewer: &Viewer, detail: &RefDetail) -> El {
    let mut chips = row().key("viewer-tags").w_full().gap(6.0).flex_wrap();
    for tag in &detail.tags {
        chips = chips.child(tag_chip(tag));
    }
    col()
        .w_full()
        .gap(8.0)
        .children((!detail.tags.is_empty()).then_some(chips))
        .child(
            field(&viewer.tag, VIEWER_TAG, "Add a tag")
                .single_line()
                .w_full()
                .placeholder("Add a tag", theme::text_muted())
                .on_edit(|s: &mut AppState| &mut s.viewer_mut().tag)
                .on_submit(|s: &mut AppState, tx| {
                    s.add_viewer_tag();
                    tx.instant();
                })
                .on_input_key(chrome::blur_on_escape),
        )
}

/// A tag of the shown ref: its name opens the library narrowed to it, its cross removes it.
fn tag_chip(tag: &str) -> El {
    let (shown, removed) = (tag.to_owned(), tag.to_owned());
    row()
        .key(format!("viewer-chip-{tag}"))
        .h(24.0)
        .items_center()
        .radius(12.0)
        .fill(Color::WHITE.alpha(0.06))
        .child(
            el().key(format!("viewer-tag-{tag}"))
                .role("button")
                .label(format!("Show images tagged {tag}"))
                .h_full()
                .pl(9.0)
                .pr(4.0)
                .center()
                .radius(12.0)
                .hover(theme::CHROME_HOVER)
                .cursor(Cursor::Pointer)
                .on_press_tx(move |s: &mut AppState, tx| {
                    s.show_tag(&shown);
                    tx.instant();
                })
                .child(text(tag).font(theme::LABEL).color(theme::text())),
        )
        .child(
            el().key(format!("viewer-untag-{tag}"))
                .role("button")
                .label(format!("Remove tag {tag}"))
                .size(22.0, 24.0)
                .center()
                .radius(12.0)
                .hover(theme::danger().alpha(0.16))
                .cursor(Cursor::Pointer)
                .on_press_tx(move |s: &mut AppState, tx| {
                    s.remove_viewer_tag(&removed);
                    tx.instant();
                })
                .child(text("×").font(theme::LABEL).color(theme::text_muted())),
        )
}

fn info(record: &RefRecord) -> El {
    let blob = &record.blob;
    let hash = blob.hash.to_hex();
    let facts = [
        ("Size", format!("{} × {}", blob.width, blob.height)),
        ("Type", blob.mime.as_str().to_owned()),
        ("File", human_bytes(blob.byte_size)),
        ("SHA-256", hash[..12].to_owned()),
    ];
    let mut rows = col().key("viewer-info").w_full().gap(4.0);
    for (name, value) in facts {
        rows = rows.child(
            row()
                .w_full()
                .h(18.0)
                .items_center()
                .child(
                    text(name)
                        .font(theme::LABEL)
                        .color(theme::text_muted())
                        .w(72.0),
                )
                .child(text(value).font(theme::LABEL).color(theme::text())),
        );
    }
    rows
}

/// The collections whose boards show the ref, each a way to that board. None when no board does.
fn collections(detail: &RefDetail) -> Option<El> {
    if detail.collections.is_empty() {
        return None;
    }
    let mut chips = row()
        .key("viewer-collections")
        .w_full()
        .gap(6.0)
        .flex_wrap();
    for collection in &detail.collections {
        let id = collection.id;
        chips = chips.child(
            el().key(format!("viewer-collection-{id}"))
                .role("button")
                .label(format!("Open {}", collection.name))
                .h(24.0)
                .px(9.0)
                .center()
                .radius(12.0)
                .fill(Color::WHITE.alpha(0.06))
                .hover(theme::CHROME_PRESS)
                .cursor(Cursor::Pointer)
                .on_press_tx(move |s: &mut AppState, tx| {
                    s.switch_collection(id);
                    tx.instant();
                })
                .child(
                    text(collection.name.clone())
                        .font(theme::LABEL)
                        .color(theme::text()),
                ),
        );
    }
    Some(section("Collections", chips))
}

fn trash_button(trashed: bool) -> El {
    let (label, ink, hover) = if trashed {
        ("Restore", theme::text(), theme::CHROME_PRESS)
    } else {
        (
            "Move to Trash",
            theme::danger(),
            theme::danger().alpha(0.16),
        )
    };
    el().key("viewer-trash")
        .role("button")
        .label(label)
        .w_full()
        .h(30.0)
        .center()
        .radius(8.0)
        .fill(Color::WHITE.alpha(0.06))
        .hover(hover)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut AppState, tx| {
            s.set_viewed_trashed(!trashed);
            tx.instant();
        })
        .child(text(label).font(theme::LABEL).color(ink))
}

/// A byte count as people read one: "512 B", "48.2 KB", "3.4 MB".
fn human_bytes(bytes: u32) -> String {
    const KB: f64 = 1024.0;
    let bytes = f64::from(bytes);
    if bytes < KB {
        format!("{bytes} B")
    } else if bytes < KB * KB {
        format!("{:.1} KB", bytes / KB)
    } else {
        format!("{:.1} MB", bytes / (KB * KB))
    }
}

/// Viewer shortcuts, for keys no focused control took.
pub(crate) fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.mods != Mods::default() {
        return false;
    }
    match ev.key {
        Key::Left => s.step_viewer(Step::Previous),
        Key::Right => s.step_viewer(Step::Next),
        Key::Escape => {
            if !chrome::dismiss_menu(s) {
                s.close_viewer();
            }
        }
        _ => return false,
    }
    tx.instant();
    true
}

#[cfg(test)]
mod tests {
    use super::human_bytes;

    #[test]
    fn byte_counts_read_in_the_largest_unit_that_fits() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(1023), "1023 B");
        assert_eq!(human_bytes(1024), "1.0 KB");
        assert_eq!(human_bytes(49_357), "48.2 KB");
        assert_eq!(human_bytes(3_565_158), "3.4 MB");
    }
}
