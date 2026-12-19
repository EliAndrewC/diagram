// GUARD_EDIT_OK: feature 489 T04 - a new operation: a qualified wait read through the task map (plan D6)
// A QUALIFIED WAIT (489 T04; plan D6, spec FR-005): `waits=` takes `<feature>:T<n>` beside the bare `T<n>`. The move tool
// (`make task-move`, 489 T05) qualifies each bare reference in a moved queue entry, so a bare id never reads as the successor's own
// task of that number. A qualified wait is resolved through the task map (`l7r_records::features::moved`), so one on a task moved since -
// once or twice - reaches where the task is now: one that resolves to the line's own feature is read as its bare id, every rule of
// a bare wait then judging it ([`resolved`]); one of another feature is met when that feature's box is ticked - on `develop` at
// `hand-in-base` `staged`, as a bare wait's is (486 T04, [`super::facts::promoted`]) - and otherwise waits, naming why
// ([`all`]). The cross-feature wait reads only the box: its done commit's landing is the bare wait's rule alone (470 T19).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{facts, Entry};
use l7r_base::py_text::is_task;

// A feature's boxes as a wait reads them: its ticked task ids, then every task id it holds, open or ticked.
type Boxes = (BTreeSet<String>, BTreeSet<String>);

// `477:T5` read as a qualified wait: its feature's number and its task.
pub(super) fn qualified(word: &str) -> Option<(&str, &str)> {
    let (feature, task) = word.split_once(':')?;
    let digits = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
    (digits && is_task(task)).then_some((feature, task))
}

// `entries` with each qualified wait resolved through the map under `clone`: one now the feature keyed `key`'s its bare id,
// another feature's its qualified form where it now stands; a wait named twice so, once.
pub(super) fn resolved(clone: &Path, key: &str, entries: Vec<Entry>) -> Vec<Entry> {
    entries
        .into_iter()
        .map(|mut e| {
            let mut waits: Vec<String> = Vec::new();
            for w in std::mem::take(&mut e.waits) {
                let w = match qualified(&w) {
                    Some((f, t)) => match l7r_records::features::moved::resolve(clone, f, t) {
                        (f, t) if f == key => t,
                        (f, t) => format!("{f}:{t}"),
                    },
                    None => w,
                };
                if !waits.contains(&w) {
                    waits.push(w);
                }
            }
            e.waits = waits;
            e
        })
        .collect()
}

// Each qualified wait of `entries` (resolved, [`resolved`]) that is not met, with the words its state names it by: its feature
// has no directory under `specs/`, no box of that task, or the box is not ticked.
pub(super) fn all(clone: &Path, entries: &[Entry]) -> BTreeMap<String, String> {
    let waits: BTreeSet<&String> = entries.iter().flat_map(|e| &e.waits).collect();
    let mut boxes: BTreeMap<&str, Option<Boxes>> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for w in waits {
        let Some((f, t)) = qualified(w) else {
            continue;
        };
        let read = boxes.entry(f).or_insert_with(|| read(clone, f));
        let why = match read {
            None => format!("{w} (no feature {f} under specs/)"),
            Some((_, every)) if !every.contains(t) => format!("{w} (no box of {f}'s)"),
            Some((ticked, _)) if ticked.contains(t) => continue,
            Some(_) => format!("{w} (another feature's task: its box not yet ticked)"),
        };
        out.insert(w.clone(), why);
    }
    out
}

// The feature keyed `key`'s ticked boxes (as a wait reads them, [`facts::promoted`]) and every box it holds, open or ticked;
// `None` where no directory of `specs/` is that feature's.
fn read(clone: &Path, key: &str) -> Option<Boxes> {
    let dir = l7r_records::features::feature_dirs(&clone.join("specs"))
        .into_iter()
        .find(|d| facts::key_of(d) == key)?;
    let text = l7r_records::features::tasks::all_text(&dir).unwrap_or_default();
    let every = text
        .lines()
        .map(str::trim_start)
        .filter_map(|l| {
            ["- [ ] ", "- [x] ", "- [X] "]
                .iter()
                .find_map(|b| l.strip_prefix(b))
        })
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let ticked = facts::promoted(clone, &dir, &facts::ticked_in(&text), true);
    Some((ticked, every))
}
