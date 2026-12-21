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
// archiving task lines, merged as their union by the hand-in's own rules (`l7r_gate_land_carry::tasks_union`) - only a tasks.md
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
use l7r_gate_land_base::branches::STAGING;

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
    let tree = merged_tree(git(
        clone,
        &["merge-tree", "--write-tree", &base, rev, commit],
    ))?;
    only_in(
        git(clone, &["diff-tree", "-r", "--name-only", rev, &tree]),
        files,
    )
}

// The tree merge-tree wrote, from its exit code and stdout: None where git failed (a code past 1, or nothing written).
fn merged_tree((rc, out): (Option<i32>, String)) -> Option<String> {
    let tree = out.lines().next().map(str::trim)?;
    matches!(rc, Some(0 | 1)).then(|| tree.to_owned())
}

// The paths diff-tree named, from its exit code and stdout, where there are some and each is one of `files`: else None.
fn only_in((rc, diff): (Option<i32>, String), files: &BTreeSet<String>) -> Option<Vec<String>> {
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
    let landed = l7r_gate_task_base::held::held_by(&clone, "origin/main", &changes);
    let ejected = lines.iter().any(|x| x["event"] == "eject");
    let mend = || {
        let files = ejected_files(&clone, lines);
        held_outside(&clone, "origin/main", &fix.commit, &files)
    };
    let road = road(!landed.is_empty(), fix.dropped, ejected, mend);
    let keep = keeper(&clone);
    let at = At {
        clone: &clone,
        keep: &keep,
    };
    let words = taken(common, &at, &fix, (id, lines), road, || {
        on_staging(&clone, &fix)
    });
    format!("lane: batch {id} ended{words}")
}

// The fix-up `fix` of batch `id` (its `lines`) taken down `road`, `on` reading whether `staging` holds it (asked but for a
// [`Road::Mend`]): the words the `owed` line adds.
fn taken(
    common: &Path,
    at: &At,
    fix: &Ended,
    (id, lines): (&str, &[serde_json::Value]),
    road: Road,
    on: impl FnOnce() -> bool,
) -> String {
    let keeps = match &road {
        Road::Dropped | Road::Outside => Some(id),
        Road::Carry(_) | Road::Mend(_) => None,
    };
    if let Some(said) = (!matches!(road, Road::Mend(_)))
        .then(|| standing(at, fix, keeps, on()))
        .flatten()
    {
        return said;
    }
    match road {
        Road::Dropped => keep(at, fix, id, "a run of the batch dropped it"),
        Road::Outside => outside_carry(common, at, fix, id, &ejected_files(at.clone, lines)),
        Road::Carry(how) => carry(common, at, fix, id, how),
        Road::Mend(mend) => {
            let kept = format!("{KEPT}{id}");
            (at.keep)(&kept, &fix.commit);
            mend_kept(fix, &kept, &mend)
        }
    }
}

// THE FIX-UP `staging` HOLDS ALREADY (497 T48), merged there by its own hand-in: nothing to carry - [`put`] would lay an empty commit
// - so its words alone where it is `on` `staging`, the commit kept for the batch `keeps` names where another repair may read it.
fn standing(at: &At, fix: &Ended, keeps: Option<&str>, on: bool) -> Option<String> {
    on.then(|| {
        let kept = keeps.map_or_else(String::new, |id| {
            let name = format!("{KEPT}{id}");
            (at.keep)(&name, &fix.commit);
            format!(", the commit kept at {name}")
        });
        format!(
            "; its fix-up {} ({}) is on staging already, merged there by its hand-in (497 T48): no carry owed{kept}",
            fix.repair,
            short(&fix.commit)
        )
    })
}

// WHERE AN ENDED FIX-UP IS TAKEN (491 T17, plan D1): its tree `clone`, and `keep`, the actor keeping a ref at a commit - [`keeper`] in
// use, a test's record of the refs on values - so the words and the refs kept are decided with no git.
struct At<'a> {
    clone: &'a Path,
    keep: &'a dyn Fn(&str, &str),
}

// The actor keeping ref `name` at `commit` in `clone`: `git update-ref`, its failure unsaid as before.
fn keeper(clone: &Path) -> impl Fn(&str, &str) + '_ {
    move |name, commit| {
        let _ = git(clone, &["update-ref", name, commit]);
    }
}

// Whether `staging` holds the fix-up `fix` (497 T48): its commit an ancestor of `staging`.
fn on_staging(clone: &Path, fix: &Ended) -> bool {
    let args = ["merge-base", "--is-ancestor", fix.commit.as_str(), STAGING];
    git(clone, &args).0 == Some(0)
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
    let keep = keeper(&clone);
    let at = At {
        clone: &clone,
        keep: &keep,
    };
    if let Some(said) = standing(&at, &fix, None, on_staging(&clone, &fix)) {
        return said;
    }
    let how = format!("by make lane-end on the round arbiter's ruling {trigger}");
    carry(common, &at, &fix, id, &how)
}

// The tree the carry runs in: the layout resolver's carry tree (463 T049), the coordinator's - the registry's entry, never the
// main checkout holding `common`.
fn tree_of(common: &Path) -> std::path::PathBuf {
    l7r_base::layout::Layout::from_common(common).carry_tree()
}

// The fix-up `fix` of batch `id`, ended `how`, carried onto `staging` or kept: the words the `owed` line adds.
fn carry(common: &Path, at: &At, fix: &Ended, id: &str, how: &str) -> String {
    match to_staging(common, at.clone, fix, &fix.commit, false, id, how) {
        Ok(to) => format!(
            "; its fix-up {} ({}) carried onto staging as {}",
            fix.repair,
            short(&fix.commit),
            short(&to)
        ),
        Err((why, tried)) => kept_or_filed(common, at, fix, &fix.commit, id, &why, tried),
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
// [`KEPT`]'s whole commit, so a delta made in the object store alone ([`scratch::outside`]) is not pruned before its builder takes it.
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
    at: &At,
    fix: &Ended,
    delta: &str,
    id: &str,
    why: &str,
    tried: bool,
) -> String {
    let kept = keep(at, fix, id, why);
    if !tried {
        return kept;
    }
    let entry = filing(delta, id, why);
    (at.keep)(&entry.attempt, delta);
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

// The integrate repair a stopped carry of batch `id`'s `delta` is filed as, stopped for `why`: its attempt the ref [`CARRY`] keeps the
// delta at.
fn filing(delta: &str, id: &str, why: &str) -> crate::repairs::Entry {
    crate::repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: vec![delta.to_owned()],
        batch: format!("ended-{id}"),
        why: l7r_queue::builder_queue::repairs::staged::WHY_ENDED.to_owned(),
        units: vec![why.to_owned()],
        attempt: format!("{CARRY}{id}"),
    }
}

// The hand step a kept fix-up's words end with.
const HAND: &str = " - carry it onto staging by hand, then make file-staged";

// The fix-up `fix` of batch `id` kept at [`KEPT`], not carried for `why`: the words the `owed` line adds.
fn keep(at: &At, fix: &Ended, id: &str, why: &str) -> String {
    let kept = format!("{KEPT}{id}");
    (at.keep)(&kept, &fix.commit);
    format!(
        "; its fix-up {} ({}) is kept at {kept}, not carried: {why}{HAND}",
        fix.repair,
        short(&fix.commit)
    )
}

// A batch that landed nothing having ejected a change (468 T123; 465 T19's keep restated): the fix-up `fix`'s hunks outside the
// ejected changes' `files` carried onto `staging` (a path in conflict taken hunk by hunk, `staging`'s side where the two conflict),
// the commit kept whole at [`KEPT`] for the ejected change's repair to read its mend: the words the `owed` line adds.
fn outside_carry(
    common: &Path,
    at: &At,
    fix: &Ended,
    id: &str,
    files: &BTreeSet<String>,
) -> String {
    let changed = git(
        at.clone,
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
    outside_carry_on(common, at, fix, id, &mend, |mend| {
        scratch::outside(at.clone, &fix.commit, mend)
    })
}

// [`outside_carry`] on the `mend` read, the fix-up's changed files among the ejected ones, `outside` making its delta but for them.
fn outside_carry_on(
    common: &Path,
    at: &At,
    fix: &Ended,
    id: &str,
    mend: &[String],
    outside: impl FnOnce(&[String]) -> Option<String>,
) -> String {
    let how = "by the lane's runner having landed nothing and ejected a change, its fix-up carried but for that change's files (468 T123)";
    if mend.is_empty() {
        return carry(common, at, fix, id, how);
    }
    let kept = format!("{KEPT}{id}");
    let named = format!("{} ({})", fix.repair, short(&fix.commit));
    let holds = format!(
        "the commit kept at {kept} holds the ejected change's mend ({}), kept for the ejected change's repair to read",
        mend.join(", ")
    );
    let Some(delta) = outside(mend) else {
        (at.keep)(&kept, &fix.commit);
        return format!(
            "; its fix-up {named} mends only the ejected change's files - {holds}, no carry owed"
        );
    };
    match to_staging(common, at.clone, fix, &delta, true, id, how) {
        Ok(to) => {
            (at.keep)(&kept, &fix.commit);
            format!(
                "; its fix-up {named} carried onto staging as {} but for the ejected change's files - {holds}",
                short(&to)
            )
        }
        Err((why, tried)) => kept_or_filed(common, at, fix, &delta, id, &why, tried),
    }
}

mod conflicts;
mod onto;
mod scratch;
mod stands;

use onto::put;

#[cfg(test)]
mod tests;
