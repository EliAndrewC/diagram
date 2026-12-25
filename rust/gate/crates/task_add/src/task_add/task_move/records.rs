// The records that still bind a moved task, carried with it:
//
// - THE RULINGS AND REVIEWS: each ruling of the closing feature and each line of its `gm-review.jsonl` that names a moved task is copied
//   into each successor holding a task it names, a ruling where `rulings` puts it there. One that stands in a moved task's own file goes
//   with that file. A task is named bare (`T241`, read as the closing feature's), qualified
//   (`477 T241`, `477:T241`, or `477-T241` as an ask's trigger writes it) or as a plan unit's (`plan:477-lane-builder-followups#T241`).
//   The copy's bare references are qualified, and a `moved_from` names the closing feature and the old references. The old line stays as
//   history. A question to the GM is not copied: the project's one list has it (`l7r_records::gm_questions`). A RULING'S FIX ROWS GO WITH IT: the `fix_of` rows of a copied ruling, which need name no moved task, are copied beside it.
//   A row still pending on a task that the closing feature has ticked is copied with the status done, or a fix already made would read as
//   open in the successor and hold its every tick.
// - THE OWED REPAIRS: each OPEN entry of the lane's `repairs.jsonl` of the closing feature that names a moved task is renamed in place.
//   Its `feature` becomes the successor holding its first moved task; each task gets its new id, bare in that successor, `<feature>:T<n>`
//   in another, and `<closing>:T<n>` for a task left behind; and a `moved_from` holds its old feature and tasks. An entry that is
//   answered, superseded or landed is left: renamed, it would be judged against the successor's tasks and could open again.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_reviews::reviews::closing::landing;
use l7r_records::features::tasks::id_key;
use l7r_records::features::{rulings, task_view};
use l7r_records::gm_questions::is_question_row;
use serde_json::{json, Value};

use super::rewrite::{alone_in, bare, qualify, said, Moved};
use super::{dir_name, number};
use crate::re;
use crate::write_file;

// The two record files of a feature's directory whose lines are copied.
pub(crate) const FILES: [&str; 2] = [rulings::OLD, "gm-review.jsonl"];

// The moved tasks `text` names, each key (`T2`) to its id as written (`T02`): bare, qualified by the closing feature's number, or
// after its directory name's `#`, or in its whole id (`F477.T2`).
fn named(text: &str, closing: &str, slug: &str, moved: &Moved) -> Vec<(String, String)> {
    let qualified = re(&format!(
        r"(?:(?<!\w){0}[ :-]|(?<!\w)F{0}\.|{1}#)(T\d+[a-z]?)\b",
        fancy_regex::escape(closing),
        fancy_regex::escape(slug)
    ));
    let written = |t: &str| (id_key(t), t.to_owned());
    let lone = alone_in(text).into_iter();
    bare(text)
        .into_iter()
        .map(|(_, t)| written(t))
        .chain(lone.map(written))
        .chain(
            qualified
                .captures_iter(text)
                .map_while(Result::ok)
                .filter_map(|c| c.get(1).map(|m| written(m.as_str()))),
        )
        .filter(|(k, _)| moved.contains_key(k))
        .collect()
}

// Every string of `v` (its keys too) gathered into `out`.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.iter().for_each(|(k, x)| {
            out.push(k);
            strings(x, out);
        }),
        _ => {}
    }
}

// `v` with the bare references of every string value qualified; its keys stay.
fn qualified(v: &Value, closing: &str, moved: &Moved) -> Value {
    match v {
        Value::String(s) => json!(qualify(s, closing, "", closing, moved)),
        Value::Array(a) => Value::Array(a.iter().map(|x| qualified(x, closing, moved)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), qualified(x, closing, moved)))
                .collect(),
        ),
        other => other.clone(),
    }
}

// The closing feature `d`'s rulings, but those that stand in a moved task's own file and go with it.
fn unmoved(d: &Path, moved: &Moved) -> String {
    let own: Vec<String> = task_view::of_dir(d)
        .iter()
        .filter(|f| moved.contains_key(&id_key(task_view::own_id(f))))
        .map(|f| {
            let text = std::fs::read_to_string(task_view::on_disk(d, f)).unwrap_or_default();
            rulings::in_file(&f.path, &text)
        })
        .collect();
    let all = rulings::text(d);
    let kept = all
        .lines()
        .filter(|l| !own.iter().any(|o| o.lines().any(|r| r == *l)));
    kept.flat_map(|l| [l, "\n"]).collect()
}

// The closing feature `d`'s record lines naming a moved task, copied into each successor of `dirs` holding one; how many copies.
pub(crate) fn copied(d: &Path, dirs: &[PathBuf], moved: &Moved) -> Result<usize, String> {
    let (closing, slug) = (number(d), dir_name(d));
    let mut n = 0;
    for file in FILES {
        let text = if file == rulings::OLD {
            unmoved(d, moved)
        } else {
            std::fs::read_to_string(d.join(file)).unwrap_or_default()
        };
        let mut into: BTreeMap<String, String> = BTreeMap::new();
        // the fixes pending on a task ticked here: done, which the successor cannot read once this directory is gone
        let ticked = landing::ticked_by_task(d);
        // each ruling copied, to the successors it went to, which its fix rows follow
        let mut rulings: BTreeMap<String, (BTreeSet<String>, Vec<String>)> = BTreeMap::new();
        // an old question row stays: the one list of the GM's questions has it, wherever its task goes
        let parsed = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok());
        for v in parsed {
            if !v.is_object() || is_question_row(&v) {
                continue;
            }
            let mut all = Vec::new();
            strings(&v, &mut all);
            let keys: BTreeMap<String, String> = all
                .iter()
                .flat_map(|s| named(s, &closing, &slug, moved))
                .collect();
            let mut olds: Vec<String> = keys.values().map(|t| said(&closing, t)).collect();
            let mut to: BTreeSet<String> = keys.keys().map(|k| moved[k].0.clone()).collect();
            if let Some((homes, of)) = v["fix_of"].as_str().and_then(|t| rulings.get(t)) {
                to.extend(homes.iter().cloned());
                olds.extend(
                    of.iter()
                        .filter(|t| !olds.contains(t))
                        .cloned()
                        .collect::<Vec<_>>(),
                );
            }
            if let Some(t) = v["trigger"].as_str().filter(|_| !to.is_empty()) {
                rulings.insert(t.to_owned(), (to.clone(), olds.clone()));
            }
            let made = v["status"] == "pending"
                && v["fix_of"]
                    .as_str()
                    .is_some_and(|t| ticked.iter().any(|d| d == t));
            for f in to {
                let mut copy = qualified(&v, &closing, moved);
                copy["moved_from"] = json!({"feature": slug, "tasks": olds});
                if made {
                    copy["status"] = json!("done");
                }
                let _ = writeln!(into.entry(f.clone()).or_default(), "{copy}");
                n += 1;
            }
        }
        for dir in dirs {
            let Some(add) = into.remove(&number(dir)) else {
                continue;
            };
            if file == rulings::OLD {
                for line in add.lines() {
                    let row = serde_json::from_str(line).unwrap_or_default();
                    rulings::append(dir, &row, line)?;
                }
                continue;
            }
            let mut was = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
            if !was.is_empty() && !was.ends_with('\n') {
                was.push('\n');
            }
            write_file(&dir.join(file), format!("{was}{add}").as_bytes())?;
            // PROCESS: GM_REVIEW_AFTER_LANDING.box_follows_rows
            if file == "gm-review.jsonl" {
                l7r_gate_reviews::reviews::gm_review::ensure_box(dir).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(n)
}

// The repair entry `e` of the closing feature (number `closing`) renamed; `None` where it names no moved task. `names` gives a
// successor's number its directory's name.
pub(crate) fn repair(
    e: &Value,
    closing: &str,
    moved: &Moved,
    names: &BTreeMap<String, String>,
) -> Option<Value> {
    let tasks: Vec<String> = e["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let of = |t: &str| -> Option<(String, String)> {
        let (k, id) = l7r_text::names::own(closing, t);
        (k == closing)
            .then(|| moved.get(&id_key(id)).cloned())
            .flatten()
    };
    let owner = tasks.iter().find_map(|t| of(t))?.0;
    let renamed: Vec<String> = tasks
        .iter()
        .map(|t| match of(t) {
            Some((f, n)) if f == owner => n,
            Some((f, n)) => format!("{f}:{n}"),
            None if t.contains(':') => t.clone(),
            None => format!("{closing}:{t}"),
        })
        .collect();
    let mut out = e.clone();
    out["moved_from"] = json!({"feature": e["feature"], "tasks": tasks});
    out["feature"] = json!(names.get(&owner).cloned().unwrap_or(owner));
    out["tasks"] = json!(renamed);
    Some(out)
}

// The repairs' text `text` with each entry of the closing feature `slug` that is among `open` renamed by [`repair`]: the new
// text and how many it renamed.
pub(crate) fn repairs_text(
    text: &str,
    slug: &str,
    open: &[l7r_queue::builder_queue::repairs::Repair],
    moved: &Moved,
    dirs: &[PathBuf],
) -> (String, usize) {
    let closing = slug.split('-').next().unwrap_or_default();
    let names: BTreeMap<String, String> = dirs.iter().map(|d| (number(d), dir_name(d))).collect();
    let mut n = 0;
    let out = text
        .split_inclusive('\n')
        .map(|raw| {
            let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
            let ours = v["feature"] == slug
                && v["repair"]
                    .as_str()
                    .is_some_and(|r| open.iter().any(|o| o.id == r));
            match ours.then(|| repair(&v, closing, moved, &names)).flatten() {
                Some(new) => {
                    n += 1;
                    format!("{new}\n")
                }
                None => raw.to_owned(),
            }
        })
        .collect();
    (out, n)
}
