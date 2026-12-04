use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{ArgGroup, Parser, Subcommand};
use refhaven_core::{CanvasItemKind, Library, NoteColor, RefId, WorldPt};
use serde::Serialize;
use serde_json::json;

use crate::actions::{self, ImageOptions, RefQuery};
use crate::view::{BoardView, CollectionView, PurImportView, RefDetailView, RefView};
use crate::{Error, mcp};

/// A local library of reference images and the boards they are arranged on.
#[derive(Debug, Parser)]
#[command(name = "refhaven", version)]
struct Cli {
    /// The library's folder. Defaults to the app's own library.
    #[arg(long, global = true, value_name = "PATH")]
    data_dir: Option<PathBuf>,
    /// Print JSON instead of text.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// List, create, rename, or delete collections. Each collection is a board.
    Collections {
        #[command(subcommand)]
        action: CollectionsCmd,
    },
    /// Save image files to the library.
    Add {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Also place the images on this collection's board (name or id).
        #[arg(long)]
        collection: Option<String>,
        /// Tag every image. Repeat for more tags.
        #[arg(long = "tag", value_name = "TAG")]
        tags: Vec<String>,
        #[arg(long)]
        note: Option<String>,
        /// Where the images came from, an http(s) URL.
        #[arg(long, value_name = "URL")]
        source: Option<String>,
    },
    /// Import a PureRef .pur board into a new collection.
    ImportPur {
        path: PathBuf,
        /// The new collection's name. Defaults to the file's name without its extension.
        #[arg(long)]
        name: Option<String>,
    },
    /// List refs, newest first.
    List {
        /// Only refs on this collection's board (name or id).
        #[arg(long)]
        collection: Option<String>,
        #[arg(long)]
        tag: Option<String>,
        /// Only refs whose name, note, source, or tags hold every word.
        #[arg(long)]
        query: Option<String>,
        /// Include refs in the trash.
        #[arg(long)]
        trashed: bool,
    },
    /// Find refs whose name, note, source, or tags hold every word, best match first.
    Search {
        query: String,
        #[arg(long)]
        collection: Option<String>,
        #[arg(long)]
        tag: Option<String>,
    },
    /// Show everything about a ref.
    Show { ref_id: RefId },
    /// Change a ref's name, note, or source.
    #[command(group(ArgGroup::new("change").required(true).multiple(true)))]
    Update {
        ref_id: RefId,
        #[arg(long, group = "change")]
        name: Option<String>,
        #[arg(long, group = "change", conflicts_with = "clear_note")]
        note: Option<String>,
        #[arg(long, group = "change")]
        clear_note: bool,
        #[arg(
            long,
            value_name = "URL",
            group = "change",
            conflicts_with = "clear_source"
        )]
        source: Option<String>,
        #[arg(long, group = "change")]
        clear_source: bool,
    },
    /// Add tags to a ref.
    Tag {
        ref_id: RefId,
        #[arg(required = true)]
        tags: Vec<String>,
    },
    /// Remove tags from a ref.
    Untag {
        ref_id: RefId,
        #[arg(required = true)]
        tags: Vec<String>,
    },
    /// Move a ref to the trash. It leaves every board until restored.
    Trash { ref_id: RefId },
    /// Take a ref out of the trash.
    Restore { ref_id: RefId },
    /// List a collection's board items in paint order, bottom first.
    Board { collection: String },
    /// Put a sticky note on a collection's board.
    AddNote {
        collection: String,
        text: String,
        #[arg(
            long,
            default_value = "sand",
            value_parser = PossibleValuesParser::new(NoteColor::ALL.map(NoteColor::as_str))
                .try_map(|color| color.parse::<NoteColor>()),
        )]
        color: NoteColor,
        /// The note's center in world units. Without it the note goes beside the board's items.
        #[arg(long, requires = "y", allow_negative_numbers = true)]
        x: Option<f64>,
        #[arg(long, requires = "x", allow_negative_numbers = true)]
        y: Option<f64>,
    },
    /// Serve the library to an agent over MCP on stdin and stdout.
    Mcp,
}

#[derive(Debug, Subcommand)]
enum CollectionsCmd {
    List,
    Create {
        name: String,
    },
    /// Rename a collection, given by name or id.
    Rename {
        collection: String,
        name: String,
    },
    /// Delete a collection and its board. Its refs stay in the library.
    Delete {
        collection: String,
    },
}

/// Runs `refhaven` with `args`, the program name first, and answers its exit code.
pub fn run_cli<I, T>(
    args: I,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = if error.use_stderr() {
                write!(stderr, "{}", error.render())
            } else {
                write!(stdout, "{}", error.render())
            };
            return u8::try_from(error.exit_code()).unwrap_or(2);
        }
    };
    match run(cli, stdin, stdout, stderr) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(stderr, "error: {error}");
            1
        }
    }
}

fn run(
    cli: Cli,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<u8, Error> {
    let mut library = match &cli.data_dir {
        Some(dir) => Library::open(std::path::absolute(dir)?)?,
        None => Library::open_default()?,
    };
    let library = &mut library;
    let mut out = Out {
        json: cli.json,
        w: stdout,
    };
    match cli.command {
        Cmd::Collections { action } => collections(library, action, &mut out)?,
        Cmd::Add {
            paths,
            collection,
            tags,
            note,
            source,
        } => {
            let options =
                ImageOptions::resolve(library, collection.as_deref(), tags, note, source)?;
            options.check_tags(library)?;
            return add(library, &paths, &options, &mut out, stderr);
        }
        Cmd::ImportPur { path, name } => {
            let import = actions::import_pur(library, &path, name)?;
            out.emit(&import, |w| write_import(w, &import))?;
        }
        Cmd::List {
            collection,
            tag,
            query,
            trashed,
        } => {
            let query = RefQuery {
                collection: collection.as_deref(),
                tag,
                query,
                include_trashed: trashed,
            };
            out.refs(&actions::list_refs(library, query)?)?;
        }
        Cmd::Search {
            query,
            collection,
            tag,
        } => {
            let query = RefQuery {
                collection: collection.as_deref(),
                tag,
                query: Some(query),
                include_trashed: false,
            };
            out.refs(&actions::search_refs(library, query)?)?;
        }
        Cmd::Show { ref_id } => {
            let detail = actions::get_ref(library, ref_id)?;
            out.emit(&detail, |w| write_detail(w, &detail))?;
        }
        Cmd::Update {
            ref_id,
            name,
            note,
            clear_note,
            source,
            clear_source,
        } => {
            let note = if clear_note {
                Some(None)
            } else {
                note.map(Some)
            };
            let source = if clear_source {
                Some(None)
            } else {
                source.map(Some)
            };
            let record = actions::update_ref(library, ref_id, name, note, source)?;
            out.emit(&record, |w| writeln!(w, "Updated {}", ref_line(&record)))?;
        }
        Cmd::Tag { ref_id, tags } => {
            let tags = actions::tag_ref(library, ref_id, &tags)?;
            out.emit(&tags, |w| {
                writeln!(w, "{ref_id} tags: {}", tag_list(&tags.tags))
            })?;
        }
        Cmd::Untag { ref_id, tags } => {
            let tags = actions::untag_ref(library, ref_id, &tags)?;
            out.emit(&tags, |w| {
                writeln!(w, "{ref_id} tags: {}", tag_list(&tags.tags))
            })?;
        }
        Cmd::Trash { ref_id } => {
            let record = actions::trash_ref(library, ref_id)?;
            out.emit(&record, |w| writeln!(w, "Trashed {}", ref_line(&record)))?;
        }
        Cmd::Restore { ref_id } => {
            let record = actions::restore_ref(library, ref_id)?;
            out.emit(&record, |w| writeln!(w, "Restored {}", ref_line(&record)))?;
        }
        Cmd::Board { collection } => {
            let board = actions::board(library, &collection)?;
            out.emit(&board, |w| write_board(w, &board))?;
        }
        Cmd::AddNote {
            collection,
            text,
            color,
            x,
            y,
        } => {
            let at = x.zip(y).map(|(x, y)| WorldPt::new(x, y));
            let placed = actions::add_note(library, &collection, &text, color, at)?;
            let center = placed.item.center;
            out.emit(&placed, |w| {
                writeln!(
                    w,
                    "Added note {} at ({:.0}, {:.0})",
                    placed.item.id, center.x, center.y
                )
            })?;
        }
        Cmd::Mcp => {
            let _ = writeln!(
                stderr,
                "refhaven mcp: serving {} on stdio",
                library.data_dir().display()
            );
            mcp::serve(library, stdin, out.w, stderr)?;
        }
    }
    Ok(0)
}

fn collections(
    library: &mut Library,
    action: CollectionsCmd,
    out: &mut Out<'_>,
) -> Result<(), Error> {
    let (collection, verb) = match action {
        CollectionsCmd::List => {
            let collections = actions::list_collections(library)?;
            return out.emit(&collections, |w| {
                collections
                    .iter()
                    .try_for_each(|collection| writeln!(w, "{}", collection_line(collection)))
            });
        }
        CollectionsCmd::Create { name } => (actions::create_collection(library, &name)?, "Created"),
        CollectionsCmd::Rename { collection, name } => (
            actions::rename_collection(library, &collection, &name)?,
            "Renamed",
        ),
        CollectionsCmd::Delete { collection } => {
            (actions::delete_collection(library, &collection)?, "Deleted")
        }
    };
    out.emit(&collection, |w| {
        writeln!(w, "{verb} collection {}", collection_line(&collection))
    })
}

/// Adds each file in turn. A file that fails is reported and skipped, and makes the exit
/// code 1.
fn add(
    library: &mut Library,
    paths: &[PathBuf],
    options: &ImageOptions,
    out: &mut Out<'_>,
    stderr: &mut dyn Write,
) -> Result<u8, Error> {
    let mut added = Vec::new();
    let mut failed = Vec::new();
    for path in paths {
        match actions::add_image(library, path, None, options) {
            Ok(image) => {
                if !out.json {
                    let reused = if image.deduplicated {
                        " (same bytes as an image already stored)"
                    } else {
                        ""
                    };
                    let id = image.detail.record.id;
                    writeln!(out.w, "added {} as {id}{reused}", path.display())?;
                }
                added.push(image);
            }
            Err(error) => {
                if !out.json {
                    writeln!(stderr, "failed {}: {error}", path.display())?;
                }
                failed.push(json!({ "path": path, "error": error.to_string() }));
            }
        }
    }
    if out.json {
        out.emit(&json!({ "added": added, "failed": failed }), |_| Ok(()))?;
    }
    Ok(u8::from(!failed.is_empty()))
}

struct Out<'a> {
    json: bool,
    w: &'a mut dyn Write,
}

impl Out<'_> {
    fn emit<T: Serialize>(
        &mut self,
        value: &T,
        human: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Result<(), Error> {
        if self.json {
            serde_json::to_writer_pretty(&mut *self.w, value)?;
            writeln!(self.w)?;
        } else {
            human(self.w)?;
        }
        Ok(())
    }

    fn refs(&mut self, refs: &[RefView]) -> Result<(), Error> {
        self.emit(&refs, |w| {
            if refs.is_empty() {
                return writeln!(w, "No refs.");
            }
            refs.iter()
                .try_for_each(|record| writeln!(w, "{}", ref_line(record)))
        })
    }
}

fn collection_line(collection: &CollectionView) -> String {
    format!("{}  {}", collection.id, collection.name)
}

fn ref_line(record: &RefView) -> String {
    let trashed = if record.trashed { "  [trashed]" } else { "" };
    let size = format!("{}x{}", record.width, record.height);
    format!("{}  {size:>11}  {}{trashed}", record.id, record.name)
}

fn tag_list(tags: &[String]) -> String {
    if tags.is_empty() {
        "(none)".to_owned()
    } else {
        tags.join(", ")
    }
}

fn write_import(w: &mut dyn Write, import: &PurImportView) -> io::Result<()> {
    writeln!(
        w,
        "Imported into collection {}",
        collection_line(&import.collection)
    )?;
    let rows = [
        ("images", import.images),
        ("deduplicated", import.deduplicated),
        ("notes", import.notes),
        ("skipped", import.skipped),
    ];
    rows.iter()
        .try_for_each(|(label, count)| writeln!(w, "{label:<12} {count}"))?;
    if import.used_fallback {
        writeln!(
            w,
            "The file is not a readable PureRef 1.x board, so its embedded images were \
             recovered and placed side by side."
        )?;
    }
    Ok(())
}

fn write_detail(w: &mut dyn Write, detail: &RefDetailView) -> io::Result<()> {
    let record = &detail.record;
    let none = || "(none)".to_owned();
    let collections = detail
        .collections
        .iter()
        .map(|collection| format!("{} ({})", collection.name, collection.id))
        .collect::<Vec<_>>();
    let rows = [
        ("id", record.id.to_string()),
        ("name", record.name.clone()),
        ("note", record.note.clone().unwrap_or_else(none)),
        ("source", record.source_url.clone().unwrap_or_else(none)),
        ("tags", tag_list(&detail.tags)),
        ("collections", tag_list(&collections)),
        ("pixels", format!("{}x{}", record.width, record.height)),
        ("type", record.mime.to_owned()),
        ("bytes", record.byte_size.to_string()),
        ("sha256", record.sha256.clone()),
        ("file", record.blob_path.display().to_string()),
        (
            "trashed",
            if record.trashed { "yes" } else { "no" }.to_owned(),
        ),
    ];
    rows.iter()
        .try_for_each(|(label, value)| writeln!(w, "{label:<12} {value}"))
}

fn write_board(w: &mut dyn Write, board: &BoardView) -> io::Result<()> {
    let collection = &board.collection;
    let camera = collection.camera;
    writeln!(
        w,
        "{} ({})  camera ({:.0}, {:.0}) zoom {}",
        collection.name, collection.id, camera.origin.x, camera.origin.y, camera.zoom
    )?;
    if board.items.is_empty() {
        return writeln!(w, "No items.");
    }
    for (index, entry) in board.items.iter().enumerate() {
        let item = &entry.item;
        let shows = match &item.kind {
            CanvasItemKind::Image { ref_id, .. } => match &entry.ref_name {
                Some(name) => format!("image {ref_id} {name:?}"),
                None => format!("image {ref_id}"),
            },
            CanvasItemKind::Note { text, color } => format!("note  {color} {text:?}"),
            CanvasItemKind::Group { label } => {
                format!("group {}", label.as_deref().unwrap_or("(unlabeled)"))
            }
        };
        writeln!(
            w,
            "{:>3}. {}  at ({:.0}, {:.0})  {:.0}x{:.0}  {shows}",
            index + 1,
            item.id,
            item.center.x,
            item.center.y,
            item.width,
            item.height
        )?;
    }
    Ok(())
}
