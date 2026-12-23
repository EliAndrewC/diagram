// An ended batch's fix-up carried onto `staging`. The commit of a batch's fix-up stands only at `refs/l7r/batch/<id>`, which the
// batch's end deletes. Carried nowhere, it would be lost, and the next snapshot batch would meet the same reds without it.
//
// The fix-up ([`of_ended`]) is read before the ref goes: the commit that arrived, its repair, and whether a run of the batch
// dropped it. Where `hand-in-base` is `staged`, its delta alone is merged onto `staging`'s tip: the commit against its parent, the
// batch as carried, never the batch's own changes, which `staging` already holds as hand-ins. The merge is made in git's object
// store ([`onto`]), so no work tree moves, neither the clone's checkout nor the lane's. It is committed as one commit whose parent
// is the tip, and `staging` is moved there by the swap (`branches::advance`, the one function that moves it); a lost swap is made
// again on the new tip, at most [`TRIES`] times. The correctness tier then promotes the commit with the hand-ins, so `develop`'s
// next snapshot holds it.
//
// Every end of a batch carries it: `make lane-end` on the round arbiter's ruling ([`carried`]), and the runner's own ([`at_end`]).
// The runner's does so only where `origin/main` lacks the delta ([`held`]), since a fix-up that the batch's own push landed is
// there already. Main can also take the batch's changes by another route, one that never brings the fix-up. Holding the batch open
// would then wait for nothing, so it is carried.
//
// The batch ends whether or not its fix-up can be carried. One that `staging` already holds needs no carry, and is kept only where
// a repair may read it. One that main lacks only in the ejected changes' files, or that mends nothing else, is kept for their
// repair, and no carry is owed. Any other that is not carried is kept at `refs/l7r/fixup-ended/<id>` ([`KEPT`]) and named in the
// `owed` line with the reason: a run of the batch dropped it, for a red of its own or a carry of it that stopped, and carrying it
// would bring that back; the setting is not `staged`; there is no `staging`; the merge stops in conflict, its paths named; the
// merged tree does not compile; or the swaps were all lost. Where a carry was tried and stopped, its delta is also filed as an
// integrate repair for a builder ([`kept_or_filed`]).
//
// A conflict in a feature's `tasks.md` does not by itself stop a carry. It is two sides adding, ticking or archiving task lines, so
// it is merged as their union by the hand-in's own rules (`l7r_gate_land_carry::tasks_union`). Only one that those rules leave to a
// hand (two edits of one box) stops, named with why.
//
// No `done` line is written for the commit carried. It reaches `staging` as `make file-staged`'s filings do, so nothing reads it as
// a hand-in of the batch's tasks.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::builder_pool::Base;
use l7r_gate_land_base::branches::STAGING;

use crate::run::fixup::{of_ended, Ended};

// Where a fix-up not carried is kept, the batch's id after it.
pub const KEPT: &str = "refs/l7r/fixup-ended/";
// The swaps tried before the carry gives up (a GUESS knob, as `HAND_IN_TRIES`: a swap is lost only to a hand-in that moves
// `staging` while one commit is made).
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

// Whether `rev` holds the fix-up `commit`'s delta outside `files`: merged onto `rev` against the commit's parent, in conflict or
// not, the result differs from `rev` only in some of `files`. Returns those paths, or None where it differs elsewhere, or nowhere
// (which [`held`] reads as held whole).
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

// The runner's end of batch `id`, its `lines` read before its ref is deleted. Where `origin/main` lacks its fix-up's delta, the
// fix-up goes down the [`road`] that the batch's end gives it. Returns the words of the `owed` line to write, "" where no fix-up
// arrived or main holds it.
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

// The fix-up `fix` of batch `id` (its `lines`) taken down `road`: the words the `owed` line adds. `on` reads whether `staging`
// holds it already; it is not asked for a [`Road::Mend`], which owes no carry either way.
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

// The words for a fix-up that `staging` holds already (`on`), merged there by its own hand-in; None where it does not. There is
// nothing to carry, and [`put`] would lay an empty commit. The commit is still kept for the batch that `keeps` names, where another
// repair may read it.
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

// Where an ended fix-up is taken: its tree `clone`, and `keep`, which keeps a ref at a commit. `keep` is [`keeper`] in use and a
// test's record of the refs, so that the words and the refs kept are decided without git.
struct At<'a> {
    clone: &'a Path,
    keep: &'a dyn Fn(&str, &str),
}

// Keeps ref `name` at `commit` in `clone` with `git update-ref`; a failure of it is not said.
fn keeper(clone: &Path) -> impl Fn(&str, &str) + '_ {
    move |name, commit| {
        let _ = git(clone, &["update-ref", name, commit]);
    }
}

// Whether `staging` holds the fix-up `fix`: its commit is an ancestor of `staging`.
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

// The road, by whether the batch `landed` a change, whether a run `dropped` the fix-up, and whether the batch `ejected` a change.
// `mend` gives the ejected files whose mend is all that main lacks, and is read only for a batch that landed.
fn road(
    landed: bool,
    dropped: bool,
    ejected: bool,
    mend: impl FnOnce() -> Option<Vec<String>>,
) -> Road {
    match (landed, dropped, ejected) {
        // landed nothing: a fix-up that a run dropped is kept and never carried, since carrying it would bring its red back
        (false, true, _) => Road::Dropped,
        // ejected a change: only the hunks in that change's files can be a mend of it. The rest mends what `staging` still holds,
        // so it is carried, and the commit is kept whole for the change's repair to read
        (false, false, true) => Road::Outside,
        // ejected nothing, as at a hold or a stop: every change is still on `staging`, so the fix-up is carried, and kept only
        // where the carry cannot be made
        (false, false, false) => Road::Carry(
            "by the lane's runner having landed nothing and ejected nothing (468 T122)",
        ),
        // a batch that landed. Where its fix-up was taken again without an ejected change, main lacks only the mend of that
        // change's files. A carry would stop in conflict on those files, so none is owed, and the commit is kept for the change's
        // repair to read. Otherwise main lacks the fix-up, because the changes landed by another route or because a run dropped it:
        // it goes to the carry, which keeps a dropped one ([`to_staging`])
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

// The tree the carry runs in: the carry tree that the layout resolver names, which is the coordinator's and never the main checkout
// that holds `common`.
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

// Where a stopped carry's delta is kept for its repair's handout to pick, the batch's id after it. It has a ref of its own beside
// [`KEPT`]'s whole commit, because a delta made in the object store alone ([`scratch::outside`]) could be pruned before its builder
// takes it.
pub const CARRY: &str = "refs/l7r/fixup-carry/";

// The fix-up `fix` of batch `id`, not carried for `why`, is kept. Where a carry onto `staging` was `tried` and stopped (a conflict,
// a red compile, a lost swap, git's own failure), its `delta` is also filed as one integrate repair, `why` `ended`, and kept at
// [`CARRY`] for the handout to pick onto `staging`, any conflict left for the builder. The session cannot carry it by hand itself:
// that is a cherry-pick, which its guard refuses. `make builder-next` offers the repair to the next free builder, held under `main`
// as a red merge's entry is.
//
// Returns the words the `owed` line adds. Where the entry cannot be written, they keep the hand step and say why.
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
            // the fix-up's own entry is answered by this filing, which carries its commit now, and its done refs are parked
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

// For a batch that landed nothing and ejected a change: the fix-up `fix`'s hunks outside the ejected changes' `files` are carried
// onto `staging` (a path in conflict taken hunk by hunk, `staging`'s side where the two conflict), and the commit is kept whole at
// [`KEPT`] for the ejected change's repair to read its mend. A fix-up that touches none of those files is carried whole, and kept
// only where the carry stops. Returns the words the `owed` line adds.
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

// [`outside_carry`] on `mend`, the fix-up's changed files that are among the ejected ones. `outside` makes the delta without them,
// None where nothing is left of it.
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
