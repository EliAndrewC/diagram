// GUARD_EDIT_OK: feature 489 T04 - a new operation: a qualified wait read through the task map (plan D6)
// A QUALIFIED WAIT (489 T04; plan D6, spec FR-005): `waits=` takes `<feature>:T<n>` beside the bare `T<n>`. The move tool
// (`make task-move`, 489 T05) qualifies each bare reference in a moved queue entry, so a bare id never reads as the successor's own
// task of that number. A qualified wait is resolved through the task map (`l7r_records::features::moved`), so one on a task moved since -
// once or twice - reaches where the task is now: one that resolves to the line's own feature is read as its bare id, every rule of
// a bare wait then judging it ([`resolved`]); one of another feature is met as that feature's own line would read it (494 T48) -
// its box ticked, on `develop` at `hand-in-base` `staged` (486 T04, [`super::facts::promoted`]), or its done commit in the tree the
// handout starts from (470 T19, 477 T61, [`super::facts::unlanded`]) - and otherwise waits, naming why ([`all`]).
// GUARD_EDIT_OK: feature 494 T48 - a qualified wait met by the bare wait's rule, its done commit read beside its box

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{facts, Entry, Facts};
use l7r_base::builder_pool::Tree;
use l7r_base::py_text::is_task;

// Another feature as a wait reads it: its facts, and how many of each task's entries are ended ([`super::through`]).
type Other = (Facts, BTreeMap<String, usize>);

// The qualified waits not met, each with the words its state names it by; and those of them that their done commit's landing alone
// holds, each with that commit, which an entry starting at `staging`'s tip may meet ([`facts::staging_met`]).
#[derive(Default)]
pub(super) struct Unmet {
    pub why: BTreeMap<String, String>,
    pub unlanded: BTreeMap<String, String>,
}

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

// The qualified waits of `entries` (resolved, [`resolved`]) that are not met: the feature has no directory, no box of that task, or
// the bare wait's rule ([`super::state`]) holds it - its box not ticked and its done commit none, not carried, ejected, or not yet
// on the start base, `develop` where `develop` says so.
pub(super) fn all(
    clone: &Path,
    trees: &[Tree],
    reads: &facts::Reads,
    entries: &[Entry],
    develop: bool,
) -> Unmet {
    let waits: BTreeSet<&String> = entries.iter().flat_map(|e| &e.waits).collect();
    let mut others: BTreeMap<&str, Option<Other>> = BTreeMap::new();
    let mut out = Unmet::default();
    for w in waits {
        let Some((f, t)) = qualified(w) else {
            continue;
        };
        let other = others
            .entry(f)
            .or_insert_with(|| read(clone, trees, reads, f));
        let why = match other {
            None => format!("{w} (no feature {f} under specs/)"),
            Some((o, _)) if o.promoted.contains(t) => continue,
            Some((o, _)) if !o.open.contains_key(t) && !o.ticked.contains(t) => {
                format!("{w} (no box of {f}'s)")
            }
            Some((o, ended)) => {
                let handed_in = ended.get(t).is_some_and(|n| *n > 0)
                    && !o.uncarried.contains(t)
                    && !o.ejected.contains_key(t);
                let mut said = format!("{w} (another feature's task: its box not yet ticked)");
                if handed_in {
                    let asked = [t.to_owned()].into();
                    let mut last = facts::unlanded(clone, reads, f, &asked, develop);
                    let Some(c) = last.remove(t) else {
                        continue;
                    };
                    said = super::not_on(w, &c, develop);
                    out.unlanded.insert(w.clone(), c);
                }
                if o.ticked.contains(t) {
                    said = format!("{w} (ticked on staging, not yet promoted to develop)");
                }
                said
            }
        };
        out.why.insert(w.clone(), why);
    }
    out
}

// The feature keyed `key` as a wait on its tasks reads it, its boxes' ticks `develop`'s ([`facts::promoted`]); `None` where no
// directory of `specs/`, in the clone or on `staging`, is that feature's.
fn read(clone: &Path, trees: &[Tree], reads: &facts::Reads, key: &str) -> Option<Other> {
    let dir = super::policy::feature_dir(clone, key)?;
    let mut f = facts::facts_in(clone, &dir, trees, reads);
    f.promoted = facts::promoted(clone, &dir, &f.ticked, true);
    let queue = std::fs::read_to_string(dir.join(l7r_base::names::QUEUE_FILE)).unwrap_or_default();
    let ended = super::through(&super::parse(&queue).unwrap_or_default(), &f);
    Some((f, ended))
}
