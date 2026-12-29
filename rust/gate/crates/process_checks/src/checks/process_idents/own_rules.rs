// A decision's rule written in full, `<IDENT>.<rule>`, in that decision's own files, made bare by the check itself.
//
// `rules.rs` refuses the full form there, and the mend is always the same edit, so `--delta` (`make builder-checks`) makes it before it
// judges, as it writes `refs.json`, and says which files it wrote. It writes only a file the change holds, and only a rule the card
// names: a misspelled one needs a person, and is refused. A line holding `PROCESS:` is left as it stands, since a citation is in full
// wherever it is, and so is a saved measurement's file, which stays as its run wrote it, and the
// record of the looks, which quotes an agent.
//
// In `why.md` it also cuts parentheses holding feature or task ids alone, `(S12)` or `(461 T148, S12)`, which `why_no_ids` refuses
// and every builder mended by that cut (S2312a). An id that is part of a sentence needs a person, and is refused.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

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

// Parentheses holding ids alone, by `refs::ID`'s form: the space before them, the stop after them, and the line's end where nothing
// follows that.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    let id = super::refs::ID.as_str();
    karo_text::regex::build(&format!(
        r"(?<gap>\s+)\({id}(?:(?:, and |, | and ){id})*\)(?<stop>[.,;:]?)(?<end>[ ]*(?=\n|\z))?"
    ))
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another
// `why.md`'s text without its parentheses of ids alone. Ones that open a line leave their stop at the end of the line before, and
// take their own line with them where it held nothing else. After a blank line there is no sentence they close, so they stay.
fn without_ids(text: &str) -> String {
    let cut = |m: &fancy_regex::Captures<'_>| {
        let (gap, stop) = (&m["gap"], &m["stop"]);
        match gap.matches('\n').count() {
            0 => stop.to_owned(),
            1 if m.name("end").is_some() => stop.to_owned(),
            // the space after the stop is the text's own, so the indent gives up one
            1 => format!("{stop}{}", gap.strip_suffix(' ').unwrap_or(gap)),
            _ => m[0].to_owned(),
        }
    };
    IDS.replace_all(text, cut).into_owned()
}

// The decision whose own file `rel` is, where a rule of it is to stand bare there.
fn owner(rel: &str) -> Option<&str> {
    let (name, file) = rel.strip_prefix(DIR)?.strip_prefix('/')?.split_once('/')?;
    let asked = file != FILE && !rules::quotes(rel) && karo_text::measurements::unit(rel).is_none();
    (asked && crate::checks::process_coverage::ledger::ident_form(name)).then_some(name)
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another
// Each of the `changed` files that is a decision's own, its rules written bare and a `why.md` rid of its parentheses of ids; the
// files written.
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
        // an old-layout ident is held to no format
        let why = !known.is_empty() && rel.ends_with("/why.md");
        let new = if why { without_ids(&new) } else { new };
        if new != text {
            std::fs::write(root.join(rel), new).map_err(|e| format!("{rel}: {e}"))?;
            wrote.push(rel.clone());
        }
    }
    Ok(wrote)
}
