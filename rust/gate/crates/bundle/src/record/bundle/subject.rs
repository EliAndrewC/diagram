// What a check bundle reads of a subject and of its rounds: the files the subject's checks read, and a round's reply looked up in this
// machine's own transcripts.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_round_marks::{reply_in, Transcripts};
use serde_json::Value;

use super::{findall, pyre};
use crate::record::modals::{followed, stem};
use crate::record::repo::read_text;

// Where [`reply_of`] and `research_held` read the transcripts: this machine's. In this crate's test build it is the empty path, which
// holds nothing, so that no test depends on the transcripts of the machine it runs on; a test that wants one names its base to
// [`reply_in`] or `research_held_in`.
#[must_use]
pub fn transcripts_base() -> PathBuf {
    #[cfg(test)]
    return PathBuf::new();
    #[cfg(not(test))]
    karo_gate_round_marks::transcripts()
}

// The transcripts under [`transcripts_base`], whose one listing every reader of the run shares.
pub static MACHINE: LazyLock<Transcripts> = LazyLock::new(|| Transcripts::new(&transcripts_base()));

// A round's reply ([`reply_in`]), its transcript looked up in [`MACHINE`].
#[must_use]
pub fn reply_of(v: &Value) -> String {
    reply_in(v, &MACHINE)
}

static LINKED: LazyLock<Regex> = LazyLock::new(|| pyre(r"research/questions/[^\s,;]+?\.html"));
static KEYED_LINE: LazyLock<Regex> = LazyLock::new(|| pyre(r"(?m)^(?:Entry|Drawing):(.*)$"));

// The files a subject's checks read: a question's pages, or a pop-up's file with the pages its Entry: and Drawing: name; then each page a
// split's pointer on them reaches (`modals::followed`, which the pop-ups' readers use too). Such a page of a question comes with its
// notes and originals, as the question's own pages do, so that a later round's change section pairs an edit made there too.
#[must_use]
pub fn subject_files(root: &Path, subject: &str) -> Vec<String> {
    let own = own_files(root, subject);
    let mut out = own.clone();
    for t in followed(root, &own).split_off(own.len()) {
        let stem = stem(&t);
        let q = stem.split_once('-').map_or(stem.as_str(), |p| p.0);
        let found = if subject.starts_with("q:") {
            own_files(root, &format!("q:{q}"))
        } else {
            vec![t]
        };
        for f in found {
            if !out.contains(&f) && root.join(&f).is_file() {
                out.push(f);
            }
        }
    }
    out
}

// A subject's own files, before the pointers are followed.
fn own_files(root: &Path, subject: &str) -> Vec<String> {
    if let Some(q) = subject.strip_prefix("q:") {
        let dir = root.join("research").join("questions");
        let prefix = format!("{q}-");
        let mut found: Vec<String> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(&prefix))
            .map(|n| format!("research/questions/{n}"))
            .collect();
        found.sort();
        return found;
    }
    if let Some(name) = subject.strip_prefix("modal:") {
        let own = format!("map-data/interactive/assets/modals/{name}.md");
        let text = read_text(&root.join(&own)).unwrap_or_default();
        let keyed = findall(&KEYED_LINE, &text, 1).join("\n");
        let mut out = vec![own];
        for f in findall(&LINKED, &keyed, 0) {
            if !out.contains(&f) && root.join(&f).is_file() {
                out.push(f);
            }
        }
        return out;
    }
    Vec::new()
}

#[cfg(test)]
mod tests;
