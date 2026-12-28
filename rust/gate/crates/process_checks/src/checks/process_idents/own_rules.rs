// A decision's rule written in full, `<IDENT>.<rule>`, in that decision's own files, made bare by the check itself.
//
// `rules.rs` refuses the full form there, and the mend is always the same edit, so `--delta` (`make builder-checks`) makes it before it
// judges, as it writes `refs.json`, and says which files it wrote. It writes only a file the change holds, and only a rule the card
// names: a misspelled one needs a person, and is refused. A line holding `PROCESS:` is left as it stands, since a citation is in full
// wherever it is, and so is a saved measurement's file, which stays as its run wrote it, and the
// record of the looks, which quotes an agent.

use std::path::Path;

use super::refs::FILE;
use super::{rules, DIR};

// `line` with each `name.<rule>` whose rule `known` holds written bare.
fn bared(name: &str, known: &[(String, usize)], line: &str) -> String {
    let mut out = line.to_owned();
    if line.contains("PROCESS:") {
        return out;
    }
    // right to left, so that each earlier span still stands
    for span in rules::spans(name, line).into_iter().rev() {
        let start = span.start + name.len() + 1;
        if known.iter().any(|(rule, _)| *rule == line[start..span.end]) {
            out.replace_range(span.start..start, "");
        }
    }
    out
}

// The decision whose own file `rel` is, where a rule of it is to stand bare there.
fn owner(rel: &str) -> Option<&str> {
    let (name, file) = rel.strip_prefix(DIR)?.strip_prefix('/')?.split_once('/')?;
    let asked = file != FILE && !rules::quotes(rel) && l7r_text::measurements::unit(rel).is_none();
    (asked && crate::checks::process_coverage::ledger::ident_form(name)).then_some(name)
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another
// Each of the `changed` files that is a decision's own, its rules written bare; the files written.
//
// # Errors
// A file that could not be written.
pub(super) fn settle(root: &Path, changed: &[String]) -> Result<Vec<String>, String> {
    let mut wrote = Vec::new();
    for rel in changed {
        let Some(name) = owner(rel) else { continue };
        // a deleted file, or one that is no text
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        // the card's own problems are the judge's to say; an old-layout ident names no rule, so none is found
        let known = rules::card(root, name, &mut Vec::new());
        let new: String = text
            .split_inclusive('\n')
            .map(|line| bared(name, &known, line))
            .collect();
        if new != text {
            std::fs::write(root.join(rel), new).map_err(|e| format!("{rel}: {e}"))?;
            wrote.push(rel.clone());
        }
    }
    Ok(wrote)
}
