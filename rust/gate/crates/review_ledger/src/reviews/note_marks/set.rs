// `karo-gate reviews note-mark` (`make note-mark`): one mark set, the mark before the last written again (`UNDO=`), or files of marks taken
// in (`TAKE=`). Each writes whole lines at the store's end, or nothing.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::super::{gitdir, reply};
use super::{evidence, form, text, Store};
use crate::Reply;

// The options that are fields of a mark, each `--<name>` with `-` for `_`.
const FIELDS: [&str; 10] = [
    "note",
    "state",
    "figure",
    "left",
    "as",
    "why",
    "on",
    "by_note",
    "quote",
    "carried_by",
];
const LISTS: [&str; 2] = ["evidence", "touches"];
const USAGE: &str = "usage: make note-mark NOTE=RN-233 STATE=full|unmeasured|partly|not-begun|waits|overtaken|no-ask [EVIDENCE=\"<IDENT>.<rule> checks.md#5 <file> <commit>\"] [FIGURE=] [LEFT=] [AS= TOUCHES=] [WHY=] [ON=] [BY_NOTE= QUOTE=] [CARRIED_BY=] [BY=], or UNDO=RN-233 WHY=, or TAKE=\"<files>\"\n";

// `--key value` pairs, a key with no value or no `--` refused.
pub(super) fn options(args: &[String], known: &[&str]) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for pair in args.chunks(2) {
        let [key, value] = pair else { return None };
        let key = key.strip_prefix("--")?.replace('-', "_");
        if !known.contains(&key.as_str()) {
            return None;
        }
        out.insert(key, value.clone());
    }
    Some(out)
}

// A list given as one text: its words, split at blanks and commas.
fn split(s: &str) -> Vec<&str> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .collect()
}

// Who sets the mark where no `BY=` says: the task that holds the tree at `root`.
fn holder(common: &Path, root: &Path) -> Option<String> {
    let here = std::fs::canonicalize(root).ok()?;
    let trees = karo_text::builder_pool::read(common);
    let tree = trees.iter().find(|t| t.tree == here && !t.free())?;
    Some(tree.holder())
}

// The ids of the tree's notes, by the ledger.
//
// # Errors
// The ledger unreadable or out of form.
pub fn notes(root: &Path) -> Result<BTreeSet<String>, String> {
    let ledger = super::super::coverage::LEDGER;
    let said = std::fs::read_to_string(root.join(ledger))
        .map_err(|e| format!("{ledger} cannot be read: {e}"))?;
    Ok(super::super::coverage::rows(&said)?
        .into_iter()
        .map(|r| r.id)
        .collect())
}

// What went in and what was passed over or refused, for the reader.
#[derive(Debug, Default)]
struct Said {
    out: String,
    refused: String,
}

// The mark the options describe.
fn mark_of(given: &BTreeMap<String, String>, by: &str, now: &str) -> Value {
    let mut m = Map::new();
    for key in FIELDS {
        if let Some(v) = given.get(key) {
            m.insert(key.to_owned(), json!(v.trim()));
        }
    }
    for key in LISTS {
        if let Some(v) = given.get(key) {
            m.insert(key.to_owned(), json!(split(v)));
        }
    }
    m.insert("by".to_owned(), json!(by));
    m.insert("utc".to_owned(), json!(now));
    Value::Object(m)
}

// The mark before `note`'s last, to be written again: the undone one stays above it.
fn undone(store: &Store, note: &str, why: &str, by: &str, now: &str) -> Result<Value, String> {
    let all = store.history(note);
    let [.., before, _] = all.as_slice() else {
        return Err(format!(
            "{note} has {} mark(s): there is none before the last to go back to - set the right one with STATE=",
            all.len()
        ));
    };
    let mut again = (*before).clone();
    again["by"] = json!(by);
    again["utc"] = json!(now);
    again["undone"] = json!(why);
    Ok(again)
}

// One line of a batch file: the file it is of, its line and the mark.
struct Line<'f> {
    file: &'f str,
    n: usize,
    mark: Value,
}

// A batch file's marks, or every bad line of it.
fn lines_of<'f>(
    (file, body): &'f (String, Result<String, String>),
    against: &form::Against<'_>,
) -> Result<Vec<Line<'f>>, Vec<String>> {
    let body = body.as_ref().map_err(|e| vec![format!("{file}: {e}")])?;
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for (at, line) in body.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let n = at + 1;
        let mark: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        let wrong = form::problems(&mark, against);
        if wrong.is_empty() {
            good.push(Line { file, n, mark });
        } else {
            bad.push(format!("{file}:{n}: {}", wrong.join("; ")));
        }
    }
    if bad.is_empty() {
        Ok(good)
    } else {
        Err(bad)
    }
}

// The lines of `lines`, oldest first, that go in after the store's, those passed over as no newer than their note's last mark, and the
// first line that may not follow the mark before it.
type Walked<'l, 'f> = (
    Vec<Value>,
    Vec<&'l Line<'f>>,
    Option<(&'l Line<'f>, String)>,
);

fn walk<'l, 'f>(store: &Store, lines: &'l [Line<'f>]) -> Walked<'l, 'f> {
    let mut last: HashMap<&str, &Value> = HashMap::new();
    let (mut taken, mut passed) = (Vec::new(), Vec::new());
    for l in lines {
        let note = text(&l.mark, "note");
        let before = last.get(note).copied().or_else(|| store.last(note));
        if before.is_some_and(|b| text(&l.mark, "utc") <= text(b, "utc")) {
            passed.push(l);
            continue;
        }
        if let Some(why) = form::lost(&l.mark, before) {
            return (taken, passed, Some((l, why)));
        }
        last.insert(note, &l.mark);
        taken.push(l.mark.clone());
    }
    (taken, passed, None)
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
// The marks of `files`, oldest first over all of them: a file with one bad line gives none, and the others go in without it.
fn taken(
    store: &Store,
    files: &[(String, Result<String, String>)],
    against: &form::Against<'_>,
) -> (Vec<Value>, Said) {
    let mut said = Said::default();
    let mut lines = Vec::new();
    for file in files {
        match lines_of(file, against) {
            Ok(good) => lines.extend(good),
            Err(bad) => {
                let _ = writeln!(
                    said.refused,
                    "{} is refused whole:\n  {}",
                    file.0,
                    bad.join("\n  ")
                );
            }
        }
    }
    // a line's place in its file settles two of one second
    lines.sort_by(|a, b| text(&a.mark, "utc").cmp(text(&b.mark, "utc")));
    loop {
        let (marks, passed, stopped) = walk(store, &lines);
        if let Some((l, why)) = stopped {
            let file = l.file;
            let _ = writeln!(
                said.refused,
                "{file} is refused whole:\n  {file}:{}: {}: {why}",
                l.n,
                text(&l.mark, "note")
            );
            lines.retain(|l| l.file != file);
            continue;
        }
        for (file, _) in files {
            let of =
                |ls: &mut dyn Iterator<Item = &Line<'_>>| ls.filter(|l| l.file == file).count();
            let (all, over) = (of(&mut lines.iter()), of(&mut passed.iter().copied()));
            if all > 0 {
                let _ = writeln!(said.out, "{file}: {} mark(s) taken in, {over} passed over as no newer than the note's last mark", all - over);
            }
        }
        return (marks, said);
    }
}

// The command over the store of `common`, for the tree at `root`; the time asked under the lock, so that the store's lines are in order.
fn run(root: &Path, common: &Path, given: &BTreeMap<String, String>) -> Result<Said, String> {
    let notes = notes(root)?;
    let seen: RefCell<HashMap<String, Result<(), String>>> = RefCell::default();
    let find = |w: &str| {
        let kept = seen.borrow().get(w).cloned();
        kept.unwrap_or_else(|| {
            let got = evidence::find(root, w).map(|_| ());
            seen.borrow_mut().insert(w.to_owned(), got.clone());
            got
        })
    };
    if let Some(files) = given.get("take") {
        let read = |f: &str| {
            let said = std::fs::read_to_string(f).map_err(|e| format!("it cannot be read: {e}"));
            (f.to_owned(), said)
        };
        let named: BTreeSet<&str> = split(files).into_iter().collect();
        let files: Vec<_> = named.into_iter().map(read).collect();
        return super::add(common, |store| {
            let now = crate::record::repo::utc_now();
            let against = form::Against {
                notes: &notes,
                now: &now,
                find: &find,
            };
            Ok(taken(store, &files, &against))
        });
    }
    let by = given
        .get("by")
        .cloned()
        .or_else(|| holder(common, root))
        .ok_or("no task holds this tree - say who sets the mark: BY=<task or session>")?;
    super::add(common, |store| {
        let now = crate::record::repo::utc_now();
        let mark = if let Some(note) = given.get("undo") {
            let why = given.get("why").filter(|w| !w.trim().is_empty());
            let why = why.ok_or("UNDO= needs WHY=: what was wrong with the mark it undoes")?;
            undone(store, note, why, &by, &now)?
        } else {
            let mark = mark_of(given, &by, &now);
            let against = form::Against {
                notes: &notes,
                now: &now,
                find: &find,
            };
            let mut wrong = form::problems(&mark, &against);
            wrong.extend(form::lost(&mark, store.last(text(&mark, "note"))));
            if !wrong.is_empty() {
                return Err(format!("nothing written:\n  {}", wrong.join("\n  ")));
            }
            mark
        };
        let out = format!(
            "{}: {} (by {by}, {now})\n",
            text(&mark, "note"),
            text(&mark, "state")
        );
        Ok((
            vec![mark],
            Said {
                out,
                refused: String::new(),
            },
        ))
    })
}

// `note-mark ...`, in the gate's tree.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    let known: Vec<&str> = FIELDS
        .into_iter()
        .chain(LISTS)
        .chain(["by", "undo", "take"])
        .collect();
    let asked = options(args, &known).filter(|g| {
        ["note", "undo", "take"]
            .iter()
            .filter(|k| g.contains_key(**k))
            .count()
            == 1
    });
    let Some(given) = asked else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let Some(common): Option<PathBuf> = gitdir(root) else {
        let why = format!("note-mark: {} is in no git repository\n", root.display());
        return reply(String::new(), why, 1);
    };
    match run(root, &common, &given) {
        Ok(said) if said.refused.is_empty() => reply(said.out, String::new(), 0),
        Ok(said) => reply(said.out, format!("note-mark: {}", said.refused), 1),
        Err(why) => reply(String::new(), format!("note-mark: {why}\n"), 1),
    }
}
