//! AN ENDED BATCH'S FIX-UP CARRIED ONTO `staging` (464 T69 (4); the GM 2026-11-29: "Are your process mistakes still things you need
//! to remember not to do ... If not that should be a task"). A batch's fix-up commit lives only at `refs/l7r/batch/<id>`, which
//! `make lane-end` deletes - so on 2026-11-29 the fix-ups of lane-22 (r45), lane-23 (r46) and lane-24 (r47) were each carried onto
//! `staging` or `develop` BY HAND, and the next snapshot batch met the same reds without them until they were. Now the verb carries it.
//!
//! The fix-up ([`crate::runner::run::fixup::of_ended`]) is read before the ref goes: the commit that arrived, its repair, and whether a run
//! of the batch dropped it. At `hand-in-base` `staged` its DELTA ALONE (the commit against its parent, the batch as carried - never
//! the batch's own changes, which `staging` already holds as hand-ins) is merged onto `staging`'s tip in git's object store
//! (`git merge-tree --write-tree --merge-base=<fix>^`, no work tree touched, so neither the clone's checkout nor the lane's tree
//! moves), committed there as one commit whose parent is the tip, and `staging` moved by the swap (`branches::advance`, the one
//! function that moves it), a lost swap done again on the tip that stands at most [`TRIES`] times. The correctness tier then promotes
//! it with the hand-ins, so develop's next snapshot batch holds it.
//!
//! NOT CARRIED, the batch ended all the same (the round arbiter's ruling is carried out either way) and the commit KEPT at
//! `refs/l7r/fixup-ended/<id>` ([`KEPT`]) and named in the `owed` line with why: a fix-up a run dropped (its own red, or a carry
//! of it that stopped - carrying it would bring that back), a setting other than `staged` (no `staging` to carry onto), no
//! `staging`, a merge that stops in conflict (its paths named), or past the tries. A decision: the easier route, no done line
//! written - the commit reaches `staging` as `make file-staged`'s filings do, so no landing ticks the batch's tasks for it.
//!
//! EVERY BATCH'S END, NOT ONLY THE VERB'S (464 T175, [`at_end`]): lane-45's fix-up r84 (e0c5c5af22) arrived on its ref, the
//! session's direct route carried `develop` - which never held it - to main, and the batch ended with every change on main (the
//! snapshot run's ALREADY ON MAIN, 464 T77), its ref deleted: the fix-up reached neither `staging` nor main, and its two lint errors
//! charged 464 T169/T170 at lane-47. So the runner's end of a batch (`fixup::ended`) carries the fix-up the same way, wherever
//! `origin/main` lacks its delta ([`held`]: the delta merged onto main changes nothing) - a fix-up the batch's own push landed is held
//! there and said nothing of; one whose batch landed nothing having ejected a change is kept and said (465 T19, the ejection whose
//! revert on the candidate cannot be made among those ends: lane-54's r94 was kept nowhere), one whose batch landed nothing and
//! ejected nothing carried (468 T122). A DECISION: carry, not hold the batch open (the task line's
//! other route) - holding waits on a fix-up whose changes main already took by a route that will never bring it, where the carry
//! is the road `make lane-end` already runs.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_land::land::branches::{self, Swap, STAGING};
use l7r_shared::builder_pool::Base;

use crate::runner::run::fixup::{of_ended, Ended};

/// Where a fix-up not carried is kept, the batch's id after it.
pub const KEPT: &str = "refs/l7r/fixup-ended/";
/// The swaps tried before the carry gives up (a GUESS knob, as `HAND_IN_TRIES`: a swap is lost only to a hand-in in one commit's
/// span).
const TRIES: usize = 3;

/// `git -C dir args`: the exit code and stdout.
fn git(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args),
    )
    .map_or((None, String::new()), |o| {
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    })
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(10)]
}

/// Whether `rev` holds the fix-up `commit`'s delta: merged onto `rev` against the commit's parent, it changes nothing.
fn held(clone: &Path, rev: &str, commit: &str) -> bool {
    let base = format!("--merge-base={commit}^");
    let (rc, out) = git(clone, &["merge-tree", "--write-tree", &base, rev, commit]);
    let tree = git(clone, &["rev-parse", &format!("{rev}^{{tree}}")]).1;
    rc == Some(0) && out.lines().next().map(str::trim) == Some(tree.trim())
}

/// The files the batch's ejected changes (its `eject` lines, each a commit) touch.
fn ejected_files(clone: &Path, lines: &[serde_json::Value]) -> BTreeSet<String> {
    lines
        .iter()
        .filter(|x| x["event"] == "eject")
        .filter_map(|x| x["change"].as_str())
        .flat_map(|c| {
            let args = [
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                "--root",
                c,
            ];
            git(clone, &args)
                .1
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether `rev` holds the fix-up `commit`'s delta outside `files` (468 T111): merged onto `rev` against the commit's parent, a
/// conflict or not, the result differs from `rev` only in some of `files` - those paths, or None where it differs elsewhere or
/// nowhere (where [`held`] reads it held whole).
fn held_outside(
    clone: &Path,
    rev: &str,
    commit: &str,
    files: &BTreeSet<String>,
) -> Option<Vec<String>> {
    let base = format!("--merge-base={commit}^");
    let (rc, out) = git(clone, &["merge-tree", "--write-tree", &base, rev, commit]);
    let tree = out
        .lines()
        .next()
        .map(str::trim)
        .filter(|_| matches!(rc, Some(0 | 1)))?;
    let (rc, diff) = git(clone, &["diff-tree", "-r", "--name-only", rev, tree]);
    let paths: Vec<String> = diff.lines().map(str::to_owned).collect();
    (rc == Some(0) && !paths.is_empty() && paths.iter().all(|p| files.contains(p))).then_some(paths)
}

/// THE RUNNER'S END OF BATCH `id` (the module's doc, 464 T175), its `lines` read before its ref is deleted: where `origin/main`
/// lacks its fix-up's delta, the fix-up carried or kept as [`carried`] does - the words of the `owed` line to write, "" where no
/// fix-up arrived or main holds it. A batch that landed nothing having ejected a change (every change ejected, an ejection whose
/// revert on the candidate cannot be made) carries nothing - its fix-up may fix an ejected change `staging` no longer holds - but
/// KEEPS it and says so (465 T19: lane-54 ended so, and its fix-up r94 was kept nowhere until then, so lane-55 met the same lint
/// reds); one that landed nothing and ejected nothing (a hold, a stop) carries it (468 T122).
pub(crate) fn at_end(common: &Path, lines: &[serde_json::Value], id: &str) -> String {
    let Some(fix) = of_ended(common, lines, id) else {
        return String::new();
    };
    let clone = tree_of(common);
    let changes: Vec<String> = lines
        .iter()
        .filter(|x| x["event"] == "batch")
        .flat_map(|x| x["changes"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect();
    if held(&clone, "origin/main", &fix.commit) {
        return String::new();
    }
    // LANDED NOTHING (465 T19, lane-54's r94): kept, never carried, where the batch ejected a change - it may fix the ejected
    // change too, which `staging` no longer holds - and said, so the changes left on `staging` meet its fixes in their next batch.
    // One that EJECTED NOTHING (468 T122: a hold's cut red only in what its fix-up fixed, 468 T119) left every change on `staging`,
    // so that reason does not hold: carried as below, kept only where the carry cannot be made
    let landed = l7r_gate_task::builder_done::held_by(&clone, "origin/main", &changes);
    let ejected = lines.iter().any(|x| x["event"] == "eject");
    if landed.is_empty() && (fix.dropped || ejected) {
        let why = if fix.dropped {
            "a run of the batch dropped it"
        } else {
            "the batch landed nothing and ejected a change it may mend"
        };
        let words = keep(&clone, &fix, id, why);
        return format!("lane: batch {id} ended{words}");
    }
    if landed.is_empty() {
        let how = "by the lane's runner having landed nothing and ejected nothing (468 T122)";
        let words = carry(common, &clone, &fix, id, how);
        return format!("lane: batch {id} ended{words}");
    }
    // HELD BUT FOR THE EJECTED CHANGES' FILES (468 T111, lane-124's r175): a fix-up re-picked onto a candidate rebuilt without an
    // ejected change (468 T110) lands all but its mend of that change's files, so main lacks only that part - a carry would stop
    // in conflict on those files as the merge onto main does, so none is owed: kept, for the ejected change's repair to read
    if let Some(mend) = held_outside(
        &clone,
        "origin/main",
        &fix.commit,
        &ejected_files(&clone, lines),
    ) {
        let kept = format!("{KEPT}{id}");
        let _ = git(&clone, &["update-ref", &kept, &fix.commit]);
        return format!(
            "lane: batch {id} ended; its fix-up {} ({}) is on origin/main but for the ejected change's files - the commit kept at {kept} holds only the ejected change's mend ({}), no carry owed, kept for the ejected change's repair to read",
            fix.repair,
            short(&fix.commit),
            mend.join(", ")
        );
    }
    let how = "by the lane's runner with its fix-up not on origin/main (its changes there by another route, 464 T175)";
    let words = carry(common, &clone, &fix, id, how);
    format!("lane: batch {id} ended{words}")
}

/// Batch `id`'s fix-up among `lines`, carried or kept, ended on the ruling `trigger`: the words the `owed` line adds, "" where no
/// fix-up arrived. Called before the batch's ref is deleted.
pub(super) fn carried(
    common: &Path,
    lines: &[serde_json::Value],
    id: &str,
    trigger: &str,
) -> String {
    let Some(fix) = of_ended(common, lines, id) else {
        return String::new();
    };
    let clone = tree_of(common);
    let how = format!("by make lane-end on the round arbiter's ruling {trigger}");
    carry(common, &clone, &fix, id, &how)
}

/// The tree the carry runs in: the layout resolver's carry tree (463 T049), the coordinator's - today the clone; in the develop
/// branch layout the registry's entry, never the main checkout holding `common`.
fn tree_of(common: &Path) -> std::path::PathBuf {
    l7r_shared::layout::Layout::from_common(common).carry_tree()
}

/// The fix-up `fix` of batch `id`, ended `how`, carried onto `staging` or kept: the words the `owed` line adds.
fn carry(common: &Path, clone: &Path, fix: &Ended, id: &str, how: &str) -> String {
    let why = if fix.dropped {
        "a run of the batch dropped it".to_owned()
    } else if l7r_shared::tiers::hand_in_base(common) != Ok(Base::Staged) {
        "hand-in-base is not staged".to_owned()
    } else {
        match onto(clone, fix, id, how, &|| ()) {
            Ok(to) => {
                return format!(
                    "; its fix-up {} ({}) carried onto staging as {}",
                    fix.repair,
                    short(&fix.commit),
                    short(&to)
                )
            }
            Err(why) => why,
        }
    };
    keep(clone, fix, id, &why)
}

/// The fix-up `fix` of batch `id` kept at [`KEPT`], not carried for `why`: the words the `owed` line adds.
fn keep(clone: &Path, fix: &Ended, id: &str, why: &str) -> String {
    let kept = format!("{KEPT}{id}");
    let _ = git(clone, &["update-ref", &kept, &fix.commit]);
    format!(
        "; its fix-up {} ({}) is kept at {kept}, not carried: {why} - carry it onto staging by hand, then make file-staged",
        fix.repair,
        short(&fix.commit)
    )
}

/// The fix-up's delta committed on `staging`'s tip and `staging` moved there, the batch ended `how`: the new tip, or why not.
/// `between` runs after each commit and before its swap (a test's other hand-in, a lost swap's stand-in; a no-op in use).
fn onto(
    clone: &Path,
    fix: &Ended,
    id: &str,
    how: &str,
    between: &dyn Fn(),
) -> Result<String, String> {
    let subject = git(clone, &["log", "-1", "--format=%s", &fix.commit]).1;
    let message = format!(
        "lane-end: batch {id}'s fix-up {} ({}) carried onto staging - {}\n\nThe batch ended {how}; its fix-up's delta alone, against the batch as carried (464 T69).\n",
        fix.repair,
        short(&fix.commit),
        subject.trim()
    );
    let base = format!("--merge-base={}^", fix.commit);
    for _ in 0..TRIES {
        let tip =
            branches::tip(clone, STAGING)?.ok_or_else(|| format!("{STAGING} does not exist"))?;
        let (rc, out) = git(
            clone,
            &[
                "merge-tree",
                "--write-tree",
                "--name-only",
                &base,
                &tip,
                &fix.commit,
            ],
        );
        let mut said = out.lines();
        let tree = said.next().unwrap_or_default().trim().to_owned();
        if rc != Some(0) {
            let paths: Vec<&str> = said.take_while(|l| !l.is_empty()).collect();
            return Err(format!(
                "its carry onto staging stops in conflict on {}",
                paths.join(", ")
            ));
        }
        let (rc, new) = git(clone, &["commit-tree", &tree, "-p", &tip, "-m", &message]);
        let new = new.trim().to_owned();
        if rc != Some(0) || new.is_empty() {
            return Err("git commit-tree failed".to_owned());
        }
        between();
        if let Swap::Moved = branches::advance(clone, STAGING, &new, &tip)? {
            return Ok(new);
        }
    }
    Err(format!("{STAGING} moved under each of {TRIES} swaps"))
}

#[cfg(test)]
mod tests;
