// A prefix red on another case of the snapshot's suite ends its bisection. Where a prefix runs red in a hook suite (`hooks <guard
// file>`) the snapshot was red in, and none of the snapshot's failing cases of that suite fails there while another of its cases
// does ([`strayed`]), the bisection stops: a red that moves from case to case blames no change, since the suite is then reading
// something of its surroundings. The snapshot's red checks are run once more on the snapshot itself ([`again`],
// `check-<n>-again.log`, one `rerun` line), and the snapshot is:
//
// - Held, where one of its failing cases fails again (the same case red twice), or where a check of the run again is red in
//   anything that is not a case of the snapshot's red suites (a lint, a build, a test, another suite: no case read says it
//   moved), or where the snapshot is held for a task id taken twice, a standing revert or a closing that owes (`snapshot.rs`'s `TAKEN`, `REVERTS`, `CLOSES`).
//   One `owed` line `why` [`WHY`] is written, nothing is ejected, and `develop` stays where the bisection left it. A held
//   snapshot is not run again until `staging` moves (`ran_red`).
// - Not reproducing otherwise: green, or red only in other cases of its red suites. The snapshot ends as a green one does
//   (`super::super::green`), held for its review where one is owed, else `develop` moved to it.
//
// This reads hook suites alone and no crate's test file. A suite's cases are its own words under its `HOOK TESTS FAILED` line,
// read whole; a Rust test that fails in another way in a prefix is not read here (`lane_base`'s `attribute/another.rs`).

use std::path::Path;

use serde_json::json;

use super::{line, short, Snap, Tier};
use crate::attribute::{cases, Case};
use crate::snapshot::{review, untested::words, REVERTS};
use crate::tier::{CLOSES, TAKEN};

// The `why` of a snapshot held after a stray prefix, its `owed` line's.
pub(super) const WHY: &str = "stray";
// A hook suite's red unit opens with this (`lane_base`'s `attribute.rs`, `hooks <guard file>`).
const SUITE: &str = "hooks ";

// A prefix of length `k` red in another case of the snapshot's red suite `suite`: the snapshot's failing cases there, `first`, and
// the prefix's, `here`.
#[derive(Debug)]
pub(super) struct Stray {
    pub k: usize,
    pub suite: String,
    pub first: Vec<Case>,
    pub here: Vec<Case>,
}

// The first of the snapshot's red `units` that is a hook suite the prefix of length `k` strayed in (the module's doc): the snapshot
// failed `first`, the prefix `here`.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again
pub(super) fn strayed(units: &[String], first: &[Case], here: &[Case], k: usize) -> Option<Stray> {
    units.iter().filter(|u| u.starts_with(SUITE)).find_map(|u| {
        let of =
            |read: &[Case]| -> Vec<Case> { read.iter().filter(|c| c.is_of(u)).cloned().collect() };
        let (was, now) = (of(first), of(here));
        let moved = !was.is_empty() && !now.is_empty() && !was.iter().any(|c| now.contains(c));
        moved.then(|| Stray {
            k,
            suite: u.clone(),
            first: was,
            here: now,
        })
    })
}

// The cases' own words, joined.
fn named(read: &[Case]) -> String {
    read.iter().map(Case::name).collect::<Vec<_>>().join("; ")
}

// One check of the run again: its target, exit and the failing cases its own output named.
struct Ran {
    target: String,
    code: i32,
    cases: Vec<Case>,
}

// Each of the snapshot's red checks run once more in `tree`, its output appended to `attempt`.
fn run_again(t: &Tier, snap: &Snap, tree: &Path, attempt: &Path) -> Result<Vec<Ran>, String> {
    std::fs::File::create(attempt).map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    let read = || std::fs::read_to_string(attempt).unwrap_or_default();
    let mut out = Vec::new();
    for target in snap.red {
        let before = read().len();
        let code = crate::snapshot::waited(t, tree, &words(target, snap.since), attempt);
        let text = read();
        out.push(Ran {
            target: target.clone(),
            code,
            cases: cases(text.get(before..).unwrap_or_default()),
        });
    }
    Ok(out)
}

// Why the run again holds the snapshot (the module's doc), or none where the red did not reproduce.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again
fn holds(snap: &Snap, units: &[String], ran: &[Ran]) -> Option<String> {
    let first = cases(&std::fs::read_to_string(snap.attempt).unwrap_or_default());
    let mut twice: Vec<Case> = Vec::new();
    for c in ran.iter().flat_map(|r| &r.cases) {
        if first.contains(c) && !twice.contains(c) {
            twice.push(c.clone());
        }
    }
    if !twice.is_empty() {
        return Some(format!("the same case red twice: {}", named(&twice)));
    }
    let suite = |c: &Case| units.iter().any(|u| u.starts_with(SUITE) && c.is_of(u));
    let other: Vec<&str> = ran
        .iter()
        .filter(|r| r.code != 0 && (r.cases.is_empty() || !r.cases.iter().all(suite)))
        .map(|r| r.target.as_str())
        .collect();
    if !other.is_empty() {
        return Some(format!(
            "red in more than its suites' cases: {}",
            other.join(", ")
        ));
    }
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    [TAKEN, REVERTS, CLOSES]
        .into_iter()
        .find(|h| output.contains(&format!("== {h} ==")))
        .map(|h| format!("{h} held as well"))
}

// The snapshot's red checks run once more after `stray` (the module's doc), `develop` at `d` as the bisection left it: false, nothing
// to run again (no ejection).
//
// # Errors
//
// A tree that could not be brought, an attempt or line that could not be written, or the green end's own.
pub(super) fn again(
    t: &Tier,
    snap: &Snap,
    d: &str,
    units: &[String],
    stray: &Stray,
) -> Result<bool, String> {
    let began = (t.now)();
    let tree = (t.tree)(snap.s)?;
    let attempt = snap
        .attempt
        .with_file_name(format!("{}-again.log", snap.id));
    let ran = run_again(t, snap, &tree, &attempt)?;
    let held = holds(snap, units, &ran);
    let red: Vec<&str> = ran
        .iter()
        .filter(|r| r.code != 0)
        .map(|r| r.target.as_str())
        .collect();
    let minutes = (((t.now)() - began) / 6.0).round() / 10.0;
    line(
        t.common,
        "rerun",
        &json!({"id": snap.id, "snapshot": snap.s, "k": stray.k, "suite": stray.suite, "first": named(&stray.first),
                "prefix": named(&stray.here), "red": red, "reproduced": held.is_some(), "why": held, "minutes": minutes,
                "attempt": attempt.to_string_lossy()}),
    )?;
    let Some(why) = held else {
        let asked = review::asked_for(t.common, snap.id);
        return crate::snapshot::green(
            t,
            &tree,
            (snap.id, snap.s, d),
            snap.chain,
            (minutes, &[]),
            asked,
        );
    };
    let said = format!(
        "lane: the correctness tier's snapshot {} ({}) is held red: its prefix p{} went red on another case of {} ({}) than the snapshot's ({}), so its bisection stopped (501 T03), and its run again holds it ({why}) - develop stays at {}; the red blames no one change: find what the suite reads of its environment, or ask the round arbiter (make arbiter-ask)",
        snap.id,
        short(snap.s),
        stray.k,
        stray.suite,
        named(&stray.here),
        named(&stray.first),
        short(d)
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": WHY, "line": said, "attempt": attempt.to_string_lossy()}),
    )
    .map(|()| false)
}

#[cfg(test)]
mod tests;
