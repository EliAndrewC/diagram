// The records that still bind a moved task, carried with it (489 T05's closing half; plan D7's last paragraph, D10(a)):
//
// - THE RULINGS AND REVIEWS (D7): each line of the closing feature's `arbiter.jsonl` and `gm-review.jsonl` that names a moved task
//   - bare (`T241`, read as the closing feature's, D6), qualified (`477 T241`, `477:T241`, `477-T241` as an ask's trigger writes
//   it) or as a plan unit's (`plan:477-lane-builder-followups#T241`) - is copied into the same file of each successor holding a task
//   it names, its strings' bare references qualified as D6 qualifies a moved line's (a qualified one left as it is, the resolver's
//   to follow, D10(b)) and a `moved_from` naming the closing feature and the old references it names. The old line stays as
//   history (FR-008: no live reader opens the closed file for it). A RULING'S FIX ROWS GO WITH IT (489 T36): the `fix_of` rows of a
//   copied ruling, which need name no moved task, are copied beside it, one pending on a task ticked in the closing feature as
//   done - else a tooling fix made before the move read as open in the successor and held its every tick.
// - THE OWED REPAIRS (D10(a)): each OPEN entry of the lane's `repairs.jsonl` (`l7r_shared::builder_queue::repairs::open`, read by the
//   caller) of the closing feature naming a moved task is renamed in place - its `feature` the successor holding its first moved
//   task, each task its new id (bare in that successor, `<feature>:T<n>` in another, a task left behind `<closing>:T<n>`) - with a
//   `moved_from` holding its old feature and tasks. An answered, superseded or landed entry is left: renamed, rules 3 and 4 would
//   read it against the successor's tasks and could open it again.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_reviews::reviews::closing::landing;
use l7r_shared::speckit::tasks::id_key;
use serde_json::{json, Value};

use super::rewrite::{bare, qualify, Moved};
use super::{dir_name, number};
use crate::tick::text::re;
use crate::write_file;

// The two record files of a feature's directory whose lines are copied (D7).
pub(crate) const FILES: [&str; 2] = ["arbiter.jsonl", "gm-review.jsonl"];

// The moved tasks `text` names, each key (`T2`) to its id as written (`T02`): bare, qualified by the closing feature's number, or
// after its directory name's `#`.
fn named(text: &str, closing: &str, slug: &str, moved: &Moved) -> Vec<(String, String)> {
    let qualified = re(&format!(
        r"(?:(?<!\w){}[ :-]|{}#)(T\d+[a-z]?)\b",
        fancy_regex::escape(closing),
        fancy_regex::escape(slug)
    ));
    let written = |t: &str| (id_key(t), t.to_owned());
    bare(text)
        .into_iter()
        .map(|(_, t)| written(t))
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

// `v` with every string value's bare references qualified as D6 qualifies a moved line's.
fn qualified(v: &Value, closing: &str, moved: &Moved) -> Value {
    match v {
        Value::String(s) => json!(qualify(s, closing, closing, moved)),
        Value::Array(a) => Value::Array(a.iter().map(|x| qualified(x, closing, moved)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), qualified(x, closing, moved)))
                .collect(),
        ),
        other => other.clone(),
    }
}

// The closing feature `d`'s record lines naming a moved task, copied into each successor of `dirs` holding one (the module's
// first part): the lines copied, by successor number.
pub(crate) fn copied(d: &Path, dirs: &[PathBuf], moved: &Moved) -> Result<usize, String> {
    let (closing, slug) = (number(d), dir_name(d));
    let mut n = 0;
    for file in FILES {
        let text = std::fs::read_to_string(d.join(file)).unwrap_or_default();
        let mut into: BTreeMap<String, String> = BTreeMap::new();
        // the fixes pending on a task ticked here: done, which the successor cannot read once this directory is gone
        let ticked = landing::ticked_by_task(d);
        // each ruling copied, to the successors it went to: its fix rows follow it (489 T36)
        let mut rulings: BTreeMap<String, (BTreeSet<String>, Vec<String>)> = BTreeMap::new();
        // a line's row as `make gm-review` numbers it: each line that parses, from 0 (`builder_queue::gm`'s `rows`)
        let parsed = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok());
        for (row, v) in parsed.enumerate() {
            if !v.is_object() {
                continue;
            }
            let mut all = Vec::new();
            strings(&v, &mut all);
            let keys: BTreeMap<String, String> = all
                .iter()
                .flat_map(|s| named(s, &closing, &slug, moved))
                .collect();
            let mut olds: Vec<String> = keys.values().map(|t| format!("{closing} {t}")).collect();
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
                // a GM question's copy names its old row, which a `waits=GM:<old>#<row>` reads it by (489 T27)
                if file == "gm-review.jsonl" {
                    copy["moved_from"]["row"] = json!(row);
                }
                let _ = writeln!(into.entry(f.clone()).or_default(), "{copy}");
                n += 1;
            }
        }
        for dir in dirs {
            let Some(add) = into.remove(&number(dir)) else {
                continue;
            };
            let mut was = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
            if !was.is_empty() && !was.ends_with('\n') {
                was.push('\n');
            }
            write_file(&dir.join(file), format!("{was}{add}").as_bytes())?;
        }
    }
    Ok(n)
}

// The repair entry `e` of the closing feature (number `closing`) renamed as the module's second part says; `None` where it names no
// moved task. `names` gives a successor's number its directory's name.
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
        let (k, id) = t.split_once(':').unwrap_or((closing, t));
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

// The repairs' text `text` with each open entry (`open`, their ids) of the closing feature `slug` renamed by [`repair`]: the new
// text and how many it renamed.
pub(crate) fn repairs_text(
    text: &str,
    slug: &str,
    open: &[l7r_shared::builder_queue::repairs::Repair],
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
