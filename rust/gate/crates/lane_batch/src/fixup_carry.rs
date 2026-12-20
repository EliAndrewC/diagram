// AN ENDED BATCH'S FIX-UP CARRIED ONTO `staging` (464 T69 (4); the GM 2026-11-29: "Are your process mistakes still things you need
// to remember not to do ... If not that should be a task"). A batch's fix-up commit lives only at `refs/l7r/batch/<id>`, which
// `make lane-end` deletes - so on 2026-11-29 the fix-ups of lane-22 (r45), lane-23 (r46) and lane-24 (r47) were each carried onto
// `staging` or `develop` BY HAND, and the next snapshot batch met the same reds without them until they were. Now the verb carries it.
//
// The fix-up ([`crate::run::fixup::of_ended`]) is read before the ref goes: the commit that arrived, its repair, and whether a run
// of the batch dropped it. At `hand-in-base` `staged` its DELTA ALONE (the commit against its parent, the batch as carried - never
// the batch's own changes, which `staging` already holds as hand-ins) is merged onto `staging`'s tip in git's object store
// (`git merge-tree --write-tree --merge-base=<fix>^`, no work tree touched, so neither the clone's checkout nor the lane's tree
// moves), committed there as one commit whose parent is the tip, and `staging` moved by the swap (`branches::advance`, the one
// function that moves it), a lost swap done again on the tip that stands at most [`TRIES`] times. The correctness tier then promotes
// it with the hand-ins, so develop's next snapshot batch holds it.
//
// NOT CARRIED, the batch ended all the same (the round arbiter's ruling is carried out either way) and the commit KEPT at
// `refs/l7r/fixup-ended/<id>` ([`KEPT`]) and named in the `owed` line with why: a fix-up a run dropped (its own red, or a carry
// of it that stopped - carrying it would bring that back), a setting other than `staged` (no `staging` to carry onto), no
// `staging`, a merge that stops in conflict (its paths named), or past the tries. A conflict in a feature's `tasks.md` is no stop
// (468 T174: lane-172's r229 and lane-174's r231 were each kept for a hand carry on one): it is two sides adding, ticking or
// archiving task lines, merged as their union by the hand-in's own rules (`l7r_gate_land::land::tasks_union`) - only a tasks.md
// those rules leave to a hand (two edits of one box) stops, named with why. A carry onto `staging` that was TRIED and stopped is
// no hand step since 477 T29 ([`kept_or_filed`]): its delta filed as an integrate repair, `why` `ended`, for a builder. A decision: the easier route, no done line
// written - the commit reaches `staging` as `make file-staged`'s filings do, so no landing ticks the batch's tasks for it.
//
// EVERY BATCH'S END, NOT ONLY THE VERB'S (464 T175, [`at_end`]): lane-45's fix-up r84 (e0c5c5af22) arrived on its ref, the
// session's direct route carried `develop` - which never held it - to main, and the batch ended with every change on main (the
// snapshot run's ALREADY ON MAIN, 464 T77), its ref deleted: the fix-up reached neither `staging` nor main, and its two lint errors
// charged 464 T169/T170 at lane-47. So the runner's end of a batch (`fixup::ended`) carries the fix-up the same way, wherever
// `origin/main` lacks its delta ([`held`]: the delta merged onto main changes nothing) - a fix-up the batch's own push landed is held
// there and said nothing of; one whose batch landed nothing having ejected a change is carried but for the ejected changes' files
// and kept whole for that change's repair (468 T123, [`outside_carry`]), one whose batch landed nothing and ejected nothing carried
// (468 T122). 465 T19 kept the first whole (lane-54's r94 had been kept nowhere), for it "may fix an ejected change `staging` no
// longer holds"; RESTATED (`docs/process/feature-work/part-2.md`): only its hunks in that change's files can - the rest mends what `staging` still holds,
// and lane-124's r175, kept whole, cost a hand carry that conflicted in 5 files. A DECISION: carry, not hold the batch open (the task line's
// other route) - holding waits on a fix-up whose changes main already took by a route that will never bring it, where the carry
// is the road `make lane-end` already runs.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::builder_pool::Base;
use l7r_gate_land::land::branches::{self, Swap, STAGING};

use crate::run::fixup::{of_ended, Ended};

// Where a fix-up not carried is kept, the batch's id after it.
pub const KEPT: &str = "refs/l7r/fixup-ended/";
// The swaps tried before the carry gives up (a GUESS knob, as `HAND_IN_TRIES`: a swap is lost only to a hand-in in one commit's
// span).
const TRIES: usize = 3;

// `git -C dir args`: the exit code and stdout.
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

// Whether `rev` holds the fix-up `commit`'s delta: merged onto `rev` against the commit's parent, it changes nothing.
fn held(clone: &Path, rev: &str, commit: &str) -> bool {
    let base = format!("--merge-base={commit}^");
    let (rc, out) = git(clone, &["merge-tree", "--write-tree", &base, rev, commit]);
    let tree = git(clone, &["rev-parse", &format!("{rev}^{{tree}}")]).1;
    rc == Some(0) && out.lines().next().map(str::trim) == Some(tree.trim())
}

// The files the batch's ejected changes (its `eject` lines, each a commit) touch.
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

// Whether `rev` holds the fix-up `commit`'s delta outside `files` (468 T111): merged onto `rev` against the commit's parent, a
// conflict or not, the result differs from `rev` only in some of `files` - those paths, or None where it differs elsewhere or
// nowhere (where [`held`] reads it held whole).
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

// THE RUNNER'S END OF BATCH `id` (the module's doc, 464 T175), its `lines` read before its ref is deleted: where `origin/main`
// lacks its fix-up's delta, the fix-up carried or kept as [`carried`] does - the words of the `owed` line to write, "" where no
// fix-up arrived or main holds it. A batch that landed nothing having ejected a change (every change ejected, an ejection whose
// revert on the candidate cannot be made) carries its fix-up's hunks outside the ejected changes' files and KEEPS the commit whole,
// saying so (465 T19 kept it whole and carried nothing - lane-54's r94 had been kept nowhere, so lane-55 met the same lint reds -
// restated by 468 T123: only the hunks in the ejected files may mend a change `staging` no longer holds); one that landed nothing
// and ejected nothing (a hold, a stop) carries it (468 T122); one a run dropped is kept.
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
    let landed = l7r_gate_task::builder_done::held_by(&clone, "origin/main", &changes);
    let ejected = lines.iter().any(|x| x["event"] == "eject");
    let mend = || {
        let files = ejected_files(&clone, lines);
        held_outside(&clone, "origin/main", &fix.commit, &files)
    };
    let road = road(!landed.is_empty(), fix.dropped, ejected, mend);
    let words = taken(common, &clone, &fix, (id, lines), road);
    format!("lane: batch {id} ended{words}")
}

// The fix-up `fix` of batch `id` (its `lines`) taken down `road`: the words the `owed` line adds.
fn taken(
    common: &Path,
    clone: &Path,
    fix: &Ended,
    (id, lines): (&str, &[serde_json::Value]),
    road: Road,
) -> String {
    let keeps = match &road {
        Road::Dropped | Road::Outside => Some(id),
        Road::Carry(_) | Road::Mend(_) => None,
    };
    if let Some(said) = (!matches!(road, Road::Mend(_)))
        .then(|| standing(clone, fix, keeps))
        .flatten()
    {
        return said;
    }
    match road {
        Road::Dropped => keep(clone, fix, id, "a run of the batch dropped it"),
        Road::Outside => outside_carry(common, clone, fix, id, &ejected_files(clone, lines)),
        Road::Carry(how) => carry(common, clone, fix, id, how),
        Road::Mend(mend) => {
            let kept = format!("{KEPT}{id}");
            let _ = git(clone, &["update-ref", &kept, &fix.commit]);
            mend_kept(fix, &kept, &mend)
        }
    }
}

// THE FIX-UP `staging` HOLDS ALREADY (497 T48), merged there by its own hand-in: nothing to carry - [`put`] would lay an empty commit
// - so its words alone, the commit kept for the batch `keeps` names where another repair may read it.
fn standing(clone: &Path, fix: &Ended, keeps: Option<&str>) -> Option<String> {
    let args = ["merge-base", "--is-ancestor", fix.commit.as_str(), STAGING];
    (git(clone, &args).0 == Some(0)).then(|| {
        let kept = keeps.map_or_else(String::new, |id| {
            let name = format!("{KEPT}{id}");
            let _ = git(clone, &["update-ref", &name, &fix.commit]);
            format!(", the commit kept at {name}")
        });
        format!(
            "; its fix-up {} ({}) is on staging already, merged there by its hand-in (497 T48): no carry owed{kept}",
            fix.repair,
            short(&fix.commit)
        )
    })
}

// Where an ended batch's fix-up goes, `origin/main` lacking its delta.
#[derive(Debug, PartialEq, Eq)]
enum Road {
    // kept, a run having dropped it
    Dropped,
    // every hunk outside the ejected changes' files carried, the commit kept whole
    Outside,
    // kept, main lacking its mend of these ejected files alone
    Mend(Vec<String>),
    // carried onto `staging`, the batch ended so
    Carry(&'static str),
}

// THE ROAD, by whether the batch `landed` a change, a run `dropped` the fix-up, it `ejected` a change, and the ejected files' `mend` main
// lacks, read only for a batch that landed.
fn road(
    landed: bool,
    dropped: bool,
    ejected: bool,
    mend: impl FnOnce() -> Option<Vec<String>>,
) -> Road {
    match (landed, dropped, ejected) {
        // LANDED NOTHING (465 T19, lane-54's r94): a fix-up a run dropped is kept, never carried (carrying it would bring its red back)
        (false, true, _) => Road::Dropped,
        // EJECTED A CHANGE (468 T123, lane-124's r175 kept whole for a hand carry that conflicted in 5 files): every hunk outside the
        // ejected changes' files carried, the commit kept whole for the ejected change's repair to read its mend
        (false, false, true) => Road::Outside,
        // EJECTED NOTHING (468 T122: a hold's cut red only in what its fix-up fixed, 468 T119): every change left on `staging`, so it
        // is carried, kept only where the carry cannot be made
        (false, false, false) => Road::Carry(
            "by the lane's runner having landed nothing and ejected nothing (468 T122)",
        ),
        // HELD BUT FOR THE EJECTED CHANGES' FILES (468 T111, lane-124's r175): a fix-up re-picked onto a candidate rebuilt without an
        // ejected change (468 T110) lands all but its mend of that change's files, so main lacks only that part - a carry would stop
        // in conflict on those files as the merge onto main does, so none is owed: kept, for the ejected change's repair to read
        (true, ..) => mend().map_or(
            Road::Carry("by the lane's runner with its fix-up not on origin/main (its changes there by another route, 464 T175)"),
            Road::Mend,
        ),
    }
}

// The words of a fix-up main holds but for its `mend` of the ejected change's files, its commit at `kept`.
fn mend_kept(fix: &Ended, kept: &str, mend: &[String]) -> String {
    format!(
        "; its fix-up {} ({}) is on origin/main but for the ejected change's files - the commit kept at {kept} holds only the ejected change's mend ({}), no carry owed, kept for the ejected change's repair to read",
        fix.repair,
        short(&fix.commit),
        mend.join(", ")
    )
}

// Batch `id`'s fix-up among `lines`, carried or kept, ended on the ruling `trigger`: the words the `owed` line adds, "" where no
// fix-up arrived. Called before the batch's ref is deleted.
#[must_use]
pub fn carried(common: &Path, lines: &[serde_json::Value], id: &str, trigger: &str) -> String {
    let Some(fix) = of_ended(common, lines, id) else {
        return String::new();
    };
    let clone = tree_of(common);
    if let Some(said) = standing(&clone, &fix, None) {
        return said;
    }
    let how = format!("by make lane-end on the round arbiter's ruling {trigger}");
    carry(common, &clone, &fix, id, &how)
}

// The tree the carry runs in: the layout resolver's carry tree (463 T049), the coordinator's - the registry's entry, never the
// main checkout holding `common`.
fn tree_of(common: &Path) -> std::path::PathBuf {
    l7r_base::layout::Layout::from_common(common).carry_tree()
}

// The fix-up `fix` of batch `id`, ended `how`, carried onto `staging` or kept: the words the `owed` line adds.
fn carry(common: &Path, clone: &Path, fix: &Ended, id: &str, how: &str) -> String {
    match to_staging(common, clone, fix, &fix.commit, false, id, how) {
        Ok(to) => format!(
            "; its fix-up {} ({}) carried onto staging as {}",
            fix.repair,
            short(&fix.commit),
            short(&to)
        ),
        Err((why, tried)) => kept_or_filed(common, clone, fix, &fix.commit, id, &why, tried),
    }
}

// The `delta` of the fix-up `fix` (its commit, or part of it) carried onto `staging` by [`put`] where it can be: the new tip, or why
// not and whether a carry was tried (false: a run dropped it, or no `staging` setting - nothing for a builder to carry onto).
fn to_staging(
    common: &Path,
    clone: &Path,
    fix: &Ended,
    delta: &str,
    hunks: bool,
    id: &str,
    how: &str,
) -> Result<String, (String, bool)> {
    if fix.dropped {
        return Err(("a run of the batch dropped it".to_owned(), false));
    }
    if l7r_lane::tiers::hand_in_base(common) != Ok(Base::Staged) {
        return Err(("hand-in-base is not staged".to_owned(), false));
    }
    put(clone, fix, delta, hunks, id, how, &|| ()).map_err(|why| (why, true))
}

// Where a stopped carry's delta is kept for its repair's handout to pick, the batch's id after it (477 T29): its own ref, beside
// [`KEPT`]'s whole commit, so a delta made in the object store alone ([`outside`]) is not pruned before its builder takes it.
pub const CARRY: &str = "refs/l7r/fixup-carry/";

// The fix-up `fix` of batch `id` not carried for `why`: kept, and where a carry onto `staging` was `tried` and stopped (a conflict,
// a red compile, a lost swap, git's own failure), its `delta` FILED as one integrate repair, `why` `ended` (477 T29), kept at
// [`CARRY`] for the handout to pick onto `staging` with its conflict left for the builder - `make builder-next` offers it, held under
// `main` as a red merge's entry is. The words the `owed` line adds. WHY: lane-253's r298 (2026-12-07 00:05:26Z) was kept with "carry
// it onto staging by hand", a cherry-pick the coordinator's guard refuses, so it cost a `[blocking]` task and a builder (477 T28).
// A DECISION: filed, not started by the runner (the coordinator's brief said filing it as integrate repairs are filed is one
// shape): the queue offers it to the next free builder; an entry the filing cannot write keeps the hand words, with why.
fn kept_or_filed(
    common: &Path,
    clone: &Path,
    fix: &Ended,
    delta: &str,
    id: &str,
    why: &str,
    tried: bool,
) -> String {
    let kept = keep(clone, fix, id, why);
    if !tried {
        return kept;
    }
    let at = format!("{CARRY}{id}");
    let _ = git(clone, &["update-ref", &at, delta]);
    let entry = crate::repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: vec![delta.to_owned()],
        batch: format!("ended-{id}"),
        why: l7r_queue::builder_queue::repairs::staged::WHY_ENDED.to_owned(),
        units: vec![why.to_owned()],
        attempt: at,
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let (head, _) = kept.split_once(HAND).unwrap_or((&kept, ""));
    match crate::repairs::file(common, &now, &entry) {
        Ok(r) => {
            // 477 T127 (lane-280's r331): the fix-up's own entry answered by this filing, its done refs parked
            let moot = crate::moot::filed(common, &fix.repair, id, &r, &now)
                .then(|| format!("; its fix-up {} answered moot by that filing", fix.repair))
                .unwrap_or_default();
            format!(
                "{head} - filed as integrate repair {r} for a builder: make builder-next offers it{moot}"
            )
        }
        Err(e) => format!("{kept} (its repair could not be filed: {e})"),
    }
}

// The hand step a kept fix-up's words end with.
const HAND: &str = " - carry it onto staging by hand, then make file-staged";

// The fix-up `fix` of batch `id` kept at [`KEPT`], not carried for `why`: the words the `owed` line adds.
fn keep(clone: &Path, fix: &Ended, id: &str, why: &str) -> String {
    let kept = format!("{KEPT}{id}");
    let _ = git(clone, &["update-ref", &kept, &fix.commit]);
    format!(
        "; its fix-up {} ({}) is kept at {kept}, not carried: {why}{HAND}",
        fix.repair,
        short(&fix.commit)
    )
}

// The fix-up's delta committed on `staging`'s tip and `staging` moved there, the batch ended `how`: the new tip, or why not.
// `between` runs after each commit and before its swap (a test's other hand-in, a lost swap's stand-in; a no-op in use).
#[cfg(test)]
fn onto(
    clone: &Path,
    fix: &Ended,
    id: &str,
    how: &str,
    between: &dyn Fn(),
) -> Result<String, String> {
    put(clone, fix, &fix.commit, false, id, how, between)
}

// [`onto`] with the delta of `delta` (the fix-up's commit, or one on its parent holding part of it, [`outside`]); with `hunks`, a
// path in conflict (a tasks.md by its union first, 468 T174) resolved to `staging`'s side hunk by hunk as a cut takes the fix-up
// (468 T119's `hunks::take`), never a stop - and
// the tree so resolved committed only where it compiles ([`builds`], 468 T126), else why, for the fix-up to be kept.
fn put(
    clone: &Path,
    fix: &Ended,
    delta: &str,
    hunks: bool,
    id: &str,
    how: &str,
    between: &dyn Fn(),
) -> Result<String, String> {
    let subject = git(clone, &["log", "-1", "--format=%s", &fix.commit]).1;
    let message = format!(
        "lane-end: batch {id}'s fix-up {} {} - {}\n\nThe batch ended {how}; its fix-up's delta alone, against the batch as carried (464 T69).\n",
        fix.repair,
        // 477 T40: the mark a hand-in's listing and the routine moot read the carry by
        l7r_gate_task::builder_done::carried::mark(&fix.commit),
        subject.trim()
    );
    let base = format!("--merge-base={delta}^");
    for _ in 0..TRIES {
        let tip =
            branches::tip(clone, STAGING)?.ok_or_else(|| format!("{STAGING} does not exist"))?;
        // 468 T265, T270: a hunk the tip already holds at its place, or whole items anywhere, left out of the delta, never laid twice
        let (delta, left) = stands::narrowed(clone, &tip, delta);
        let delta = delta.as_str();
        let message = if left.is_empty() {
            message.clone()
        } else {
            format!(
                "{message}Left out, staging already holding them at their place or as whole items (468 T265, T270): hunks of {}.\n",
                left.join(", ")
            )
        };
        let (rc, out) = git(clone, &["merge-tree", "--write-tree", &base, &tip, delta]);
        let mut said = out.lines();
        let mut tree = said.next().unwrap_or_default().trim().to_owned();
        // the conflicted file info: `<mode> <blob> <stage>\t<path>`, up to the blank line
        let stops: Vec<(String, String, String, String)> = said
            .take_while(|l| !l.is_empty())
            .filter_map(|l| {
                let (m, p) = l.split_once('\t')?;
                let m: Vec<&str> = m.split_whitespace().collect();
                Some((
                    (*m.first()?).to_owned(),
                    (*m.get(1)?).to_owned(),
                    (*m.get(2)?).to_owned(),
                    p.to_owned(),
                ))
            })
            .collect();
        if rc != Some(0) {
            // a conflict (code 1) resolved where its rules reach (468 T174: a tasks.md always, the rest with `hunks`); git's own
            // failure, or what they leave, stops
            (rc == Some(1))
                .then_some(())
                .ok_or_else(|| format!("git merge-tree failed ({rc:?})"))?;
            let (resolved, took) = resolve(clone, &tree, &stops, hunks)
                .map_err(|left| format!("its carry onto staging stops in conflict on {left}"))?;
            if took {
                builds(clone, &resolved, delta)?;
            }
            tree = resolved;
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

// `git -C dir args` against the index file `index` (a scratch index, so no work tree or real index moves): the exit code and stdout.
fn indexed(dir: &Path, index: &Path, args: &[&str]) -> (Option<i32>, String) {
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .env("GIT_INDEX_FILE", index)
            .args(args),
    )
    .map_or((None, String::new()), |o| {
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    })
}

// Merge-tree's `tree` (its conflicted paths written with markers) with each of `stops` (mode, blob, stage, path) resolved: a feature's
// tasks.md as the UNION of its sides by the carry's own rules (`l7r_gate_land::land::tasks_union`, 468 T174), whatever `hunks`
// says; with `hunks`, any other path - and a tasks.md the union cannot settle or with a side missing (468 T177) - taken hunk by
// hunk: `staging`'s side where the two conflict, the fix-up's where only it changed, a path `staging` lacks left absent. The tree
// and whether a path was taken hunk by hunk (owing [`builds`]), or the paths left to a hand: without `hunks`, each tasks.md the
// union cannot settle with its why and each other path; every path where one cannot be taken hunk by hunk or git fails.
fn resolve(
    clone: &Path,
    tree: &str,
    stops: &[(String, String, String, String)],
    hunks: bool,
) -> Result<(String, bool), String> {
    let mut paths: Vec<&str> = stops.iter().map(|s| s.3.as_str()).collect();
    paths.dedup();
    let all = || paths.join(", ");
    let dir = l7r_base::tempdir::TempDir::new("l7r-lane-carry-hunks");
    let index = dir.path().join("index");
    (indexed(clone, &index, &["read-tree", tree]).0 == Some(0))
        .then_some(())
        .ok_or_else(all)?;
    // the text written as a blob at `p` in the scratch index, with `mode`
    let stage = |p: &str, mode: &str, text: &[u8]| -> bool {
        let at = dir.path().join("blob");
        std::fs::write(&at, text).is_ok() && {
            let sha = git(clone, &["hash-object", "-w", &at.to_string_lossy()]).1;
            let info = format!("{mode},{},{p}", sha.trim());
            indexed(
                clone,
                &index,
                &["update-index", "--add", "--cacheinfo", &info],
            )
            .0 == Some(0)
        }
    };
    let mut left: Vec<String> = Vec::new();
    let mut took = false;
    for &p in &paths {
        let side = |n: &str| stops.iter().find(|s| s.3 == p && s.2 == n);
        let blob = |n: &str| side(n).map(|s| s.1.as_str());
        if l7r_gate_land::land::tasks_md(p) {
            let text = |n: &str| blob(n).map(|b| git(clone, &["cat-file", "blob", b]).1);
            let union = match (text("1"), text("2"), text("3"), side("2")) {
                (Some(base), Some(ours), Some(theirs), Some(mine)) => {
                    l7r_gate_land::land::tasks_union(clone, &base, &ours, &theirs)
                        .map(|union| (union, mine))
                        .map_err(|why| format!("{p} ({why})"))
                }
                _ => Err(p.to_owned()),
            };
            match union {
                Ok((union, mine)) => {
                    stage(p, &mine.0, union.as_bytes())
                        .then_some(())
                        .ok_or_else(all)?;
                    continue;
                }
                // 468 T177: with `hunks`, a tasks.md the union cannot settle (or a side missing) is taken hunk by hunk below, as
                // before 468 T174, never a stop
                Err(why) if !hunks => {
                    left.push(why);
                    continue;
                }
                Err(_) => {}
            }
        }
        if !hunks {
            left.push(p.to_owned());
            continue;
        }
        took = true;
        let taken = crate::run::snapshot::red::hunks::take(clone, blob("1"), blob("2"), blob("3"))
            .ok_or_else(all)?;
        let done = match (taken, side("2")) {
            (crate::run::snapshot::red::hunks::Taken::Text(text), Some(mine)) => {
                stage(p, &mine.0, &text)
            }
            _ => indexed(clone, &index, &["update-index", "--force-remove", "--", p]).0 == Some(0),
        };
        done.then_some(()).ok_or_else(all)?;
    }
    left.is_empty()
        .then_some(())
        .ok_or_else(|| left.join(", "))?;
    let (rc, out) = indexed(clone, &index, &["write-tree"]);
    (rc == Some(0))
        .then(|| (out.trim().to_owned(), took))
        .ok_or_else(all)
}

// The paths of a carried tree a compile check reads: the Makefile's `rust-compiles`, the script it runs and the build slot that script
// takes (497 T54), the crates, and the pins `rust/embed` compiles in.
const CHECKED: [&str; 5] = [
    "Makefile",
    "rust",
    "scripts/container",
    "scripts/gates/rust-compiles.sh",
    "scripts/hooks/lib/build-slot.sh",
];

// A CARRY TAKEN HUNK BY HUNK MUST COMPILE (468 T126, as the lane's cut carry since 468 T124): `tree`'s [`CHECKED`] paths checked out
// in a scratch repository named `<clone>-carry` (so its `rust-compiles` keeps one cargo target of its own, its dependencies warm from
// the last check), and the crates of `delta`'s `.rs` files checked there by `make rust-compiles`: Ok where they build or there are
// none, else why, for the fix-up to be kept. WHY: the carry works in git's object store with no work tree, so a fix-up whose
// conflicted hunks were left `staging`'s side could reach `staging` half-applied and turn the correctness tier red there.
fn builds(clone: &Path, tree: &str, delta: &str) -> Result<(), String> {
    use crate::run::snapshot::red::hunks::{crates_of, rust_compiles};
    let dir = l7r_base::tempdir::TempDir::new("l7r-lane-carry-compiles");
    let name = clone
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let root = dir.path().join(format!("{name}-carry"));
    let index = dir.path().join("index");
    let ready = std::fs::create_dir_all(&root).is_ok()
        && git(&root, &["init", "-q"]).0 == Some(0)
        && CHECKED.iter().all(|p| checked_in(clone, &index, tree, p))
        && indexed(
            clone,
            &index,
            &[
                "checkout-index",
                "-a",
                &format!("--prefix={}/", root.display()),
            ],
        )
        .0 == Some(0);
    let files = git(
        clone,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", delta],
    )
    .1;
    let crates = crates_of(&root, &files);
    if ready && rust_compiles(&root, &crates, clone) {
        return Ok(());
    }
    Err(format!(
        "its carry onto staging, taken hunk by hunk, does not compile (make rust-compiles CRATE=\"{}\")",
        crates.join(" ")
    ))
}

// `tree`'s path `p` (a directory or a file) put in the scratch `index`: true where it is, or `tree` has no such path.
fn checked_in(clone: &Path, index: &Path, tree: &str, p: &str) -> bool {
    let at = format!("{tree}:{p}");
    match git(clone, &["cat-file", "-t", &at]).1.trim() {
        "tree" => {
            let prefix = format!("--prefix={p}/");
            indexed(clone, index, &["read-tree", &prefix, &at]).0 == Some(0)
        }
        "blob" => {
            let entry = git(clone, &["ls-tree", tree, "--", p]).1;
            let m: Vec<&str> = entry.split_whitespace().collect();
            m.len() > 2 && {
                let info = format!("{},{},{p}", m[0], m[2]);
                indexed(
                    clone,
                    index,
                    &["update-index", "--add", "--cacheinfo", &info],
                )
                .0 == Some(0)
            }
        }
        _ => true,
    }
}

// The fix-up `commit`'s delta with `files` taken out (468 T123): a commit on its parent whose tree is the commit's but for `files`,
// which are the parent's - None where nothing is left outside them or git fails.
fn outside(clone: &Path, commit: &str, files: &[String]) -> Option<String> {
    let parent = format!("{commit}^");
    let dir = l7r_base::tempdir::TempDir::new("l7r-lane-carry-outside");
    let index = dir.path().join("index");
    (indexed(clone, &index, &["read-tree", commit]).0 == Some(0)).then_some(())?;
    for f in files {
        let entry = git(clone, &["ls-tree", &parent, "--", f]).1;
        let rc = match entry
            .split_once('\t')
            .map(|(m, _)| m.split_whitespace().collect::<Vec<_>>())
        {
            Some(m) if m.len() == 3 => {
                let info = format!("{},{},{f}", m[0], m[2]);
                indexed(
                    clone,
                    &index,
                    &["update-index", "--add", "--cacheinfo", &info],
                )
                .0
            }
            _ => indexed(clone, &index, &["update-index", "--force-remove", "--", f]).0,
        };
        (rc == Some(0)).then_some(())?;
    }
    let (rc, tree) = indexed(clone, &index, &["write-tree"]);
    let tree = tree.trim();
    let was = git(clone, &["rev-parse", &format!("{parent}^{{tree}}")]).1;
    (rc == Some(0) && tree != was.trim()).then_some(())?;
    let (rc, made) = git(
        clone,
        &["commit-tree", tree, "-p", &parent, "-m", "outside"],
    );
    (rc == Some(0)).then(|| made.trim().to_owned())
}

// A batch that landed nothing having ejected a change (468 T123; 465 T19's keep restated): the fix-up `fix`'s hunks outside the
// ejected changes' `files` carried onto `staging` (a path in conflict taken hunk by hunk, `staging`'s side where the two conflict),
// the commit kept whole at [`KEPT`] for the ejected change's repair to read its mend: the words the `owed` line adds.
fn outside_carry(
    common: &Path,
    clone: &Path,
    fix: &Ended,
    id: &str,
    files: &BTreeSet<String>,
) -> String {
    let changed = git(
        clone,
        &[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            &format!("{}^", fix.commit),
            &fix.commit,
        ],
    )
    .1;
    let mend: Vec<String> = changed
        .lines()
        .filter(|p| files.contains(*p))
        .map(str::to_owned)
        .collect();
    let how = "by the lane's runner having landed nothing and ejected a change, its fix-up carried but for that change's files (468 T123)";
    if mend.is_empty() {
        return carry(common, clone, fix, id, how);
    }
    let kept = format!("{KEPT}{id}");
    let named = format!("{} ({})", fix.repair, short(&fix.commit));
    let holds = format!(
        "the commit kept at {kept} holds the ejected change's mend ({}), kept for the ejected change's repair to read",
        mend.join(", ")
    );
    let Some(delta) = outside(clone, &fix.commit, &mend) else {
        let _ = git(clone, &["update-ref", &kept, &fix.commit]);
        return format!(
            "; its fix-up {named} mends only the ejected change's files - {holds}, no carry owed"
        );
    };
    match to_staging(common, clone, fix, &delta, true, id, how) {
        Ok(to) => {
            let _ = git(clone, &["update-ref", &kept, &fix.commit]);
            format!(
                "; its fix-up {named} carried onto staging as {} but for the ejected change's files - {holds}",
                short(&to)
            )
        }
        Err((why, tried)) => kept_or_filed(common, clone, fix, &delta, id, &why, tried),
    }
}

mod stands;

#[cfg(test)]
mod tests;
