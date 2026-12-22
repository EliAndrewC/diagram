// THE ADVERSARIAL COVERAGE CHECK (479 T04; spec FR-005, SC-003; plan D3, D7): an agent, `coverage-check`, reads each `COVERED`
// item of the process reviewer's ledger (`docs/process/coverage.jsonl`) - the item's ORIGINAL WORDS (D3: a passage's block and the
// session's text with it, not the block alone) beside every file of each ident directory its `by` names (`docs/process/<IDENT>/`, its `measurements/` units named, not
// bundled: [`MEASUREMENTS`], 484 T18) -
// and rules it `CAPTURED`, `PARTIAL` or `MISSED`; a `PARTIAL` says whether the passage holds DISTINCT concerns, quoting each (the
// ground D3's split records), or is ONE concern partly spoken to.
//
// - `l7r-gate reviews coverage-bundle [--ids RN-001,RN-002]` (`make coverage-bundle [IDS=]`): the items in bundles of
//   [`BUNDLE_ITEMS`] under `<git common dir>/l7r-coverage/<stamp>/`, each a `bundle-<n>.md` the agent reads and a `bundle-<n>.json`
//   the record reads back (the items, their idents and words, the ledger's commit), and one dispatch line a bundle - a wave,
//   dispatched at once. A split passage (`split_into`) is counted by its children (D3), so it is bundled through them.
// - `l7r-gate reviews coverage-checked <reply>` (`make coverage-checked FILE=`): each ruling of the reply one line of
//   `docs/process/coverage-rulings.jsonl` - `id` (`CR-001` on, one past the file's highest, never reused), `item`, `idents`, `ruling`,
//   `why`, `concerns` (the quoted concerns of a DISTINCT `PARTIAL`, else empty), `date`, `ledger_commit`. A reply missing an item of
//   its bundle, naming one not in it, a ruling outside the three, a `PARTIAL` saying neither DISTINCT nor ONE, or a concern not
//   quoted from the item's words is refused whole, nothing written (`record.rs`).
//
// INFORMAL (FR-005): run when asked, read by no gate. WHY files of their own and not the tier review's or impl-drift's records:
// its verdicts and its reading differ from both (FR-020's test for a new agent, D7). The record is the coordinating session's to
// file: a kept file of `l7r_lane::coordinator` since 479 T18, so `make file-staged` commits it with no `FILES=` and its filing
// is spec-only.

mod record;
mod words;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub use words::Words;

use crate::Reply;

// Items a bundle (GUESS knob, D7: eight passages and their idents' files read well inside one agent's context; no other size tried).
pub const BUNDLE_ITEMS: usize = 8;
// The ledger (D4).
pub const LEDGER: &str = "docs/process/coverage.jsonl";
// The notes, whose items carry written id lines (D3).
pub const NOTES: &str = "docs/process/reviewer-notes.md";
// The notes' parts (484 T34): `<PARTS>/part-1.md`, `part-2.md` and on, read after the head to the first number absent.
pub const PARTS: &str = "docs/process/reviewer-notes";
// The rulings' record (D7).
pub const RULINGS: &str = "docs/process/coverage-rulings.jsonl";
// Where each ident's directory stands (D10): `docs/process/<IDENT>/`.
pub const IDENTS: &str = "docs/process";
// The agent a bundle is dispatched to.
pub const AGENT: &str = "coverage-check";

// One ledger row, the fields the bundle reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub source: String,
    pub anchor: String,
    pub status: String,
    pub by: Vec<String>,
    pub split: bool,
    pub child: bool,
}

// A JSON value's text, or none.
fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

// The ledger's rows, or the first line that is no JSON object.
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
        let by = match v.get("by") {
            Some(Value::String(s)) => vec![s.clone()],
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            _ => Vec::new(),
        };
        out.push(Row {
            id: text(&v, "id"),
            source: text(&v, "source"),
            anchor: text(&v, "anchor"),
            status: text(&v, "status"),
            by,
            split: v
                .get("split_into")
                .is_some_and(|s| s.as_array().is_some_and(|a| !a.is_empty())),
            child: v.get("split_from").is_some_and(|s| !s.is_null()),
        });
    }
    Ok(out)
}

// The rows to bundle: every `COVERED` row not counted by its children, or those `ids` names - each of which must be such a row.
//
// # Errors
// An id that is no row of the ledger, a split row or a row not `COVERED`.
pub fn chosen(rows: &[Row], ids: Option<&[String]>) -> Result<Vec<Row>, String> {
    let judged = |r: &Row| r.status == "COVERED" && !r.split;
    let Some(ids) = ids else {
        return Ok(rows.iter().filter(|r| judged(r)).cloned().collect());
    };
    let mut out = Vec::new();
    for id in ids {
        let Some(row) = rows.iter().find(|r| &r.id == id) else {
            return Err(format!("{id} is no row of {LEDGER}"));
        };
        if row.split {
            return Err(format!(
                "{id} is split - its children are judged, not it (plan D3): name them"
            ));
        }
        if row.status != "COVERED" {
            return Err(format!(
                "{id} is {}, not COVERED - only a COVERED item has a decision to judge it against",
                row.status
            ));
        }
        if !out.contains(row) {
            out.push(row.clone());
        }
    }
    Ok(out)
}

// The notes' text in `root`: the head, then each of its [`PARTS`] in order, as one text - an item's words end at the next id line
// or heading, and each part opens with its title, so no item runs from one file into the next.
fn notes_text(root: &Path) -> String {
    let read = |p: String| std::fs::read_to_string(root.join(p)).ok();
    let parts = (1..).map_while(|n| read(format!("{PARTS}/part-{n}.md")));
    read(NOTES.to_owned())
        .into_iter()
        .chain(parts)
        .collect::<Vec<_>>()
        .join("\n")
}

// An item's words, by its kind (D3).
#[must_use]
pub fn words_of(root: &Path, notes: &str, row: &Row) -> Words {
    if row.child {
        return Words {
            under: None,
            text: Ok(row.anchor.clone()),
        };
    }
    if row.source == NOTES {
        let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
        return words::of_notes(notes, &row.id, &read);
    }
    words::of_source(root, row)
}

// An ident directory's measurement units (484 T10 moved them in): `<ident>/measurements/<date>/<unit>/`, named in a bundle but
// not bundled whole (484 T18: `BUILDER_CONTEXT_CAP`'s two units were 274,776 bytes of one bundle). WHY: the decision and its
// `measurements.jsonl` already say what each unit shows, which is what an item is ruled against.
pub const MEASUREMENTS: &str = "measurements";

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

// An ident directory's files, sorted, as `(path from the root, text)`, but those of its `measurements/` units, and the line
// naming those units when it holds any.
fn ident_files(root: &Path, dir: &Path) -> (Vec<(String, String)>, Option<String>) {
    let mut all = Vec::new();
    paths(dir, &mut all);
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
    let line = (!held.is_empty()).then(|| {
        format!(
            "MEASUREMENTS NOT BUNDLED: {rel}/ holds {} file(s) in {} unit(s) ({}); named, not given: the decision and its measurements.jsonl stand for them.\n",
            held.len(),
            units.len(),
            units.into_iter().collect::<Vec<_>>().join(", ")
        )
    });
    (found, line)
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
the decision's, each quoted>\nSPLIT: DISTINCT | ONE   (a PARTIAL only)\nCONCERN: \"<the words of one concern, quoted whole from the \
item's words>\"   (a DISTINCT PARTIAL only, one line a concern, two or more)\n";

// One bundle's Markdown (for the agent) and JSON (for the record), its items `rows`.
pub fn bundle_text(
    root: &Path,
    notes: &str,
    rows: &[Row],
    path: &Path,
    n: usize,
    of: usize,
    commit: &str,
) -> (String, Value) {
    let mut md = format!("# Coverage check, bundle {n} of {of} (479 T04)\n\nBUNDLE: {}\nLEDGER: {commit}\nITEMS: {}\n\n{FORM}", path.display(), rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" "));
    let mut items = Vec::new();
    let mut idents: BTreeSet<&str> = BTreeSet::new();
    for row in rows {
        let w = words_of(root, notes, row);
        let _ = write!(md, "\n## ITEM {}\n\nSOURCE: {}\n", row.id, row.source);
        if let Some(under) = &w.under {
            let _ = writeln!(md, "UNDER: {under}");
        }
        if row.child {
            let _ = writeln!(
                md,
                "A SPLIT CHILD: its words are its concern as the passage's ruling quoted it"
            );
        }
        let _ = write!(md, "BY: {}\n\n### The item's words\n\n", row.by.join(" "));
        match &w.text {
            Ok(t) => md.push_str(&fenced(t)),
            Err(why) => {
                let _ = writeln!(md, "NO WORDS FOUND: {why}. Rule MISSED only if the anchor's own words below are not spoken to.\n\nANCHOR: {}", row.anchor);
            }
        }
        idents.extend(row.by.iter().map(String::as_str));
        items.push(json!({"id": row.id, "idents": row.by, "words": w.text.as_deref().unwrap_or(&row.anchor)}));
    }
    md.push_str("\n# The idents' directories (each once, read for every item naming it)\n");
    for ident in idents {
        let dir = root.join(IDENTS).join(ident);
        let _ = write!(md, "\n## {ident} ({IDENTS}/{ident}/)\n\n");
        let (found, measured) = ident_files(root, &dir);
        if let Some(line) = measured {
            md.push_str(&line);
        } else if found.is_empty() {
            let _ = writeln!(
                md,
                "NO FILES: {IDENTS}/{ident}/ holds nothing - no decision of it to read."
            );
        }
        for (rel, t) in found {
            let _ = write!(md, "### {rel}\n\n{}\n", fenced(&t));
        }
    }
    (md, json!({"ledger_commit": commit, "items": items}))
}

// The bundles' run: the files written under `out` and the dispatch lines, or why none.
//
// # Errors
// The ledger unreadable or out of form, an id `chosen` refuses, or a bundle that cannot be written.
pub fn bundle(
    root: &Path,
    ids: Option<&[String]>,
    out: &Path,
    commit: &str,
) -> Result<String, String> {
    let ledger = std::fs::read_to_string(root.join(LEDGER))
        .map_err(|e| format!("{LEDGER} cannot be read: {e}"))?;
    let picked = chosen(&rows(&ledger)?, ids)?;
    if picked.is_empty() {
        return Ok(format!(
            "coverage-bundle: 0 COVERED items in {LEDGER} - nothing to bundle\n"
        ));
    }
    let notes = notes_text(root);
    std::fs::create_dir_all(out).map_err(|e| format!("{} cannot be made: {e}", out.display()))?;
    let groups: Vec<&[Row]> = picked.chunks(BUNDLE_ITEMS).collect();
    let mut said = format!(
        "coverage-bundle: {} COVERED item(s) in {} bundle(s) of at most {BUNDLE_ITEMS}, under {}\n",
        picked.len(),
        groups.len(),
        out.display()
    );
    said.push_str("Dispatch every bundle AT ONCE (one message, a wave), each a fresh agent:\n");
    for (i, group) in groups.iter().enumerate() {
        let md_path = out.join(format!("bundle-{:02}.md", i + 1));
        let (md, data) = bundle_text(root, &notes, group, &md_path, i + 1, groups.len(), commit);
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
    bundle_by(args, root, &|| {
        super::git(root, &["log", "-1", "--format=%H", "--", LEDGER])
    })
}

// [`bundle_cli`] with the ledger's newest commit handed in, none or "" where it has none (491 T44).
fn bundle_by(args: &[String], root: &Path, ledger_commit: &dyn Fn() -> Option<String>) -> Reply {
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
    let commit = ledger_commit()
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "uncommitted".to_owned());
    let stamp = crate::record::repo::utc_now().replace([':', '-'], "");
    match bundle(
        root,
        ids.as_deref(),
        &common.join("l7r-coverage").join(stamp),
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
    let today = crate::record::repo::utc_now()[..10].to_owned();
    match std::fs::read_to_string(file)
        .map_err(|e| format!("{file} cannot be read: {e}"))
        .and_then(|t| record::record(root, &t, &today))
    {
        Ok(said) => super::reply(said, String::new(), 0),
        Err(why) => super::reply(String::new(), format!("coverage-checked: {why}\n"), 1),
    }
}
