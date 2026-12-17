//! Threaded comments carried through a saved file.
//!
//! Like conditional formatting rules (`cf_store`), each sheet's comment threads are written as
//! JSON into a hidden workbook name, `_vc_threads`, and read back into the sheets when the
//! file is opened, so a conversation, its authors, times and resolved state survive a save.

use serde_json::{Value as Json, json};
use vietcell_core::addr::CellAddr;
use vietcell_model::{
    Workbook,
    annotation::thread::{CommentEntry, CommentThread},
};

/// The hidden name the threads travel in.
pub const NAME: &str = "_vc_threads";

/// Every sheet's threads as one JSON array, or `None` when there are none.
pub fn encode(book: &Workbook) -> Option<String> {
    let mut all = Vec::new();
    for sheet in book.sheets() {
        for (at, thread) in &sheet.threads {
            if thread.entries.is_empty() {
                continue;
            }
            all.push(json!({
                "sheet": sheet.name(),
                "cell": at.to_string(),
                "entries": thread.entries.iter().map(|e| json!({
                    "author": e.author,
                    "time": e.timestamp,
                    "text": e.text,
                    "resolved": e.resolved,
                })).collect::<Vec<_>>(),
            }));
        }
    }
    (!all.is_empty()).then(|| Json::Array(all).to_string())
}

/// Put the threads in `text` back on their sheets. Entries for a sheet or cell that no longer
/// exists are skipped rather than failing the open.
pub fn decode(book: &mut Workbook, text: &str) {
    let Ok(Json::Array(all)) = serde_json::from_str::<Json>(text) else {
        return;
    };
    for item in all {
        let (Some(sheet), Some(cell)) = (
            item.get("sheet").and_then(Json::as_str),
            item.get("cell")
                .and_then(Json::as_str)
                .and_then(|c| c.parse::<CellAddr>().ok()),
        ) else {
            continue;
        };
        let Some(id) = book.sheet_named(sheet).map(|s| s.id()) else {
            continue;
        };
        let mut thread = CommentThread::default();
        for entry in item
            .get("entries")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
        {
            let field = |k: &str| entry.get(k).and_then(Json::as_str).unwrap_or("").to_owned();
            let mut e = CommentEntry::new(field("author"), field("time"), field("text"));
            e.resolved = entry
                .get("resolved")
                .and_then(Json::as_bool)
                .unwrap_or(false);
            thread.entries.push(e);
        }
        if thread.entries.is_empty() {
            continue;
        }
        if let Some(out) = book.sheet_mut(id) {
            out.threads.insert(cell, thread);
        }
    }
}
