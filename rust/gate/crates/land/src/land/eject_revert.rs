// EJECTION BY A REVERT (feature 461 T136, plan D21 steps 3 to 5): a change ejected from a shared branch - `staging`, `develop`, or a
// batch's candidate ref (D22) - is taken out by a REVERT COMMIT on that branch's tip, which moves it forward by the swap
// ([`branches::advance`]); no branch is rewritten.
//
// - `git revert --no-commit` of the failing commit in a clean tool-owned tree detached at the tip; then THE RECORD - everything
//   under `specs/` and the review ledger's month files (`docs/records/review-ledger/`) - put back as the tip has it ([`kept`]), so the revert covers the code and not the
//   record (the round arbiter's ruling of 2026-11-28, D21 step 3's measured ground). A file of the record a first-pass red was
//   placed on ([`Ejection::record_red`]) is not put back: git's revert reverts it too. A record file the revert would move is the
//   record at both its paths, and a revert leaving it at neither is refused (477 T168, [`kept`]).
// - A revert that stops on a path (a code path, or such a record file) a LATER hand-in of the chain also changed reverts that hand-in
//   with it, newest first ([`stops`]): the newest not yet taken that touches a stopping path, one at a time, until the reverts apply.
//   A merge that took main is never reverted with it.
// - THE REVERT TOUCHES ONLY ITS CHANGE'S OWN FILES (464 T77, [`foreign`]): a revert whose staged diff names a path the failing
//   change never changed - a later hand-in reverted with it reaching past the change's files - is a revert that cannot be made,
//   never a snapshot-wide revert (lane-25's b0bee691b2 reverted 90 files of 17 later hand-ins' work to eject one 6-file change).
//   Since 477 T587 such a revert is no revert at all: ONE `integrate` entry `why` `on-top` ([`on_top`]) fixes the red on top of the
//   branch, its handout at `staging`'s tip as develop's own red's.
// - A CHANGE `develop` HOLDS (477 T644, [`develop_holds`]) is never reverted on any other branch: ONE `integrate` entry `why`
//   `on-top` as above, nothing reverted, so no `staging` snapshot reverts what `develop` holds (`lane`'s `snapshot/reverts.rs`).
// - A STOP ON THE COMMENT FORM ALONE (477 T587, [`form_merged`]): an unmerged Rust file that merges clean once its three sides are
//   in the one form (`///` and `//!` read as `//`, 477 T576) is merged so, as 477 T580's sweep wrote it, and the revert goes on.
// - ONE commit, naming the task, the snapshot and each change reverted with it, moves the branch; a lost swap builds the revert again
//   on the tip that stands, at most [`TAKE_TRIES`] times (the taking of main's bound and reading).
// - Each change reverted with it is then CARRIED BACK onto the new tip by the carry's no-commit form and its rules
//   ([`carry::apply`]), oldest first: clean, it is committed there again under its own message (`git commit -C`), moved on by the
//   swap and its done ref moved to the new commit, no repair and no pin; stopped, it truly rests on the failing change's lines, and
//   is ejected `why` `with` - an `integrate` entry whose `attempt` names the failing change's repair.
// - The failing change is filed as D7's repair, unchanged: a `fix` entry (`why` the caller's, `red` at the tiers - an `eject` line
//   with that `why` is a pin, `crate::tripwire`'s count), filed before its `eject` line; before both, ONE `revert` line (`branch`,
//   `reverted`, `to`, `snapshot`, `with`), which names the change under `reverted` so the `eject` stays the last line naming it.
// - A HELD CHANGE (461 T180, [`Ejection::hold`]: the caller's tripwire found the task's second pin): reverted and its `with`
//   changes carried back as above, but NO repair filed - its `eject` line carries `repair` null and the trigger the round arbiter
//   is owed (`arbiter`), as the lane's runner writes a held change's; a `with` entry names that trigger where it names a repair.
// - A REVERT THAT CANNOT BE MADE (a stop no later hand-in explains, D21 step 5): the tree back at the tip, the branch unmoved, ONE
//   `integrate` entry (`why` `revert`, its units the paths the change's own revert leaves unmerged - what its repair's tree, which
//   reverts the change alone, holds, 477 T20 - its `attempt` each stopping path with why) and its `eject` line.
//
// - A CHANGE ALREADY REVERTED (477 T467, [`Ejected::Settled`]): one with code outside the record whose revert stages nothing on the
//   tip - an earlier ejection took it out - is settled, never an error: nothing reverted, filed or logged, the reverting commit named
//   where a message names the change. lane-444's runner stopped three times on 483 T59, reverted from staging by db397c48e7.
// - AN ENTRY ALREADY FILED (464 T103, [`Ejection::repair`]): the change is ejected under it - its `eject` line naming it, no new
//   entry - so a red develop's ONE repair names every change ejected for that red.
//
// - A TASK TICKED ALREADY (477 T264, [`ticked_at`]): the tasks the kept record holds ticked - their promotion onto develop ticked
//   them before the eject - are named on the `eject` line and the new repair entry as `ticked`, and the repair queue's LANDED rule
//   closes no such entry, so the reverted work has its repair open (a held change's repair is the arbiter's ruling's, as before).
// - ITS TICK TAKEN BACK (477 T354, [`untick`]): such a task whose tick is a commit after the change is unticked in the revert
//   commit, its box open again and out of the archive, and the arbiter fix that tick settled reopened; the `eject` line names them
//   (`unticked`, `reopened`), and `ticked` still names every task the tip held ticked.
//
// Its failing change's done ref is left for the repair to supersede (D21's table).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_task::builder_done::REFS as DONE_REFS;
use l7r_shared::builder_queue::repairs::staged::WHY_ON_TOP;
use l7r_shared::builder_queue::repairs::INTEGRATE;
use l7r_shared::builder_queue::task_refs::{self, TASK_BRANCHES};
use l7r_shared::lane_log::write;
use serde_json::json;

use super::branches::{self, short, Swap};
use super::carry::apply::{apply, Applied};
use super::carry::ledger::NO_UNION;
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines, refusals};
use develop::develop_holds;
use untick::Untick;

// The review ledger, the record's one folder outside `specs/`: its month files (484 T04, `l7r_shared::ledger::folder`).
pub const LEDGER: &str = l7r_shared::ledger::folder::DIR;

// Whether `path` is of the record (D21 step 3): under `specs/`, or the review ledger.
#[must_use]
pub fn of_record(path: &str) -> bool {
    path.starts_with("specs/") || l7r_shared::ledger::folder::is_ledger(path)
}

// Whose a hand-in of the chain is: its feature (the spec directory's name) and tasks, for a `with` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    pub commit: String,
    pub feature: String,
    pub tasks: Vec<String>,
}

// One ejection to make.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ejection {
    // The ref reverted on: `refs/heads/staging`, `refs/heads/develop` or a batch's candidate.
    pub branch: String,
    // The failing change: a commit of the branch's first-parent chain.
    pub change: String,
    // Its feature's spec directory and its tasks.
    pub feature: String,
    pub tasks: Vec<String>,
    // The snapshot (or batch candidate) the red was found on, and the batch the entries name.
    pub snapshot: String,
    pub batch: String,
    // The repair's `why` (`red`, `inferred`, ...), its units and attempt file.
    pub why: String,
    pub units: Vec<String>,
    pub attempt: String,
    // The record's files a first-pass red was placed on: reverted with the code, not put back.
    pub record_red: Vec<String>,
    // The chain's other hand-ins' owners, for a `with` entry (one not named: its tasks read from its done refs).
    pub owners: Vec<Owner>,
    // The trigger the round arbiter is owed where the red-gate tripwire HOLDS the change (461 T180, the module's doc): reverted
    // all the same, but no repair filed, its `eject` line naming the trigger with no repair.
    pub hold: Option<String>,
    // An entry already filed that this ejection is made under (464 T103: a red develop's ONE repair, filed by the caller before
    // its first `eject` line, a later ejection for the same red attaching to it): no entry filed here, the `eject` line naming it.
    pub repair: Option<String>,
}

// A change reverted with the failing one, and what its carrying back came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    // On the branch again as `new`, its done refs moved there.
    Carried {
        old: String,
        new: String,
    },
    // Its carry stopped: ejected `why` `with` as `repair`, the paths that stop.
    With {
        old: String,
        repair: String,
        stops: Vec<String>,
    },
}

// What the ejection came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ejected {
    // The revert commit `revert` moved the branch; the change filed as `repair`; each change reverted with it, carried back or not.
    Reverted {
        revert: String,
        repair: String,
        with: Vec<Back>,
    },
    // The revert could not be made: the branch unmoved, an `integrate` entry `repair` filed for `stops`.
    Cannot {
        repair: String,
        stops: Vec<String>,
    },
    // The revert `revert` moved the branch and the change is HELD for the round arbiter's `trigger` ([`Ejection::hold`]): no
    // repair filed; each change reverted with it, carried back or not. `revert` empty and `with` none where a fix on top held it,
    // nothing reverted ([`on_top`], 477 T644).
    Held {
        revert: String,
        trigger: String,
        with: Vec<Back>,
    },
    // ALREADY REVERTED (477 T467): the change's code is already out of the branch - an earlier ejection's revert (`revert`, the
    // newest first-parent commit after the change whose message names it, none where no message does) took it out - so the eject
    // is settled: nothing reverted, filed or logged, the branch unmoved.
    Settled {
        revert: Option<String>,
    },
}

// A git call that must succeed: its output.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!("git {} failed: {}", args.join(" "), out.trim()));
    }
    Ok(out)
}

// The tree back at `tip`, nothing of a revert or a pick standing.
fn back_to(tree: &Path, tip: &str) -> Result<(), String> {
    git(tree, &["revert", "--quit"])?;
    must(tree, &["reset", "-q", "--hard"])?;
    must(tree, &["checkout", "-q", "--detach", tip])?;
    Ok(())
}

// The paths `sha` changes against its first parent, a rename read as its two paths (`--no-renames`, as [`foreign`] reads the
// staged revert): with rename detection a renamed file's old path was missing here, so [`foreign`] named it against the failing
// change though the stacked revert of the renaming hand-in brought it (476 T14, repair r298).
fn touched(tree: &Path, sha: &str) -> Result<Vec<String>, String> {
    Ok(lines(&must(
        tree,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            &format!("{sha}^1"),
            sha,
        ],
    )?))
}

fn is_merge(tree: &Path, sha: &str) -> Result<bool, String> {
    Ok(branches::tip(tree, &format!("{sha}^2"))?.is_some())
}

// `path` as `tip` has it, in the index and the working tree: checked out, or removed where `tip` lacks it.
fn as_at(tree: &Path, tip: &str, path: &str) -> Result<(), String> {
    let spec = format!("{tip}:{path}");
    if git(tree, &["cat-file", "-e", &spec])?.0 == 0 {
        must(tree, &["checkout", tip, "--", path])?;
    } else {
        must(tree, &["rm", "-q", "-f", "--ignore-unmatch", "--", path])?;
    }
    Ok(())
}

// The moves the staged revert makes against `tip` that touch the record (477 T168): each a record file's path at `tip` and the path
// the revert brings it back to, one of the two of the record. Read with rename detection asked by name (`--find-renames`, its
// default 50% likeness), so a user's `diff.renames` changes nothing.
fn moves(tree: &Path, tip: &str) -> Result<Vec<(String, String)>, String> {
    let out = must(
        tree,
        &["diff", "--cached", "--name-status", "--find-renames", tip],
    )?;
    Ok(lines(&out)
        .iter()
        .filter_map(|l| match l.split('\t').collect::<Vec<_>>()[..] {
            [s, at, back] if s.starts_with('R') && (of_record(at) || of_record(back)) => {
                Some((at.to_owned(), back.to_owned()))
            }
            _ => None,
        })
        .collect())
}

// The record put back as `tip` has it (D21 step 3), but the files a first-pass red was placed on. A record file a change MOVED is
// the record at both its paths (477 T168): the revert 71f5bbbad5 of 484 T11 put the ledger's record path back as the tip had it
// (gone, moved away) and reverted its new path as code, so staging held the ledger at neither path (ask:ledger-lost-on-eject). A
// revert that would still leave a moved record file at neither path - a red placed on one of its paths alone - is refused, the tree
// back at `tip`.
pub(super) fn kept(tree: &Path, tip: &str, red: &[String]) -> Result<(), String> {
    let moved = moves(tree, tip)?;
    let record = |p: &str| of_record(p) || moved.iter().any(|(a, b)| a == p || b == p);
    let staged = ["diff", "--cached", "--name-only", "--no-renames", tip];
    for path in lines(&must(tree, &staged)?) {
        if record(&path) && !red.contains(&path) {
            as_at(tree, tip, &path)?;
        }
    }
    for (at, back) in &moved {
        if lines(&must(tree, &["ls-files", "--", at, back])?).is_empty() {
            back_to(tree, tip)?;
            return Err(format!(
                "the revert would leave the record file {at} (moved from {back}) at neither path - a moved record file is the record \
                 at both (477 T168): name both paths among the red's record files, or neither"
            ));
        }
    }
    Ok(())
}

// Whether the unmerged Rust file `path` merges clean with its three sides in the one comment form (477 T587): each `///` and
// `//!` read as `//`, as `make comment-form-fix` writes it (`l7r_gate_core::comment_form::plain`), and merged again by `git
// merge-file`; clean, the merge is written and added, the form 477 T580's sweep left. A path not Rust, a side missing (a file one
// side removed) or a conflict that stands in the one form is a stop as before. WHY: after T580 swept 2,905 files, a revert of a
// change written before it stopped on each file whose doc lines the sweep rewrote beside the change's own, and stacking the sweep's
// revert reached past the change's files (r554 for 485 T76: 2,917 files).
fn form_merged(tree: &Path, path: &str) -> Result<bool, String> {
    if std::path::Path::new(path)
        .extension()
        .is_none_or(|e| e != "rs")
    {
        return Ok(false);
    }
    let scratch = l7r_shared::tempdir::TempDir::new("l7r-eject-form");
    let mut sides = Vec::new();
    for (stage, name) in [(2, "ours"), (1, "base"), (3, "theirs")] {
        let (rc, text) = git(tree, &["show", &format!(":{stage}:{path}")])?;
        if rc != 0 {
            return Ok(false);
        }
        untick::put(
            scratch.path(),
            name,
            &l7r_gate_core::comment_form::plain(&text, &|_| true),
        )?;
        sides.push(scratch.path().join(name).to_string_lossy().into_owned());
    }
    let mut args = vec!["merge-file", "-p", "-q"];
    args.extend(sides.iter().map(String::as_str));
    let (rc, merged) = git(tree, &args)?;
    if rc != 0 {
        return Ok(false);
    }
    untick::put(tree, path, &merged)?;
    must(tree, &["add", "--", path])?;
    Ok(true)
}

// One revert of the stack: applied (its record conflicts taken as the tip has them), or the paths that stop.
pub(super) fn one(
    tree: &Path,
    tip: &str,
    sha: &str,
    red: &[String],
) -> Result<Result<(), Vec<String>>, String> {
    let (rc, out) = git(tree, &["-c", NO_UNION, "revert", "--no-commit", sha])?;
    if rc == 0 {
        return Ok(Ok(()));
    }
    let unmerged = lines(&git(tree, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Err(format!(
            "git revert --no-commit {} said: {}",
            short(sha),
            lines(&out).join(" | ")
        ));
    }
    let mut stops = Vec::new();
    for path in unmerged {
        if of_record(&path) && !red.contains(&path) {
            as_at(tree, tip, &path)?;
        } else if !form_merged(tree, &path)? {
            stops.push(path);
        }
    }
    Ok(if stops.is_empty() { Ok(()) } else { Err(stops) })
}

// Where a stack of reverts stopped: the later hand-in whose revert stopped (none, the failing change's), and the paths.
type Stop = (Option<usize>, Vec<String>);

// A revert that cannot be made: the paths the change's own revert leaves unmerged - what its repair's tree holds, the handout's
// keep reverting the change alone (477 T20) - and each stopping path with why it stops.
type Cannot = (Vec<String>, Vec<String>);

// Why a revert was not made: it cannot be, or the change is already out of the branch (477 T467, [`Ejected::Settled`]: the revert that
// took it out, where a message names it).
enum Unmade {
    Cannot(Cannot),
    // its stacked revert would reach past its change's own files ([`foreign`]'s words): fixed on top, nothing reverted (477 T587)
    OnTop(Vec<String>),
    Settled(Option<String>),
}

// The revert made and its changes reverted with it (oldest first), or why it was not.
type Made = Result<(String, Vec<String>, Untick), Unmade>;

// The reverts of `change` and of `with` (chain indexes), newest first, made uncommitted on `tip`: none stopping, or the reverted
// commit and the paths that stop.
fn stack(
    tree: &Path,
    tip: &str,
    change: &str,
    later: &[String],
    with: &[usize],
    red: &[String],
) -> Result<Result<(), Stop>, String> {
    back_to(tree, tip)?;
    let mut order: Vec<usize> = with.to_vec();
    order.sort_unstable_by(|a, b| b.cmp(a));
    for i in order {
        if let Err(stops) = one(tree, tip, &later[i], red)? {
            return Ok(Err((Some(i), stops)));
        }
    }
    Ok(one(tree, tip, change, red)?.map_err(|stops| (None, stops)))
}

// The newest later hand-in, newer than the revert that stopped (`at`, none the failing change) and not yet taken, that changed a
// stopping path - never a merge (D21: newest first, until it applies).
fn stops(
    tree: &Path,
    later: &[String],
    with: &[usize],
    at: Option<usize>,
    paths: &[String],
) -> Result<Option<usize>, String> {
    let from = at.map_or(0, |i| i + 1);
    for i in (from..later.len()).rev() {
        if with.contains(&i) || is_merge(tree, &later[i])? {
            continue;
        }
        if touched(tree, &later[i])?.iter().any(|p| paths.contains(p)) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

// The paths the revert staged on `tip` that `change` itself never changed, each with why it stops (464 T77): an eject's revert
// touches only its change's own files. lane-25's b0bee691b2 reverted T37 with 17 later hand-ins and so 90 files (3,441 lines) of
// their work; a later hand-in reverted with it is allowed only where every file it changes is the change's own.
//
// Each is named against the stacked revert that brings it and the stop it was stacked for (`taken`: each later hand-in reverted
// with it, and the stopping paths it touched) - 477 T20: lane-251's eject of 476 T56 worded T98's five files as ones "the revert of
// 2575b63175 would touch", T98's revert stacked for T56's stop. [`touched`] reads each stacked hand-in without renames as this
// diff does (476 T14); a path no stacked revert touches is worded against the change's own revert.
fn foreign(
    tree: &Path,
    tip: &str,
    change: &str,
    taken: &[(String, Vec<String>)],
) -> Result<Vec<String>, String> {
    let names = |args: &[&str]| -> Result<Vec<String>, String> {
        let mut all = vec!["diff", "--name-only", "--no-renames"];
        all.extend(args);
        Ok(lines(&must(tree, &all)?))
    };
    let own = names(&[&format!("{change}^1"), change])?;
    let by = short(change);
    let mut out = Vec::new();
    for p in names(&["--cached", tip])? {
        if own.contains(&p) {
            continue;
        }
        let mut whose = Vec::new();
        for (sha, stopped) in taken {
            if touched(tree, sha)?.contains(&p) {
                whose.push(format!(
                    "of {} - stacked where a revert stopped on {} -",
                    short(sha),
                    stopped.join(", ")
                ));
            }
        }
        // a path no stacked revert touches is named against the change's own revert (477 T20)
        let whose = if whose.is_empty() {
            format!("of {by}")
        } else {
            whose.join(" and the revert ")
        };
        out.push(format!("{p} (the revert {whose} would touch it, a file {by} never changed - an eject reverts only its change's own files)"));
    }
    Ok(out)
}

// The revert that took `change` out of `tip`'s chain (477 T467): the newest first-parent commit after it whose message names it - an
// eject's (`eject: revert <feature> <tasks> (<short>)`) or git's own (`This reverts commit <sha>.`) - none where no message does.
fn reverted_by(tree: &Path, tip: &str, change: &str) -> Result<Option<String>, String> {
    let range = format!("{change}..{tip}");
    let grep = format!("--grep={}", short(change));
    let out = must(
        tree,
        &["log", "--first-parent", "-F", &grep, "--format=%H", &range],
    )?;
    Ok(lines(&out).into_iter().next())
}

// The revert made and committed on `tip`: the commit and the changes reverted with it (oldest first), or the paths that stop with
// the revert's words (the tree back at `tip`).
fn made(tree: &Path, e: &Ejection, tip: &str) -> Result<Made, String> {
    if git(tree, &["merge-base", "--is-ancestor", &e.change, tip])?.0 != 0 {
        return Err(format!(
            "{} is not on {}'s chain at {} - nothing to revert",
            short(&e.change),
            e.branch,
            short(tip)
        ));
    }
    let range = format!("{}..{tip}", e.change);
    let later = lines(&must(
        tree,
        &["rev-list", "--first-parent", "--reverse", &range],
    )?);
    let mut with: Vec<usize> = Vec::new();
    // each later hand-in stacked, with the stopping paths it touched; and the paths the change's own revert stops on, the first
    // stop's but the record
    let mut taken: Vec<(String, Vec<String>)> = Vec::new();
    let mut own: Vec<String> = Vec::new();
    loop {
        match stack(tree, tip, &e.change, &later, &with, &e.record_red)? {
            Ok(()) => break,
            Err((at, paths)) => {
                if with.is_empty() {
                    // the repair tree's keep reverts with no red (`one(.., &[])`), the record put back as the tip has it, so a
                    // record file the red was placed on is never unmerged there (477 T23)
                    own = paths.iter().filter(|p| !of_record(p)).cloned().collect();
                }
                if let Some(i) = stops(tree, &later, &with, at, &paths)? {
                    let mine = touched(tree, &later[i])?;
                    let hit = paths.iter().filter(|p| mine.contains(p)).cloned();
                    taken.push((later[i].clone(), hit.collect()));
                    with.push(i);
                    continue;
                }
                back_to(tree, tip)?;
                let whose = at.map_or_else(|| short(&e.change), |i| short(&later[i]));
                let why = paths
                    .iter()
                    .map(|p| {
                        format!(
                            "{p} (the revert of {whose} stops; no later hand-in to revert with it)"
                        )
                    })
                    .collect();
                return Ok(Err(Unmade::Cannot((own, why))));
            }
        }
    }
    kept(tree, tip, &e.record_red)?;
    if git(tree, &["diff", "--cached", "--quiet", tip])?.0 == 0 {
        back_to(tree, tip)?;
        // A CHANGE WITH CODE WHOSE REVERT STAGES NOTHING IS ALREADY OUT (477 T467): an earlier ejection reverted it - settled
        if touched(tree, &e.change)?.iter().any(|p| !of_record(p)) {
            return Ok(Err(Unmade::Settled(reverted_by(tree, tip, &e.change)?)));
        }
        return Err(format!(
            "{} changes nothing outside the record - nothing to revert",
            short(&e.change)
        ));
    }
    let other = foreign(tree, tip, &e.change, &taken)?;
    if !other.is_empty() {
        back_to(tree, tip)?;
        return Ok(Err(Unmade::OnTop(other)));
    }
    // the tick of a task ticked after the change taken back with its work (477 T354, [`untick`])
    let undone = untick::untick(tree, tip, e).or_else(|why| back_to(tree, tip).and(Err(why)))?;
    with.sort_unstable();
    let withs: Vec<String> = with.iter().map(|i| later[*i].clone()).collect();
    let named: Vec<String> = withs.iter().map(|s| short(s)).collect();
    let msg = message(e, tip, &named, &undone);
    must(
        tree,
        &["-c", "core.editor=true", "commit", "-q", "-m", &msg],
    )?;
    git(tree, &["revert", "--quit"])?;
    let left = refusals(tree)?;
    if !left.is_empty() || branches::tip(tree, "HEAD^1")?.as_deref() != Some(tip) {
        back_to(tree, tip)?;
        return Err(format!(
            "NOT VERIFIED - the revert of {} on {}: {}",
            short(&e.change),
            short(tip),
            left.join("; ")
        ));
    }
    let to = branches::tip(tree, "HEAD")?.unwrap_or_default();
    Ok(Ok((to, withs, undone)))
}

// The revert commit's message: what it reverts, the record kept, the hand-ins reverted with it (`named`, short) and the ticks taken
// back (`undone`).
fn message(e: &Ejection, tip: &str, named: &[String], undone: &Untick) -> String {
    let mut msg = format!(
        "eject: revert {} {} ({}) of snapshot {} - {}\n\nThe record (specs/, {LEDGER}) kept as {} has it",
        e.feature,
        e.tasks.join(" "),
        short(&e.change),
        short(&e.snapshot),
        e.why,
        short(tip)
    );
    if !e.record_red.is_empty() {
        let _ = write!(msg, ", but {}, reverted", e.record_red.join(", "));
    }
    if !named.is_empty() {
        let _ = write!(
            msg,
            ".\nReverted with it, to be carried back: {}",
            named.join(", ")
        );
    }
    if !undone.tasks.is_empty() {
        let (tasks, ticks) = (undone.tasks.join(" "), undone.ticks.join(" "));
        let _ = write!(
            msg,
            ".\n{tasks} unticked, its tick {ticks} taken back with the work (477 T354)"
        );
        if !undone.reopened.is_empty() {
            let _ = write!(
                msg,
                "; the arbiter fix it settled reopened: {}",
                undone.reopened.join(", ")
            );
        }
    }
    msg.push_str(".\n");
    msg
}

// The hand-in refs naming `sha`: its done refs and its task branches (463 T154, `task_refs`).
fn done_refs(tree: &Path, sha: &str) -> Result<Vec<String>, String> {
    Ok(lines(&must(
        tree,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "--points-at",
            sha,
            DONE_REFS,
            TASK_BRANCHES,
        ],
    )?))
}

// `sha`'s feature and tasks: its owner's, else its hand-in refs' tasks (a task branch names each of its own).
fn owner(tree: &Path, e: &Ejection, sha: &str) -> Result<(String, Vec<String>), String> {
    if let Some(o) = e.owners.iter().find(|o| o.commit == sha) {
        return Ok((o.feature.clone(), o.tasks.clone()));
    }
    let tasks = done_refs(tree, sha)?
        .iter()
        .map(String::as_str)
        .flat_map(task_refs::names)
        .filter_map(|n| n.rsplit_once('-').map(|(_, t)| t.to_owned()))
        .collect();
    Ok((String::new(), tasks))
}

// The commit `e`'s branch names, or that it names none.
fn branch_tip(tree: &Path, e: &Ejection) -> Result<String, String> {
    branches::tip(tree, &e.branch)?.ok_or_else(|| format!("{} names no commit", e.branch))
}

// What a carry back's apply came to: verified (none), the paths that stop it (a conflict, or an end that did not verify), or why it
// was refused. Its own function so the end that does not verify is asked by its answer handed in: no `-n` pick in a scratch
// repository reaches it (as `hand_in::integrate::of`).
fn stopped(applied: Applied) -> Result<Option<Vec<String>>, String> {
    match applied {
        Applied::Verified { .. } => Ok(None),
        Applied::Conflict(stops) => Ok(Some(stops)),
        Applied::NotVerified { fails, .. } => Ok(Some(fails)),
        Applied::Refused(why) => Err(why),
    }
}

// One change reverted with the failing one carried back onto the branch's tip (the module's doc).
fn carried_back(
    tree: &Path,
    common: &Path,
    now: &str,
    e: &Ejection,
    sha: &str,
    repair: &str,
) -> Result<Back, String> {
    for _ in 0..TAKE_TRIES {
        let tip = branch_tip(tree, e)?;
        back_to(tree, &tip)?;
        let stops = match stopped(apply(tree, sha, false)?) {
            Ok(None) => {
                must(tree, &["-c", "core.editor=true", "commit", "-q", "-C", sha])?;
                let moved_to = branches::tip(tree, "HEAD")?.unwrap_or_default();
                between();
                match branches::advance(tree, &e.branch, &moved_to, &tip)? {
                    Swap::Moved => {
                        for name in done_refs(tree, sha)? {
                            must(tree, &["update-ref", &name, &moved_to, sha])?;
                        }
                        return Ok(Back::Carried {
                            old: sha.to_owned(),
                            new: moved_to,
                        });
                    }
                    Swap::Lost(_) => continue,
                }
            }
            Ok(Some(stops)) => stops,
            Err(why) => {
                back_to(tree, &tip)?;
                return Err(format!(
                    "the carry back of {} was refused: {why}",
                    short(sha)
                ));
            }
        };
        back_to(tree, &tip)?;
        let (feature, tasks) = owner(tree, e, sha)?;
        let r = write::file(
            common,
            now,
            &write::Entry {
                feature,
                tasks,
                kind: INTEGRATE.to_owned(),
                ejected: vec![sha.to_owned()],
                batch: e.batch.clone(),
                why: "with".to_owned(),
                units: stops.clone(),
                attempt: format!(
                    "reverted with {} (repair {repair}) and carried back onto {} {}, it stops - it rests on that change's lines",
                    short(&e.change),
                    e.branch,
                    short(&tip)
                ),
            },
        )?;
        write::append(
            common,
            now,
            "eject",
            &json!({"batch": e.batch, "change": sha, "repair": r, "why": "with", "with": repair}),
        )?;
        return Ok(Back::With {
            old: sha.to_owned(),
            repair: r,
            stops,
        });
    }
    Err(format!(
        "the swap of {} was lost {TAKE_TRIES} times running while {} was carried back",
        e.branch,
        short(sha)
    ))
}

// The revert that could not be made, filed (D21 step 5): its units the paths its repair's tree holds unmerged (`unmerged`, which
// the brief lists as in conflict, 477 T20), its attempt each stopping path with why.
fn cannot(
    common: &Path,
    now: &str,
    e: &Ejection,
    (unmerged, stops): Cannot,
) -> Result<Ejected, String> {
    let repair = write::file(
        common,
        now,
        &write::Entry {
            feature: e.feature.clone(),
            tasks: e.tasks.clone(),
            kind: INTEGRATE.to_owned(),
            ejected: vec![e.change.clone()],
            batch: e.batch.clone(),
            why: "revert".to_owned(),
            units: unmerged,
            attempt: format!(
                "git revert --no-commit of {} on {}, newest first with the later hand-ins it stops on: {}",
                short(&e.change),
                e.branch,
                stop_list(common, e, &stops)?
            ),
        },
    )?;
    write::append(
        common,
        now,
        "eject",
        &json!({"batch": e.batch, "change": e.change, "repair": repair, "why": "revert"}),
    )?;
    Ok(Ejected::Cannot { repair, stops })
}

// A revert whose stack would reach past its change's own files, filed as a fix on top (477 T587): nothing reverted, ONE `integrate`
// entry `why` [`WHY_ON_TOP`] - its units the red's, its attempt the red's output and the files the revert would have touched - handed
// out at `staging`'s tip as develop's own red is; its `eject` line ejects nothing (`why` `revert`, as [`cannot`]'s). WHY: after 477
// T580's comment sweep the stacked revert of r554 (485 T76) would have touched 2,917 files, and check-2824/2825 on 485 T82 stood
// stuck the same way (ask:tier-485-T82-stuck).
fn on_top(
    common: &Path,
    now: &str,
    e: &Ejection,
    (cause, why, stops): (&str, &str, Vec<String>),
) -> Result<Ejected, String> {
    // a change the tripwire HOLDS (461 T180) is held for the round arbiter here too, nothing reverted and no repair filed (477 T644)
    if let Some(trigger) = &e.hold {
        write::append(
            common,
            now,
            "eject",
            &json!({"batch": e.batch, "change": e.change, "repair": null, "why": e.why, "arbiter": trigger,
                    "attempt": e.attempt}),
        )?;
        return Ok(Ejected::Held {
            revert: String::new(),
            trigger: trigger.clone(),
            with: Vec::new(),
        });
    }
    let repair = write::file(
        common,
        now,
        &write::Entry {
            feature: e.feature.clone(),
            tasks: e.tasks.clone(),
            kind: INTEGRATE.to_owned(),
            ejected: vec![e.change.clone()],
            batch: e.batch.clone(),
            why: WHY_ON_TOP.to_owned(),
            units: e.units.clone(),
            attempt: format!(
                "{} ({} red); nothing reverted: fix the red on top of {} - {cause}: {}",
                e.attempt,
                e.why,
                e.branch,
                stop_list(common, e, &stops)?
            ),
        },
    )?;
    write::append(
        common,
        now,
        "eject",
        &json!({"batch": e.batch, "change": e.change, "repair": repair, "why": why}),
    )?;
    Ok(Ejected::Cannot { repair, stops })
}

// The stops an entry's attempt names before "(+k more, every one in <file>)" (a GUESS knob: one stop with its why runs to some 250
// characters, and the brief's block keeps under the prefix guard's 2,000).
// PROCESS: GUESS
const STOPS_NAMED: usize = 2;

// A revert's stops as its entry's attempt names them (477 T187; the round arbiter's ruling ask:r376-t24-unrevertable): every one
// where [`STOPS_NAMED`] or fewer, else the first of them, how many more and the file in the lane's directory that holds them all,
// one a line (`l7r-lane/reverts/<batch>-<change>.txt`). WHY: lane-325's revert of 484 T24 stopped on 229 paths, its attempt ran to
// 60,143 characters, and the brief of its repair r376 printed a 60,449-character REPAIR line that no dispatch could carry. The
// lane's own line of the revert says them so too (477 T586: check-2820's named every one, 876,457 bytes).
//
// # Errors
//
// The file of them all that cannot be written.
pub fn stop_list(common: &Path, e: &Ejection, stops: &[String]) -> Result<String, String> {
    if stops.len() <= STOPS_NAMED {
        return Ok(stops.join("; "));
    }
    let dir = common.join("l7r-lane/reverts");
    let file = dir.join(format!("{}-{}.txt", e.batch, short(&e.change)));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, stops.join("\n") + "\n"))
        .map_err(|why| format!("{} could not be written: {why}", file.display()))?;
    Ok(format!(
        "{} (+{} more, every one in {})",
        stops[..STOPS_NAMED].join("; "),
        stops.len() - STOPS_NAMED,
        file.display()
    ))
}

// `e`'s change ejected from its branch by a revert, in the clean tool-owned tree `tree`, at `now` (the module's doc). The tree is
// left detached at the branch's tip.
//
// # Errors
//
// A tree that is not clean, a branch that names nothing, a change not on its chain or holding nothing outside the record (one with code already reverted is
// [`Ejected::Settled`]), a revert
// whose end did not verify, the swap lost [`TAKE_TRIES`] times, or the log or the repairs' file unwritable - each a line saying
// which.
pub fn eject(tree: &Path, now: &str, e: &Ejection) -> Result<Ejected, String> {
    // the git common directory by the layout resolver, from the files (463 T047): the tree's `.git` is a FILE in every worktree
    let common = l7r_shared::layout::common_dir(tree)
        .ok_or_else(|| format!("{} is no git tree", tree.display()))?;
    let stops = refusals(tree)?;
    let dirty = git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1;
    if !stops.is_empty() || !dirty.trim().is_empty() {
        return Err(format!(
            "{} is not clean - a change is reverted only in a clean tool-owned tree: {}",
            tree.display(),
            [stops, lines(&dirty)].concat().join("; ")
        ));
    }
    // the change leaves its batch all the same, so its `eject` line keeps the red's `why`, a pin of the tripwire (461 T18)
    if let Some((cause, stops)) = develop_holds(tree, e)? {
        return on_top(&common, now, e, (cause, &e.why, stops));
    }
    let mut old = branch_tip(tree, e)?;
    let mut tries = 0;
    let (revert, withs, undone) = loop {
        if tries == TAKE_TRIES {
            back_to(tree, &old)?;
            return Err(format!(
                "the swap of {} was lost {TAKE_TRIES} times running - {} not reverted, the branch stands at {}",
                e.branch,
                short(&e.change),
                short(&old)
            ));
        }
        tries += 1;
        let (to, withs, undone) = match made(tree, e, &old)? {
            Ok(made) => made,
            Err(Unmade::Cannot(no)) => return cannot(&common, now, e, no),
            Err(Unmade::OnTop(stops)) => {
                let cause = format!(
                    "a revert of {} reaches past its own files",
                    short(&e.change)
                );
                return on_top(&common, now, e, (&cause, "revert", stops));
            }
            Err(Unmade::Settled(revert)) => return Ok(Ejected::Settled { revert }),
        };
        between();
        match branches::advance(tree, &e.branch, &to, &old)? {
            Swap::Moved => break (to, withs, undone),
            Swap::Lost(now_at) => old = now_at,
        }
    };
    write::append(
        &common,
        now,
        "revert",
        &json!({"branch": e.branch, "reverted": e.change, "to": revert, "snapshot": e.snapshot, "with": withs}),
    )?;
    // the tasks the tip held ticked, unticked here or not: the repair stays open against a tick main may still hold (477 T264)
    let ticked = ticked_at(tree, &format!("{revert}^1"), e).join(" ");
    let (unticked, reopened) = (undone.tasks.join(" "), undone.reopened);
    if let Some(trigger) = &e.hold {
        write::append(
            &common,
            now,
            "eject",
            &json!({"batch": e.batch, "change": e.change, "repair": null, "why": e.why, "arbiter": trigger,
                    "attempt": e.attempt, "revert": revert, "ticked": ticked, "unticked": unticked, "reopened": reopened}),
        )?;
        let with = withs
            .iter()
            .map(|sha| carried_back(tree, &common, now, e, sha, trigger))
            .collect::<Result<_, _>>()?;
        let tip = branches::tip(tree, &e.branch)?.unwrap_or_default();
        back_to(tree, &tip)?;
        return Ok(Ejected::Held {
            revert,
            trigger: trigger.clone(),
            with,
        });
    }
    let repair = match &e.repair {
        Some(id) => id.clone(),
        None => write::file_with(
            &common,
            now,
            &write::Entry {
                feature: e.feature.clone(),
                tasks: e.tasks.clone(),
                kind: "fix".to_owned(),
                ejected: vec![e.change.clone()],
                batch: e.batch.clone(),
                why: e.why.clone(),
                units: e.units.clone(),
                attempt: e.attempt.clone(),
            },
            &[("ticked", ticked.as_str())][..usize::from(!ticked.is_empty())],
        )?,
    };
    write::append(
        &common,
        now,
        "eject",
        &json!({"batch": e.batch, "change": e.change, "repair": repair, "why": e.why, "revert": revert, "ticked": ticked,
                "unticked": unticked, "reopened": reopened}),
    )?;
    let mut with = Vec::new();
    for sha in &withs {
        with.push(carried_back(tree, &common, now, e, sha, &repair)?);
    }
    let tip = branches::tip(tree, &e.branch)?.unwrap_or_default();
    back_to(tree, &tip)?;
    Ok(Ejected::Reverted {
        revert,
        repair,
        with,
    })
}

// The tasks of `e` whose boxes the record of `rev` (the tip the revert was made on) holds ticked (477 T264): a box ticks
// at its promotion onto develop (477 T198), so an eject after it leaves the tick standing over reverted work - named on the `eject`
// line and its repair entry's `ticked`, which `l7r_shared`'s repair queue reads as no answer (477 T241, ticked at 9c4bc70f34,
// reverted by 026e6863aa with nothing open).
fn ticked_at(tree: &Path, rev: &str, e: &Ejection) -> Vec<String> {
    let mut texts = l7r_shared::speckit::tasks::TextsAt::new(tree, rev);
    e.tasks
        .iter()
        .filter(|t| {
            let (key, id) = t.split_once(':').unwrap_or((&e.feature, t));
            l7r_shared::speckit::tasks::archived(texts.get(key), id)
        })
        .cloned()
        .collect()
}

// The test seam between a commit and its swap: a second writer moving the branch first.
#[cfg(test)]
thread_local! {
    static BETWEEN: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn between() {
    let seam = BETWEEN.with(|b| b.borrow_mut().take());
    if let Some(seam) = seam {
        seam();
        BETWEEN.with(|b| *b.borrow_mut() = Some(seam));
    }
}

#[cfg(not(test))]
fn between() {}

mod develop;
mod untick;

#[cfg(test)]
mod tests;
