// What the owed passes' transcripts say of whose they are, kept between runs: an agent's prompt, its meta file, how its transcript
// opens, the brief of the builder that dispatched it. Some hundreds of passes stay owed to other features and sessions, and each
// hand-in's write opened a file or more for each of them, and walked every session's workflow runs, to learn again that they are not its
// own: half a second with the files in memory, and 18 s waiting on the disk with them out of it.
//
// None of it changes: a pass is logged when its agent stops, its transcript and its meta file already written, so an answer stands, a
// miss too (`settle::costed` keeps its misses by the same rule). They are kept in `karo-cache/ledger-facts.json` under the transcripts'
// root, and read anew under another root or another [`FORM`]. A reading that fails is not kept.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::{json, Map, Value};

// The file, beside the kept costs.
const FILE: &str = "ledger-facts.json";

// What a kept answer means: another form where a reader of these files comes to read them otherwise.
// PROCESS: NONE (a cache's form, no process decision)
const FORM: u64 = 1;

// The most answers kept. Past it only those this run asked for are, so that passes since answered leave the file.
// PROCESS: GUESS
const MOST: usize = 6000;

#[derive(Default)]
pub(super) struct Facts {
    file: Option<PathBuf>,
    root: String,
    kept: Map<String, Value>,
    asked: BTreeSet<String>,
    learned: bool,
}

impl Facts {
    // Those kept beside the kept costs `costs` for the transcripts under `root`; none kept, now or after, where no costs are.
    pub(super) fn beside(costs: Option<PathBuf>, root: &str) -> Self {
        let file = costs.map(|f| f.with_file_name(FILE));
        let text = file.as_deref().map(std::fs::read_to_string);
        let whole = text.and_then(Result::ok);
        let whole: Value = whole
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let ours = whole["form"] == FORM && whole["root"] == root;
        let kept = whole["facts"].as_object().filter(|_| ours);
        Self {
            kept: kept.cloned().unwrap_or_default(),
            file,
            root: root.to_owned(),
            ..Self::default()
        }
    }

    // The answer kept under `key`.
    pub(super) fn get(&mut self, key: &str) -> Option<Value> {
        let known = self.kept.get(key)?.clone();
        self.asked.insert(key.to_owned());
        Some(known)
    }

    pub(super) fn put(&mut self, key: &str, answer: Value) {
        self.asked.insert(key.to_owned());
        self.kept.insert(key.to_owned(), answer);
        self.learned = true;
    }

    // The answer kept under `key`, else the one `read` gives, kept.
    pub(super) fn or(&mut self, key: &str, read: impl FnOnce() -> Value) -> Value {
        self.get(key).unwrap_or_else(|| {
            let answer = read();
            self.put(key, answer.clone());
            answer
        })
    }

    // What this run learned written for the next, whole by a rename. A failure costs the next run its speed, never its answer.
    pub(super) fn keep(&mut self) {
        let Some(file) = self.file.as_ref().filter(|_| self.learned) else {
            return;
        };
        if self.kept.len() > MOST {
            let asked = &self.asked;
            self.kept.retain(|k, _| asked.contains(k));
        }
        let whole = json!({"form": FORM, "root": self.root, "facts": self.kept});
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&tmp, whole.to_string());
        let _ = std::fs::rename(&tmp, file);
    }
}

#[cfg(test)]
mod tests;
