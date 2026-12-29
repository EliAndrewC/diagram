// The review ledger's readers, each listed with what it reads the rows for (`rust/gate/crates/checks/ledger-readers.jsonl`, one a line).
//
// A ledger row is the history of a review pass that ran, and no reader takes it for a task's state: so an eject, which keeps the rows
// of the work it takes back, does no harm. The list holds that over every source under `rust/` that is no test and names the ledger in
// its code. A reader that would take a row as a task's state breaks the rule, and is no line to add.
//
// Only the files the change touches are judged, so that the change that adds or moves a reader is the one refused. The list is a file,
// not a table here, so that a line added to it is read by a program already built. A run is recorded by `usage_log`
// under `USAGE_LOG_TOOL`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{delta_files, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-ledger-readers";

const LIST: &str = "rust/gate/crates/checks/ledger-readers.jsonl";

// The ledger is a folder, which a reader finds by its name or through `karo_records::ledger::folder`.
const NAMES: [&str; 2] = ["review-ledger", "ledger::folder"];

#[derive(serde::Deserialize)]
struct Reader {
    file: String,
    reads: String,
}

// Whether `path` is a source the list covers: Rust under `rust/`, and no test.
fn covered(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    path.starts_with("rust/")
        && path.ends_with(".rs")
        && !path.contains("/tests/")
        && name != "tests.rs"
        && !name.ends_with("_tests.rs")
}

// Whether the source at `path` names the ledger in its code. A comment that names it reads nothing; a file gone reads nothing.
fn names_ledger(root: &Path, path: &str) -> bool {
    std::fs::read_to_string(root.join(path))
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .any(|line| NAMES.iter().any(|n| line.contains(n)))
}

// The list's files, and a refusal for each line that is no reader with its reason.
fn listed(text: &str) -> (BTreeSet<String>, Vec<String>) {
    let (mut files, mut bad) = (BTreeSet::new(), Vec::new());
    for (n, line) in text.lines().enumerate() {
        match serde_json::from_str::<Reader>(line) {
            Ok(r) if !r.reads.trim().is_empty() => {
                files.insert(r.file);
            }
            _ => bad.push(format!(
                "{LIST}:{}: not a reader with its reason - write it as {}",
                n + 1,
                row("<path>")
            )),
        }
    }
    (files, bad)
}

fn row(file: &str) -> String {
    format!(r#"{{"file": "{file}", "reads": "<what it reads the rows for>"}}"#)
}

// Every refusal of the change `changed` names, in the tree at `root`.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state
fn refusals(root: &Path, changed: &[String]) -> Vec<String> {
    let text = std::fs::read_to_string(karo_text::settings_dir::at(root, LIST)).unwrap_or_default();
    let (files, malformed) = listed(&text);
    let mut out = Vec::new();
    // each file judged, with whether the list names it
    let mut judged: BTreeMap<&str, bool> = changed
        .iter()
        .filter(|p| covered(p))
        .map(|p| (p.as_str(), files.contains(p)))
        .collect();
    if changed
        .iter()
        .any(|p| karo_text::settings_dir::named(p) == LIST)
    {
        out.extend(malformed);
        judged.extend(files.iter().map(|f| (f.as_str(), true)));
    }
    for (path, on_list) in judged {
        match (names_ledger(root, path), on_list) {
            (true, false) => out.push(format!(
                "{path}: reads the review ledger and is not listed - add to {LIST}: {}",
                row(path)
            )),
            (false, true) => out.push(format!(
                "{path}: listed, and reads the review ledger no longer - drop its line from {LIST}"
            )),
            _ => {}
        }
    }
    out
}

// `karo-gate check ledger-readers [ROOT]`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let root = args.first().map_or(root, Path::new);
    let bad = refusals(root, &delta_files(root));
    if bad.is_empty() {
        return Outcome::out(
            "check-ledger-readers: every reader of the review ledger this change touches is listed\n"
                .to_owned(),
        );
    }
    Outcome::refuse(format!(
        "{}\n\ncheck-ledger-readers: a ledger row is the history of a review pass, never a task's state: a reader that would take it \
         for one is changed, not listed.\n",
        bad.join("\n")
    ))
}

#[cfg(test)]
mod tests;
