// `karo-gate reviews note-marks` (`make note-marks`): where the notes stand. It prints the count and the list of each state, which add up
// to the ledger's notes, a note with no mark counted as not begun; the rulings on the marks as they stand; each half of a mark and
// its pointer that lacks the other; and each note that waits on work which is closed. `--note RN-233` prints one note's marks and
// rulings, oldest first.
//
// A pointer is the words `Answers RN-233 with <rule>` in a decision's `history.md`, the rule in backticks, or `Answers RN-233` in a
// question list. An `RN-` number in any other words only mentions the note, and is not read. A history's oldest entries are rolled over
// into `history/<nn>.md` as it grows, so those parts are read as the `history.md` they came from.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::quoted::flat;
use karo_records::features::lookup::{self, At, Folder};
use serde_json::Value;

use super::super::{gitdir, reply};
use super::{evidence, form, list, text, Store};
use crate::Reply;

const PROCESS: &str = "docs/process";
const LISTS: &str = "docs/process/question-lists";
// The ids on one printed line.
// PROCESS: NONE (how a list is laid out)
const A_LINE: usize = 12;

// The notes a page answers, by the pointers in it; `ruled` where the form names a rule too.
fn answered(page: &str, ruled: bool) -> BTreeSet<String> {
    let page = flat(page);
    let one = |after: &str| {
        let n: String = after.chars().take_while(char::is_ascii_digit).collect();
        let rest = &after[n.len()..];
        let whole = !ruled || rest.starts_with(" with `");
        (n.len() >= 3 && whole).then(|| format!("RN-{n}"))
    };
    page.split("Answers RN-").skip(1).filter_map(one).collect()
}

// The names in a directory, in order; none where there is no such directory.
fn names(root: &Path, dir: &str) -> Vec<String> {
    let all = std::fs::read_dir(root.join(dir)).into_iter().flatten();
    let mut names: Vec<String> = all
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// The files of a decision's history: the parts its oldest entries were rolled over into, then `history.md`.
fn history_files(root: &Path, decision: &str) -> Vec<String> {
    let dir = format!("{PROCESS}/{decision}/history");
    let parts = names(root, &dir).into_iter().filter(|n| n.ends_with(".md"));
    parts
        .map(|n| format!("{dir}/{n}"))
        .chain([format!("{dir}.md")])
        .collect()
}

// Every page that can answer a note and does, with each note it answers and the file whose words say so: the page itself, or a part
// of the history it stands for.
fn pointers(root: &Path) -> BTreeMap<String, BTreeMap<String, String>> {
    let histories = names(root, PROCESS).into_iter().map(|d| {
        (
            format!("{PROCESS}/{d}/history.md"),
            history_files(root, &d),
            true,
        )
    });
    let lists = names(root, LISTS).into_iter().map(|f| {
        let list = format!("{LISTS}/{f}");
        (list.clone(), vec![list], false)
    });
    let mut out: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (page, files, ruled) in histories.chain(lists) {
        for file in files {
            let words = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
            for note in answered(&words, ruled) {
                out.entry(page.clone())
                    .or_default()
                    .insert(note, file.clone());
            }
        }
    }
    out
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note
// Each mark that a decision or a list answers its note, wholly or partly, where that page does not point back; and each pointer to a
// note whose mark does not name the page.
fn unmatched(root: &Path, notes: &BTreeSet<String>, store: &Store) -> Vec<String> {
    let pointers = pointers(root);
    let mut pages_of: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut out = Vec::new();
    for note in notes {
        let Some(mark) = store.last(note) else {
            continue;
        };
        if !form::addressed(mark) && text(mark, "state") != "partly" {
            continue;
        }
        let mut pages = BTreeSet::new();
        for word in list(mark, "evidence") {
            match evidence::find(root, word) {
                Ok(e) => pages.extend(evidence::pointer_page(&e)),
                Err(why) => out.push(format!(
                    "{note} ({}) rests on what is gone: {why}",
                    text(mark, "state")
                )),
            }
        }
        let silent: Vec<&str> = pages
            .iter()
            .filter(|p| !pointers.get(*p).is_some_and(|a| a.contains_key(note)))
            .map(String::as_str)
            .collect();
        if !silent.is_empty() {
            out.push(format!(
                "{note} ({}) is not named in {}",
                text(mark, "state"),
                silent.join(", ")
            ));
        }
        pages_of.insert(note, pages);
    }
    for (page, answers) in &pointers {
        for (note, file) in answers {
            if !pages_of
                .get(note.as_str())
                .is_some_and(|p| p.contains(page))
            {
                let state = store.last(note).map_or("no mark", |m| text(m, "state"));
                out.push(format!("{file} says it answers {note}, whose mark ({state}) does not name it as addressed there"));
            }
        }
    }
    out
}

// Where the work that `on` names stands closed, as a path from the root; none where it is open, or where `on` is the reviewer or a
// question for the GM. A feature's requirement is closed with its feature.
//
// # Errors
// The lookup's sentence, where the work is found nowhere or twice: a wait on it would never end either.
fn closed(root: &Path, on: &str) -> Result<Option<String>, String> {
    if on == "reviewer" || on.starts_with("GM: ") {
        return Ok(None);
    }
    let at = At::Tree(root);
    let (path, open) = if let Some((feature, _)) = on.split_once(" FR-") {
        let f = lookup::feature(at, feature).map_err(|m| m.to_string())?;
        (f.path, f.folder == Folder::Open)
    } else {
        let t = lookup::task(at, on).map_err(|m| m.to_string())?;
        (t.path, t.open)
    };
    Ok((!open).then_some(path))
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note
// Each note whose mark waits on a task or a feature that is closed, or that is not there: its mark is to be set again.
fn waited_out(root: &Path, notes: &BTreeSet<String>, store: &Store) -> Vec<String> {
    let waits = notes
        .iter()
        .filter_map(|n| store.last(n).map(|m| (n, m)))
        .filter(|(_, m)| text(m, "state") == "waits");
    let one = |(note, mark): (&String, &Value)| {
        let on = text(mark, "on");
        match closed(root, on) {
            Ok(None) => None,
            Ok(Some(path)) => Some(format!("{note} waits on {on}, which is closed: {path}")),
            Err(why) => Some(format!("{note} waits on {on}, which is not found: {why}")),
        }
    };
    waits.filter_map(one).collect()
}

// The rulings on the marks that say a note is addressed whole.
fn ruled(notes: &BTreeSet<String>, store: &Store) -> String {
    let marks: Vec<&Value> = notes
        .iter()
        .filter_map(|n| store.last(n))
        .filter(|m| form::addressed(m))
        .collect();
    let by = |want: &str| -> Vec<&str> {
        let got = |m: &&&Value| store.ruling(m).map_or("", |r| text(r, "ruling")) == want;
        marks.iter().filter(got).map(|m| text(m, "note")).collect()
    };
    let named = |ids: Vec<&str>| match ids.len() {
        0 => "0".to_owned(),
        n => format!("{n} ({})", ids.join(" ")),
    };
    format!(
        "rulings on the {} addressed: CAPTURED {}, PARTIAL {}, MISSED {}, not judged since their mark {}\n",
        marks.len(),
        by("CAPTURED").len(),
        named(by("PARTIAL")),
        named(by("MISSED")),
        by("").len()
    )
}

// The counts, the lists, the rulings, what does not match and what waits on closed work.
fn overview(root: &Path, notes: &BTreeSet<String>, store: &Store) -> String {
    let state = |n: &String| store.last(n).map_or("not-begun", |m| text(m, "state"));
    let mut out = format!("note-marks: {} notes\n", notes.len());
    for (name, words) in form::STATES {
        let ids: Vec<&str> = notes
            .iter()
            .filter(|n| state(n) == name)
            .map(String::as_str)
            .collect();
        let bare = ids.iter().filter(|n| store.last(n).is_none()).count();
        let bare = if bare > 0 {
            format!(", {bare} of them with no mark")
        } else {
            String::new()
        };
        let _ = writeln!(out, "\n{words} ({name}): {}{bare}", ids.len());
        for row in ids.chunks(A_LINE) {
            let _ = writeln!(out, "  {}", row.join(" "));
        }
    }
    let _ = write!(out, "\n{}", ruled(notes, store));
    let faults = [
        (
            "marks and pointers with one half missing",
            unmatched(root, notes, store),
        ),
        (
            "waits on closed work, to be marked again by make note-mark",
            waited_out(root, notes, store),
        ),
    ];
    for (what, found) in faults {
        let _ = writeln!(out, "\n{what}: {}", found.len());
        for f in found {
            let _ = writeln!(out, "  {f}");
        }
    }
    if store.unread > 0 {
        let _ = writeln!(
            out,
            "\n{} line(s) of the store could not be read and are passed over",
            store.unread
        );
    }
    out
}

// One note's marks and rulings, oldest first, each line as it is kept.
fn history(note: &str, store: &Store) -> String {
    let mut all: Vec<&Value> = store.history(note);
    all.extend(store.rulings.iter().filter(|r| text(r, "note") == note));
    all.sort_by(|a, b| text(a, "utc").cmp(text(b, "utc")));
    let mut out = format!(
        "note-marks: {note}, {} line(s), oldest first; its last mark counts\n",
        all.len()
    );
    for line in all {
        let kind = if text(line, "kind").is_empty() {
            "state"
        } else {
            "ruling"
        };
        let _ = writeln!(
            out,
            "\n{} {} by {}",
            text(line, "utc"),
            text(line, kind),
            text(line, "by")
        );
        for (key, v) in line.as_object().into_iter().flatten() {
            if !["note", "kind", "utc", "by", kind].contains(&key.as_str()) {
                let v = v
                    .as_str()
                    .map_or_else(|| list(line, key).join(" "), str::to_owned);
                let _ = writeln!(out, "  {key}: {v}");
            }
        }
    }
    out
}

// `note-marks [--note <id>]`, in the gate's tree.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    let Some(given) = super::set::options(args, &["note"]) else {
        return reply(
            String::new(),
            "usage: make note-marks [NOTE=RN-233]\n".to_owned(),
            2,
        );
    };
    let refused = |why: String| reply(String::new(), format!("note-marks: {why}\n"), 1);
    let Some(common) = gitdir(root) else {
        return refused(format!("{} is in no git repository", root.display()));
    };
    let store = Store::read(&common);
    match (super::set::notes(root), given.get("note")) {
        (Err(why), _) => refused(why),
        (Ok(notes), None) => reply(overview(root, &notes, &store), String::new(), 0),
        (Ok(notes), Some(n)) if notes.contains(n) => reply(history(n, &store), String::new(), 0),
        (Ok(_), Some(n)) => refused(format!(
            "{n} is no note of {}",
            super::super::coverage::LEDGER
        )),
    }
}
