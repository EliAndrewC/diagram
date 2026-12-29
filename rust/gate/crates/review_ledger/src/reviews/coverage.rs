// The adversarial note-mark check: an agent, `note-mark-check`, reads each note for the process reviewer that a mark says is addressed
// (`note_marks.rs`) and says whether what the mark rests on really speaks to it. It is given the note's original words ([`words`]) beside
// its evidence: a decision's directory whole (`docs/process/<IDENT>/`), its generated list of citations ([`REFS`]) and its
// `measurements/` units ([`MEASUREMENTS`]) named and not given; a question list or any other file whole; a commit's message and the files it changed. It rules `CAPTURED`,
// `PARTIAL`, saying what is left, or `MISSED`.
//
// - `karo-gate reviews coverage-bundle [--ids RN-001,RN-002]` (`make coverage-bundle [IDS=]`) writes the notes in bundles of
//   [`BUNDLE_ITEMS`] under `<git common dir>/karo-coverage/<stamp>/`: each a `bundle-<n>.md` the agent reads and a `bundle-<n>.json` the
//   record reads back (the notes, the mark each was judged on, the tree's commit). It prints one dispatch line a bundle, for all to go at
//   once.
// - `karo-gate reviews coverage-checked <reply>` (`make coverage-checked FILE=`) adds each ruling of the reply to the store of the marks, a
//   line of `kind: ruling`. A reply out of form is refused whole (`record.rs`).
//
// No gate asks for the check: it is run when someone asks. The check has an agent and records of its own because its verdicts and what
// it reads differ from those of the tier review and of every other check.

mod record;
mod words;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub use words::Words;

use super::note_marks::evidence::{self, Evidence};
use super::note_marks::{form, list, text as field, Store};
use crate::Reply;

// PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
// Items a bundle. GUESS knob: eight items and their idents' files read well inside one agent's context; no other size was tried.
pub const BUNDLE_ITEMS: usize = 8;
// The ledger.
pub const LEDGER: &str = "docs/process/coverage.jsonl";
// The notes, whose items carry written id lines.
pub const NOTES: &str = "docs/process/reviewer-notes.md";
// The notes' parts: `<PARTS>/part-1.md`, `part-2.md` and on, read after the head to the first number absent.
pub const PARTS: &str = "docs/process/reviewer-notes";
// Where each ident's directory stands: `docs/process/<IDENT>/`.
pub const IDENTS: &str = "docs/process";
// The agent a bundle is dispatched to.
pub const AGENT: &str = "note-mark-check";

// One ledger row: a note, the file its words stand in, and where in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub source: String,
    pub anchor: String,
}

// A note to judge: its row and the mark that says it is addressed.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub row: Row,
    pub mark: Value,
}

// A JSON value's text, or none.
fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

// The ledger's rows.
//
// # Errors
// The first line of the ledger that is no JSON object, named by its number.
pub fn rows(ledger: &str) -> Result<Vec<Row>, String> {
    let mut out = Vec::new();
    for (n, line) in ledger.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .ok()
            .filter(Value::is_object)
            .ok_or_else(|| format!("{LEDGER} line {} is no JSON object", n + 1))?;
        out.push(Row {
            id: text(&v, "id"),
            source: text(&v, "source"),
            anchor: text(&v, "anchor"),
        });
    }
    Ok(out)
}

// The notes to bundle: every one marked addressed in full or not measured, or those `ids` names, each of which must have a mark with
// evidence to judge it against.
//
// # Errors
// An id that is no row of the ledger, or one whose last mark names no evidence.
pub fn chosen(rows: &[Row], store: &Store, ids: Option<&[String]>) -> Result<Vec<Item>, String> {
    let item = |row: &Row| {
        let mark = store.last(&row.id)?.clone();
        Some(Item {
            row: row.clone(),
            mark,
        })
    };
    let Some(ids) = ids else {
        let addressed = |i: &Item| form::addressed(&i.mark);
        return Ok(rows.iter().filter_map(item).filter(addressed).collect());
    };
    let mut out: Vec<Item> = Vec::new();
    for id in ids {
        let Some(row) = rows.iter().find(|r| &r.id == id) else {
            return Err(format!("{id} is no row of {LEDGER}"));
        };
        let Some(item) = item(row).filter(|i| !list(&i.mark, "evidence").is_empty()) else {
            return Err(format!(
                "{id} has no mark that names evidence - there is nothing to judge it against (make note-marks NOTE={id})"
            ));
        };
        if !out.contains(&item) {
            out.push(item);
        }
    }
    Ok(out)
}

// The notes' text in `root`: the head, then each of its [`PARTS`] in order, as one text - an item's words end at the next id line
// or heading, and each part opens with its `#` title, one of those headings, so no item runs from one file into the next.
fn notes_text(root: &Path) -> String {
    let read = |p: String| std::fs::read_to_string(root.join(p)).ok();
    let parts = (1..).map_while(|n| read(format!("{PARTS}/part-{n}.md")));
    read(NOTES.to_owned())
        .into_iter()
        .chain(parts)
        .collect::<Vec<_>>()
        .join("\n")
}

// An item's words, by its kind.
#[must_use]
pub fn words_of(root: &Path, notes: &str, row: &Row) -> Words {
    if row.source == NOTES {
        let read = |p: &str| {
            std::fs::read_to_string(root.join(karo_gate_core::spec_dir::found(root, p))).ok()
        };
        return words::of_notes(notes, &row.id, &read);
    }
    words::of_source(root, row)
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.measurement_units_named
// An ident directory's measurement units, `<ident>/measurements/<date>/<unit>/`. A bundle names them and does not hold them: they can
// run to hundreds of kilobytes, and the decision and its `measurements.jsonl` already say what each unit shows, which is what an item
// is ruled against.
pub const MEASUREMENTS: &str = "measurements";
// PROCESS: REVIEWER_NOTE_NEVER_LOST.measurement_units_named
// An ident directory's generated list of the files that cite the decision (`make process-refs`). A bundle names it and does not hold it:
// it says where the decision is cited, never what was decided.
pub const REFS: &str = "refs.json";

// Every file under `dir`, sorted; none where it cannot be read.
fn paths(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            paths(&p, out);
        } else {
            out.push(p);
        }
    }
}

// An ident directory's files, sorted, as `(path from the root, text)`, but its [`REFS`] and those of its `measurements/` units, and
// the lines naming what is left out.
fn ident_files(root: &Path, dir: &Path) -> (Vec<(String, String)>, String) {
    let mut all = Vec::new();
    paths(dir, &mut all);
    let refs = dir.join(REFS);
    let cited = all.contains(&refs);
    all.retain(|p| p != &refs);
    let measured = dir.join(MEASUREMENTS);
    let (held, kept): (Vec<PathBuf>, Vec<PathBuf>) =
        all.into_iter().partition(|p| p.starts_with(&measured));
    let found = kept
        .into_iter()
        .map(|p| {
            let text = String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()).into_owned();
            (
                p.strip_prefix(root).unwrap_or(&p).display().to_string(),
                text,
            )
        })
        .collect();
    let units: BTreeSet<String> = held
        .iter()
        .filter_map(|p| p.strip_prefix(&measured).ok())
        .map(|rest| {
            let parts: Vec<String> = rest
                .components()
                .take(2)
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            parts.join("/")
        })
        .collect();
    let rel = measured.strip_prefix(root).unwrap_or(&measured).display();
    let mut left_out = String::new();
    if cited {
        let refs = refs.strip_prefix(root).unwrap_or(&refs).display();
        let _ = writeln!(left_out, "CITATIONS NOT BUNDLED: {refs}, the generated list of the files that cite the decision; named, not given.");
    }
    if !held.is_empty() {
        let _ = writeln!(
            left_out,
            "MEASUREMENTS NOT BUNDLED: {rel}/ holds {} file(s) in {} unit(s) ({}); named, not given: the decision and its measurements.jsonl stand for them.",
            held.len(),
            units.len(),
            units.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    (found, left_out)
}

// A fence longer than any run of backticks in `text`, so the text is shown whole.
fn fenced(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(3) + 1);
    format!("{fence}text\n{text}\n{fence}\n")
}

// The rubric's reminder every bundle opens with; the agent file holds the rules.
const FORM: &str = "Rule EVERY item below by the rules of your agent file, and reply in this form and nothing after it:\n\n\
BUNDLE: <this bundle's path, copied from the line above>\n\nITEM <id>\nRULING: CAPTURED | PARTIAL | MISSED\nWHY: <the item's words and \
the evidence's, each quoted>\nLEFT: <what the evidence does not speak to>   (a PARTIAL only)\n";

// PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
// One piece of evidence as the bundle gives it, `named` the words the marks give it by.
fn given(root: &Path, named: &str) -> String {
    let whole = |rel: &str| match std::fs::read(root.join(rel)) {
        Ok(t) => format!("### {rel}\n\n{}\n", fenced(&String::from_utf8_lossy(&t))),
        Err(e) => format!("NO FILE: {rel} cannot be read: {e}\n"),
    };
    match evidence::find(root, named) {
        Err(why) => format!("NOT FOUND: {why}\n"),
        Ok(Evidence::List(l)) => whole(&format!("{IDENTS}/question-lists/{l}")),
        Ok(Evidence::File(f)) => whole(&f),
        Ok(Evidence::Commit(c)) => {
            let shown = ["show", "--name-status", "--format=%H %cI%n%n%B", c.as_str()];
            let said = super::git(root, &shown).unwrap_or_default();
            format!(
                "### commit {c}, its message and the files it changed\n\n{}\n",
                fenced(&said)
            )
        }
        Ok(Evidence::Decision(ident)) => {
            let (found, left_out) = ident_files(root, &root.join(IDENTS).join(ident));
            let files = found
                .iter()
                .map(|(rel, t)| format!("### {rel}\n\n{}\n", fenced(t)));
            std::iter::once(left_out).chain(files).collect()
        }
    }
}

// What a piece of evidence stands under in the bundle, so that a decision is given once whichever of its rules are named, and a list once
// whichever of its questions.
fn under(word: &str) -> &str {
    let ident = word.split_once('.').map_or(word, |(i, _)| i);
    if ident.contains('_') && !ident.contains(|c: char| c.is_ascii_lowercase() || c == '/') {
        return ident;
    }
    match word.split_once('#') {
        Some((page, _)) => page,
        None => word,
    }
}

// One bundle's Markdown (for the agent) and JSON (for the record), its notes `items`.
fn bundle_text(
    root: &Path,
    notes: &str,
    items: &[Item],
    path: &Path,
    (n, of): (usize, usize),
    commit: &str,
) -> (String, Value) {
    let ids: Vec<&str> = items.iter().map(|i| i.row.id.as_str()).collect();
    let mut md = format!(
        "# Note-mark check, bundle {n} of {of}\n\nBUNDLE: {}\nTREE: {commit}\nITEMS: {}\n\n{FORM}",
        path.display(),
        ids.join(" ")
    );
    let mut kept = Vec::new();
    let mut named: BTreeMap<&str, &str> = BTreeMap::new();
    for Item { row, mark } in items {
        let w = words_of(root, notes, row);
        let _ = write!(md, "\n## ITEM {}\n\nSOURCE: {}\n", row.id, row.source);
        if let Some(under) = &w.under {
            let _ = writeln!(md, "UNDER: {under}");
        }
        let evidence = list(mark, "evidence");
        let _ = writeln!(
            md,
            "MARKED: {}\nBY: {}",
            field(mark, "state"),
            evidence.join(" ")
        );
        for key in ["figure", "left"] {
            let said = field(mark, key);
            if !said.is_empty() {
                let _ = writeln!(md, "{}, as marked: {said}", key.to_uppercase());
            }
        }
        md.push_str("\n### The item's words\n\n");
        match &w.text {
            Ok(t) => md.push_str(&fenced(t)),
            Err(why) => {
                let _ = writeln!(md, "NO WORDS FOUND: {why}. Rule MISSED only if the anchor's own words below are not spoken to.\n\nANCHOR: {}", row.anchor);
            }
        }
        for word in &evidence {
            named.entry(under(word)).or_insert(word);
        }
        kept.push(json!({"id": row.id, "mark": field(mark, "utc"), "evidence": evidence}));
    }
    md.push_str("\n# The evidence (each once, read for every item naming it)\n");
    for (head, word) in named {
        let _ = write!(md, "\n## {head}\n\n{}", given(root, word));
    }
    (md, json!({"commit": commit, "items": kept}))
}

// The bundles' run: the files written under `out` and the dispatch lines, or why none.
//
// # Errors
// The ledger unreadable or out of form, an id `chosen` refuses, or a bundle that cannot be written.
pub fn bundle(
    root: &Path,
    store: &Store,
    ids: Option<&[String]>,
    out: &Path,
    commit: &str,
) -> Result<String, String> {
    let ledger = std::fs::read_to_string(root.join(LEDGER))
        .map_err(|e| format!("{LEDGER} cannot be read: {e}"))?;
    let picked = chosen(&rows(&ledger)?, store, ids)?;
    if picked.is_empty() {
        return Ok(format!(
            "coverage-bundle: no note of {LEDGER} is marked full or unmeasured - nothing to bundle\n"
        ));
    }
    let notes = notes_text(root);
    std::fs::create_dir_all(out).map_err(|e| format!("{} cannot be made: {e}", out.display()))?;
    let groups: Vec<&[Item]> = picked.chunks(BUNDLE_ITEMS).collect();
    let mut said = format!(
        "coverage-bundle: {} item(s) in {} bundle(s) of at most {BUNDLE_ITEMS}, under {}\n",
        picked.len(),
        groups.len(),
        out.display()
    );
    said.push_str("Dispatch every bundle AT ONCE (one message, a wave), each a fresh agent:\n");
    for (i, group) in groups.iter().enumerate() {
        let md_path = out.join(format!("bundle-{:02}.md", i + 1));
        let (md, data) = bundle_text(root, &notes, group, &md_path, (i + 1, groups.len()), commit);
        let wrote = std::fs::write(&md_path, md)
            .and_then(|()| std::fs::write(md_path.with_extension("json"), data.to_string() + "\n"));
        wrote.map_err(|e| format!("{} cannot be written: {e}", md_path.display()))?;
        let _ = writeln!(said, "  Agent(subagent_type: \"{AGENT}\", prompt: \"Read the bundle {} and rule each item in it.\")", md_path.display());
    }
    said.push_str(
        "Save each final reply whole to a file and record it: make coverage-checked FILE=<reply>\n",
    );
    Ok(said)
}

// `coverage-bundle [--ids <a,b>]`, in the gate's tree.
#[must_use]
pub fn bundle_cli(args: &[String], root: &Path) -> Reply {
    bundle_by(args, root, &|| super::git(root, &["rev-parse", "HEAD"]))
}

// [`bundle_cli`] with the tree's commit handed in, none in a repository with no commit.
fn bundle_by(args: &[String], root: &Path, head: &dyn Fn() -> Option<String>) -> Reply {
    let ids: Option<Vec<String>> = args
        .windows(2)
        .find(|w| w[0] == "--ids")
        .map(|w| {
            w[1].split([',', ' '])
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty());
    let Some(common) = super::gitdir(root) else {
        return super::reply(
            String::new(),
            format!(
                "coverage-bundle: {} is in no git repository\n",
                root.display()
            ),
            1,
        );
    };
    let commit = head().unwrap_or_else(|| "uncommitted".to_owned());
    let stamp = crate::record::repo::utc_now().replace([':', '-'], "");
    match bundle(
        root,
        &Store::read(&common),
        ids.as_deref(),
        &common.join("karo-coverage").join(stamp),
        &commit,
    ) {
        Ok(said) => super::reply(said, String::new(), 0),
        Err(why) => super::reply(String::new(), format!("coverage-bundle: {why}\n"), 1),
    }
}

// `coverage-checked <reply>`, in the gate's tree.
#[must_use]
pub fn checked_cli(args: &[String], root: &Path) -> Reply {
    let Some(file) = args.first().filter(|f| !f.is_empty()) else {
        return super::reply(
            String::new(),
            "usage: make coverage-checked FILE=<the agent's reply, saved whole>\n".to_owned(),
            2,
        );
    };
    let common =
        super::gitdir(root).ok_or_else(|| format!("{} is in no git repository", root.display()));
    match common.and_then(|c| {
        let said =
            std::fs::read_to_string(file).map_err(|e| format!("{file} cannot be read: {e}"))?;
        record::record(&c, &said)
    }) {
        Ok(said) => super::reply(said, String::new(), 0),
        Err(why) => super::reply(String::new(), format!("coverage-checked: {why}\n"), 1),
    }
}
