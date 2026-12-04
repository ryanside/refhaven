# refhaven

A native, local-first reference library and infinite canvas built in Rust with Rune.

## Architecture

- `crates/refhaven-scene`: pure canvas geometry, camera math, hit testing, interactive cropping, interaction state machine, and undo/redo history.
- `crates/refhaven-core`: SQLite WAL and FTS5 library index, content-addressed SHA-256 blob store, PureRef `.pur` importer, and append-only operation log.
- `crates/refhaven-app`: native Rune desktop client with a custom `wgpu` quad compositor, PureRef-style overlay modes, gallery and trash views, standalone viewer with metadata inspector, drag-and-drop, clipboard paste, and headless GPU verification.
- `crates/refhaven-cli`: local command-line client (`refhaven`) and stdio JSON-RPC 2.0 MCP server (`refhaven mcp`) sharing one action layer over `refhaven-core`.

## Build and test

```sh
cargo test --workspace
cargo run -p refhaven-app
cargo run -p refhaven-cli -- --help
```

## License

AGPL-3.0. See [LICENSE](LICENSE).
