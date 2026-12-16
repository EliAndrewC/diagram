// A RED AT THE DEVELOP-TO-MAIN TIER UNDER A SNAPSHOT (feature 464 T02; FR-012 "A red", FR-004; 461 plan D22's reds, D21 steps 2 to
// 5), in place of T01's stops: what the snapshot batch's run ([`super::run`]) does with an attempt that is not green.
//
// - A RED ONLY IN WHAT ONE PASS FIXES (coverage, lint, format) goes to T120's ONE fix-up builder, unchanged (`fixup::owed`): the
//   candidate's ref is the batch's ref, so the builder's tree starts at the candidate and its hand-in is one commit on
//   `refs/l7r/batch/<id>`; the next attempt is that ref's tip, nothing carried. A red the fix-up's own gate repeats is placed and
//   ejected (one fix-up a batch, `Fix::spent`).
// - ANY OTHER PLACED RED, a first-pass row naming a change (`why` `refusal`) and the change a bisection finds are EJECTED BY A REVERT
//   MADE TWICE ([`eject_twice`]): first on `staging`'s tip by `eject_revert::eject` - the correctness tier's ejection whole: the
//   record put back, the later hand-ins it meets reverted with it and carried back, the ONE repair filed before the `eject` line, the
//   tripwire's hold - and then the same commits picked onto the candidate (`git cherry-pick` of the commits the ejection made: its
//   revert and each change it carried back, never a hand-in that reached `staging` meanwhile, 464 T28), so the two reverts are the
//   same change on two chains and the taking of main after the push merges them as one. Where that pick stops (a change reverted
//   with it is not in the snapshot) the candidate takes `git revert` of the failing commit alone, its record put back as the
//   candidate has it. A `revert` line of the candidate's ref (`batch`, `staging` the other revert) names
//   it, so a later bisection reads the span. No ref is rewritten: each of `staging` and the candidate gains commits.
// - A RED PLACED ON NO CHANGE (or on several) is BISECTED BY PREFIX over the candidate's first-parent chain less what `origin/main`
//   holds ([`bisect`], `crate::bisect`): each prefix brought onto `origin/main` as the candidate is, and landed - a GREEN PREFIX IS
//   PUSHED AT ONCE, as gated. A prefix INSIDE A SPAN (between an ejected commit and its revert, on `staging` or the candidate) is
//   gated alone (`make done`) with that revert applied uncommitted, and never pushed; so is a prefix holding no change not yet
//   landed. The first red prefix's last commit is the failing change: ejected as above; a merge that took main is ONE `integrate`
//   entry `why` `main`; a commit the tier cannot eject (an earlier ejection, a revert) owes its line and ends the batch. Where the
//   first change's prefix is red, `origin/main` is gated alone first (477 T30, [`base_red`]): red there, the red is the base's, one
//   `integrate` entry `why` `main` and nothing blamed. A copy a
//   hold-out picked onto the candidate is read as the change it was picked from (468 T170, `out::origin_of`).
// - A PUSH THAT FAILS TWICE is ONE `integrate` entry `why` `push` and the batch's end - with no `eject` line: under the staged setting
//   an `eject` line reads a change reverted, and nothing was.
// - A REVERT THAT CANNOT BE MADE on `staging` is `eject_revert`'s `integrate` entry `why` `revert`, and the change and those built on
//   it are held out of the candidate (468 T175, `out::hold_out`), the rest run again in the batch; so is a change reverted on
//   `staging` whose revert on the candidate cannot be made, with those reverted with it (468 T176) - neither ends the batch.
//
// BUILT-ON-REFUSED LINES (461 plan D23's "what broke on work a later tier refused"): at each ejection, one line on the pool's log for
// each held tree whose start base (the registry's `base`, 461 T134) holds the ejected commit, `at` `eject`; and at that tree's
// hand-in (its next `done` line), one more, `at` `hand-in`, written by the lane's next snapshot step ([`hand_ins_built_on`]).

use std::path::Path;

use l7r_gate_land::land::branches::{short, STAGING};
use l7r_gate_land::land::eject_revert::{eject, of_record, stop_list, Back, Ejected, Ejection};
use l7r_shared::builder_pool;
use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};
use l7r_shared::lane_log::OPEN_FIELD;
use serde_json::{json, Value};

use super::super::{
    attempt_file, bring, git, in_tree, land, spec_of, Attempt, HandIn, Lane, Redden, BATCH_REF,
};
use crate::log;
use crate::tripwire;

mod candidate;
pub(crate) mod hunks;
mod settled;

use candidate::onto_candidate;
#[cfg(test)]
use candidate::repick;
pub(in crate::runner::run) use candidate::{reform, revert_alone};

// The pool log's event of a tree that started on code a later tier ejected.
pub const BUILT_ON_REFUSED: &str = "built-on-refused";

// A red attempt of a snapshot batch, as its reading needs it.
pub(in crate::runner::run) struct Snap<'a> {
    pub id: &'a str,
    // The snapshot `develop`'s tip the batch froze.
    pub d: &'a str,
    pub tree: &'a Path,
}

// What a red's reading came to: the changes ejected (with those reverted with them and ejected `with`), those a green prefix
// landed, those reverted with an ejected one and carried back onto `staging` (`old`, `new`: `eject_revert` moved their done refs to
// `new`, so the batch's end deletes the ref there, 464 T12), and the batch's end line where it ends the batch.
#[derive(Debug, Default)]
pub(in crate::runner::run) struct Out {
    pub gone: Vec<String>,
    pub landed: Vec<String>,
    pub carried: Vec<(String, String)>,
    pub end: Option<String>,
    // The fix-up the rebuilt candidate could not take again (lane-127's review f187): the run writes its code-1 `fixed` line and
    // voids its review.
    pub dropped: bool,
}

fn rev_list(dir: &Path, args: &[&str]) -> Vec<String> {
    let mut all = vec!["rev-list"];
    all.extend(args);
    git(dir, &all).1.lines().map(str::to_owned).collect()
}

fn holds(dir: &Path, tip: &str, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, tip]).0 == Some(0)
}

fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned()
}

fn is_merge(tree: &Path, sha: &str) -> bool {
    git(tree, &["rev-parse", "-q", "--verify", &format!("{sha}^2")]).0 == Some(0)
}

pub(super) fn clean(tree: &Path) {
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["revert", "--abort"]);
    let _ = git(tree, &["merge", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["clean", "-fdq"]);
}

// The batch's candidate ref.
pub(in crate::runner::run) fn ref_of(id: &str) -> String {
    format!("{BATCH_REF}{id}")
}

// A placed red, a refusal's named changes: each change ejected twice ([`eject_twice`]), held out where its revert cannot be made.
pub(in crate::runner::run) fn placed(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    placed: &[(usize, Vec<String>)],
    why: &str,
) -> Result<Out, String> {
    placed_at(l, s, todo, &r.attempt, placed, why, false)
}

// [`placed`] of a red read in `attempt` (a change asked ejected by hand: its ruling's trigger, 477 T146), `spent` the fix-up an
// earlier ejection of the same step already dropped.
pub(in crate::runner::run) fn placed_at(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    attempt: &str,
    placed: &[(usize, Vec<String>)],
    why: &str,
    spent: bool,
) -> Result<Out, String> {
    let mut out = Out {
        dropped: spent,
        ..Out::default()
    };
    for (i, units) in placed {
        let h = todo[*i];
        if out.gone.contains(&h.commit) {
            continue;
        }
        let record_red = if why == super::super::REFUSAL {
            record_named(s.tree, &h.commit, units)
        } else {
            Vec::new()
        };
        // a fix-up an earlier ejection of this call dropped is not picked again by a later rebuild: its code-1 `fixed` line is written
        // only once `placed` returns (review f193)
        let one = eject_twice(l, s, h, why, units, attempt, record_red, out.dropped)?;
        out.gone.extend(one.gone);
        out.carried.extend(one.carried);
        // an ejection never ends the batch since 468 T175, T176: a revert that cannot be made holds its change out
        out.dropped |= one.dropped;
    }
    Ok(out)
}

// The record's files of `sha` a refusal's rows name (D22: such a row's file is reverted too, not put back).
fn record_named(tree: &Path, sha: &str, rows: &[String]) -> Vec<String> {
    git(
        tree,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
    )
    .1
    .lines()
    .filter(|p| of_record(p) && rows.iter().any(|r| r.contains(p)))
    .map(str::to_owned)
    .collect()
}

// THE EJECTION, MADE TWICE (the module's doc): `h` reverted on `staging`'s tip with its repair, then the same commits picked onto the
// candidate; the changes that left the batch, held out of the candidate where either revert cannot be made ([`held_out`]). `spent`: the fix-up already
// dropped by an earlier ejection of the same reading, so a rebuild leaves it off ([`onto_candidate`]).
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "an ejection reads the batch, its tree, the change, its why, units, attempt and record rows, and whether the fix-up is already dropped (review f193), each its caller's own; its two reverts made in place"
)]
fn eject_twice(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    why: &str,
    units: &[String],
    attempt: &str,
    record_red: Vec<String>,
    spent: bool,
) -> Result<Out, String> {
    let tree = s.tree;
    clean(tree);
    let log_lines = log::read(l.common);
    let hand_ins = super::super::all_hand_ins(l.common);
    // a change asked ejected on the round arbiter's ruling (477 T146, [`ARBITER`]) carries a ruling out: it pins nothing, and asks none
    let trips = if why == ARBITER {
        Vec::new()
    } else {
        tripwire::trips(
            &log_lines,
            &crate::repairs::read(l.common),
            &hand_ins,
            &h.feature,
            &h.tasks,
            s.id,
        )
    };
    let subject = tripwire::subject(&h.feature, &trips);
    let feature = spec_of(tree, s.id, &h.feature)?;
    let ejection = Ejection {
        branch: STAGING.to_owned(),
        change: h.commit.clone(),
        feature: feature.clone(),
        tasks: h.tasks.clone(),
        snapshot: s.d.to_owned(),
        batch: s.id.to_owned(),
        why: why.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_owned(),
        record_red,
        owners: Vec::new(),
        hold: (!trips.is_empty()).then(|| format!("ask:{subject}")),
        repair: None,
    };
    let stamp = l7r_gate_core::record::repo::utc_now();
    let cause = cause(why, units, attempt);
    let whose = format!("{feature} {} ({})", h.tasks.join(" "), short(&h.commit));
    let (revert, repair, with) = match eject(tree, &stamp, &ejection)? {
        Ejected::Reverted {
            revert,
            repair,
            with,
        } => (revert, format!("as repair {repair}"), with),
        Ejected::Held {
            revert,
            trigger,
            with,
        } => {
            let files = tripwire::files(&trips, attempt).join(" ");
            let ask = format!("{whose} was ejected red again at the develop-to-main tier, batch {}. Rule: continue, accept, or a process fault.", s.id);
            let asked = super::super::ask_in(tree, &feature, &subject, &ask, &files, attempt);
            // 477 T244: the stop holds the change, not the batch - marked open, so `lane_log::state_of` reads the batch gating
            // whether the candidate's revert below is made (`revert`) or held out (`held_out`, an `owed` line alone)
            l.append(
                "stop",
                &json!({"batch": s.id, "why": "arbiter", "trigger": trigger, "spec": feature, "tasks": h.tasks,
                        "held": [h.commit], "attempts": files, OPEN_FIELD: true}),
            )?;
            (
                revert,
                format!("no repair filed: the round arbiter is owed {trigger} - {asked}"),
                with,
            )
        }
        // ALREADY REVERTED ON STAGING (477 T467, [`settled`]): settled, its repair the earlier ejection's - never the runner's stop
        Ejected::Settled { revert } => {
            let said = format!(
                "lane: batch {} (develop's snapshot {}) {cause} on {whose}",
                s.id,
                short(s.d)
            );
            return settled::settled(l, s, h, revert.as_deref(), spent, &said);
        }
        // A REVERT THAT CANNOT BE MADE HOLDS ITS CHANGE OUT (468 T175, `out::hold_out`): the change and those built on it leave the
        // candidate, nothing reverted there, and the rest runs again in this batch
        Ejected::Cannot { repair, stops } => {
            // 477 T586: a few, how many more and the file of them all, as its entry's attempt names them
            let stops = stop_list(l.common, &ejection, &stops)?;
            return held_out(l, s, vec![h.commit.clone()], spent, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, whose revert on staging cannot be made ({stops}) - filed as integrate repair {repair}; {named} held out of the candidate, left on develop, and the rest runs again: {attempt}", s.id, short(s.d))
            });
        }
    };
    after_eject();
    // ONLY THE COMMITS EJECT MADE (464 T28, the tier review's 2c6061153b): its revert, then each change it carried back, in its order -
    // never `staging`'s whole span since before it, which a hand-in reaching `staging` meanwhile would join
    let mut made = vec![revert.clone()];
    made.extend(carried(&with).into_iter().map(|(_, new)| new));
    let (on_candidate, commits, dropped) = match onto_candidate(l, s, h, &made, &revert, spent) {
        Ok(picked) => picked,
        // A REVERT MADE ON STAGING THAT CANNOT BE MADE ON THE CANDIDATE HOLDS ITS CHANGE OUT (468 T176): the change, those reverted
        // with it and those built on them leave the candidate, as a revert that cannot be made on staging does, and the rest runs again
        Err(why) => {
            built_on_refused(l.common, tree, s.id, &h.commit)?;
            let held = std::iter::once(h.commit.clone())
                .chain(with_old(&with))
                .collect();
            let mut out = held_out(l, s, held, spent, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, ejected from staging by the revert {} {repair}, whose revert on the candidate cannot be made ({why}); {named} held out of the candidate, and the rest runs again: {attempt}", s.id, short(s.d), short(&revert))
            })?;
            out.carried = carried(&with);
            return Ok(out);
        }
    };
    let mut gone = vec![h.commit.clone()];
    gone.extend(with_old(&with));
    l.append(
        "revert",
        &json!({"branch": ref_of(s.id), "reverted": h.commit, "to": on_candidate, "snapshot": s.d, "batch": s.id,
                "staging": revert, "commits": commits}),
    )?;
    built_on_refused(l.common, tree, s.id, &h.commit)?;
    let said = format!("lane: batch {} (develop's snapshot {}) {cause} - {whose} ejected by the revert {} on the candidate and {} on staging, {repair} - make builder-next hands it to a fresh builder; the rest runs again: {attempt}", s.id, short(s.d), short(&on_candidate), short(&revert));
    l.append("owed", &json!({"batch": s.id, "line": said}))?;
    Ok(Out {
        gone,
        carried: carried(&with),
        dropped,
        ..Out::default()
    })
}

// The `why` of a change asked ejected by hand on the round arbiter's ruling (477 T146, `asked`): its repair is the ruling's, as the
// tripwire's hold files one (`eject::file_ruled`), and it pins nothing (`tripwire::PINS`).
pub(in crate::runner::run) const ARBITER: &str = "arbiter";

// What an ejection's line says brought it: `red in <units>`, or for [`ARBITER`] the ruling (`attempt` its trigger) and its words.
fn cause(why: &str, units: &[String], attempt: &str) -> String {
    if why == ARBITER {
        format!(
            "asked ejected on the round arbiter's ruling {attempt} ({})",
            units.join(", ")
        )
    } else {
        format!("red in {}", red_in(units, attempt))
    }
}

// What a red attempt is said red in (477 T606, `attribute::preflight`): its `units`, or where none was read, the preflight's failing
// check and first refusal from the `attempt` file's output.
fn red_in(units: &[String], attempt: &str) -> String {
    let output = if units.is_empty() {
        std::fs::read_to_string(attempt).unwrap_or_default()
    } else {
        String::new()
    };
    crate::attribute::preflight::red_in(units, &output)
}

// The changes of `with` reverted with the ejected one (their old commits).
fn with_old(with: &[Back]) -> impl Iterator<Item = String> + '_ {
    with.iter().filter_map(|b| match b {
        Back::With { old, .. } => Some(old.clone()),
        Back::Carried { .. } => None,
    })
}

// THE EJECTED CHANGE HELD OUT OF THE CANDIDATE (468 T175, T176; `out::hold_out`): `held` and those built on them leave the candidate,
// nothing reverted there, the fix-up taken hunk by hunk unless `spent`, and one `owed` line, `line` given the changes named.
fn held_out(
    l: &Lane,
    s: &Snap,
    held: Vec<String>,
    spent: bool,
    line: impl FnOnce(&str) -> String,
) -> Result<Out, String> {
    let fix = (!spent)
        .then(|| super::super::fixup::Fix::read(l, s.id).commit)
        .flatten();
    let made = super::out::hold_out(l, s.id, s.tree, &held, fix.as_deref())?;
    let mut gone = held;
    gone.extend(made.built_on);
    let all = super::super::all_hand_ins(l.common);
    let set: Vec<&HandIn> = all.iter().filter(|x| gone.contains(&x.commit)).collect();
    l.append(
        "owed",
        &json!({"batch": s.id, "line": line(&super::super::named(&set))}),
    )?;
    Ok(Out {
        gone,
        dropped: made.dropped,
        ..Out::default()
    })
}

// The test seam between the ejection and the candidate's pick: a hand-in reaching `staging` meanwhile.
#[cfg(test)]
thread_local! {
    pub(in crate::runner::run) static AFTER_EJECT: std::cell::RefCell<Option<Box<dyn Fn()>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn after_eject() {
    if let Some(seam) = AFTER_EJECT.with(|b| b.borrow_mut().take()) {
        seam();
    }
}

#[cfg(not(test))]
const fn after_eject() {}

// The changes of `with` carried back onto `staging`: each one's old commit and the new one its done refs moved to.
fn carried(with: &[Back]) -> Vec<(String, String)> {
    with.iter()
        .filter_map(|b| match b {
            Back::Carried { old, new } => Some((old.clone(), new.clone())),
            Back::With { .. } => None,
        })
        .collect()
}

// The pool log's line `line`, stamped now, appended.
fn pool_line(common: &Path, line: &Value) -> Result<(), String> {
    use std::io::Write as _;
    let path = common.join(l7r_shared::builder_queue::LOG);
    let mut line = line.clone();
    line["utc"] = json!(l7r_gate_core::record::repo::utc_now());
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("lane: {}: {e}", path.display()))
}

// At an ejection of `sha`: one [`BUILT_ON_REFUSED`] line for each held tree whose start base holds it.
fn built_on_refused(common: &Path, tree: &Path, id: &str, sha: &str) -> Result<(), String> {
    for t in builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.tasks.iter().any(|x| x == builder_pool::LANE))
    {
        let Some(at) = builder_pool::started(common, &t.tree) else {
            continue;
        };
        if !holds(tree, &at.base, sha) {
            continue;
        }
        let holder = format!("{} {}", t.feature, t.tasks.join(" "));
        pool_line(
            common,
            &json!({"event": BUILT_ON_REFUSED, "at": "eject", "tree": t.tree, "detail": holder, "base": at.base,
                    "change": sha, "batch": id}),
        )?;
    }
    Ok(())
}

// AT THAT TREE'S HAND-IN (the module's doc): each `at` `eject` line of the pool's log followed by a `done` line of its tree, handed
// in, and by no `at` `hand-in` line of that tree and change - one written, naming the hand-in's commit.
//
// # Errors
//
// The pool's log unwritable.
pub(in crate::runner::run) fn hand_ins_built_on(common: &Path) -> Result<(), String> {
    let lines = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let mut owed = Vec::new();
    for (i, x) in lines.iter().enumerate() {
        if x["event"] != BUILT_ON_REFUSED || x["at"] != "eject" {
            continue;
        }
        let later = &lines[i + 1..];
        let said = later.iter().any(|y| {
            y["event"] == BUILT_ON_REFUSED
                && y["at"] == "hand-in"
                && y["tree"] == x["tree"]
                && y["change"] == x["change"]
        });
        let done = later
            .iter()
            .find(|y| y["event"] == "done" && y["handed_in"] == true && y["tree"] == x["tree"]);
        if let (false, Some(done)) = (said, done) {
            owed.push(json!({"event": BUILT_ON_REFUSED, "at": "hand-in", "tree": x["tree"], "detail": done["detail"],
                             "change": x["change"], "batch": x["batch"], "commit": done["commit"]}));
        }
    }
    owed.iter().try_for_each(|x| pool_line(common, x))
}

// The spans of `chain`: each `revert` line (of `staging` or a candidate) whose reverted commit and revert both lie on it - each of
// `chain` read as the commit it was picked from by a hold-out of batch `id` too (`origin`, 468 T170).
fn spans(
    chain: &[String],
    origin: &[String],
    lane: &[Value],
) -> Vec<(usize, String, usize, String)> {
    let at = |sha: &str| {
        (0..chain.len()).find(|&k| log::names(&chain[k], sha) || log::names(&origin[k], sha))
    };
    lane.iter()
        .filter(|x| x["event"] == "revert")
        .filter_map(|x| {
            let (e, r) = (x["reverted"].as_str()?, x["to"].as_str()?);
            let (i, j) = (at(e)?, at(r)?);
            (i < j).then(|| (i, chain[i].clone(), j, chain[j].clone()))
        })
        .collect()
}

// `tree` brought onto `origin/main` at `tip`: a checkout where `tip` holds it, else main merged into `tip` (its first parent `tip`).
// False where that merge does not end clean (the tree put back).
pub(in crate::runner::run) fn onto_main(tree: &Path, tip: &str) -> bool {
    let main = head(tree);
    if git(tree, &["checkout", "-q", "--detach", tip]).0 != Some(0) {
        return false;
    }
    if holds(tree, "HEAD", &main) {
        return true;
    }
    let msg = format!(
        "lane: origin/main {} merged into {}",
        short(&main),
        short(tip)
    );
    if git(
        tree,
        &["merge", "-q", "--no-ff", "--no-edit", "-m", &msg, &main],
    )
    .0 == Some(0)
    {
        return true;
    }
    // a merge stopped on a feature's archive alone (two ticks' parts numbered alike) finished by the archive's rule (464 T133)
    if l7r_gate_land::land::pull_archive::finish(tree).is_ok() {
        return true;
    }
    clean(tree);
    false
}

// The lane's tree brought and put at `tip` with `origin/main` merged in, the run counted; none where that merge fails (a prefix's
// first bringing and, after a first-pass hold or refusal, its second, one path for both).
fn brought(
    l: &Lane,
    id: &str,
    tip: &str,
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<Option<std::path::PathBuf>, String> {
    let tree = bring(l, id)?;
    if !onto_main(&tree, tip) {
        return Ok(None);
    }
    ride(&tree, fix);
    *runs += 1;
    Ok(Some(tree))
}

// THE FIX-UP RIDES THE PREFIX (464 T82; `fixup`'s doc, "the commit RIDES every later set of the batch"): the batch's fix-up `fix`
// picked onto the prefix just brought, where the prefix does not hold it already (a revert made after it on the candidate); a pick
// that stops (the prefix lacks a file the fix-up edits) takes each hunk that applies (468 T119, [`hunks`]). WHY: batch lane-26
// (2026-11-30) bisected with the fix-up left off every prefix, each red again in the lint it had fixed.
fn ride(tree: &Path, fix: Option<&str>) {
    let Some(fix) = fix.filter(|c| !holds(tree, "HEAD", c)) else {
        return;
    };
    // each hunk that applies (468 T119, [`hunks`]); none applying, the prefix gated as it stands
    let _ = hunks::carry(tree, fix);
}

// A red placed on no change, or on several: the candidate's chain bisected by prefix (the module's doc); `runs` counts each prefix's.
pub(in crate::runner::run) fn bisect(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<Out, String> {
    let name = ref_of(s.id);
    // the fix-up is no point of the chain: it rides every prefix ([`ride`], 464 T82)
    let chain: Vec<String> = rev_list(
        s.tree,
        &["--first-parent", "--reverse", &name, "^origin/main"],
    )
    .into_iter()
    .filter(|c| fix != Some(c.as_str()))
    .collect();
    let lane = log::read(l.common);
    // A COPY A HOLD-OUT PICKED IS READ AS ITS CHANGE (468 T170, `out::origin_of`): no hand-in names the copy's own sha
    let origin: Vec<String> = chain
        .iter()
        .map(|c| super::out::origin_of(&lane, s.id, c))
        .collect();
    let spans = spans(&chain, &origin, &lane);
    let of = |k: usize| {
        todo.iter()
            .copied()
            .find(|h| log::names(&h.commit, &origin[k]))
    };
    let mut out = Out::default();
    // a prefix red only in what the fix-up fixed is no red prefix (468 T119, `fixup::fixed`)
    let fixed = super::super::fixup::fixed::units(l, s.id);
    let found = crate::bisect::first_red(chain.len(), &mut |k| {
        let last = k - 1;
        let inside: Vec<&(usize, String, usize, String)> = spans
            .iter()
            .filter(|(i, _, j, _)| *i <= last && last < *j)
            .collect();
        let set: Vec<&HandIn> = (0..k)
            .filter_map(of)
            .filter(|h| !out.landed.contains(&h.commit))
            .collect();
        let Some(tree) = brought(l, s.id, &chain[last], fix, runs)? else {
            return Ok(false);
        };
        if inside.is_empty() && !set.is_empty() {
            match land(l, s.id, &tree, &set, (*runs, true), None)? {
                Attempt::Pushed => {
                    out.landed.extend(set.iter().map(|h| h.commit.clone()));
                    return Ok(true);
                }
                // a green gate whose push failed, or refused only on the ledger row before the ticks (461 T117): no red prefix
                Attempt::PushFailed { .. } | Attempt::Again => return Ok(true),
                Attempt::Red(r) => return Ok(super::super::fixup::fixed::only(&fixed, &r.units)),
                // A PREFIX'S LANDING THE TREE'S GATE LOCK REFUSED (464 T88, `gate_lock`): its holder waited out, the prefix gated
                // in the same tree, never pushed - the refusal said nothing of its changes
                Attempt::Waited => {
                    *runs += 1;
                    return gate(l, s.id, &tree, todo, &[], &chain[last], (k, *runs), &fixed);
                }
                // A FIRST-PASS HOLD OR REFUSAL OF A PREFIX says nothing of the red the bisection seeks - the whole snapshot passed its
                // first pass, and a prefix can cut off the task a change waits for - so it is no red prefix (464 T12): the prefix
                // gated alone, as one inside a span is, and never pushed
                Attempt::Held { .. } | Attempt::Refused(..) | Attempt::Unowned(_) => {
                    return brought(l, s.id, &chain[last], fix, runs)?.map_or(Ok(false), |tree| {
                        gate(l, s.id, &tree, todo, &[], &chain[last], (k, *runs), &fixed)
                    });
                }
            }
        }
        gate(
            l,
            s.id,
            &tree,
            todo,
            &inside,
            &chain[last],
            (k, *runs),
            &fixed,
        )
    })?;
    // A RED THE BASE BRINGS (477 T30): the first change's prefix red, the base the search took for green is asked alone first
    if found == 0 {
        if let Some(end) = base_red(l, s, todo, r, runs, &fixed)? {
            out.end = Some(end);
            return Ok(out);
        }
    }
    let bad = &chain[found];
    if is_merge(s.tree, bad) {
        out.end = Some(main_red(l, s, todo, bad, r)?);
        return Ok(out);
    }
    let Some(h) = of(found).filter(|h| !out.landed.contains(&h.commit)) else {
        out.end = Some(format!("lane: batch {} (develop's snapshot {}) red in {}; its bisection ends on {}, which it cannot eject (an earlier ejection or its revert: a flaky red?) - the batch ends with what landed: {}", s.id, short(s.d), red_in(&r.units, &r.attempt), short(bad), r.attempt));
        return Ok(out);
    };
    let one = eject_twice(l, s, h, "red", &r.units, &r.attempt, Vec::new(), false)?;
    out.gone = one.gone;
    out.carried = one.carried;
    out.end = one.end;
    out.dropped = one.dropped;
    Ok(out)
}

// A RED THE BASE BRINGS (477 T30): a bisection whose first change's prefix is red rests on its empty prefix, `origin/main`, being
// green, which no run showed. That base gated alone (`make done`, never pushed, the fix-up not riding it: it is the batch's), its
// `run` line `k` 0; red there, the red is the base's - ONE `integrate` entry `why` `main` keyed `main-<that tip>` (the red merge's
// form, so a later batch's is mooted as its duplicate and a green run holding the tip answers it) and the batch's end line saying
// so, nothing ejected or blamed; none where the base is green, and the first change is the red as before. WHY: lane-253
// (2026-12-07 00:05:26Z) ended on d543530b01, 477 T20, "which it cannot eject (... a flaky red?)", landing nothing in 24.4 minutes,
// while the red was 477 T22's (dd2ebaec16), on main by the direct route and in no change of the batch; an ejectable first change
// would have been reverted for it.
fn base_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    runs: &mut usize,
    fixed: &[String],
) -> Result<Option<String>, String> {
    let main = git(s.tree, &["rev-parse", "origin/main"])
        .1
        .trim()
        .to_owned();
    // a bringing that does not end reads as no base red (none is expected: `main` is the tip `brought` checks out)
    let green = brought(l, s.id, &main, None, runs)?
        .map(|tree| gate(l, s.id, &tree, todo, &[], &main, (0, *runs), fixed))
        .transpose()?;
    if green != Some(false) {
        return Ok(None);
    }
    let what = format!(
        "red in {}, and origin/main {} alone is red in it: the red is the base's, no change of the batch blamed or ejected",
        red_in(&r.units, &r.attempt),
        short(&main)
    );
    main_repair(l, s, todo, &main, r, &what).map(Some)
}

// A prefix gated alone (`make done`), each span's revert applied uncommitted, nothing pushed: its `run` line, with its red units,
// and whether it was green - or red only in what the fix-up `fixed` (468 T119, `fixup::fixed`), no red prefix either.
#[expect(
    clippy::too_many_arguments,
    reason = "a prefix's gate reads the batch, its tree, its set, the spans inside it, its length and the attempt's count, and the fix-up's units, each its caller's own (464 T12, 468 T119)"
)]
fn gate(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    inside: &[&(usize, String, usize, String)],
    prefix: &str,
    (k, n): (usize, usize),
    fixed: &[String],
) -> Result<bool, String> {
    let began = (l.now)();
    let mut applied = Vec::new();
    for (_, e, _, r) in inside {
        let picked = git(tree, &["cherry-pick", "--no-commit", r]).0 == Some(0);
        if !picked {
            clean(tree);
            if git(tree, &["revert", "--no-commit", e]).0 != Some(0) {
                clean(tree);
                return Ok(false);
            }
        }
        applied.push(r.clone());
    }
    let feature = todo.first().map_or("", |h| h.feature.as_str());
    let spec = spec_of(tree, id, feature)?;
    let spec_dir = format!("specs/{spec}");
    let (attempt, file, err) = attempt_file(l, id, n)?;
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", id),
    ];
    let t0 = now_stamp(std::time::SystemTime::now());
    let code = in_tree(tree, &["--no-print-directory", "done"], &env)
        .stdout(file)
        .stderr(err)
        .status()
        .map_or(-1, |s| s.code().unwrap_or(-1));
    let t1 = now_stamp(std::time::SystemTime::now());
    clean(tree);
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(tree, &spec, l.env));
    let red: Vec<String> = crate::attribute::reds(&events, (&t0, &t1), tree, &output)
        .into_iter()
        .map(|r| r.unit)
        .collect();
    l.append(
        "run",
        &json!({"batch": id, "n": n, "prefix": prefix, "k": k, "code": code, "minutes": minutes,
                "attempt": attempt.to_string_lossy(), "reverted": applied, "gate": "done", "red": red}),
    )?;
    // a gate the tree's lock refused is no red prefix (464 T88): its holder waited out, the prefix gated again; none, the runner stops
    if let Some(line) = (code != 0)
        .then(|| super::super::gate_lock::refusal(&output))
        .flatten()
    {
        super::super::gate_lock::wait(l, id, n, tree, line, &attempt.to_string_lossy())?;
        return gate(l, id, tree, todo, inside, prefix, (k, n), fixed);
    }
    Ok(code == 0 || super::super::fixup::fixed::only(fixed, &red))
}

// The words a red merge's end line says where the runner started its repair's builder (468 T144): the batch's end line is written
// moved ([`super::super::landed`]), the tier's own `owed` line, moved, naming the builder.
pub(in crate::runner::run) const STARTED: &str =
    "its builder started by the lane's runner (468 T144)";

// The words a red merge's end line says where the runner asked its repair's builder and none started (468 T144): the tier's own
// `owed` line, unmoved, is the session's; the batch's end line owes nothing beside it.
pub(in crate::runner::run) const APART: &str =
    "its builder not started: the repair's own owed line asks it (468 T144)";

// A merge that took main found red: ONE `integrate` entry `why` `main` (its `batch` `main-<the merge>`), the batch's end line.
//
// STARTED BY THE RUNNER (468 T144; lane-147's r198, 2026-12-03 15:56:49Z, which no runner started): at `lane-dispatch=runner` the
// repair's builder is started through the tier's [`crate::dispatch::builder::tier::owe`], as the tier's own red merge starts it -
// its `owed` line moved, its wake when it hands in nothing the tier's `wake`, swept by both runners - and the end line says
// [`STARTED`], written moved; a builder that did not start leaves the tier's line the session's and the end line says [`APART`].
fn main_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    r: &Redden,
) -> Result<String, String> {
    let what = format!(
        "turns red at {}, the merge that took main, in {}",
        short(merge),
        red_in(&r.units, &r.attempt)
    );
    main_repair(l, s, todo, merge, r, &what)
}

// The ONE `integrate` entry `why` `main` keyed `main-<at>` - a red merge's ([`main_red`]) or a red base's ([`base_red`]) - its
// builder started at `lane-dispatch=runner`, and the batch's end line, `what` the red said after the snapshot.
fn main_repair(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    r: &Redden,
    what: &str,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks: Vec::new(),
        kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{merge}"),
        why: "main".to_owned(),
        units: r.units.clone(),
        attempt: r.attempt.clone(),
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let repair = crate::repairs::file(l.common, &now, &entry)?;
    // 468 T141: the same red as an earlier red merge's repair still open - this one mooted; the batch's end line owes nothing
    if let Some(first) = crate::moot::duplicate::same_red(l.common, &repair, &now)? {
        return Ok(format!("lane: batch {} (develop's snapshot {}) {what} - the same red as open repair {first}: repair {repair} {}; the batch ends with what landed: {}", s.id, short(s.d), crate::moot::duplicate::SAID, r.attempt));
    }
    let said = |how: &str| {
        format!("lane: batch {} (develop's snapshot {}) {what} - filed as integrate repair {repair}{how}; the batch ends with what landed: {}", s.id, short(s.d), r.attempt)
    };
    // at the session's dispatch the end line alone is its line, as before the knob
    if !l7r_shared::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let fields =
        json!({"id": s.id, "snapshot": s.d, "why": "main", "repair": repair, "line": said("")});
    let built = crate::dispatch::builder::tier::owe(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

// A green snapshot whose push failed twice: ONE `integrate` entry `why` `push`, no `eject` line (nothing was reverted); the batch's
// end line.
pub(in crate::runner::run) fn push_failed(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    line: &str,
    attempt: &str,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let tasks: Vec<String> = todo.iter().flat_map(|h| h.tasks.clone()).collect();
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks,
        kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: s.id.to_owned(),
        why: "push".to_owned(),
        units: vec![line.to_owned()],
        attempt: attempt.to_owned(),
    };
    let repair = crate::repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    Ok(format!("lane: batch {} (develop's snapshot {}) green but its push failed twice ({line}) - filed as integrate repair {repair}, nothing ejected: the changes stay on develop for the next snapshot: {attempt}", s.id, short(s.d)))
}

// The `batch` of [`unmerged`]'s entry for the snapshot `d` and `origin/main` at `main`: the quiet rule reads it (464 T11).
pub(in crate::runner::run) fn unmerged_key(d: &str, main: &str) -> String {
    format!("main-{d}-{main}")
}

// The candidate's merge of `origin/main` that does not end clean: ONE `integrate` entry `why` `main` (its `batch`
// `main-<snapshot>-<main>`, filed once), the batch's end line. 464 T51: the entry names both ends (`snapshot`, `main`), which the
// queue closes once `staging` holds them (`builder_queue::repairs::staged`), and is a conflict's - its units the files `git
// merge-tree` finds in conflict, its attempt the merge - since the tree keeps none: r39 read as a red merge with no gate output.
pub(in crate::runner::run) fn unmerged(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
    todo: &[HandIn],
) -> Result<String, String> {
    let main = head(tree);
    let files = git(
        tree,
        &[
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            d,
            &main,
        ],
    )
    .1;
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(tree, id, first)?,
        tasks: Vec::new(),
        kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: unmerged_key(d, &main),
        why: "main".to_owned(),
        // the first line is the tree written, the rest the conflicting paths
        units: files.lines().skip(1).map(str::to_owned).collect(),
        attempt: format!(
            "git merge of origin/main {} into develop's snapshot {}, aborted",
            short(&main),
            short(d)
        ),
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let ends = [("snapshot", d), ("main", main.as_str())];
    let repair = crate::repairs::file_with(l.common, &now, &entry, &ends)?;
    Ok(format!("lane: batch {id}: develop's snapshot {} does not merge clean with origin/main {} - filed as integrate repair {repair}; the batch ends, nothing landed", short(d), short(&main)))
}

#[cfg(test)]
mod tests;
