// The sources a research run cited and holds no copy of. The page runner asks this at a queue's end (`crates/pages/src/runner/work.rs`), so
// that a run is not said done while a source it read stands in its session's downloads alone, which are removed after some days.

use std::path::Path;

use karo_gate_core::cohort::git;
use karo_text::pyjson::py_str;
use l7r_gate_research::record::archive as rec;

use crate::manifest::research;
use crate::{Error, Result};

// The parts of the record whose pages cite a source.
const PAGES: [&str; 2] = ["research/questions", "research/sources"];

// One line for each URL that the record's pages gained since the commit `since`, still cite and have no copy of: no row, a row that covers
// nothing, an upload still waiting, or a capture that brought nothing.
//
// # Errors
// `RuntimeError` where git cannot compare; the record's or the manifest's refusal.
pub fn unheld(root: &Path, since: &str) -> Result<Vec<String>> {
    let (went, diff) = git(
        root,
        &["diff", "--no-color", "-U0", since, "--", PAGES[0], PAGES[1]],
    );
    if !went {
        return Err(Error::new(
            "RuntimeError",
            format!("git cannot compare the record's pages with {since}"),
        ));
    }
    let added: Vec<&str> = diff.lines().filter_map(|l| l.strip_prefix('+')).collect();
    let added = rec::urls_in(&added.join("\n"), true);
    let dir = research(root);
    let rows = rec::load(&dir)?;
    let mut out = Vec::new();
    for (url, who) in rec::cited(&dir)? {
        if !added.contains(&url) {
            continue;
        }
        let Some(why) = no_copy(rows.get(&rec::url_id(&url))) else {
            continue;
        };
        out.push(format!(
            "archive: {url} ({}) has no copy - {why}: `make archive URL='{url}'`, with FILE=<the file the session downloaded> where the \
             site refuses",
            who.place()
        ));
    }
    Ok(out)
}

// Why a row holds no copy of its URL; none where it holds one. A GM's copy named in the row is a copy whatever the fetch brought.
fn no_copy(row: Option<&serde_json::Value>) -> Option<String> {
    let Some(row) = row else {
        return Some("never archived".to_owned());
    };
    let outcome = row.get("outcome").map_or_else(String::new, py_str);
    let held = rec::ARCHIVED.contains(&outcome.as_str())
        || (outcome == "partial" && !rec::error_page(row));
    if held {
        return None;
    }
    let reason = row.get("reason").map_or_else(String::new, py_str);
    Some(format!("{outcome}, {reason}"))
}

#[cfg(test)]
mod tests;
