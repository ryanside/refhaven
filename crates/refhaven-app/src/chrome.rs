//! The little chrome there is: a floating pill top-left that also switches views, a selection
//! bar that shows only while something on the board is selected, a status toast, and hints for
//! an empty board or a file drag.

use refhaven_scene::{ArrangeMode, CanvasItemKind, Command, FlipAxis, Interaction, NoteColor};
use rune::{Color, Cursor, Cx, El, Key, KeyEvent, TextEdit, Tx, col, el, row, text, text_input};

use crate::app::{AppState, GalleryScope, ViewMode};
use crate::canvas::{command, open_image_picker, open_pur_picker};
use crate::theme;

const PILL_H: f32 = 32.0;
const MARGIN: f32 = 12.0;
const BAR_TOP: f32 = 8.0;
/// Where a gallery's or the viewer's own content starts, clear of the top bar.
pub(crate) const CONTENT_TOP: f32 = BAR_TOP + PILL_H + 12.0;

/// Every piece of chrome, each placed absolutely over the view.
pub fn chrome(s: &AppState, cx: &mut Cx<AppState>) -> Vec<El> {
    let (width, height) = cx.window_size();
    let left = MARGIN + cx.titlebar_inset();
    let mut pieces = vec![top_bar(s).absolute(left, BAR_TOP)];
    if s.ui.collections_menu_open {
        pieces.push(collections_menu(s).absolute(left, BAR_TOP + PILL_H + 6.0));
    }
    if matches!(s.view(), ViewMode::Canvas) {
        if s.scene().draw_order().is_empty() {
            pieces.push(empty_hint(width, height));
        }
        if let Some(bar) = selection_bar(s) {
            pieces.push(centered(bar, height - 52.0, width));
        }
    }
    if let Some(toast) = &s.ui.status_toast {
        pieces.push(centered(toast_el(&toast.text), height - 96.0, width));
    }
    if s.ui.drop_hover {
        pieces.push(drop_highlight(width, height));
    }
    pieces
}

/// A full-width row at `top` that centers `piece` without taking presses itself.
fn centered(piece: El, top: f32, width: f32) -> El {
    row()
        .absolute(0.0, top)
        .w(width)
        .justify_center()
        .child(piece)
}

fn pill() -> El {
    row()
        .h(PILL_H)
        .px(4.0)
        .gap(2.0)
        .items_center()
        .radius(10.0)
        .fill(theme::chrome().alpha(0.92))
        .border(1.0, theme::CHROME_BORDER)
        .shadow(4.0, 16.0, Color::BLACK.alpha(0.35))
}

pub(crate) fn button(
    key: impl Into<String>,
    label: impl Into<String>,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    el().key(key.into())
        .role("button")
        .label(label.clone())
        .h(24.0)
        .px(8.0)
        .center()
        .radius(6.0)
        .hover(theme::CHROME_HOVER)
        .press(theme::CHROME_PRESS)
        .cursor(Cursor::Pointer)
        .on_press_tx(on_press)
        .child(text(label).font(theme::LABEL).color(theme::text()))
}

/// A text field in the app's one style. The caller binds its `TextEdit` with `on_edit`.
pub(crate) fn field(edit: &TextEdit, key: &'static str, label: &'static str) -> El {
    text_input(edit, theme::LABEL)
        .key(key)
        .label(label)
        .min_h(28.0)
        .px(8.0)
        .py(6.0)
        .radius(6.0)
        .fill(Color::WHITE.alpha(0.06))
        .color(theme::text())
        .caret(theme::text(), theme::accent().alpha(0.35))
}

/// Gives the keyboard back to the view when Escape is pressed in a field. Use as a field's
/// `on_input_key`.
pub(crate) fn blur_on_escape(_: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let escape = ev.key == Key::Escape;
    if escape {
        tx.blur();
    }
    escape
}

/// Closes the collections menu and its name field. Returns whether either was open.
pub(crate) fn dismiss_menu(s: &mut AppState) -> bool {
    let open = s.ui.collections_menu_open || s.ui.new_collection.is_some();
    s.ui.collections_menu_open = false;
    s.ui.new_collection = None;
    open
}

/// One of the top bar's four views. The one on show, or under the viewer, is lit.
fn view_button(key: &'static str, label: &'static str, s: &AppState, view: ViewMode) -> El {
    let (fill, ink) = if *s.view().base() == view {
        (theme::CHROME_PRESS, theme::text())
    } else {
        (Color::TRANSPARENT, theme::text_muted())
    };
    el().key(key)
        .role("button")
        .label(label)
        .h(24.0)
        .px(8.0)
        .center()
        .radius(6.0)
        .fill(fill)
        .hover(theme::CHROME_HOVER)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut AppState, tx| {
            s.show(view.clone());
            tx.instant();
        })
        .child(text(label).font(theme::LABEL).color(ink))
}

fn divider() -> El {
    el().w(1.0).h(16.0).mx(3.0).fill(theme::CHROME_BORDER)
}

fn top_bar(s: &AppState) -> El {
    let zoom = s.scene().camera().zoom;
    let mut bar = pill()
        .key("top-bar")
        .child(
            el().key("grip")
                .w(12.0)
                .h(20.0)
                .center()
                .window_drag()
                .cursor(Cursor::Grab)
                .child(
                    el().size(3.0, 12.0)
                        .radius(1.5)
                        .fill(Color::WHITE.alpha(0.2)),
                ),
        )
        .child(button(
            "collections",
            format!("{}  ▾", s.active_collection_name()),
            |s, _| s.ui.collections_menu_open = !s.ui.collections_menu_open,
        ))
        .child(divider())
        .child(view_button("view-canvas", "Canvas", s, ViewMode::Canvas))
        .child(view_button(
            "view-gallery",
            "Gallery",
            s,
            ViewMode::Gallery(GalleryScope::Collection(s.active_collection())),
        ))
        .child(view_button(
            "view-library",
            "Library",
            s,
            ViewMode::Gallery(GalleryScope::Library),
        ))
        .child(view_button(
            "view-trash",
            "Trash",
            s,
            ViewMode::Gallery(GalleryScope::Trash),
        ))
        .child(divider());
    if matches!(s.view(), ViewMode::Canvas) {
        bar = bar
            .child(button("add-images", "+ Images", |_, tx| {
                open_image_picker(tx)
            }))
            .child(button("add-note", "+ Note", |s, tx| {
                command(s, Command::AddNote(NoteColor::Sand), tx)
            }))
            .child(button("fit", "Fit", |s, tx| {
                command(s, Command::FitAll, tx)
            }))
            .child(button("zoom", format!("{:.0}%", zoom * 100.0), |s, tx| {
                command(s, Command::ActualSize, tx)
            }))
            .child(divider());
    }
    bar = bar.child(button(
        "opacity",
        format!("◐ {:.0}%", s.window.background_alpha * 100.0),
        |s, _| s.cycle_background(),
    ));
    if s.window.overlay {
        let label = if s.window.click_through {
            "Clicks pass"
        } else {
            "Clicks stop"
        };
        bar = bar.child(button("click-through", label, |s, _| {
            s.toggle_click_through()
        }));
    }
    bar
}

fn collections_menu(s: &AppState) -> El {
    let mut menu = col()
        .key("collections-menu")
        .w(220.0)
        .padding(4.0)
        .gap(1.0)
        .radius(10.0)
        .fill(theme::chrome().alpha(0.97))
        .border(1.0, theme::CHROME_BORDER)
        .shadow(6.0, 20.0, Color::BLACK.alpha(0.4));
    for (index, collection) in s.collections().iter().enumerate() {
        let id = collection.id;
        let active = id == s.active_collection();
        menu = menu.child(
            row()
                .key(format!("collection-{index}"))
                .role("menuitem")
                .label(collection.name.clone())
                .h(28.0)
                .px(8.0)
                .gap(8.0)
                .items_center()
                .radius(6.0)
                .hover(theme::CHROME_HOVER)
                .cursor(Cursor::Pointer)
                .on_press_tx(move |s: &mut AppState, tx| {
                    s.switch_collection(id);
                    tx.instant();
                })
                .child(el().size(6.0, 6.0).radius(3.0).fill(if active {
                    theme::accent()
                } else {
                    Color::TRANSPARENT
                }))
                .child(
                    text(collection.name.clone())
                        .font(theme::LABEL)
                        .color(if active {
                            theme::text()
                        } else {
                            theme::text_muted()
                        })
                        .truncate(),
                ),
        );
    }
    menu = menu.child(el().h(1.0).my(3.0).w_full().fill(theme::CHROME_BORDER));
    let creator = match &s.ui.new_collection {
        Some(name) => field(name, "collection-name", "New collection name")
            .single_line()
            .placeholder("Collection name", theme::text_muted())
            .on_edit(|s: &mut AppState| {
                s.ui.new_collection.get_or_insert_with(|| TextEdit::new(""))
            })
            .on_submit(|s: &mut AppState, tx| {
                let name =
                    s.ui.new_collection
                        .as_ref()
                        .map(|edit| edit.text.clone())
                        .unwrap_or_default();
                s.create_collection(&name);
                tx.instant();
            }),
        None => menu_action("collection-new", "New collection", |s, tx| {
            s.ui.new_collection = Some(TextEdit::new(""));
            tx.focus_when_shown("collection-name", false);
        }),
    };
    menu.child(creator)
        .child(menu_action("import-pur", "Import .pur", |s, tx| {
            s.ui.collections_menu_open = false;
            open_pur_picker(tx);
        }))
}

/// A row of the collections menu that starts something, where the others name a collection.
fn menu_action(
    key: &'static str,
    label: &'static str,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("menuitem")
        .label(label)
        .h(28.0)
        .px(8.0)
        .items_center()
        .radius(6.0)
        .hover(theme::CHROME_HOVER)
        .cursor(Cursor::Pointer)
        .on_press_tx(on_press)
        .child(
            text(format!("{label}…"))
                .font(theme::LABEL)
                .color(theme::text()),
        )
}

fn selection_bar(s: &AppState) -> Option<El> {
    let scene = s.scene();
    if matches!(scene.interaction(), Interaction::Cropping { .. }) {
        return Some(crop_bar());
    }
    if scene.selection().is_empty() {
        return None;
    }
    let selected: Vec<_> = scene
        .selection()
        .iter()
        .filter_map(|id| scene.item(*id))
        .collect();
    let one_group = selected.first().and_then(|item| item.parent).is_some()
        && selected
            .iter()
            .all(|item| item.parent == selected[0].parent);
    let any_note = selected
        .iter()
        .any(|item| matches!(item.kind, CanvasItemKind::Note { .. }));
    let images = selected
        .iter()
        .filter(|item| matches!(item.kind, CanvasItemKind::Image { .. }))
        .count();
    let any_cropped = selected
        .iter()
        .any(|item| matches!(item.kind, CanvasItemKind::Image { crop: Some(_), .. }));
    let mut bar = pill()
        .key("selection-bar")
        .child(button("sel-front", "Front", |s, tx| {
            command(s, Command::BringToFront, tx)
        }))
        .child(button("sel-back", "Back", |s, tx| {
            command(s, Command::SendToBack, tx)
        }));
    if one_group {
        bar = bar.child(button("sel-ungroup", "Ungroup", |s, tx| {
            command(s, Command::Ungroup, tx)
        }));
    } else if selected.len() > 1 {
        bar = bar.child(button("sel-group", "Group", |s, tx| {
            command(s, Command::Group, tx)
        }));
    }
    if selected.len() > 1 {
        bar = bar.child(button("sel-arrange", "Arrange", |s, tx| {
            command(s, Command::Arrange(ArrangeMode::Optimal), tx)
        }));
    }
    if images > 0 {
        bar = bar
            .child(divider())
            .child(button("sel-flip-h", "Flip H", |s, tx| {
                command(s, Command::Flip(FlipAxis::Horizontal), tx)
            }))
            .child(button("sel-flip-v", "Flip V", |s, tx| {
                command(s, Command::Flip(FlipAxis::Vertical), tx)
            }))
            .child(button("sel-gray", "Gray", |s, tx| {
                command(s, Command::ToggleGrayscale, tx)
            }));
    }
    if images == 1 {
        bar = bar.child(button("sel-crop", "Crop", |s, tx| {
            command(s, Command::EnterCrop, tx)
        }));
    }
    if s.selected_image().is_some() {
        bar = bar.child(button("sel-inspect", "Inspect", |s, tx| {
            s.inspect_selected();
            tx.instant();
        }));
    }
    if any_cropped {
        bar = bar.child(button("sel-reset-crop", "Reset crop", |s, tx| {
            command(s, Command::ResetCrop, tx)
        }));
    }
    if any_note {
        bar = bar.child(divider());
        for color in NoteColor::ALL {
            bar = bar.child(swatch(color));
        }
    }
    bar = bar.child(divider()).child(
        el().key("sel-delete")
            .role("button")
            .label("Delete")
            .h(24.0)
            .px(8.0)
            .center()
            .radius(6.0)
            .hover(theme::danger().alpha(0.16))
            .cursor(Cursor::Pointer)
            .on_press_tx(|s: &mut AppState, tx| command(s, Command::Delete, tx))
            .child(text("Delete").font(theme::LABEL).color(theme::danger())),
    );
    Some(bar)
}

/// The bar while an image is cropped, in place of the selection's.
fn crop_bar() -> El {
    pill()
        .key("crop-bar")
        .child(button("crop-done", "Done", |s, tx| {
            command(s, Command::CommitCrop, tx)
        }))
        .child(button("crop-reset", "Reset", |s, tx| {
            command(s, Command::ResetCrop, tx)
        }))
        .child(button("crop-cancel", "Cancel", |s, tx| {
            command(s, Command::Cancel, tx)
        }))
}

fn swatch(color: NoteColor) -> El {
    let (paper, _) = theme::note_colors(color);
    el().key(format!("swatch-{color}"))
        .role("button")
        .label(format!("{color} note"))
        .size(24.0, 24.0)
        .center()
        .radius(6.0)
        .hover(theme::CHROME_HOVER)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut AppState, tx| {
            s.set_note_color(color);
            tx.instant();
        })
        .child(
            el().size(14.0, 14.0)
                .radius(7.0)
                .fill(paper)
                .border(1.0, Color::WHITE.alpha(0.25)),
        )
}

fn toast_el(message: &str) -> El {
    pill()
        .key("toast")
        .role("status")
        .px(12.0)
        .child(text(message).font(theme::LABEL).color(theme::text()))
}

fn empty_hint(width: f32, height: f32) -> El {
    col()
        .key("empty-hint")
        .absolute(0.0, height / 2.0 - 28.0)
        .w(width)
        .items_center()
        .gap(6.0)
        .child(
            text("Drop images or a PureRef board here")
                .font(theme::HINT)
                .color(theme::text()),
        )
        .child(
            text("⌘O to add images · ⌘V to paste · N for a note")
                .font(theme::LABEL)
                .color(theme::text_muted()),
        )
}

fn drop_highlight(width: f32, height: f32) -> El {
    el().key("drop-highlight")
        .absolute(6.0, 6.0)
        .size(width - 12.0, height - 12.0)
        .radius(12.0)
        .border(2.0, theme::accent())
        .fill(theme::accent().alpha(0.06))
}
