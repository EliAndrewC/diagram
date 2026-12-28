// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.unverified_moves_nothing
// Ejection by a revert. A change ejected from a shared branch (`staging`, `develop` or a batch's candidate ref) is taken out by a
// revert commit on that branch's tip, and the branch moves forward onto it by a swap ([`branches::advance`]). No branch is
// rewritten.
//
// How the revert is made:
//
// - `git revert --no-commit` of the failing change runs in a clean tool-owned tree detached at the tip. Then the record, which is
//   everything under `specs/` and the review ledger's month files, is put back as the tip has it ([`kept`]): the revert takes back
//   the code and not the record of what was done. The exception is a record file that a first-pass red was placed on
//   ([`Ejection::record_red`]), which is reverted with the code.
// - The decisions' `refs.json` lists are written again as the kept record leaves them ([`lists`]), in the same commit: a ledger file that
//   stays may name a decision whose list the revert took back.
// - A revert may stop on a path that a later hand-in of the chain also changed. That hand-in is then reverted with it, the newest one
//   that touches a stopping path first ([`stops`]), one at a time until the reverts apply. A merge that took main is never reverted
//   with it.
// - An unmerged Rust file that merges clean once the doc comments of its three sides are read as plain `//` ones is merged so
//   ([`form_merged`]), and the revert goes on.
// - One commit moves the branch. It names the tasks, the snapshot and each change reverted with the failing one. Where the swap is
//   lost to another writer, the revert is built again on the new tip, at most [`TAKE_TRIES`] times.
// - Each change reverted with the failing one is then carried back onto the new tip by the carry's no-commit form
//   ([`carry::apply`]), oldest first. Where it applies clean it is committed under its own message, and its hand-in refs move to the
//   new commit. Where it stops it truly rests on the failing change's lines, and it is ejected `why` `with` under the failing
//   change's own repair. That repair's changes are then the failing one and each of these, in their order. Were each given an entry of
//   its own, the first repair would start without the changes that belong to it, and the others with nothing to build on.
//
// When nothing is reverted:
//
// - A revert that would touch a file the failing change never changed ([`foreign`]) is not made, because ejecting one small change
//   could take out the work of many later hand-ins. One `integrate` entry `why` `on-top` is filed instead ([`on_top`]): its repair
//   fixes the red on top of the branch, in a tree at `staging`'s tip.
// - A change that `develop` holds ([`develop_holds`]) is not reverted on any other branch, so that no snapshot of `staging` reverts
//   what `develop` holds. It gets an `on-top` entry in the same way.
// - A revert that stops where no later hand-in explains it cannot be made. The tree goes back to the tip and the branch stays. One
//   `integrate` entry `why` `revert` is filed. Its units are the paths that the change's own revert leaves unmerged, since its
//   repair's tree reverts that change alone; its `attempt` gives the stopping paths with why, as [`stop_list`] words them.
// - A change with code outside the record whose revert stages nothing was taken out by an earlier ejection. It is settled
//   ([`Ejected::Settled`]) and is no error: nothing is reverted, filed or logged.
//
// What is filed and logged for a revert that was made:
//
// - One `revert` line comes first. It names the change under `reverted`, so that the `eject` line stays the last one that names it as
//   its `change`. The failing change's repair, a `fix` entry with the caller's `why`, is filed before its `eject` line. An `eject`
//   line with that `why` is a pin that the tripwire counts (`rust/gate/crates/lane_base/src/tripwire.rs`).
// - Where the caller names an entry already filed ([`Ejection::repair`]), the change is ejected under that one, so that one repair
//   names every change ejected for the same red.
// - Where the caller's tripwire holds the change ([`Ejection::hold`]), no repair is filed. The `eject` line has a null `repair` and
//   the trigger that the round arbiter is owed (`arbiter`). The line of each change that could not be carried back is written the same
//   way, and the caller holds those with the failing one ([`resting`]), so that the one repair the ruling files names them all.
//   A held change that is not reverted, for either reason above, has no `revert` on its line and the mark `on_top` ([`held_unreverted`]).
// - Tasks that the tip holds ticked are named as `ticked` on the `eject` line and in the new repair entry ([`ticked_at`]). The repair
//   queue takes a repair whose tasks are ticked as answered, unless the entry names them so.
// - Where the tick is in the change or came after it, the revert commit also takes it back ([`untick`]) and reopens the arbiter fix
//   that the tick settled. The `eject` line names these as `unticked` and `reopened`.
//
// The hand-in refs of the failing change are left for its repair to supersede.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_task_base::held::REFS as DONE_REFS;
use l7r_lane::lane_log::write;
use l7r_lane::repair_type::{INTEGRATE, ON_TOP, WHY_ON_TOP};
use l7r_lane_facts::ref_names::TASK_BRANCHES;
use serde_json::{json, Value};

use super::branches::{self, short, Swap};
use super::carry::apply::{apply, Applied};
use super::carry::ledger::NO_UNION;
use super::carry::refs_ident;
use super::take_main::{AGAIN, TAKE_TRIES};
use super::unfinished::{git, lines, refusals};
use develop::develop_holds;
use lists::lists;
use put_back::put_back;
use recorded::recorded;
use untick::Untick;

// The review ledger's folder of month files, the one part of the record outside `specs/`.
pub const LEDGER: &str = l7r_records::ledger::folder::DIR;

// Whether `path` is of the record: under `specs/`, or in the review ledger.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.record_stays
#[must_use]
pub fn of_record(path: &str) -> bool {
    path.starts_with("specs/") || l7r_records::ledger::folder::is_ledger(path)
}

// One ejection to make.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ejection {
    // The ref that is reverted on: `refs/heads/staging`, `refs/heads/develop` or a batch's candidate.
    pub branch: String,
    // The failing change: a commit of the branch's first-parent chain.
    pub change: String,
    // Its feature's spec directory and its tasks.
    pub feature: String,
    pub tasks: Vec<String>,
    // The snapshot or batch candidate that the red was found on, and the batch that the entries name.
    pub snapshot: String,
    pub batch: String,
    // The repair's `why` (`red`, `inferred` and so on), its units and its attempt file.
    pub why: String,
    pub units: Vec<String>,
    pub attempt: String,
    // The record's files that a first-pass red was placed on. They are reverted with the code and not put back.
    pub record_red: Vec<String>,
    // The trigger that the round arbiter is owed, where the tripwire holds the change. The change is reverted all the same, or stands
    // where nothing can be reverted ([`held_unreverted`]). No repair is filed, and its `eject` line names this trigger.
    pub hold: Option<String>,
    // An entry the caller has filed already. An ejection that reverts the change is made under it and files no other, so that one repair
    // names every change ejected for one red. A revert that is not made files an `integrate` entry of its own.
    pub repair: Option<String>,
}

// A change that was reverted with the failing one, and what carrying it back came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    // On the branch again as `new`, with its hand-in refs moved there.
    Carried { old: String, new: String },
    // Its carry stopped on `stops`: it is ejected `why` `with`, under the failing change's repair.
    With { old: String, stops: Vec<String> },
}

// The changes of `with` that could not be carried back, in their order. They are laid back together with the failing change.
#[must_use]
pub fn resting(with: &[Back]) -> Vec<String> {
    with.iter()
        .filter_map(|b| match b {
            Back::With { old, .. } => Some(old.clone()),
            Back::Carried { .. } => None,
        })
        .collect()
}

// What the ejection came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ejected {
    // The branch moved to the commit `revert`. `repair` is the id of the entry that the failing change is ejected under, and `with` is
    // each change reverted with it.
    Reverted {
        revert: String,
        repair: String,
        with: Vec<Back>,
    },
    // Nothing was reverted and the branch did not move. An `integrate` entry `repair` is filed for `stops`.
    Cannot {
        repair: String,
        stops: Vec<String>,
    },
    // The change is held for the round arbiter's `trigger` ([`Ejection::hold`]), and no repair is filed. The branch moved to `revert`,
    // with each change of `with` reverted too. `revert` and `with` are empty where the hold met a fix on top ([`on_top`]) or a revert
    // that cannot be made ([`cannot`]), since nothing is then reverted.
    Held {
        revert: String,
        trigger: String,
        with: Vec<Back>,
    },
    // The change's code was already out of the branch, so nothing is reverted, filed or logged. `revert` is the newest first-parent
    // commit after the change whose message names it, or None where no message does.
    Settled {
        revert: Option<String>,
    },
}

// Runs a git call that must succeed, and returns its output.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!("git {} failed: {}", args.join(" "), out.trim()));
    }
    Ok(out)
}

// Puts the tree back at `tip`, with nothing left of a revert or a pick.
fn back_to(tree: &Path, tip: &str) -> Result<(), String> {
    git(tree, &["revert", "--quit"])?;
    must(tree, &["reset", "-q", "--hard"])?;
    must(tree, &["checkout", "-q", "--detach", tip])?;
    Ok(())
}

// The paths `sha` changes against its first parent. A rename counts as both its paths, as it does where [`foreign`] reads the staged
// revert. With rename detection a renamed file's old path would be missing here, and [`foreign`] would blame the failing change for
// a path that the revert of the renaming hand-in brings back.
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

// The moves of a record file that the staged revert makes against `tip`: each the file's path at `tip` and the path the revert brings
// it back to, at least one of the two in the record. Rename detection is asked for by name, so that a user's `diff.renames` setting
// changes nothing.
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

// Puts the record back as `tip` has it, except the files that a first-pass red was placed on (`red`). A record file that the change
// moved is of the record at both its paths, even where one is outside it: with only one of the two put back, the file could end at
// neither. A revert that would still leave it at neither path, because a red was placed on one of them alone, is refused, and the
// tree goes back to `tip`.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.record_stays
pub fn kept(tree: &Path, tip: &str, red: &[String]) -> Result<(), String> {
    let moved = moves(tree, tip)?;
    let record = |p: &str| of_record(p) || moved.iter().any(|(a, b)| a == p || b == p);
    let staged = ["diff", "--cached", "--name-only", "--no-renames", tip];
    let mut back = lines(&must(tree, &staged)?);
    back.retain(|p| record(p) && !red.contains(p));
    put_back(tree, tip, &back)?;
    if moved.is_empty() {
        return Ok(());
    }
    // one listing for them all: a move of a whole folder is of a thousand files
    let stand: HashSet<String> = lines(&must(tree, &["ls-files"])?).into_iter().collect();
    for (at, back) in &moved {
        if !stand.contains(at) && !stand.contains(back) {
            back_to(tree, tip)?;
            return Err(format!(
                "the revert would leave the record file {at} (moved from {back}) at neither path - a moved record file is the record \
                 at both (477 T168): name both paths among the red's record files, or neither"
            ));
        }
    }
    Ok(())
}

// Merges the unmerged Rust file `path` again with its three sides in the one comment form, each `///` and `//!` read as `//`
// (`l7r_gate_comments::comment_form::plain`). Where that merges clean, the result is written and staged. Without this, the revert of a
// change written in the old form stops on each file whose doc lines were rewritten since beside the change's own lines, and to revert
// the commit that rewrote them would touch thousands of files. False, the file still unmerged, where it is no Rust file, where a side
// lacks it, or where the conflict stands in the one form too.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired
fn form_merged(tree: &Path, path: &str) -> Result<bool, String> {
    if std::path::Path::new(path)
        .extension()
        .is_none_or(|e| e != "rs")
    {
        return Ok(false);
    }
    let scratch = l7r_os::tempdir::TempDir::new("l7r-eject-form");
    let mut sides = Vec::new();
    for (stage, name) in [(2, "ours"), (1, "base"), (3, "theirs")] {
        let (rc, text) = git(tree, &["show", &format!(":{stage}:{path}")])?;
        if rc != 0 {
            return Ok(false);
        }
        untick::put(
            scratch.path(),
            name,
            &l7r_gate_comments::comment_form::plain(&text, &|_| true),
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

// Makes one revert of the stack. Its conflicts in the record are taken as the tip has them, except in the files of `red`. The inner
// error is the paths it stops on.
pub fn one(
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
    let (back, others): (Vec<_>, Vec<_>) = unmerged
        .into_iter()
        .partition(|p| of_record(p) && !red.contains(p));
    put_back(tree, tip, &back)?;
    let mut stops = Vec::new();
    for path in others {
        if !form_merged(tree, &path)? {
            stops.push(path);
        }
    }
    Ok(if stops.is_empty() { Ok(()) } else { Err(stops) })
}

// Where a stack of reverts stopped: the index of the later hand-in whose revert it was, None for the failing change's, and the paths.
type Stop = (Option<usize>, Vec<String>);

// A revert that cannot be made: the paths that the change's own revert leaves unmerged, as they stand in its repair's tree, which
// reverts that change alone; and each stopping path with why it stops.
type Cannot = (Vec<String>, Vec<String>);

// Why a revert was not made.
enum Unmade {
    Cannot(Cannot),
    // Its revert would reach past the change's own files, each named by [`foreign`]. The red is fixed on top and nothing reverted.
    OnTop(Vec<String>),
    Settled(Option<String>),
}

// The revert commit, the changes reverted with the failing one (oldest first) and the ticks taken back, or why it was not made.
type Made = Result<(String, Vec<String>, Untick), Unmade>;

// Makes the reverts of `change` and of `with` (indexes into `later`) uncommitted on `tip`, newest first. The inner error is the one
// that stopped.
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

// The newest later hand-in that changed one of the stopping `paths`, is not yet in `with` and is newer than the one whose revert
// stopped (`at`, None for the failing change). A merge is never chosen.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back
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

// The paths that the revert staged on `tip` and that `change` itself never changed, each with why it stops. An eject's revert touches
// only its change's own files. Without this check, a revert that takes later hand-ins with it can take back the work of many of them.
// So a later hand-in may be reverted with the change only where every file it changes outside the record is one of the change's own;
// the record has been put back before this is asked.
//
// Each path is named with the stacked revert that brings it and the paths that one was stacked for (`taken` holds both), so that the
// repair is not told that the change's own revert touches it.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead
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
    let mut stacked = Vec::new();
    for (sha, stopped) in taken {
        stacked.push((sha, stopped, touched(tree, sha)?));
    }
    let mut out = Vec::new();
    for p in names(&["--cached", tip])? {
        // a list is written from the tree as it stands ([`lists`]), and is no hand-in's own work
        if own.contains(&p) || refs_ident(&p).is_some() {
            continue;
        }
        let mut whose = Vec::new();
        for (sha, stopped, theirs) in &stacked {
            if theirs.contains(&p) {
                whose.push(format!(
                    "of {} - stacked where a revert stopped on {} -",
                    short(sha),
                    stopped.join(", ")
                ));
            }
        }
        // a path that no stacked revert touches is laid to the change's own revert
        let whose = if whose.is_empty() {
            format!("of {by}")
        } else {
            whose.join(" and the revert ")
        };
        out.push(format!("{p} (the revert {whose} would touch it, a file {by} never changed - an eject reverts only its change's own files)"));
    }
    Ok(out)
}

// The revert that took `change` out of `tip`'s chain: the newest first-parent commit after it whose message names it, an eject's
// (`eject: revert <feature> <tasks> (<short>)`) or git's own (`This reverts commit <sha>.`). None where no message does.
fn reverted_by(tree: &Path, tip: &str, change: &str) -> Result<Option<String>, String> {
    let range = format!("{change}..{tip}");
    let grep = format!("--grep={}", short(change));
    let out = must(
        tree,
        &["log", "--first-parent", "-F", &grep, "--format=%H", &range],
    )?;
    Ok(lines(&out).into_iter().next())
}

// Why the revert of `change` staged nothing, with the tree put back at `tip`: a change with code was taken out by an earlier ejection, and
// one of the record and the generated lists alone is the error.
fn emptied(tree: &Path, tip: &str, change: &str) -> Result<Unmade, String> {
    back_to(tree, tip)?;
    let code = |p: &String| !of_record(p) && refs_ident(p).is_none();
    if touched(tree, change)?.iter().any(code) {
        return Ok(Unmade::Settled(reverted_by(tree, tip, change)?));
    }
    Err(format!(
        "{} changes nothing outside the record - nothing to revert",
        short(change)
    ))
}

// Makes the revert and commits it on `tip`, or says why it was not made, with the tree back at `tip`.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert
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
    // `taken` is each later hand-in stacked, with the stopping paths it touched. `own` is the paths outside the record that the
    // change's own revert stops on, which are those of the first stop.
    let mut taken: Vec<(String, Vec<String>)> = Vec::new();
    let mut own: Vec<String> = Vec::new();
    loop {
        match stack(tree, tip, &e.change, &later, &with, &e.record_red)? {
            Ok(()) => break,
            Err((at, paths)) => {
                if with.is_empty() {
                    // The repair's tree makes the revert with no red file named, and so has every record file put back as the
                    // tip has it. A record file is therefore never unmerged there, even one the red was placed on.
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
    lists(tree, tip)?;
    if git(tree, &["diff", "--cached", "--quiet", tip])?.0 == 0 {
        return emptied(tree, tip, &e.change).map(Err);
    }
    let other = foreign(tree, tip, &e.change, &taken)?;
    if !other.is_empty() {
        back_to(tree, tip)?;
        return Ok(Err(Unmade::OnTop(other)));
    }
    // a tick made in the change or after it is taken back with the work
    let undone = untick::untick(tree, tip, e).or_else(|why| back_to(tree, tip).and(Err(why)))?;
    // the tick's files moved back may be named by a decision
    lists(tree, tip)?;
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
            "NOT VERIFIED - the revert of {} on {}: {}{AGAIN}",
            short(&e.change),
            short(tip),
            left.join("; ")
        ));
    }
    let to = branches::tip(tree, "HEAD")?.unwrap_or_default();
    Ok(Ok((to, withs, undone)))
}

// The message of the revert commit: what it reverts, that the record is kept, the hand-ins reverted with it (`named`) and the ticks
// taken back (`undone`).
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

// The refs that keep the hand-in `sha`: its done refs and its task branches.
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

// The commit that `e`'s branch names, or an error where it names none.
fn branch_tip(tree: &Path, e: &Ejection) -> Result<String, String> {
    branches::tip(tree, &e.branch)?.ok_or_else(|| format!("{} names no commit", e.branch))
}

// What the apply of a carry back came to: None where it is verified, else the paths that stop it, by a conflict or by an end that did
// not verify. It is a function of its own so that a test can hand it the end that did not verify, which no pick in a scratch
// repository reaches.
fn stopped(applied: Applied) -> Result<Option<Vec<String>>, String> {
    match applied {
        Applied::Verified { .. } => Ok(None),
        Applied::Conflict(stops) => Ok(Some(stops)),
        Applied::NotVerified { fails, .. } => Ok(Some(fails)),
        Applied::Refused(why) => Err(why),
    }
}

// Carries one change that was reverted with the failing one back onto the branch's tip (see the top of this file). `under` holds the
// keys that its `eject` line shares with the failing change's: the `repair` that lays both back, or a null `repair` and the `arbiter`
// trigger that holds both.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back
fn carried_back(
    tree: &Path,
    common: &Path,
    now: &str,
    e: &Ejection,
    sha: &str,
    under: &Value,
) -> Result<Back, String> {
    for _ in 0..TAKE_TRIES {
        let tip = branch_tip(tree, e)?;
        back_to(tree, &tip)?;
        let stops = match stopped(apply(tree, sha, false)?) {
            Ok(None) => {
                lists(tree, &tip)?;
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
        let mut fields = json!({"batch": e.batch, "change": sha, "why": "with", "with": e.change, "stops": stops});
        for key in ["repair", "arbiter"] {
            if let Some(v) = under.get(key) {
                fields[key] = v.clone();
            }
        }
        write::append(common, now, "eject", &fields)?;
        return Ok(Back::With {
            old: sha.to_owned(),
            stops,
        });
    }
    Err(format!(
        "the swap of {} was lost {TAKE_TRIES} times running while {} was carried back",
        e.branch,
        short(sha)
    ))
}

// Holds a change that is not reverted for the round arbiter's `trigger`: no repair is filed, since the ruling files its one. The `eject`
// line keeps the red's `why`, by which the tripwire counts it, and has the mark [`ON_TOP`] and the red's units, by which the correctness
// tier knows a change that still stands on `staging` (`rust/gate/crates/lane_tier/src/snapshot/unreverted.rs`).
fn held_unreverted(
    common: &Path,
    now: &str,
    e: &Ejection,
    trigger: &str,
) -> Result<Ejected, String> {
    write::append(
        common,
        now,
        "eject",
        &json!({"batch": e.batch, "change": e.change, "repair": null, "why": e.why, "arbiter": trigger,
                "attempt": e.attempt, "units": e.units, ON_TOP: true}),
    )?;
    Ok(Ejected::Held {
        revert: String::new(),
        trigger: trigger.to_owned(),
        with: Vec::new(),
    })
}

// Files the `integrate` entry of a revert that could not be made. Its units are the paths its repair's tree holds unmerged, which the
// repair's brief lists as in conflict. Its attempt is the stopping paths with why, as [`stop_list`] words them.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired
fn cannot(
    common: &Path,
    now: &str,
    e: &Ejection,
    (unmerged, stops): Cannot,
) -> Result<Ejected, String> {
    if let Some(trigger) = &e.hold {
        return held_unreverted(common, now, e, trigger);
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

// Files a red as a fix on top of the branch, with nothing reverted, because of `cause`: the revert would reach past its change's own
// files, or `develop` holds the change. The one `integrate` entry has `why` [`WHY_ON_TOP`], the red's units, and as its attempt the
// red's output with `stops`. Its repair starts at `staging`'s tip. The `eject` line has the `why` that is given, and the mark
// [`ON_TOP`]. A held change's line is [`held_unreverted`]'s.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead
fn on_top(
    common: &Path,
    now: &str,
    e: &Ejection,
    (cause, why, stops): (&str, &str, Vec<String>),
) -> Result<Ejected, String> {
    if let Some(trigger) = &e.hold {
        return held_unreverted(common, now, e, trigger);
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
        &json!({"batch": e.batch, "change": e.change, "repair": repair, "why": why, ON_TOP: true}),
    )?;
    Ok(Ejected::Cannot { repair, stops })
}

// How many stops an entry's attempt names before "(+k more, every one in <file>)". One stop with its why can run to some 250
// characters, and a repair's brief must stay under the 2,000 that the prefix guard allows.
// PROCESS: GUESS
const STOPS_NAMED: usize = 2;

// A revert's stops as its entry's attempt and the lane's own line name them. [`STOPS_NAMED`] or fewer are all given. Of more, the
// first are given, then how many more there are and the file in the lane's directory that holds every one, one a line
// (`l7r-lane/reverts/<batch>-<change>.txt`). A revert can stop on hundreds of paths, and a brief that named them all would be too long
// to dispatch.
//
// # Errors
//
// The file of all the stops cannot be written.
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

// Ejects `e`'s change from its branch by a revert, in the clean tool-owned tree `tree`, at the time `now` (see the top of this file).
// The tree is left detached at a tip of the branch, or as it was where `develop` holds the change.
//
// # Errors
//
// In one line: a tree that is not clean, a branch that names nothing, a change that is not on the branch's chain or changes nothing
// outside the record, a revert that would leave a moved record file at neither of its paths, a revert whose end did not verify, a
// carry back that is refused, a swap lost [`TAKE_TRIES`] times, or a log or repairs' file that cannot be written.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert
pub fn eject(tree: &Path, now: &str, e: &Ejection) -> Result<Ejected, String> {
    // the layout resolver finds the common directory, since the `.git` of a worktree is a file
    let common = l7r_text::layout::common_dir(tree)
        .ok_or_else(|| format!("{} is no git tree", tree.display()))?;
    let done = taken_off(tree, &common, now, e)?;
    if !matches!(done, Ejected::Settled { .. }) {
        deletion_red(tree, &common, now, e)?;
    }
    Ok(done)
}

// The event of the lane's log for an ejected change whose message said its deletion was safe.
pub const DELETION_RED: &str = "deletion-red";

// Counts `e`'s change among the deletions that went red, where a light builder handed it in as one: a [`DELETION_RED`] line, by which
// the rule that takes them untested is judged.
fn deletion_red(tree: &Path, common: &Path, now: &str, e: &Ejection) -> Result<(), String> {
    let message = must(tree, &["log", "-1", "--format=%B", &e.change])?;
    let Some(said) = l7r_gate_comments::comment_form::deletes::reason(&message) else {
        return Ok(());
    };
    let fields = json!({"batch": e.batch, "change": e.change, "feature": e.feature, "tasks": e.tasks, "why": e.why, "said": said});
    write::append(common, now, DELETION_RED, &fields)
}

// [`eject`]'s work, `common` the tree's common git directory.
fn taken_off(tree: &Path, common: &Path, now: &str, e: &Ejection) -> Result<Ejected, String> {
    let stops = refusals(tree)?;
    let dirty = git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1;
    if !stops.is_empty() || !dirty.trim().is_empty() {
        return Err(format!(
            "{} is not clean - a change is reverted only in a clean tool-owned tree: {}",
            tree.display(),
            [stops, lines(&dirty)].concat().join("; ")
        ));
    }
    // the change leaves its batch all the same, so its `eject` line keeps the red's `why`, by which the tripwire counts it
    if let Some((cause, stops)) = develop_holds(tree, e)? {
        return on_top(common, now, e, (cause, &e.why, stops));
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
            Err(Unmade::Cannot(no)) => return cannot(common, now, e, no),
            Err(Unmade::OnTop(stops)) => {
                let cause = format!(
                    "a revert of {} reaches past its own files",
                    short(&e.change)
                );
                return on_top(common, now, e, (&cause, "revert", stops));
            }
            Err(Unmade::Settled(revert)) => return Ok(Ejected::Settled { revert }),
        };
        between();
        match branches::advance(tree, &e.branch, &to, &old)? {
            Swap::Moved => break (to, withs, undone),
            Swap::Lost(now_at) => old = now_at,
        }
    };
    recorded(tree, common, now, e, revert, &withs, undone)
}

// The tasks of `e` whose boxes the record at `rev`, the tip that the revert was made on, holds ticked. Their ticks would stand over
// reverted work, so the `eject` line and the repair entry name them as `ticked`, by which the repair queue knows not to take those
// ticks for an answer to the repair.
fn ticked_at(tree: &Path, rev: &str, e: &Ejection) -> Vec<String> {
    let mut texts = l7r_records::features::tasks::TextsAt::new(tree, rev);
    e.tasks
        .iter()
        .filter(|t| {
            let (key, id) = task_now(&mut texts, &e.feature, t);
            l7r_records::features::tasks::archived(texts.get(&key), &id)
        })
        .cloned()
        .collect()
}

// A test's way in between a commit and its swap, to have a second writer move the branch first.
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
mod lists;
mod put_back;
mod recorded;
mod untick;

#[cfg(test)]
mod tests;

// The feature key and id that `task` has now, `task` being an id of `feature` or `<key>:<id>` of another: where the task map at the
// rev of `texts` moved it, its new place, else as it is written.
pub(super) fn task_now(
    texts: &mut l7r_records::features::tasks::TextsAt,
    feature: &str,
    task: &str,
) -> (String, String) {
    let (key, id) = l7r_text::names::own(feature, task);
    l7r_records::features::moved::moved_in(&texts.moves(), key, id)
        .unwrap_or_else(|| (key.to_owned(), id.to_owned()))
}
