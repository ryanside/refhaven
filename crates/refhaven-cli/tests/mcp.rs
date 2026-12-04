//! The MCP server, driven in memory through `serve` and over real stdio through the binary.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use common::{
    BIN, import_counts, names, path_str, shown, write_oversized, write_png, write_pur_board,
};
use refhaven_cli::mcp::{MAX_LINE_BYTES, serve};
use refhaven_core::Library;
use serde_json::{Value, json};
use tempfile::TempDir;

const MISSING_REF: &str = "01a2427a-b175-7258-afae-2d07975401fe";

struct Server {
    dir: TempDir,
    library: Library,
    next_id: i64,
}

impl Server {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        Self {
            dir,
            library,
            next_id: 0,
        }
    }

    fn files(&self) -> &Path {
        self.dir.path()
    }

    /// Feeds raw input to the server and answers each line it wrote, parsed.
    fn send_bytes(&mut self, input: &[u8]) -> Vec<Value> {
        self.serve(&mut Cursor::new(input))
    }

    /// Runs the server over `input` until it ends and answers each line it wrote, parsed.
    fn serve(&mut self, input: &mut dyn BufRead) -> Vec<Value> {
        let mut output = Vec::new();
        let mut log = Vec::new();
        serve(&mut self.library, input, &mut output, &mut log).unwrap();
        String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn send(&mut self, input: &str) -> Vec<Value> {
        self.send_bytes(input.as_bytes())
    }

    /// Sends one request and answers the whole response.
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let request =
            json!({ "jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params });
        let replies = self.send(&format!("{request}\n"));
        assert_eq!(replies.len(), 1, "{replies:?}");
        let reply = replies.into_iter().next().unwrap();
        assert_eq!(reply["jsonrpc"], "2.0");
        assert_eq!(reply["id"], self.next_id);
        reply
    }

    fn result(&mut self, method: &str, params: Value) -> Value {
        let reply = self.request(method, params);
        assert!(reply.get("error").is_none(), "{reply}");
        reply["result"].clone()
    }

    fn error_code(&mut self, method: &str, params: Value) -> i64 {
        let reply = self.request(method, params);
        reply["error"]["code"]
            .as_i64()
            .unwrap_or_else(|| panic!("no error in {reply}"))
    }

    fn call(&mut self, tool: &str, arguments: Value) -> (bool, String) {
        let result = self.result(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 1);
        assert_eq!(content[0]["type"], "text");
        (
            result["isError"].as_bool().unwrap(),
            content[0]["text"].as_str().unwrap().to_owned(),
        )
    }

    /// Calls a tool that must succeed and parses its JSON text.
    fn tool(&mut self, tool: &str, arguments: Value) -> Value {
        let (is_error, text) = self.call(tool, arguments);
        assert!(!is_error, "{tool} failed: {text}");
        serde_json::from_str(&text).unwrap()
    }

    /// Calls a tool that must fail as a tool result and answers its message.
    fn tool_error(&mut self, tool: &str, arguments: Value) -> String {
        let (is_error, text) = self.call(tool, arguments);
        assert!(is_error, "{tool} succeeded: {text}");
        text
    }

    fn png(&self, name: &str, seed: u8) -> String {
        path_str(&write_png(self.files(), name, seed)).to_owned()
    }

    fn read(&mut self, uri: &str) -> Value {
        let result = self.result("resources/read", json!({ "uri": uri }));
        let contents = &result["contents"][0];
        assert_eq!(contents["uri"], uri);
        assert_eq!(contents["mimeType"], "application/json");
        serde_json::from_str(contents["text"].as_str().unwrap()).unwrap()
    }
}

fn ids(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect()
}

/// How many image files the library holds on disk.
fn blob_files(server: &Server) -> usize {
    let Ok(prefixes) = fs::read_dir(server.files().join("library").join("blobs")) else {
        return 0;
    };
    prefixes
        .map(|prefix| fs::read_dir(prefix.unwrap().path()).unwrap().count())
        .sum()
}

#[test]
fn initialize_echoes_a_supported_protocol_version_or_offers_the_latest() {
    let mut server = Server::new();
    for (requested, answered) in [
        ("2024-11-05", "2024-11-05"),
        ("2025-03-26", "2025-03-26"),
        ("1999-01-01", "2025-03-26"),
    ] {
        let result = server.result(
            "initialize",
            json!({ "protocolVersion": requested, "capabilities": {}, "clientInfo": { "name": "test", "version": "0" } }),
        );
        assert_eq!(result["protocolVersion"], answered);
        assert_eq!(result["serverInfo"]["name"], "refhaven");
        assert_eq!(result["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(result["capabilities"]["tools"].is_object());
        assert!(result["capabilities"]["resources"].is_object());
    }
}

#[test]
fn notifications_and_client_responses_get_no_reply() {
    let mut server = Server::new();
    let replies = server.send(concat!(
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"create_collection","arguments":{"name":"Ghost"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":"x","result":{}}"#,
        "\n\n",
        r#"{"jsonrpc":"2.0","id":"after","method":"ping"}"#,
        "\n",
    ));
    assert_eq!(
        replies,
        [json!({ "jsonrpc": "2.0", "id": "after", "result": {} })]
    );
    let names: Vec<_> = server
        .tool("list_collections", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].clone())
        .collect();
    assert_eq!(names, ["Inbox"]);
}

#[test]
fn tools_list_gives_every_tool_a_schema_and_every_listed_tool_answers() {
    let mut server = Server::new();
    let tools = server.result("tools/list", json!({}))["tools"]
        .as_array()
        .unwrap()
        .clone();
    let names: BTreeSet<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    let expected = BTreeSet::from([
        "list_collections",
        "create_collection",
        "list_refs",
        "search_refs",
        "get_ref",
        "add_image",
        "import_pur",
        "update_ref",
        "tag_ref",
        "untag_ref",
        "trash_ref",
        "restore_ref",
        "get_board",
        "add_note",
    ]);
    assert_eq!(names, expected);

    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{name}");
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object", "{name}");
        let properties = schema["properties"].as_object().unwrap();
        for required in schema["required"].as_array().unwrap() {
            assert!(
                properties.contains_key(required.as_str().unwrap()),
                "{name}: {required}"
            );
        }
        let reply = server.request("tools/call", json!({ "name": name, "arguments": {} }));
        let message = reply["error"]["message"].as_str().unwrap_or_default();
        assert!(!message.contains("unknown tool"), "{name}: {reply}");
    }
}

#[test]
fn tools_manage_refs_from_adding_to_restoring() {
    let mut server = Server::new();
    let board = server.tool("create_collection", json!({ "name": "Beach" }));
    let a = server.png("a.png", 1);

    let added = server.tool(
        "add_image",
        json!({
            "path": a,
            "name": "Sunset",
            "collection": "beach",
            "tags": ["Warm  Light", "sky"],
            "note": "hero shot",
            "source_url": "https://example.com/a",
        }),
    );
    let record = &added["ref"];
    let id = record["id"].as_str().unwrap().to_owned();
    assert_eq!(record["name"], "Sunset");
    assert_eq!(record["tags"], json!(["sky", "warm light"]));
    assert_eq!(record["note"], "hero shot");
    assert_eq!(record["source_url"], "https://example.com/a");
    assert_eq!(record["collections"][0]["id"], board["id"]);
    assert_eq!(added["deduplicated"], false);
    assert_eq!(added["placed"]["collection_id"], board["id"]);

    let again = server.tool("add_image", json!({ "path": a }));
    assert_eq!(again["deduplicated"], true);
    assert_eq!(again["ref"]["name"], "a.png");
    assert_eq!(again["ref"]["sha256"], record["sha256"]);
    assert_eq!(again["placed"], Value::Null);
    let other = again["ref"]["id"].as_str().unwrap().to_owned();

    assert_eq!(
        ids(&server.tool("list_refs", json!({}))),
        [other.as_str(), id.as_str()]
    );
    assert_eq!(
        ids(&server.tool("list_refs", json!({ "collection": "Beach" }))),
        [id.as_str()]
    );
    assert_eq!(
        ids(&server.tool("list_refs", json!({ "tag": "sky" }))),
        [id.as_str()]
    );
    assert_eq!(
        ids(&server.tool("search_refs", json!({ "query": "hero" }))),
        [id.as_str()]
    );
    assert_eq!(
        ids(&server.tool("search_refs", json!({ "query": "a.png" }))),
        [other.as_str()]
    );

    let detail = server.tool("get_ref", json!({ "ref_id": id }));
    assert_eq!(
        (detail["width"].as_u64(), detail["height"].as_u64()),
        (Some(8), Some(6))
    );
    assert_eq!(detail["mime"], "image/png");

    let updated = server.tool(
        "update_ref",
        json!({ "ref_id": id, "name": "Dusk", "note": null }),
    );
    assert_eq!(updated["name"], "Dusk");
    assert_eq!(updated["note"], Value::Null);
    assert_eq!(updated["source_url"], "https://example.com/a");
    let kept = server.tool("update_ref", json!({ "ref_id": id, "source_url": "" }));
    assert_eq!(
        (kept["name"].as_str(), kept["source_url"].as_str()),
        (Some("Dusk"), None)
    );

    let tagged = server.tool("tag_ref", json!({ "ref_id": id, "tags": ["Ocean"] }));
    assert_eq!(tagged["tags"], json!(["ocean", "sky", "warm light"]));
    let untagged = server.tool(
        "untag_ref",
        json!({ "ref_id": id, "tags": ["sky", "ocean"] }),
    );
    assert_eq!(untagged["tags"], json!(["warm light"]));

    let trashed = server.tool("trash_ref", json!({ "ref_id": id }));
    assert_eq!(trashed["trashed"], true);
    assert_eq!(ids(&server.tool("list_refs", json!({}))), [other.as_str()]);
    let with_trash = server.tool("list_refs", json!({ "include_trashed": true }));
    assert_eq!(with_trash.as_array().unwrap().len(), 2);
    assert!(
        server.tool("get_board", json!({ "collection": "Beach" }))["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let restored = server.tool("restore_ref", json!({ "ref_id": id }));
    assert_eq!(restored["trashed"], false);
    let items = server.tool("get_board", json!({ "collection": "Beach" }))["items"].clone();
    assert_eq!(items[0]["kind"]["ref_id"], id.as_str());
    assert_eq!(items[0]["ref_name"], "Dusk");
}

#[test]
fn add_image_saves_the_image_its_board_item_and_its_tags_together_or_not_at_all() {
    let mut server = Server::new();
    let a = server.png("a.png", 1);

    // The second tag is refused once the image, its board item, and the first tag are written.
    let refused = server.tool_error(
        "add_image",
        json!({ "path": a, "collection": "Inbox", "tags": ["first", " "] }),
    );
    assert!(refused.contains("tag"), "{refused}");
    assert_eq!(
        server.tool("list_refs", json!({ "include_trashed": true })),
        json!([])
    );
    assert_eq!(
        server.tool(
            "list_refs",
            json!({ "tag": "first", "include_trashed": true })
        ),
        json!([])
    );
    let board = server.tool("get_board", json!({ "collection": "Inbox" }));
    assert_eq!(board["items"], json!([]));
    assert_eq!(blob_files(&server), 0);

    let added = server.tool(
        "add_image",
        json!({ "path": a, "collection": "Inbox", "tags": ["first", "second"] }),
    );
    assert_eq!(added["ref"]["tags"], json!(["first", "second"]));
    let board = server.tool("get_board", json!({ "collection": "Inbox" }));
    assert_eq!(shown(&board), ["a.png"]);
    assert_eq!(blob_files(&server), 1);
}

#[test]
fn import_pur_lays_a_pureref_board_out_in_a_new_collection() {
    let mut server = Server::new();
    let path = path_str(&write_pur_board(server.files(), "Mood Board.pur")).to_owned();

    let import = server.tool("import_pur", json!({ "path": path }));
    assert_eq!(import["collection"]["name"], "Mood Board");
    assert_eq!(
        import_counts(&import),
        json!({ "images": 3, "deduplicated": 1, "notes": 2, "skipped": 0, "used_fallback": false })
    );

    let id = import["collection"]["id"].clone();
    let board = server.tool("get_board", json!({ "collection": id }));
    assert_eq!(board["collection"], import["collection"]);
    assert_eq!(
        shown(&board),
        ["Alpha", "Beta", "Alpha", "Warm light", "Cool shade"]
    );
    let items = &board["items"];
    assert_eq!(items[0]["kind"]["ref_id"], items[2]["kind"]["ref_id"]);
    let refs = server.tool("list_refs", json!({ "collection": id }));
    let mut ref_names = names(&refs);
    ref_names.sort_unstable();
    assert_eq!(ref_names, ["Alpha", "Beta"]);

    let named = server.tool("import_pur", json!({ "path": path, "name": "Picked" }));
    assert_eq!(named["collection"]["name"], "Picked");
    assert_eq!(
        names(&server.tool("list_collections", json!({}))),
        ["Inbox", "Mood Board", "Picked"]
    );
}

#[test]
fn import_pur_turns_a_file_away_whole_and_makes_no_collection() {
    let mut server = Server::new();
    let board = path_str(&write_pur_board(server.files(), "board.pur")).to_owned();
    let garbage = server.files().join("garbage.pur");
    std::fs::write(&garbage, "definitely not a board").unwrap();
    let missing = server.files().join("missing.pur");

    assert!(
        server
            .tool_error("import_pur", json!({ "path": garbage }))
            .contains("pur file")
    );
    assert!(
        server
            .tool_error("import_pur", json!({ "path": missing }))
            .contains("io:")
    );
    assert!(
        server
            .tool_error("import_pur", json!({ "path": board, "name": "  " }))
            .contains("collection name")
    );
    for arguments in [json!({}), json!({ "path": board, "collection": "Inbox" })] {
        assert_eq!(
            server.error_code(
                "tools/call",
                json!({ "name": "import_pur", "arguments": arguments })
            ),
            -32602
        );
    }

    assert_eq!(
        names(&server.tool("list_collections", json!({}))),
        ["Inbox"]
    );
    assert_eq!(server.tool("list_refs", json!({})), json!([]));
}

#[test]
fn add_note_goes_on_top_of_the_board() {
    let mut server = Server::new();
    let a = server.png("a.png", 1);
    server.tool("add_image", json!({ "path": a, "collection": "Inbox" }));

    let placed = server.tool(
        "add_note",
        json!({ "collection": "inbox", "text": "Try warmer", "color": "coral", "x": 10, "y": -20 }),
    );
    assert_eq!(placed["item"]["center"], json!({ "x": 10.0, "y": -20.0 }));
    let beside = server.tool("add_note", json!({ "collection": "Inbox", "text": "Next" }));
    assert_eq!(beside["item"]["kind"]["color"], "sand");

    let board = server.tool("get_board", json!({ "collection": "Inbox" }));
    let kinds: Vec<_> = board["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["kind"]["kind"].clone())
        .collect();
    assert_eq!(kinds, ["image", "note", "note"]);
    assert_eq!(board["items"][1]["kind"]["text"], "Try warmer");
    assert_eq!(board["items"][2]["id"], beside["item"]["id"]);
    assert_eq!(board["collection"]["camera"]["zoom"], 1.0);

    assert_eq!(server.error_code("tools/call", json!({ "name": "add_note", "arguments": { "collection": "Inbox", "text": "x", "x": 1 } })), -32602);
    assert_eq!(server.error_code("tools/call", json!({ "name": "add_note", "arguments": { "collection": "Inbox", "text": "x", "color": "red" } })), -32602);
    assert!(
        server
            .tool_error("add_note", json!({ "collection": "Inbox", "text": " " }))
            .contains("empty")
    );
}

#[test]
fn library_refusals_are_tool_errors_the_agent_can_read() {
    let mut server = Server::new();
    assert!(
        server
            .tool_error("get_ref", json!({ "ref_id": MISSING_REF }))
            .contains("not found")
    );
    assert!(
        server
            .tool_error("trash_ref", json!({ "ref_id": MISSING_REF }))
            .contains("not found")
    );
    let big = path_str(&write_oversized(server.files(), "big.png")).to_owned();
    assert!(
        server
            .tool_error("add_image", json!({ "path": big }))
            .contains("limit")
    );
    let missing = path_str(&server.files().join("missing.png")).to_owned();
    assert!(
        server
            .tool_error("add_image", json!({ "path": missing }))
            .contains("No such file")
    );
    assert!(
        server
            .tool_error("get_board", json!({ "collection": "Nowhere" }))
            .contains("no collection")
    );
    assert!(
        server
            .tool_error("search_refs", json!({ "query": "  " }))
            .contains("empty")
    );

    let a = server.png("a.png", 1);
    let blank_tag = server.tool_error("add_image", json!({ "path": a, "tags": ["ok", " "] }));
    assert!(blank_tag.contains("tag"), "{blank_tag}");
    assert!(
        server
            .tool("list_refs", json!({}))
            .as_array()
            .unwrap()
            .is_empty()
    );

    let id = server.tool("add_image", json!({ "path": a }))["ref"]["id"].clone();
    server.tool_error(
        "tag_ref",
        json!({ "ref_id": id, "tags": ["kept-out", " "] }),
    );
    assert_eq!(
        server.tool("get_ref", json!({ "ref_id": id }))["tags"],
        json!([])
    );
    assert!(
        server
            .tool_error(
                "update_ref",
                json!({ "ref_id": id, "source_url": "ftp://x" })
            )
            .contains("source_url")
    );
}

#[test]
fn malformed_messages_get_json_rpc_errors_and_the_server_keeps_going() {
    let mut server = Server::new();
    let replies = server.send_bytes(b"{oops\n\xff\xfe\n42\n[]\n{\"id\":1,\"method\":\"ping\"}\n{\"jsonrpc\":\"2.0\",\"id\":2}\n{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"ping\"}\n");
    let answers: Vec<_> = replies
        .iter()
        .map(|reply| (reply["id"].clone(), reply["error"]["code"].clone()))
        .collect();
    assert_eq!(
        answers,
        [
            (Value::Null, json!(-32700)),
            (Value::Null, json!(-32700)),
            (Value::Null, json!(-32600)),
            (Value::Null, json!(-32600)),
            (json!(1), json!(-32600)),
            (json!(2), json!(-32600)),
            (json!(3), Value::Null),
        ]
    );

    assert_eq!(server.error_code("no/such/method", json!({})), -32601);
    assert_eq!(server.error_code("tools/call", json!({})), -32602);
    assert_eq!(
        server.error_code("tools/call", json!({ "name": "launch_rockets" })),
        -32602
    );
    assert_eq!(
        server.error_code("tools/call", json!({ "name": "get_ref", "arguments": {} })),
        -32602
    );
    assert_eq!(
        server.error_code(
            "tools/call",
            json!({ "name": "get_ref", "arguments": { "ref_id": "zzz" } })
        ),
        -32602
    );
    assert_eq!(
        server.error_code(
            "tools/call",
            json!({ "name": "list_refs", "arguments": { "colection": "Inbox" } })
        ),
        -32602
    );
    assert_eq!(
        server.error_code(
            "tools/call",
            json!({ "name": "tag_ref", "arguments": { "ref_id": MISSING_REF, "tags": "x" } })
        ),
        -32602
    );
    assert_eq!(server.error_code("resources/read", json!({})), -32602);
    let listed = server.result("tools/call", json!({ "name": "list_collections" }));
    assert_eq!(listed["isError"], false);
}

#[test]
fn a_request_id_must_be_a_string_or_an_integer() {
    let mut server = Server::new();
    // One message line with the id written as raw JSON.
    let line = |id: &str, rest: &str| format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},{rest}}}\n");
    let create = r#""method":"tools/call","params":{"name":"create_collection","arguments":{"name":"Ghost"}}"#;

    for bad in ["null", "1.5", "1.0", "true", "[]", "{}"] {
        let replies = server.send(&line(bad, create));
        assert_eq!(replies.len(), 1, "id {bad}: {replies:?}");
        assert_eq!(
            (&replies[0]["id"], &replies[0]["error"]["code"]),
            (&Value::Null, &json!(-32600)),
            "id {bad}"
        );
    }
    let collections = server.tool("list_collections", json!({}));
    assert_eq!(
        names(&collections),
        ["Inbox"],
        "a refused request is not run"
    );

    // The error for a message with no method names its id only when a request may have that id.
    let replies = server.send(&(line("1.5", r#""x":0"#) + &line("7", r#""x":0"#)));
    let ids: Vec<_> = replies.iter().map(|reply| reply["id"].clone()).collect();
    assert_eq!(ids, [Value::Null, json!(7)]);

    for good in [r#""abc""#, r#""""#, "0", "-3", "18446744073709551615"] {
        let replies = server.send(&line(good, r#""method":"ping""#));
        let id: Value = serde_json::from_str(good).unwrap();
        assert_eq!(
            replies,
            [json!({ "jsonrpc": "2.0", "id": id, "result": {} })],
            "id {good}"
        );
    }
}

#[test]
fn a_line_over_the_size_limit_is_refused_and_the_next_request_is_answered() {
    // A ping padded with spaces to `len` bytes, which is a valid request at any length.
    let ping = |id: u32, len: usize| {
        let open = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping""#);
        format!("{open}{}}}", " ".repeat(len - open.len() - 1))
    };
    let input = format!(
        "{}\n{}\n{}\n{}",
        ping(1, MAX_LINE_BYTES + 1),
        ping(2, MAX_LINE_BYTES),
        ping(3, 64),
        ping(4, 2 * MAX_LINE_BYTES),
    );

    // The whole input in one read, then in the small reads a pipe gives.
    for chunk in [input.len(), 4096] {
        let mut server = Server::new();
        let replies = server.serve(&mut BufReader::with_capacity(
            chunk,
            Cursor::new(input.as_bytes()),
        ));
        let answers: Vec<_> = replies
            .iter()
            .map(|reply| (reply["id"].clone(), reply["error"]["code"].clone()))
            .collect();
        assert_eq!(
            answers,
            [
                (Value::Null, json!(-32600)),
                (json!(2), Value::Null),
                (json!(3), Value::Null),
                (Value::Null, json!(-32600)),
            ],
            "read {chunk} bytes at a time"
        );
        let refusal = replies[0]["error"]["message"].as_str().unwrap();
        assert!(refusal.contains("maximum size"), "{refusal}");
    }
}

#[test]
fn a_batch_is_answered_in_one_array() {
    let mut server = Server::new();
    let replies = server.send(concat!(
        r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":2,"method":"nope"}]"#,
        "\n",
        r#"[{"jsonrpc":"2.0","method":"notifications/initialized"}]"#,
        "\n",
    ));
    assert_eq!(replies.len(), 1);
    let batch = replies[0].as_array().unwrap();
    assert_eq!(batch[0], json!({ "jsonrpc": "2.0", "id": 1, "result": {} }));
    assert_eq!(batch[1]["error"]["code"], -32601);
}

#[test]
fn resources_list_and_read_the_library() {
    let mut server = Server::new();
    let resources = server.result("resources/list", json!({}))["resources"].clone();
    let uris: Vec<_> = resources
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    assert_eq!(uris, ["refhaven://collections", "refhaven://library"]);
    let templates =
        server.result("resources/templates/list", json!({}))["resourceTemplates"].clone();
    assert_eq!(templates.as_array().unwrap().len(), 2);

    let a = server.png("a.png", 1);
    let added = server.tool("add_image", json!({ "path": a, "collection": "Inbox" }));
    let id = added["ref"]["id"].as_str().unwrap().to_owned();
    let doomed = server.tool("add_image", json!({ "path": a }))["ref"]["id"].clone();
    server.tool("trash_ref", json!({ "ref_id": doomed }));

    let collections = server.read("refhaven://collections");
    assert_eq!(collections[0]["name"], "Inbox");
    let inbox = collections[0]["id"].as_str().unwrap().to_owned();

    let summary = server.read("refhaven://library");
    assert_eq!(summary["collections"], 1);
    assert_eq!(summary["refs"], 1);
    assert_eq!(summary["trashed_refs"], 1);
    assert_eq!(
        summary["data_dir"],
        path_str(&server.files().join("library"))
    );

    let board = server.read(&format!("refhaven://collection/{inbox}"));
    assert_eq!(board["collection"]["id"], inbox.as_str());
    assert_eq!(board["items"][0]["kind"]["ref_id"], id.as_str());

    let detail = server.read(&format!("refhaven://ref/{id}"));
    assert_eq!(detail["id"], id.as_str());
    assert_eq!(detail["collections"][0]["id"], inbox.as_str());

    let missing = server.request(
        "resources/read",
        json!({ "uri": format!("refhaven://ref/{MISSING_REF}") }),
    );
    assert_eq!(missing["error"]["code"], -32002);
    for bad in [
        "refhaven://ref/zzz",
        "refhaven://nope",
        "https://example.com",
        "refhaven://collections/extra",
    ] {
        assert_eq!(
            server.error_code("resources/read", json!({ "uri": bad })),
            -32602,
            "{bad}"
        );
    }
}

/// Reads stdout lines on a thread so a server that never answers fails the test instead of
/// hanging it.
fn line_reader(stdout: impl std::io::Read + Send + 'static) -> mpsc::Receiver<String> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if send.send(line.unwrap()).is_err() {
                return;
            }
        }
    });
    receive
}

#[test]
fn the_binary_answers_each_request_on_stdout_as_it_arrives() {
    let dir = TempDir::new().unwrap();
    let image = write_png(dir.path(), "a.png", 1);
    let mut child = Command::new(BIN)
        .arg("--data-dir")
        .arg(dir.path().join("library"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let lines = line_reader(child.stdout.take().unwrap());
    let timeout = Duration::from_secs(10);
    let mut ask = |request: &str| -> Value {
        writeln!(stdin, "{request}").unwrap();
        stdin.flush().unwrap();
        let line = lines.recv_timeout(timeout).expect("no reply");
        serde_json::from_str(&line).unwrap()
    };

    let initialized = ask(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
    );
    assert_eq!(initialized["id"], 1);
    assert_eq!(initialized["result"]["protocolVersion"], "2025-03-26");

    // The notification gets no reply, so the next line out answers the next request.
    let tools = ask(concat!(
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    ));
    assert_eq!(tools["id"], 2);
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 14);

    let add = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "add_image", "arguments": { "path": image, "collection": "Inbox" } } });
    let added = ask(&add.to_string());
    assert_eq!(added["result"]["isError"], false);
    let text: Value =
        serde_json::from_str(added["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text["ref"]["name"], "a.png");

    let malformed = ask("{not json");
    assert_eq!(
        (malformed["id"].clone(), malformed["error"]["code"].clone()),
        (Value::Null, json!(-32700))
    );

    let missing = ask(&format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"get_ref","arguments":{{"ref_id":"{MISSING_REF}"}}}}}}"#
    ));
    assert_eq!(missing["id"], 4);
    assert_eq!(missing["result"]["isError"], true);

    let listed = ask(r#"{"jsonrpc":"2.0","id":5,"method":"resources/list"}"#);
    assert_eq!(listed["result"]["resources"].as_array().unwrap().len(), 2);

    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        lines.recv_timeout(timeout),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    let log = String::from_utf8(output.stderr).unwrap();
    assert!(log.contains("refhaven mcp: serving"), "{log}");
    assert!(log.contains("unreadable message"), "{log}");
}
