//! A Model Context Protocol server over stdio: one JSON-RPC 2.0 message per line in, one
//! response per request line out. Diagnostics go to the log writer, never to the output. A line
//! over `MAX_LINE_BYTES` is refused without being held in memory.

use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::str::FromStr;

use refhaven_core::{CollectionId, CoreError, Library, NoteColor, RefId, WorldPt};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};

use crate::Error;
use crate::actions::{self, ImageOptions, RefQuery};

/// Newest first. `initialize` echoes the client's version when it is listed here.
pub const PROTOCOL_VERSIONS: [&str; 2] = ["2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;
const RESOURCE_NOT_FOUND: i64 = -32002;

/// The longest line the server reads as a message, not counting its newline.
pub const MAX_LINE_BYTES: usize = 4 * 1024 * 1024;
/// How much of the line buffer is kept from one message to the next.
const KEPT_LINE_BYTES: usize = 64 * 1024;

/// Answers each request read from `input` until it ends. Only a failure to read input or
/// write output stops the loop.
pub fn serve(
    library: &mut Library,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    log: &mut dyn Write,
) -> io::Result<()> {
    let mut line = Vec::new();
    loop {
        let reply = match read_line(input, &mut line)? {
            Line::End => return Ok(()),
            Line::TooLong => {
                let _ = writeln!(
                    log,
                    "refhaven mcp: dropped a message over {MAX_LINE_BYTES} bytes"
                );
                Some(failure(
                    Value::Null,
                    INVALID_REQUEST,
                    format!("request exceeds maximum size of {MAX_LINE_BYTES} bytes"),
                ))
            }
            Line::Read if line.iter().all(u8::is_ascii_whitespace) => None,
            Line::Read => handle_line(library, &line, log),
        };
        line.clear();
        line.shrink_to(KEPT_LINE_BYTES);
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
}

/// What `read_line` came to.
enum Line {
    /// The input ended.
    End,
    /// A line, now in the buffer without its newline.
    Read,
    /// A line over `MAX_LINE_BYTES`, read to its end and dropped.
    TooLong,
}

/// Reads the next line into `line`, which must be empty. The buffer never grows past
/// `MAX_LINE_BYTES`: a longer line is taken from the input a chunk at a time and not kept.
fn read_line(input: &mut dyn BufRead, line: &mut Vec<u8>) -> io::Result<Line> {
    let mut too_long = false;
    loop {
        let chunk = match input.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if chunk.is_empty() {
            return Ok(if too_long {
                Line::TooLong
            } else if line.is_empty() {
                Line::End
            } else {
                Line::Read
            });
        }
        let newline = chunk.iter().position(|&byte| byte == b'\n');
        let text = &chunk[..newline.unwrap_or(chunk.len())];
        if line.len() + text.len() > MAX_LINE_BYTES {
            too_long = true;
            line.clear();
        } else if !too_long {
            line.extend_from_slice(text);
        }
        let used = text.len() + usize::from(newline.is_some());
        input.consume(used);
        if newline.is_some() {
            return Ok(if too_long { Line::TooLong } else { Line::Read });
        }
    }
}

fn handle_line(library: &mut Library, line: &[u8], log: &mut dyn Write) -> Option<Value> {
    match serde_json::from_slice::<Value>(line) {
        Err(error) => {
            let _ = writeln!(log, "refhaven mcp: unreadable message: {error}");
            Some(failure(
                Value::Null,
                PARSE_ERROR,
                format!("parse error: {error}"),
            ))
        }
        Ok(Value::Array(batch)) if batch.is_empty() => Some(failure(
            Value::Null,
            INVALID_REQUEST,
            "empty batch".to_owned(),
        )),
        Ok(Value::Array(batch)) => {
            let replies: Vec<Value> = batch
                .into_iter()
                .filter_map(|message| handle_message(library, message, log))
                .collect();
            (!replies.is_empty()).then_some(Value::Array(replies))
        }
        Ok(message) => handle_message(library, message, log),
    }
}

/// A message's `id` member. MCP takes a string or an integer as a request's id, so any other
/// value, `null` among them, is `Invalid`.
enum Id {
    Missing,
    Valid(Value),
    Invalid,
}

impl Id {
    fn of(id: Option<Value>) -> Self {
        match id {
            None => Self::Missing,
            Some(Value::String(id)) => Self::Valid(Value::String(id)),
            Some(Value::Number(id)) if id.is_i64() || id.is_u64() => Self::Valid(Value::Number(id)),
            Some(_) => Self::Invalid,
        }
    }

    /// The id an error names: the message's own when it is valid, and `null` otherwise.
    fn echo(self) -> Value {
        match self {
            Self::Valid(id) => id,
            Self::Missing | Self::Invalid => Value::Null,
        }
    }
}

/// Answers a request, or `None` for a notification or a response from the client.
fn handle_message(library: &mut Library, message: Value, log: &mut dyn Write) -> Option<Value> {
    let Value::Object(mut message) = message else {
        return Some(failure(
            Value::Null,
            INVALID_REQUEST,
            "a message must be a JSON object".to_owned(),
        ));
    };
    let id = Id::of(message.remove("id"));
    let method = match message.remove("method") {
        Some(Value::String(method))
            if message.get("jsonrpc").and_then(Value::as_str) == Some("2.0") =>
        {
            method
        }
        None if !matches!(id, Id::Missing)
            && (message.contains_key("result") || message.contains_key("error")) =>
        {
            return None;
        }
        _ => {
            return Some(failure(
                id.echo(),
                INVALID_REQUEST,
                "expected a JSON-RPC 2.0 request with a method".to_owned(),
            ));
        }
    };
    let id = match id {
        Id::Valid(id) => id,
        Id::Missing => {
            if !method.starts_with("notifications/") {
                let _ = writeln!(log, "refhaven mcp: ignored {method:?} sent without an id");
            }
            return None;
        }
        Id::Invalid => {
            return Some(failure(
                Value::Null,
                INVALID_REQUEST,
                "a request id must be a string or an integer".to_owned(),
            ));
        }
    };
    let params = message.remove("params").unwrap_or_else(|| json!({}));
    Some(match dispatch(library, &method, params) {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => failure(id, error.code, error.message),
    })
}

fn failure(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

struct RpcError {
    code: i64,
    message: String,
}

impl RpcError {
    fn invalid_params(message: impl Into<String>) -> Self {
        Self {
            code: INVALID_PARAMS,
            message: message.into(),
        }
    }
}

fn dispatch(library: &mut Library, method: &str, params: Value) -> Result<Value, RpcError> {
    match method {
        "initialize" => Ok(initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => {
            Ok(json!({ "tools": TOOLS.iter().map(Tool::describe).collect::<Vec<_>>() }))
        }
        "tools/call" => call_tool(library, params),
        "resources/list" => Ok(json!({ "resources": resource_list() })),
        "resources/templates/list" => Ok(json!({ "resourceTemplates": resource_templates() })),
        "resources/read" => read_resource(library, params),
        _ => Err(RpcError {
            code: METHOD_NOT_FOUND,
            message: format!("method not found: {method}"),
        }),
    }
}

fn initialize(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    let version = PROTOCOL_VERSIONS
        .into_iter()
        .find(|&version| Some(version) == requested)
        .unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {}, "resources": {} },
        "serverInfo": { "name": "refhaven", "version": env!("CARGO_PKG_VERSION") },
        "instructions": "Refhaven is a local library of reference images (refs). Collections are \
            boards that arrange refs and sticky notes on a canvas. Tools that take a collection \
            accept its id or its name, ignoring case.",
    })
}

fn parse<T: DeserializeOwned>(params: Value) -> Result<T, RpcError> {
    serde_json::from_value(params)
        .map_err(|error| RpcError::invalid_params(format!("invalid params: {error}")))
}

#[derive(Deserialize)]
struct CallParams {
    name: String,
    #[serde(default)]
    arguments: Option<Value>,
}

fn call_tool(library: &mut Library, params: Value) -> Result<Value, RpcError> {
    let CallParams { name, arguments } = parse(params)?;
    let tool = TOOLS
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| RpcError::invalid_params(format!("unknown tool: {name}")))?;
    let arguments = arguments.unwrap_or_else(|| json!({}));
    let (text, is_error) = match (tool.call)(library, arguments) {
        Ok(text) => (text, false),
        Err(CallError::Arguments(message)) => return Err(RpcError::invalid_params(message)),
        Err(CallError::Failed(error)) => (error.to_string(), true),
    };
    Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
}

/// Arguments that do not fit the tool's schema are a protocol error. A well-formed call the
/// library turns down is a tool result with `isError`, so the agent can read why.
enum CallError {
    Arguments(String),
    Failed(Error),
}

impl From<Error> for CallError {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

fn arguments<T: DeserializeOwned>(arguments: Value) -> Result<T, CallError> {
    serde_json::from_value(arguments)
        .map_err(|error| CallError::Arguments(format!("invalid arguments: {error}")))
}

fn text(value: &impl Serialize) -> Result<String, CallError> {
    serde_json::to_string_pretty(value).map_err(|error| CallError::Failed(error.into()))
}

struct Tool {
    name: &'static str,
    description: &'static str,
    input_schema: fn() -> Value,
    call: fn(&mut Library, Value) -> Result<String, CallError>,
}

impl Tool {
    fn describe(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": (self.input_schema)(),
        })
    }
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn string(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn uuid(description: &str) -> Value {
    json!({ "type": "string", "format": "uuid", "description": description })
}

fn tags(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "minItems": 1, "description": description })
}

const COLLECTION: &str = "A collection's id or name (case is ignored).";
const REF_ID: &str = "The ref's id.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArgs {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameArgs {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListRefsArgs {
    collection: Option<String>,
    tag: Option<String>,
    query: Option<String>,
    #[serde(default)]
    include_trashed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchArgs {
    query: String,
    collection: Option<String>,
    tag: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefArgs {
    ref_id: RefId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddImageArgs {
    path: PathBuf,
    name: Option<String>,
    collection: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    note: Option<String>,
    source_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportPurArgs {
    path: PathBuf,
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateRefArgs {
    ref_id: RefId,
    name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    note: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    source_url: Option<Option<String>>,
}

/// Tells a field set to `null`, `Some(None)`, from one left out, `None`.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TagsArgs {
    ref_id: RefId,
    tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CollectionArgs {
    collection: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddNoteArgs {
    collection: String,
    text: String,
    color: Option<NoteColor>,
    x: Option<f64>,
    y: Option<f64>,
}

const TOOLS: [Tool; 14] = [
    Tool {
        name: "list_collections",
        description: "List every collection, oldest first. Each collection is a board.",
        input_schema: || object(json!({}), &[]),
        call: |library, args| {
            let NoArgs {} = arguments(args)?;
            text(&actions::list_collections(library)?)
        },
    },
    Tool {
        name: "create_collection",
        description: "Create an empty collection.",
        input_schema: || object(json!({ "name": string("1 to 255 characters.") }), &["name"]),
        call: |library, args| {
            let NameArgs { name } = arguments(args)?;
            text(&actions::create_collection(library, &name)?)
        },
    },
    Tool {
        name: "list_refs",
        description: "List refs (saved images), newest first, keeping those that match every \
            filter given. Trashed refs are left out unless include_trashed is true.",
        input_schema: || {
            object(
                json!({
                    "collection": string("Only refs on this collection's board, by id or name."),
                    "tag": string("Only refs with this tag."),
                    "query": string("Only refs whose name, note, source URL, or tags hold every word, as a prefix."),
                    "include_trashed": { "type": "boolean", "default": false, "description": "Include refs in the trash." },
                }),
                &[],
            )
        },
        call: |library, args| {
            let ListRefsArgs {
                collection,
                tag,
                query,
                include_trashed,
            } = arguments(args)?;
            let query = RefQuery {
                collection: collection.as_deref(),
                tag,
                query,
                include_trashed,
            };
            text(&actions::list_refs(library, query)?)
        },
    },
    Tool {
        name: "search_refs",
        description: "Full-text search of ref names, notes, source URLs, and tags. Every word \
            must match, as a prefix. Best matches first; trashed refs are left out.",
        input_schema: || {
            object(
                json!({
                    "query": string("Words to match."),
                    "collection": string(COLLECTION),
                    "tag": string("Only refs with this tag."),
                }),
                &["query"],
            )
        },
        call: |library, args| {
            let SearchArgs {
                query,
                collection,
                tag,
            } = arguments(args)?;
            let query = RefQuery {
                collection: collection.as_deref(),
                tag,
                query: Some(query),
                include_trashed: false,
            };
            text(&actions::search_refs(library, query)?)
        },
    },
    Tool {
        name: "get_ref",
        description: "Everything about one ref: name, note, source URL, tags, collections, pixel \
            size, MIME type, byte size, SHA-256, the stored file's path, and whether it is trashed.",
        input_schema: || object(json!({ "ref_id": uuid(REF_ID) }), &["ref_id"]),
        call: |library, args| {
            let RefArgs { ref_id } = arguments(args)?;
            text(&actions::get_ref(library, ref_id)?)
        },
    },
    Tool {
        name: "add_image",
        description: "Save a PNG, JPEG, WebP, or GIF file (50 MiB at most) to the library. \
            Given a collection, also place it on that board. Answers the new ref, whether the \
            library already held the same bytes (deduplicated), and the board item placed.",
        input_schema: || {
            object(
                json!({
                    "path": string("Path to the image file. Use an absolute path; a relative one resolves against the server's working directory."),
                    "name": string("The ref's name. Defaults to the file name."),
                    "collection": string(COLLECTION),
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to add." },
                    "note": string("A note about the image."),
                    "source_url": string("Where the image came from, an http(s) URL."),
                }),
                &["path"],
            )
        },
        call: |library, args| {
            let AddImageArgs {
                path,
                name,
                collection,
                tags,
                note,
                source_url,
            } = arguments(args)?;
            let options =
                ImageOptions::resolve(library, collection.as_deref(), tags, note, source_url)?;
            text(&actions::add_image(library, &path, name, &options)?)
        },
    },
    Tool {
        name: "import_pur",
        description: "Import a PureRef .pur file (512 MiB at most) into a new collection. A \
            PureRef 1.x board keeps its layout, and its texts become notes. Any other file gives \
            up only its embedded images, placed side by side (used_fallback). Answers the new \
            collection, how many image items (images) and notes it placed, how many of those \
            image items reuse the ref of an earlier one showing the same image (deduplicated), \
            and how many items it could not import (skipped).",
        input_schema: || {
            object(
                json!({
                    "path": string("Path to the .pur file. Use an absolute path; a relative one resolves against the server's working directory."),
                    "name": string("The new collection's name, 1 to 255 characters. Defaults to the file's name without its extension."),
                }),
                &["path"],
            )
        },
        call: |library, args| {
            let ImportPurArgs { path, name } = arguments(args)?;
            text(&actions::import_pur(library, &path, name)?)
        },
    },
    Tool {
        name: "update_ref",
        description: "Change a ref's name, note, or source URL. A field left out stays as it \
            is; a note or source_url of null or \"\" clears it.",
        input_schema: || {
            object(
                json!({
                    "ref_id": uuid(REF_ID),
                    "name": string("1 to 255 characters."),
                    "note": { "type": ["string", "null"], "description": "The new note, or null to clear it." },
                    "source_url": { "type": ["string", "null"], "description": "An http(s) URL, or null to clear it." },
                }),
                &["ref_id"],
            )
        },
        call: |library, args| {
            let UpdateRefArgs {
                ref_id,
                name,
                note,
                source_url,
            } = arguments(args)?;
            text(&actions::update_ref(
                library, ref_id, name, note, source_url,
            )?)
        },
    },
    Tool {
        name: "tag_ref",
        description: "Add tags to a ref. Tags are lowercased with runs of spaces collapsed. \
            Answers the ref's tags.",
        input_schema: || {
            object(
                json!({ "ref_id": uuid(REF_ID), "tags": tags("Tags to add, 1 to 50 characters each.") }),
                &["ref_id", "tags"],
            )
        },
        call: |library, args| {
            let TagsArgs { ref_id, tags } = arguments(args)?;
            text(&actions::tag_ref(library, ref_id, &tags)?)
        },
    },
    Tool {
        name: "untag_ref",
        description: "Remove tags from a ref. Answers the ref's tags.",
        input_schema: || {
            object(
                json!({ "ref_id": uuid(REF_ID), "tags": tags("Tags to remove.") }),
                &["ref_id", "tags"],
            )
        },
        call: |library, args| {
            let TagsArgs { ref_id, tags } = arguments(args)?;
            text(&actions::untag_ref(library, ref_id, &tags)?)
        },
    },
    Tool {
        name: "trash_ref",
        description: "Move a ref to the trash. It disappears from boards and lists until restored.",
        input_schema: || object(json!({ "ref_id": uuid(REF_ID) }), &["ref_id"]),
        call: |library, args| {
            let RefArgs { ref_id } = arguments(args)?;
            text(&actions::trash_ref(library, ref_id)?)
        },
    },
    Tool {
        name: "restore_ref",
        description: "Take a ref out of the trash.",
        input_schema: || object(json!({ "ref_id": uuid(REF_ID) }), &["ref_id"]),
        call: |library, args| {
            let RefArgs { ref_id } = arguments(args)?;
            text(&actions::restore_ref(library, ref_id)?)
        },
    },
    Tool {
        name: "get_board",
        description: "A collection's board: its saved camera and its items in paint order, \
            bottom first, each with its position (center), size, rotation, and what it shows.",
        input_schema: || object(json!({ "collection": string(COLLECTION) }), &["collection"]),
        call: |library, args| {
            let CollectionArgs { collection } = arguments(args)?;
            text(&actions::board(library, &collection)?)
        },
    },
    Tool {
        name: "add_note",
        description: "Put a sticky note on a collection's board, above every item. Without x \
            and y it goes beside the board's items.",
        input_schema: || {
            object(
                json!({
                    "collection": string(COLLECTION),
                    "text": string("The note's text."),
                    "color": { "type": "string", "enum": NoteColor::ALL.map(NoteColor::as_str), "default": "sand" },
                    "x": { "type": "number", "description": "The note's center in world units. Give y too." },
                    "y": { "type": "number", "description": "The note's center in world units. Give x too." },
                }),
                &["collection", "text"],
            )
        },
        call: |library, args| {
            let AddNoteArgs {
                collection,
                text: note,
                color,
                x,
                y,
            } = arguments(args)?;
            let at = match (x, y) {
                (Some(x), Some(y)) => Some(WorldPt::new(x, y)),
                (None, None) => None,
                _ => return Err(CallError::Arguments("give x and y together".to_owned())),
            };
            let color = color.unwrap_or(NoteColor::Sand);
            text(&actions::add_note(library, &collection, &note, color, at)?)
        },
    },
];

/// The resources a client can read.
enum Resource {
    Collections,
    Library,
    Collection(CollectionId),
    Ref(RefId),
}

impl FromStr for Resource {
    type Err = RpcError;

    fn from_str(uri: &str) -> Result<Self, Self::Err> {
        let invalid = || RpcError::invalid_params(format!("unknown resource uri: {uri}"));
        let path = uri.strip_prefix("refhaven://").ok_or_else(invalid)?;
        match path.split_once('/') {
            None if path == "collections" => Ok(Self::Collections),
            None if path == "library" => Ok(Self::Library),
            Some(("collection", id)) => id.parse().map(Self::Collection).map_err(|_| invalid()),
            Some(("ref", id)) => id.parse().map(Self::Ref).map_err(|_| invalid()),
            _ => Err(invalid()),
        }
    }
}

fn resource_list() -> Value {
    json!([
        {
            "uri": "refhaven://collections",
            "name": "Collections",
            "description": "Every collection, oldest first.",
            "mimeType": "application/json",
        },
        {
            "uri": "refhaven://library",
            "name": "Library summary",
            "description": "Where the library lives and how many collections, refs, and trashed refs it holds.",
            "mimeType": "application/json",
        },
    ])
}

fn resource_templates() -> Value {
    json!([
        {
            "uriTemplate": "refhaven://collection/{id}",
            "name": "Collection board",
            "description": "A collection and its board items in paint order.",
            "mimeType": "application/json",
        },
        {
            "uriTemplate": "refhaven://ref/{id}",
            "name": "Ref",
            "description": "Everything about one ref.",
            "mimeType": "application/json",
        },
    ])
}

#[derive(Deserialize)]
struct ReadParams {
    uri: String,
}

fn read_resource(library: &Library, params: Value) -> Result<Value, RpcError> {
    let ReadParams { uri } = parse(params)?;
    let contents = match uri.parse::<Resource>()? {
        Resource::Collections => actions::list_collections(library).and_then(|v| json_text(&v)),
        Resource::Library => actions::library_summary(library).and_then(|v| json_text(&v)),
        Resource::Collection(id) => actions::board_by_id(library, id).and_then(|v| json_text(&v)),
        Resource::Ref(id) => actions::get_ref(library, id).and_then(|v| json_text(&v)),
    };
    let text = contents.map_err(|error| match error {
        Error::Core(CoreError::NotFound(entity)) => RpcError {
            code: RESOURCE_NOT_FOUND,
            message: format!("resource not found: {entity}"),
        },
        other => RpcError {
            code: INTERNAL_ERROR,
            message: other.to_string(),
        },
    })?;
    Ok(json!({ "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] }))
}

fn json_text(value: &impl Serialize) -> Result<String, Error> {
    Ok(serde_json::to_string_pretty(value)?)
}
