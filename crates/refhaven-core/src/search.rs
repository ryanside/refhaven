use refhaven_scene::RefId;
use rusqlite::Connection;

use crate::CoreError;

/// Rewrites the ref's search row from its current name, note, source URL, and tags.
pub(crate) fn refresh(conn: &Connection, ref_id: RefId) -> Result<(), CoreError> {
    let id = ref_id.to_string();
    conn.execute("DELETE FROM refs_fts WHERE ref_id = ?1", [&id])?;
    conn.execute(
        "INSERT INTO refs_fts (ref_id, name, note, source_url, tags_text)
         SELECT r.id, r.name, r.note, r.source_url,
                (SELECT group_concat(t.name, ' ') FROM tags t WHERE t.ref_id = r.id)
         FROM refs r WHERE r.id = ?1",
        [&id],
    )?;
    Ok(())
}

/// Turns typed text into an FTS5 query that matches every word as a prefix. Each word is
/// quoted, so no user input is read as FTS5 syntax.
pub(crate) fn match_expr(query: &str) -> Option<String> {
    let terms: Vec<String> = query
        .split_whitespace()
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}
