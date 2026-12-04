//! End-to-end tests that run the `refhaven` binary against a library in a temp folder.

mod common;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{
    BIN, import_counts, names, path_str, png, shown, write_oversized, write_png, write_pur_board,
};
use serde_json::{Value, json};
use tempfile::TempDir;

struct Refhaven {
    dir: TempDir,
}

impl Refhaven {
    fn new() -> Self {
        Self {
            dir: TempDir::new().unwrap(),
        }
    }

    fn files(&self) -> &Path {
        self.dir.path()
    }

    fn png(&self, name: &str, seed: u8) -> PathBuf {
        write_png(self.files(), name, seed)
    }

    fn run<S: AsRef<OsStr>>(&self, args: impl IntoIterator<Item = S>) -> Output {
        Command::new(BIN)
            .arg("--data-dir")
            .arg(self.files().join("library"))
            .args(args)
            .output()
            .unwrap()
    }

    /// Runs with `--json`, asserts success, and parses stdout.
    fn json<S: AsRef<OsStr>>(&self, args: impl IntoIterator<Item = S>) -> Value {
        let mut all: Vec<OsString> = vec!["--json".into()];
        all.extend(args.into_iter().map(|arg| arg.as_ref().to_owned()));
        let output = self.run(&all);
        assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
        serde_json::from_slice(&output.stdout).unwrap()
    }

    /// Runs, asserts the exit code, and answers stderr.
    fn fails<S: AsRef<OsStr>>(&self, code: i32, args: impl IntoIterator<Item = S>) -> String {
        let output = self.run(args);
        assert_eq!(
            output.status.code(),
            Some(code),
            "stdout: {}",
            stdout(&output)
        );
        stderr(&output)
    }

    fn text<S: AsRef<OsStr>>(&self, args: impl IntoIterator<Item = S>) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
        stdout(&output)
    }

    fn add(&self, paths: &[&Path], flags: &[&str]) -> Value {
        let mut args = vec!["add"];
        args.extend(paths.iter().map(|path| path_str(path)));
        args.extend(flags);
        self.json(args)
    }

    /// Adds one image and answers its ref id.
    fn add_one(&self, path: &Path, flags: &[&str]) -> String {
        let added = self.add(&[path], flags);
        added["added"][0]["ref"]["id"].as_str().unwrap().to_owned()
    }

    fn list_ids(&self, args: &[&str]) -> Vec<String> {
        let mut all = vec!["list"];
        all.extend(args);
        ids(&self.json(all))
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().to_owned())
        .collect()
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry.as_str().unwrap())
        .collect()
}

#[test]
fn collections_are_created_renamed_deleted_and_found_by_name_or_id() {
    let rh = Refhaven::new();
    let initial = rh.json(["collections", "list"]);
    assert_eq!(initial[0]["name"], "Inbox");

    let created = rh.json(["collections", "create", "Moodboard"]);
    let id = created["id"].as_str().unwrap();
    assert_eq!(created["name"], "Moodboard");

    let renamed = rh.json(["collections", "rename", "  MOODBOARD ", "Palette"]);
    assert_eq!(renamed["id"], id);
    assert_eq!(renamed["name"], "Palette");
    assert_eq!(rh.json(["board", id])["collection"]["name"], "Palette");

    let twin = rh.json(["collections", "create", "palette"]);
    let ambiguous = rh.fails(1, ["board", "Palette"]);
    assert!(ambiguous.contains(id), "{ambiguous}");
    assert!(
        ambiguous.contains(twin["id"].as_str().unwrap()),
        "{ambiguous}"
    );
    assert!(rh.fails(1, ["board", "Nowhere"]).contains("no collection"));

    rh.json(["collections", "delete", id]);
    let names: Vec<_> = rh
        .json(["collections", "list"])
        .as_array()
        .unwrap()
        .iter()
        .map(|collection| collection["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Inbox", "palette"]);
    assert!(rh.text(["collections", "list"]).contains("Inbox"));
}

#[test]
fn add_saves_files_with_tags_note_and_source_and_places_them() {
    let rh = Refhaven::new();
    let a = rh.png("a.png", 1);
    let b = rh.png("b.png", 2);
    let added = rh.add(
        &[&a, &b, &a],
        &[
            "--collection",
            "inbox",
            "--tag",
            "Golden  Hour",
            "--tag",
            "sky",
            "--note",
            "warm",
            "--source",
            "https://example.com/a",
        ],
    );
    assert_eq!(added["failed"], Value::Array(vec![]));
    let added = added["added"].as_array().unwrap();
    let deduplicated: Vec<_> = added.iter().map(|image| &image["deduplicated"]).collect();
    assert_eq!(deduplicated, [false, false, true]);

    let inbox = rh.json(["collections", "list"])[0]["id"].clone();
    for image in added {
        let record = &image["ref"];
        assert_eq!(strings(&record["tags"]), ["golden hour", "sky"]);
        assert_eq!(record["note"], "warm");
        assert_eq!(record["source_url"], "https://example.com/a");
        assert_eq!(record["collections"][0]["id"], inbox);
        assert_eq!(image["placed"]["collection_id"], inbox);
    }
    let (first, second, third) = (&added[0]["ref"], &added[1]["ref"], &added[2]["ref"]);
    assert_eq!(first["name"], "a.png");
    assert_eq!(first["sha256"], third["sha256"]);
    assert_ne!(first["sha256"], second["sha256"]);
    assert_ne!(first["id"], third["id"]);

    let blob = PathBuf::from(first["blob_path"].as_str().unwrap());
    assert!(blob.is_absolute(), "{}", blob.display());
    assert_eq!(fs::read(blob).unwrap(), fs::read(&a).unwrap());

    let board = rh.json(["board", "Inbox"]);
    assert_eq!(board["items"].as_array().unwrap().len(), 3);
}

#[test]
fn add_reports_files_it_cannot_save_and_keeps_the_rest() {
    let rh = Refhaven::new();
    let good = rh.png("good.png", 1);
    let big = write_oversized(rh.files(), "big.png");
    let text = rh.files().join("notes.txt");
    fs::write(&text, "not an image").unwrap();
    let missing = rh.files().join("missing.png");

    let output = rh.run([
        "--json",
        "add",
        path_str(&big),
        path_str(&good),
        path_str(&text),
        path_str(&missing),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["added"].as_array().unwrap().len(), 1);
    let failed = report["failed"].as_array().unwrap();
    let failed_paths: Vec<_> = failed
        .iter()
        .map(|failure| failure["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        failed_paths,
        [path_str(&big), path_str(&text), path_str(&missing)]
    );
    assert!(failed[0]["error"].as_str().unwrap().contains("limit"));
    assert!(
        failed[1]["error"]
            .as_str()
            .unwrap()
            .contains("invalid image")
    );
    assert_eq!(rh.list_ids(&[]).len(), 1);

    let human = rh.run(["add", path_str(&big)]);
    assert_eq!(human.status.code(), Some(1));
    assert!(stderr(&human).contains("failed"), "{}", stderr(&human));
    assert!(stderr(&human).contains("big.png"));
}

#[test]
fn add_with_a_bad_tag_or_collection_saves_nothing() {
    let rh = Refhaven::new();
    let a = rh.png("a.png", 1);
    assert!(
        rh.fails(1, ["add", path_str(&a), "--tag", "   "])
            .contains("tag")
    );
    assert!(
        rh.fails(1, ["add", path_str(&a), "--collection", "Nowhere"])
            .contains("no collection")
    );
    assert!(rh.list_ids(&[]).is_empty());
}

#[test]
fn import_pur_lays_a_pureref_board_out_in_a_new_collection() {
    let rh = Refhaven::new();
    let path = write_pur_board(rh.files(), "Mood Board.pur");

    let import = rh.json(["import-pur", path_str(&path)]);
    assert_eq!(import["collection"]["name"], "Mood Board");
    assert_eq!(
        import_counts(&import),
        json!({ "images": 3, "deduplicated": 1, "notes": 2, "skipped": 0, "used_fallback": false })
    );

    let id = import["collection"]["id"].as_str().unwrap();
    let board = rh.json(["board", id]);
    assert_eq!(
        shown(&board),
        ["Alpha", "Beta", "Alpha", "Warm light", "Cool shade"]
    );
    let items = &board["items"];
    assert_eq!(items[0]["kind"]["ref_id"], items[2]["kind"]["ref_id"]);
    let refs = rh.json(["list", "--collection", id]);
    let mut ref_names = names(&refs);
    ref_names.sort_unstable();
    assert_eq!(ref_names, ["Alpha", "Beta"]);

    let text = rh.text(["import-pur", path_str(&path), "--name", "Picked"]);
    let mut lines = text.lines();
    assert!(lines.next().unwrap().ends_with("  Picked"), "{text}");
    let counts: Vec<Vec<&str>> = lines
        .map(|line| line.split_whitespace().collect())
        .collect();
    assert_eq!(
        counts,
        [
            ["images", "3"],
            ["deduplicated", "1"],
            ["notes", "2"],
            ["skipped", "0"]
        ]
    );
    assert_eq!(
        names(&rh.json(["collections", "list"])),
        ["Inbox", "Mood Board", "Picked"]
    );
}

#[test]
fn import_pur_recovers_the_images_in_a_file_that_is_not_a_pureref_1_board() {
    let rh = Refhaven::new();
    // Chunks that walk from IHDR to IEND but hold no image a decoder accepts.
    let mut broken_png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    broken_png.extend([0; 17]);
    broken_png.extend(b"\0\0\0\0IEND\xae\x42\x60\x82");
    let path = rh.files().join("scan.pur");
    let bytes = [b"PUREREF2".to_vec(), png(1), broken_png, png(2)].concat();
    fs::write(&path, bytes).unwrap();

    let import = rh.json(["import-pur", path_str(&path)]);
    assert_eq!(import["collection"]["name"], "scan");
    assert_eq!(
        import_counts(&import),
        json!({ "images": 2, "deduplicated": 0, "notes": 0, "skipped": 1, "used_fallback": true })
    );
    let id = import["collection"]["id"].as_str().unwrap();
    assert_eq!(rh.list_ids(&["--collection", id]).len(), 2);
    assert_eq!(rh.json(["board", id])["items"].as_array().unwrap().len(), 2);

    let text = rh.text(["import-pur", path_str(&path)]);
    assert!(text.contains("recovered"), "{text}");
}

#[test]
fn import_pur_turns_a_file_away_whole_and_makes_no_collection() {
    let rh = Refhaven::new();
    let board = write_pur_board(rh.files(), "board.pur");
    let garbage = rh.files().join("garbage.pur");
    fs::write(&garbage, "definitely not a board").unwrap();
    let missing = rh.files().join("missing.pur");

    assert!(
        rh.fails(1, ["import-pur", path_str(&garbage)])
            .contains("pur file")
    );
    assert!(
        rh.fails(1, ["import-pur", path_str(&missing)])
            .contains("io:")
    );
    assert!(
        rh.fails(1, ["import-pur", path_str(&board), "--name", "  "])
            .contains("collection name")
    );
    rh.fails(2, ["import-pur"]);

    assert_eq!(names(&rh.json(["collections", "list"])), ["Inbox"]);
    assert!(rh.list_ids(&[]).is_empty());
}

#[test]
fn list_filters_by_collection_tag_query_and_trash() {
    let rh = Refhaven::new();
    rh.json(["collections", "create", "Beach"]);
    let sunset = rh.add_one(
        &rh.png("sunset.png", 1),
        &["--collection", "beach", "--tag", "warm"],
    );
    let forest = rh.add_one(&rh.png("forest.png", 2), &["--tag", "green"]);
    let dusk = rh.add_one(&rh.png("dusk.png", 3), &["--tag", "warm"]);

    assert_eq!(
        rh.list_ids(&[]),
        [dusk.as_str(), forest.as_str(), sunset.as_str()]
    );
    assert_eq!(rh.list_ids(&["--collection", "Beach"]), [sunset.as_str()]);
    assert_eq!(
        rh.list_ids(&["--tag", "WARM"]),
        [dusk.as_str(), sunset.as_str()]
    );
    assert_eq!(rh.list_ids(&["--query", "fore"]), [forest.as_str()]);
    assert_eq!(
        rh.list_ids(&["--tag", "warm", "--query", "sun"]),
        [sunset.as_str()]
    );

    rh.json(["trash", &forest]);
    assert_eq!(rh.list_ids(&[]), [dusk.as_str(), sunset.as_str()]);
    let with_trash = rh.json(["list", "--trashed"]);
    assert_eq!(
        ids(&with_trash),
        [dusk.as_str(), forest.as_str(), sunset.as_str()]
    );
    assert_eq!(with_trash[1]["trashed"], true);
    assert!(rh.text(["list", "--trashed"]).contains("[trashed]"));
    assert!(rh.text(["list", "--tag", "nothing"]).contains("No refs."));
}

#[test]
fn search_matches_words_as_prefixes_and_rejects_a_blank_query() {
    let rh = Refhaven::new();
    let sunset = rh.add_one(&rh.png("a.png", 1), &["--note", "golden sunset over water"]);
    let forest = rh.add_one(&rh.png("b.png", 2), &["--tag", "sunlit forest"]);

    assert_eq!(ids(&rh.json(["search", "sunset gold"])), [sunset.as_str()]);
    assert_eq!(ids(&rh.json(["search", "sunl"])), [forest.as_str()]);
    let both = ids(&rh.json(["search", "sun"]));
    assert_eq!(both.len(), 2);
    assert_eq!(
        ids(&rh.json(["search", "sun", "--tag", "sunlit forest"])),
        [forest.as_str()]
    );
    assert!(rh.fails(1, ["search", "   "]).contains("empty"));
}

#[test]
fn show_reports_every_detail_of_a_ref() {
    let rh = Refhaven::new();
    let path = rh.png("a.png", 1);
    let id = rh.add_one(&path, &["--collection", "Inbox", "--tag", "sky"]);

    let detail = rh.json(["show", &id]);
    assert_eq!(detail["id"], id.as_str());
    assert_eq!(detail["name"], "a.png");
    assert_eq!(detail["note"], Value::Null);
    assert_eq!(strings(&detail["tags"]), ["sky"]);
    assert_eq!(detail["collections"][0]["name"], "Inbox");
    assert_eq!(
        (detail["width"].as_u64(), detail["height"].as_u64()),
        (Some(8), Some(6))
    );
    assert_eq!(detail["mime"], "image/png");
    assert_eq!(
        detail["byte_size"].as_u64(),
        Some(fs::metadata(&path).unwrap().len())
    );
    assert_eq!(detail["sha256"].as_str().unwrap().len(), 64);
    assert_eq!(detail["trashed"], false);

    let text = rh.text(["show", &id]);
    for expected in ["a.png", "sky", "Inbox", "8x6", "image/png", "sha256"] {
        assert!(text.contains(expected), "{expected} missing from {text}");
    }
}

#[test]
fn show_turns_away_a_bad_or_unknown_ref_id() {
    let rh = Refhaven::new();
    assert!(
        rh.fails(2, ["show", "not-a-uuid"])
            .contains("invalid value")
    );
    let unknown = "01a2427a-b175-7258-afae-2d07975401fe";
    assert!(rh.fails(1, ["show", unknown]).contains("not found"));
}

#[test]
fn update_sets_and_clears_fields() {
    let rh = Refhaven::new();
    let id = rh.add_one(&rh.png("a.png", 1), &[]);

    let updated = rh.json([
        "update",
        &id,
        "--name",
        "Warm light",
        "--note",
        "for the hero",
        "--source",
        "https://example.com/x",
    ]);
    assert_eq!(updated["name"], "Warm light");
    assert_eq!(updated["note"], "for the hero");
    assert_eq!(updated["source_url"], "https://example.com/x");

    rh.json(["update", &id, "--clear-note"]);
    let detail = rh.json(["show", &id]);
    assert_eq!(detail["note"], Value::Null);
    assert_eq!(detail["source_url"], "https://example.com/x");
    assert_eq!(detail["name"], "Warm light");

    rh.json(["update", &id, "--clear-source"]);
    assert_eq!(rh.json(["show", &id])["source_url"], Value::Null);

    rh.fails(2, ["update", &id]);
    rh.fails(2, ["update", &id, "--note", "x", "--clear-note"]);
    assert!(
        rh.fails(1, ["update", &id, "--source", "ftp://x"])
            .contains("source_url")
    );
    assert_eq!(rh.json(["show", &id])["source_url"], Value::Null);
}

#[test]
fn tag_and_untag_normalize_and_apply_all_or_none() {
    let rh = Refhaven::new();
    let id = rh.add_one(&rh.png("a.png", 1), &[]);

    let tagged = rh.json(["tag", &id, "  Golden   HOUR ", "dusk"]);
    assert_eq!(strings(&tagged["tags"]), ["dusk", "golden hour"]);
    let untagged = rh.json(["untag", &id, "GOLDEN hour"]);
    assert_eq!(strings(&untagged["tags"]), ["dusk"]);

    rh.fails(1, ["tag", &id, "kept-out", " "]);
    assert_eq!(strings(&rh.json(["show", &id])["tags"]), ["dusk"]);
    rh.fails(1, ["untag", &id, "dusk", " "]);
    assert_eq!(strings(&rh.json(["show", &id])["tags"]), ["dusk"]);
    rh.fails(2, ["tag", &id]);
    let unknown = "01a2427a-b175-7258-afae-2d07975401fe";
    assert!(rh.fails(1, ["tag", unknown, "x"]).contains("not found"));
    assert!(rh.text(["untag", &id, "dusk"]).contains("(none)"));
}

#[test]
fn trash_takes_a_ref_off_its_board_until_restored() {
    let rh = Refhaven::new();
    let id = rh.add_one(&rh.png("a.png", 1), &["--collection", "Inbox"]);
    assert_eq!(
        rh.json(["board", "Inbox"])["items"][0]["kind"]["ref_id"],
        id.as_str()
    );

    let trashed = rh.json(["trash", &id]);
    assert_eq!(trashed["trashed"], true);
    assert!(
        rh.json(["board", "Inbox"])["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(rh.list_ids(&[]).is_empty());
    assert_eq!(rh.json(["show", &id])["trashed"], true);

    let restored = rh.json(["restore", &id]);
    assert_eq!(restored["trashed"], false);
    assert_eq!(
        rh.json(["board", "Inbox"])["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn board_lists_items_in_paint_order_with_the_camera() {
    let rh = Refhaven::new();
    let first = rh.add_one(&rh.png("first.png", 1), &["--collection", "Inbox"]);
    let second = rh.add_one(&rh.png("second.png", 2), &["--collection", "Inbox"]);

    let board = rh.json(["board", "Inbox"]);
    assert_eq!(board["collection"]["camera"]["zoom"], 1.0);
    let items = board["items"].as_array().unwrap();
    let shown: Vec<_> = items
        .iter()
        .map(|item| item["kind"]["ref_id"].as_str().unwrap())
        .collect();
    assert_eq!(shown, [first.as_str(), second.as_str()]);
    assert_eq!(items[0]["ref_name"], "first.png");
    assert!(items[0]["z"].as_str().unwrap() < items[1]["z"].as_str().unwrap());

    let text = rh.text(["board", "Inbox"]);
    assert!(text.contains("camera"), "{text}");
    assert!(
        text.find("first.png").unwrap() < text.find("second.png").unwrap(),
        "{text}"
    );
}

#[test]
fn add_note_puts_a_note_on_top_beside_the_items_or_at_a_point() {
    let rh = Refhaven::new();
    rh.add_one(&rh.png("a.png", 1), &["--collection", "Inbox"]);

    let beside = rh.json(["add-note", "inbox", "Look at the light", "--color", "sky"]);
    assert_eq!(beside["item"]["kind"]["text"], "Look at the light");
    assert_eq!(beside["item"]["kind"]["color"], "sky");
    let placed = rh.json(["add-note", "Inbox", "pinned", "--x", "-100", "--y=50.5"]);
    assert_eq!(placed["item"]["center"]["x"], -100.0);
    assert_eq!(placed["item"]["center"]["y"], 50.5);
    assert_eq!(placed["item"]["kind"]["color"], "sand");

    let items = rh.json(["board", "Inbox"])["items"]
        .as_array()
        .unwrap()
        .clone();
    let kinds: Vec<_> = items
        .iter()
        .map(|item| item["kind"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["image", "note", "note"]);
    let image_right =
        items[0]["center"]["x"].as_f64().unwrap() + items[0]["width"].as_f64().unwrap() / 2.0;
    let note_left =
        items[1]["center"]["x"].as_f64().unwrap() - items[1]["width"].as_f64().unwrap() / 2.0;
    assert!(note_left > image_right, "{note_left} <= {image_right}");
    assert_eq!(items[2]["id"], placed["item"]["id"]);

    assert!(rh.text(["board", "Inbox"]).contains("\"pinned\""));
    rh.fails(2, ["add-note", "Inbox", "x", "--color", "red"]);
    rh.fails(2, ["add-note", "Inbox", "x", "--x", "1"]);
    assert!(rh.fails(1, ["add-note", "Inbox", "  "]).contains("empty"));
    assert!(
        rh.fails(1, ["add-note", "Nowhere", "x"])
            .contains("no collection")
    );
}

#[test]
fn human_output_and_help_go_to_stdout() {
    let rh = Refhaven::new();
    let a = rh.png("a.png", 1);
    let added = rh.text(["add", path_str(&a)]);
    assert!(added.starts_with("added "), "{added}");
    assert!(rh.text(["--help"]).contains("mcp"));
    assert!(
        rh.text(["collections", "create", "Ideas"])
            .contains("Created collection")
    );
    assert!(rh.text(["board", "ideas"]).contains("No items."));
    assert!(
        rh.fails(2, ["frobnicate"])
            .contains("unrecognized subcommand")
    );
}
