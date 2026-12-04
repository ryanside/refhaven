# refhaven

A native, local-first reference library and infinite canvas built in Rust with Rune.

## Architecture

- `crates/refhaven-scene`: pure canvas geometry, camera math, hit testing, interaction state machine, and undo/redo history.
- `crates/refhaven-core`: SQLite WAL and FTS5 library index, content-addressed SHA-256 blob store, and append-only operation log.
- `crates/refhaven-app`: native Rune desktop client with PureRef-style overlay modes, drag-and-drop, clipboard paste, and headless GPU verification.

## Build and test

```sh
cargo test --workspace
cargo run -p refhaven-app
```

## License

AGPL-3.0. See [LICENSE](LICENSE).
