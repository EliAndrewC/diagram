// `check process-idents --history-gaps <IDENT>` (`make process-history-gaps IDENT=`): the task ids that the ident's citing code
// names and its history does not. A builder who converts a decision weighs each in a history entry or notes that it changed no rule
// (`docs/process/procedures/process-decision-conversion.md`). It lists and refuses nothing, because whether a task changed a rule
// takes judgment: the rule `history_on_change` is the `process-format` agent's.
//
// The code read is each file that `refs.json` lists as citing the ident, and its tests: a `<stem>.rs`'s `<stem>/tests.rs` and every
// file under `<stem>/tests/`. Each `<feature> T<n>` found comes with the files naming it and its task line, the first that
// `capture.rs`'s reader finds, cut at `LINE_SHOWN` characters.
//
// The Makefile and every `.md` are left out, though `refs.json` lists them, and the reply names them. A Makefile citation sits in one
// file whose help lines name hundreds of tasks of every subject, which would bury the rest, and a document is no code a task changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_text::names::STANDALONE;
use serde_json::Value;

use super::capture::{features, ids, task_line, Number};
use super::refs::FILE;
use super::{place, review, DIR};
use crate::checks::Outcome;

// A task line's characters shown before it is cut (GUESS: a line holds its subject well within it).
// PROCESS: NONE - a display width
pub(super) const LINE_SHOWN: usize = 300;

// Whether a citing file is left out of the scan: the Makefile and a document.
fn left_out(file: &str) -> bool {
    karo_text::makefile::holds(file)
        || Path::new(file)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

// The test files of a citing `.rs` file at `root`: `<stem>/tests.rs` and every file under `<stem>/tests/`, sorted.
fn tests_of(root: &Path, file: &str) -> Vec<String> {
    let Some(stem) = file.strip_suffix(".rs") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let single = format!("{stem}/tests.rs");
    if root.join(&single).is_file() {
        out.push(single);
    }
    let mut dirs = vec![format!("{stem}/tests")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(root.join(&dir))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = format!("{dir}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                dirs.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

// The citing files `refs.json` at `dir` lists, sorted and each once; none where it is unreadable.
fn citers(dir: &Path) -> Option<BTreeSet<String>> {
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(FILE)).ok()?).ok()?;
    Some(
        refs.get("citations")?
            .as_array()?
            .iter()
            .filter_map(|c| c.get("file").and_then(Value::as_str))
            .map(str::to_owned)
            .collect(),
    )
}

// A task line cut at `LINE_SHOWN` characters.
pub(super) fn cut(line: &str) -> String {
    match line.char_indices().nth(LINE_SHOWN) {
        Some((at, _)) => format!("{}...", &line[..at]),
        None => line.to_owned(),
    }
}

// `--history-gaps <IDENT>`: the list, or exit 2 on an ident with no directory, of the old layout or with no readable `refs.json`.
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let own = place(name);
    let dir = root.join(&own);
    if !super::super::process_coverage::ledger::ident_form(name) || !dir.is_dir() {
        return Outcome::usage(&format!(
            "check-process-idents: {name} has no directory {own} - name an ident that stands (ls {DIR}/)\n"
        ));
    }
    if !review::new_layout(root, name) {
        return Outcome::usage(&format!(
            "check-process-idents: {name} is of the old layout - its citers are read from {FILE}, which a new-layout ident alone has (483 plan D10)\n"
        ));
    }
    let Some(citing) = citers(&dir) else {
        return Outcome::usage(&format!(
            "check-process-idents: {own}{FILE} is missing or unreadable - write it: make process-refs IDENT={name}\n"
        ));
    };
    let (skipped, kept): (Vec<String>, Vec<String>) = citing.into_iter().partition(|f| left_out(f));
    let mut read: Vec<String> = Vec::new();
    for file in &kept {
        read.push(file.clone());
        read.extend(tests_of(root, file));
    }
    // each id once by feature and number, in first-named order, with the files naming it
    let mut named: Vec<(String, Number, String)> = Vec::new();
    let mut by: BTreeMap<(String, Number), Vec<String>> = BTreeMap::new();
    let dirs = features(root);
    // `S2` stands for other things in code, so it is a standalone task's id only where one is filed
    let filed = |f: &str, n: Number| f != STANDALONE || task_line(root, &dirs, f, n).is_some();
    for file in &read {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        for (feature, n, id) in ids(&text).into_iter().filter(|(f, n, _)| filed(f, *n)) {
            let files = by.entry((feature.clone(), n)).or_default();
            if files.is_empty() {
                named.push((feature, n, id));
            }
            files.push(file.clone());
        }
    }
    named.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    let history = ids(&super::history::text(&dir));
    let in_history = |f: &str, n: Number| history.iter().any(|(hf, hn, _)| hf == f && *hn == n);
    let gaps: Vec<&(String, Number, String)> = named
        .iter()
        .filter(|(f, n, _)| !in_history(f, *n))
        .collect();
    let skipped_said = if skipped.is_empty() {
        String::new()
    } else {
        format!(": {}", skipped.join(", "))
    };
    let mut out = format!(
        "check-process-idents: {name}: {} task id(s) its citing code names that {own}history.md does not, of {} named there ({} in history.md) - weigh each that changed a rule in an entry, call the rest no change in the source notes (history_on_change); read {} file(s), left out {}{skipped_said}\n",
        gaps.len(),
        named.len(),
        named.len() - gaps.len(),
        read.len(),
        skipped.len()
    );
    for (feature, n, id) in gaps {
        let files = by
            .get(&(feature.clone(), *n))
            .map_or(String::new(), |f| f.join(", "));
        let line = task_line(root, &dirs, feature, *n).map_or_else(
            || "no task line found".to_owned(),
            |(file, line)| {
                format!(
                    "{file}: {}",
                    cut(&line.split_whitespace().collect::<Vec<_>>().join(" "))
                )
            },
        );
        let _ = writeln!(out, "- {id} ({files}): {line}");
    }
    Outcome::out(out)
}
