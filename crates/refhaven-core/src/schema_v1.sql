CREATE TABLE blobs (
    hash TEXT PRIMARY KEY,
    mime TEXT NOT NULL,
    byte_size INTEGER NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE refs (
    id TEXT PRIMARY KEY,
    blob_hash TEXT NOT NULL REFERENCES blobs(hash),
    name TEXT NOT NULL,
    note TEXT,
    source_url TEXT,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    deleted_at_ms INTEGER
);
CREATE INDEX refs_by_created ON refs (created_at_ms, id);
CREATE INDEX refs_by_blob ON refs (blob_hash);

CREATE TABLE tags (
    ref_id TEXT NOT NULL REFERENCES refs(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (ref_id, name)
);
CREATE INDEX tags_by_name ON tags (name, ref_id);

CREATE TABLE collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    camera_x REAL NOT NULL DEFAULT 0.0,
    camera_y REAL NOT NULL DEFAULT 0.0,
    camera_zoom REAL NOT NULL DEFAULT 1.0,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE collection_refs (
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    ref_id TEXT NOT NULL REFERENCES refs(id) ON DELETE CASCADE,
    added_at_ms INTEGER NOT NULL,
    PRIMARY KEY (collection_id, ref_id)
);
CREATE INDEX collection_refs_by_ref ON collection_refs (ref_id);

CREATE TABLE canvas_items (
    id TEXT PRIMARY KEY,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    parent_id TEXT,
    item_kind TEXT NOT NULL,
    ref_id TEXT REFERENCES refs(id),
    x REAL NOT NULL,
    y REAL NOT NULL,
    width REAL NOT NULL,
    height REAL NOT NULL,
    rotation REAL NOT NULL,
    z TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX canvas_items_by_collection ON canvas_items (collection_id, z);
CREATE INDEX canvas_items_by_ref ON canvas_items (ref_id, collection_id);

CREATE VIRTUAL TABLE refs_fts USING fts5 (
    ref_id UNINDEXED,
    name,
    note,
    source_url,
    tags_text,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TABLE ops (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    op_id TEXT NOT NULL UNIQUE,
    lamport INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL,
    kind TEXT NOT NULL,
    payload_json TEXT NOT NULL
);
CREATE INDEX ops_by_lamport ON ops (lamport);
