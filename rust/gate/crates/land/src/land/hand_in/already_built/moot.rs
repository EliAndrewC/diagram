//! A MOOT REPAIR'S TASKS TICKED (468 T169): [`moot_ticked`], after `make builder-done ALREADY_BUILT=` answers a lane repair moot.

use std::path::Path;

use l7r_gate_task::builder_done::Found;
use l7r_gate_task::task_withdraw::last_boxes;
use l7r_gate_task::tick;
use l7r_shared::builder_pool::Base;

use super::super::super::branches::STAGING;
use super::super::followed;
use super::super::staged::{self, HAND_IN_TRIES};
use super::{onto_staging, ticked, Close, Onto};

/// What [`moot_ticked`] adds to the moot's reply: said inside its parentheses, its end (`nothing owed`, or the tick owed), and a
/// refusal put before its stderr.
pub(super) struct Ticked {
    pub(super) said: String,
    pub(super) owed: String,
    pub(super) refusal: String,
}

const NOTHING_OWED: &str = "nothing owed";

impl Ticked {
    /// Nothing said, nothing refused: only the reply's end.
    fn quiet(owed: String) -> Self {
        Self {
            said: String::new(),
            owed,
            refusal: String::new(),
        }
    }
}

/// THE MOOT REPAIR'S TASKS TICKED (468 T169; the 2026-12-05 case): r224 (463 T151) and r228 (463 T149,T153,T155) were answered moot
/// here at ~05:08Z, their changes f41b970ba8 and 562ef8922f on origin/main (landed in lane-172 unreverted, their ticks refused), and
/// their boxes stayed open - the moot only said "make tick now takes its tasks" - until the session ticked all four by hand. So where
/// the moot line ([`moot_tasks`]) found every change on origin/main, its tasks still open at `staging`'s tip are ticked there as
/// `make tick` ticks them, the note `why` (the feature's report written first where they are its last boxes, as a withdrawal's last
/// boxes are), committed and swapped as a withdrawal is. A DECISION: a refused tick (the round arbiter's open fix of feature 379, a
/// closing check) does not undo the moot - the moot is the lane's answer and stands - so the tree is put back and freed, the one line
/// ending with the tick owed and the refusal said on stderr; the queue passes the tasks over as owed their tick
/// (`builder_queue::policy::on_main`). A change found on `staging` alone, or a hand-in base off `staging`, ticks nothing here: its
/// tasks are owed their landing, and the queue passes them over so (the same reader).
pub(super) fn moot_ticked(
    f: &Found,
    knob: Base,
    repair: &str,
    why: &str,
    close: &Close,
) -> Result<Ticked, String> {
    let tasks = moot_tasks(f.common(), repair);
    if tasks.is_empty() {
        return Ok(Ticked::quiet(NOTHING_OWED.to_owned()));
    }
    let names = tasks
        .iter()
        .map(|(k, ts)| format!("{k} {}", ts.join(",")))
        .collect::<Vec<_>>()
        .join("; ");
    let base = followed(f, knob);
    if !staged::onto(f, base) {
        return Ok(Ticked::quiet(format!(
            "make tick owes {names}: hand-in-base is {}, and this ticks onto {STAGING} only",
            staged::word(f, base)
        )));
    }
    let write = |tree: &Path| {
        let mut done = Vec::new();
        for (feature, ts) in &tasks {
            let open: Vec<String> = ts
                .iter()
                .filter(|t| open_at(tree, feature, t))
                .cloned()
                .collect();
            if open.is_empty() {
                continue;
            }
            let last = last_boxes(tree, feature, &open);
            ticked(tree, feature, &open, why, close, last)?;
            done.push(format!("{feature} {}", open.join(",")));
        }
        if done.is_empty() {
            return Ok(None);
        }
        let ticks = done.join("; ");
        let message = f.message();
        let rest = message.split_once('\n').map_or("", |(_, r)| r);
        let head = format!(
            "ticked as already built: {ticks} (repair {repair} answered moot, its change on origin/main)"
        );
        Ok(Some((format!("{head}\n{rest}"), ticks)))
    };
    Ok(match onto_staging(f, &write)? {
        Onto::Moved(sha, ticks) => Ticked {
            said: format!(
                "; {ticks} ticked, committed as {} and {STAGING} moved to it",
                sha.get(..10).unwrap_or(&sha)
            ),
            owed: NOTHING_OWED.to_owned(),
            refusal: String::new(),
        },
        Onto::Nothing => Ticked::quiet(NOTHING_OWED.to_owned()),
        Onto::Refused(refusal) => Ticked {
            said: String::new(),
            owed: format!("its tasks' tick refused (below), make tick owes {names}"),
            refusal,
        },
        Onto::Lost => Ticked::quiet(format!(
            "the swap of {STAGING} was lost {} times running, make tick owes {names}",
            HAND_IN_TRIES + 1
        )),
        Onto::Base(refusal) => Ticked {
            said: String::new(),
            owed: format!("{STAGING} could not be read (below), make tick owes {names}"),
            refusal: refusal.stderr,
        },
    })
}

/// THE TASKS A MOOT LINE TICKS (468 T169): of the pool's log under `common`, the last `moot` line answering `repair` - where its
/// evidence found every change on origin/main (none `on` staging; a `why` `main` entry's names no base, which is main's) - each
/// hand-in's tasks of its changes (their `done` lines), each by its own feature (`lane_log::own`), once, in the log's order.
fn moot_tasks(common: &Path, repair: &str) -> Vec<(String, Vec<String>)> {
    let pool = l7r_shared::lane_log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let Some(line) = pool
        .iter()
        .rev()
        .find(|l| l["event"] == l7r_shared::lane_log::MOOT && l["repair_of"] == repair)
    else {
        return Vec::new();
    };
    let found = line["on_main"].as_array().map_or(&[][..], Vec::as_slice);
    if found.iter().any(|e| e["on"] == "staging") {
        return Vec::new();
    }
    let changes: Vec<&str> = line["changes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let hand_ins = l7r_shared::lane_log::hand_ins(&pool);
    let theirs = hand_ins.iter().filter(|h| {
        changes
            .iter()
            .any(|c| l7r_shared::lane_log::names(&h.commit, c))
    });
    for (k, t) in theirs.flat_map(l7r_shared::lane_log::HandIn::owned) {
        match out.iter_mut().find(|(key, _)| *key == k) {
            Some((_, ts)) if ts.contains(&t) => {}
            Some((_, ts)) => ts.push(t),
            None => out.push((k, vec![t])),
        }
    }
    out
}

/// Whether `task`'s box is open in `feature`'s tasks.md in `tree`'s repository.
fn open_at(tree: &Path, feature: &str, task: &str) -> bool {
    let open = format!("- [ ] {task} ");
    tick::spec_dir(&tick::repo_root(tree), feature)
        .and_then(|d| std::fs::read_to_string(d.join("tasks.md")).ok())
        .is_some_and(|text| text.lines().any(|l| l.starts_with(&open)))
}
