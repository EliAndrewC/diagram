// A run's readers and whether a run is owed (483 T30, T28 folded in; spec US8 scenario 3, FR-030; plan D15).
//
// READERS: `READERS=` names a run's readers from the three. Unnamed, an ident's first run has them all (the pilot's three, another
// ident's two) and a rerun the reader alone, "a rerun uses the reader and the grader alone" (US8 scenario 3), under the GM's cost
// concern of 2026-12-11. Named, the reader is always one (it is the quiz), full-source stays the pilot's (FR-028), and a first
// run keeps the no-history control (scenario 3's exception).
//
// OWED: a run is owed once any file of the decision or its questions has changed since the last run, by the blob ids `run.json`
// keeps (`files`, `questions_md`). refs.json (generated), a measurement's script or runs, and the quiz's run directories are not
// the decision's files (the plan's reading of scenario 3). A run recorded before 483 T30 kept no `files`: whether they changed
// cannot be told, so a rerun is owed.

use std::path::Path;

use serde_json::{Map, Value};

use super::{blob, Reader, PILOT};

// The files of a decision whose change owes a rerun (plan D15): the new layout's, and an old layout's `decision.md`.
const FILES: [&str; 6] = [
    "CLAUDE.md",
    "why.md",
    "history.md",
    "ident.json",
    "decision.md",
    "measurements/CLAUDE.md",
]; // PROCESS: NONE - which of an ident's files are the decision a quiz tests, plan D15's list

// The blob of each file of the decision `dir` holds, by its path in the directory; its history's parts (477 T695) among them.
pub(super) fn files(root: &Path, dir: &Path) -> Value {
    let mut map = Map::new();
    let parts = crate::checks::process_idents::history::files(dir)
        .into_iter()
        .map(|(rel, _)| rel)
        .filter(|rel| rel != "history.md");
    for f in FILES.iter().map(|f| (*f).to_owned()).chain(parts) {
        let path = dir.join(&f);
        if path.is_file() {
            map.insert(f, Value::String(blob(root, &path)));
        }
    }
    Value::Object(map)
}

// Whether a run is owed after the run `last` recorded, `now` the record a run would start with.
pub(super) fn owed(last: &Value, now: &Value) -> bool {
    last.get("files").is_none()
        || last.get("files") != now.get("files")
        || last.get("questions_md") != now.get("questions_md")
}

// `READERS=`'s words (spaces or commas between them), in the readers' own order.
pub(super) fn named(words: &str) -> Result<Vec<Reader>, String> {
    let mut seen = Vec::new();
    for w in words.split([' ', ',']).filter(|w| !w.is_empty()) {
        let r = Reader::parse(w).ok_or_else(|| {
            format!("READERS= names \"{w}\" - each one of reader, no-history, full-source")
        })?;
        seen.push(r);
    }
    Ok(Reader::ALL
        .into_iter()
        .filter(|r| seen.contains(r))
        .collect())
}

// A new run's readers: `READERS=`'s, checked, or by default all of the ident's on a `first` run and the reader alone after.
pub(super) fn chosen(words: Option<&str>, ident: &str, first: bool) -> Result<Vec<Reader>, String> {
    let Some(words) = words else {
        return Ok(if first {
            Reader::of(ident)
        } else {
            vec![Reader::Blind]
        });
    };
    let readers = named(words)?;
    if !readers.contains(&Reader::Blind) {
        return Err("READERS= leaves out reader - the blind reader, the directory whole, is the quiz itself (spec US8 scenario 3)".to_owned());
    }
    if readers.contains(&Reader::FullSource) && ident != PILOT {
        return Err("READERS= names full-source - the full-source control is the pilot's alone (spec FR-028)".to_owned());
    }
    if first && !readers.contains(&Reader::NoHistory) {
        return Err("READERS= leaves out no-history - a first run keeps the no-history control (spec US8 scenario 3's exception); a rerun may name the reader alone".to_owned());
    }
    Ok(readers)
}
