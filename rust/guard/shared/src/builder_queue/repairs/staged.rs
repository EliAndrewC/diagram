// THE STAGED SETTING'S INTEGRATE REPAIRS, AS THE QUEUE READS THEM (feature 464 T03; 461 plan D18, D21 steps 2 and 5, D7's table;
// US5: what the tools cannot do goes to a fresh agent, never the coordinator's context). Four writers file them, all built:
//
// - `why` `main`, filed by the taking of main (the land crate's `take_main.rs`, a merge the rules cannot finish: `batch`
//   `main-<origin/main's tip>`, a `take-main` line naming the entry) or by the correctness tier's bisection (the lane's
//   `snapshot/red.rs`, `main_red`: a merge that took main is where a prefix turns red, `batch` `main-<the merge>`, no `take-main`
//   line). Neither names a task or a feature, and neither writes an `eject` line (nothing is ejected), so rule 1 of the module's
//   doc never offered one - [`main_open`] is its own rule: OPEN while no done line answers it and, for a conflict the taking filed,
//   while `staging` lacks that tip of main (a later taking or the repair's own merge closes it) and no later open taking names
//   every file it conflicts in ([`uncovered`], 477 T426). A red merge is already on
//   `staging`; it is open until answered. ITS HOLDER, a DECISION of T03 (the record silent): no task is its own, so the entry's id
//   is its task and [`MAIN_KEY`] its feature - `make builder-brief REPAIR=r<n>`, 477 T108 - which the pool holds as
//   any hold and frees at its hand-in (no tasks.md ticks it). A THIRD WRITER (464 T51), the lane's `unmerged` (develop's snapshot
//   that does not merge clean with `origin/main`, `batch` `main-<snapshot>-<main>`), is closed once `staging` holds both ends - its
//   `snapshot` and `main` keys, or the batch's two shas for an entry filed before them (r39) - and read as a conflict to merge again.
// - `why` `revert` (`eject_revert.rs`, `cannot`): an `eject` line names it, so rules 1-4 read it as any fix's; briefed as a fix,
//   read from the revert's output and its stopping paths ([`Repair::read`]).
// - `why` [`WHY_ON_TOP`] (477 T587, `eject_revert.rs`, `on_top`): a revert whose stack reached past its change's files, nothing
//   reverted; its `eject` line opens it as a `revert` entry's does, and it is handed out at `staging`'s tip keeping nothing.
// - `why` `with` (`eject_revert.rs`, a change reverted with a failing one whose carry back stopped): open by rules 1-4, but READY
//   only once the revert that ejected its failing change is on `develop` (T03's line): before, its fresh builder - branching from
//   `develop` - would meet the failing change's lines still to come. The revert is the `revert` line whose `with` names the change
//   (its `to`), set on the entry as [`Repair::revert`] by [`revert_of`]; [`waits`] asks `develop` for it, one git call an entry.
// - `why` `hold` (464 T01, the lane's `runner/run/snapshot.rs`: a first-pass hold that ended batches past `HOLD_WAIT_S`, `batch`
//   `hold-<the first batch it ended>`): filed with NO `eject` line by design - the held change failed nothing and stays in the chain,
//   and an eject line would read it ejected (`lane_log::less_ejected`) - so rule 1 never offered it (464 T07). [`hold_open`] is its
//   own rule: OPEN while no done line answers it and its held change (the entry's `ejected`) is not on `origin/main` as the clone
//   last fetched it (one git call a change; a clone with no `origin/main` reads it not landed). Its feature and tasks are the
//   entry's (the held change's), briefed as a fix, read from the first pass's output with the rows and the commands they name
//   ([`Repair::read`]).
// GUARD_EDIT_OK: feature 464 T03 - a new operation, the staged setting's integrate repairs offered by the builders' queue

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::Repair;

// The feature word a `why` `main` entry is held under: it has none of its own (the module's doc).
pub const MAIN_KEY: &str = "main";
// The `why` of the correctness tier's repair of a red that is develop's own (468 T156, the lane's `snapshot/red.rs` step 4): filed
// with no `eject` line and no task, held and briefed as a red merge's `why` `main` entry is.
pub const WHY_DEVELOP: &str = "develop";
// The `why` of a snapshot batch's repair of the stopping tier review findings its spent fix-up left on a commit no ejection takes
// out (468 T157, the lane's `runner/run/snapshot/spent.rs`): filed with no `eject` line and no task, held and briefed as a red
// merge's `why` `main` entry is, open until a done line answers it.
pub const WHY_SPENT: &str = "spent";
// GUARD_EDIT_OK: feature 477 T29 - a new operation, an ended batch's stopped fix-up carry offered as a repair
// The `why` of an ended batch's fix-up whose carry onto `staging` stopped (477 T29, the lane's `end/carry.rs`): filed with no
// `eject` line and no task, its `ejected` the delta kept at its own ref (the entry's `attempt`), held under `main` as a red merge's
// entry is and handed out at `staging` with that delta picked onto it, its conflict kept for the builder; open until answered.
// WHY: lane-253's r298 was left to the session as a hand carry the coordinator may not make, costing a task and a builder (477 T28).
pub const WHY_ENDED: &str = "ended";
// GUARD_EDIT_OK: feature 477 T79 - a new operation, a red promotion snapshot's hand-ins' red offered as a repair
// The `why` of the correctness tier's repair of a red its bisection left behind a red merge of main (477 T79, the lane's
// `snapshot/red/hand_ins.rs`): the snapshot's red units the merge's own prefix is not red in - the hand-ins' - or the whole red
// where the merge's repair was already handed in; filed with no `eject` line and no task, held under `main` and handed out at
// `staging`'s tip as develop's own red is, open until answered. WHY: at check-1594 (2026-12-07) such a red was said "filed as" a
// repair handed in hours before, nothing open, and develop stood still with nothing naming the red.
pub const WHY_HAND_INS: &str = "hand-ins";
// GUARD_EDIT_OK: feature 477 T587 - a new operation, an eject whose stacked revert reaches past its files fixed on top
// The `why` of an ejection whose stacked revert would reach past its change's own files (477 T587, the land crate's
// `eject_revert.rs`, `on_top`): nothing is reverted - its `eject` line ejects nothing, as a revert that cannot be made's - and the
// change's red is fixed on top of `staging`'s tip, handed out there as develop's own red is. WHY: after 477 T580's comment sweep
// (every `///` and `//!` to `//`, 2,905 files) the stacked revert of r554 (485 T76) would have touched 2,917 files.
pub const WHY_ON_TOP: &str = "on-top";

// The branch a `with` entry's revert must be on before it is ready.
const DEVELOP: &str = "refs/heads/develop";
// The branch a taking's conflict is closed by holding that tip of main.
const STAGING: &str = "refs/heads/staging";
// Where the clone last fetched main: a `hold` entry's held change on it has landed.
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";
// The `why` of a hold's entry (the lane's `snapshot::WHY_HOLD`: a copy, since this crate cannot build on the lane's).
pub const WHY_HOLD: &str = "hold";
// GUARD_EDIT_OK: feature 477 T476 - adding an operation: a stalled taking's entry closed by develop
// The `closes` key of the lane's entry for a taking of main stalled (477 T476, the lane's `snapshot/stalled.rs`): its ends are
// `snapshot` and `main` as an unmerged snapshot's, but it is closed once `develop` holds that main, not once `staging` holds both.
pub const CLOSES_ON_DEVELOP: &str = "develop";

// Whether `e` is closed by `develop` holding its main ([`CLOSES_ON_DEVELOP`]).
fn on_develop(e: &Value) -> bool {
    e["closes"] == CLOSES_ON_DEVELOP
}

// Whether `sha` is an ancestor of (or is) `branch` in `common`'s repository; a name git cannot read is not.
fn holds(common: &Path, sha: &str, branch: &str) -> bool {
    !sha.is_empty()
        && crate::spawn::output(Command::new("git").arg("-C").arg(common).args([
            "merge-base",
            "--is-ancestor",
            sha,
            branch,
        ]))
        .is_ok_and(|o| o.status.success())
}

// THE ANCESTRY THE OPEN ENTRIES ASK, ONE READ A BRANCH (472 T13): every commit a reading will ask of a branch, gathered first and
// answered by `facts::held_by` in two git calls whatever their count - each entry asked `git merge-base --is-ancestor` a commit,
// 22 of a `make builder-next`'s 118 git starts (observed 2026-12-02, a git shim on PATH logging every call). A commit not gathered
// is asked alone, as before, so a reading never answers from a set that did not ask it.
pub struct Ancestry<'a> {
    common: &'a Path,
    // By branch: the commits asked, and those it holds.
    asked:
        std::collections::BTreeMap<&'static str, (Vec<String>, std::collections::BTreeSet<String>)>,
}

impl<'a> Ancestry<'a> {
    // The answers in `common`'s repository to `asks`, each a branch and a commit.
    pub(super) fn of(common: &'a Path, asks: &[(&'static str, String)]) -> Self {
        let mut by: std::collections::BTreeMap<&'static str, Vec<String>> =
            std::collections::BTreeMap::new();
        for (b, c) in asks.iter().filter(|(_, c)| !c.is_empty()) {
            let v = by.entry(b).or_default();
            if !v.contains(c) {
                v.push(c.clone());
            }
        }
        // every branch's asks in one existence read and one ancestry read a branch (470 T97)
        let each: Vec<(&str, Vec<&str>)> = by
            .iter()
            .map(|(b, cs)| (*b, cs.iter().map(String::as_str).collect()))
            .collect();
        let held = super::super::facts::held_by_each(common, &each);
        let asked = by
            .into_iter()
            .zip(held)
            .map(|((b, cs), held)| (b, (cs, held)))
            .collect();
        Self { common, asked }
    }

    // Whether `branch` holds `sha` (is it, or has it as an ancestor); empty is held by nothing.
    pub(super) fn holds(&self, sha: &str, branch: &'static str) -> bool {
        match self.asked.get(branch) {
            Some((cs, held)) if cs.iter().any(|c| c == sha) => held.contains(sha),
            _ => holds(self.common, sha, branch),
        }
    }
}

// The commits [`hold_open`] and [`main_open`] will ask of the open entry `e` (unanswered: `answered` is whether a done or moot
// line names a repair in `repair_of`, 470 T135), each with its branch.
// GUARD_EDIT_OK: feature 477 T257 - the lane's take-main lines handed in once, not the whole lane an entry (the same lines read)
// `took` is the lane's `take-main` lines, in its order ([`take_mains`]).
pub(super) fn asks(
    e: &Value,
    took: &[&Value],
    answered: &dyn Fn(&str) -> bool,
    out: &mut Vec<(&'static str, String)>,
) {
    let Some(id) = e["repair"].as_str().filter(|i| !i.is_empty()) else {
        return;
    };
    if answered(id) {
        return;
    }
    if is_hold(e) {
        out.extend(
            super::strings(&e["ejected"])
                .into_iter()
                .map(|c| (ORIGIN_MAIN, c)),
        );
    }
    if is_main(e) {
        // GUARD_EDIT_OK: feature 477 T257 - the take-main lines handed in, the same lines read
        let took = took
            .iter()
            .filter(|l| {
                l["event"] == "take-main" && l["repair"] == id && l.get("conflict").is_some()
            })
            .filter_map(|l| l["main"].as_str());
        out.extend(took.take(1).map(|m| (STAGING, m.to_owned())));
        // GUARD_EDIT_OK: feature 477 T476 - adding an operation: a stalled taking's entry asks develop for main
        if let Some((d, m)) = unmerged_ends(e) {
            if on_develop(e) {
                out.push((DEVELOP, m));
            } else {
                out.extend([(STAGING, d), (STAGING, m)]);
            }
        }
    }
}

// GUARD_EDIT_OK: feature 477 T257 - a new operation: the lane's take-main lines gathered once a reading of the repairs
// The `take-main` lines of `lane`, in its order: all [`asks`] and [`main_open`] read of it (477 T257).
pub(super) fn take_mains(lane: &[Value]) -> Vec<&Value> {
    lane.iter().filter(|l| l["event"] == "take-main").collect()
}

// Whether `e` is a `why` `hold` entry (464 T07).
pub(super) fn is_hold(e: &Value) -> bool {
    e["kind"] == super::INTEGRATE && e["why"] == WHY_HOLD
}

// A `why` `hold` entry `e`, where it is open (the module's doc): unanswered, and its held change not on `origin/main`.
// GUARD_EDIT_OK: feature 477 T265 - an entry's answer asked of the done lines gathered by repair, not a pass of them an entry
// `answered` says whether a done (or `moot`) line answers a repair id (the caller's lines by `repair_of`, 477 T265).
pub(super) fn hold_open(
    known: &Ancestry,
    e: &Value,
    answered: &dyn Fn(&str) -> bool,
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    if answered(id) {
        return None;
    }
    let changes = super::strings(&e["ejected"]);
    if changes.iter().any(|c| known.holds(c, ORIGIN_MAIN)) {
        return None;
    }
    let feature = e["feature"].as_str().unwrap_or_default();
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: feature.chars().take_while(char::is_ascii_digit).collect(),
        tasks: super::strings(&e["tasks"]),
        kind: super::INTEGRATE.to_owned(),
        batch: text("batch"),
        why: text("why"),
        units: super::strings(&e["units"]),
        attempt: text("attempt"),
        changes,
        ..Repair::default()
    })
}

// GUARD_EDIT_OK: feature 477 T29 - a new operation, the `ended` entry read by the `main` rule
// Whether `e` is a `why` `main` entry, or a `why` [`WHY_DEVELOP`] (468 T156), [`WHY_SPENT`] (468 T157), [`WHY_ENDED`] (477
// T29) or [`WHY_HAND_INS`] (477 T79) one, read by the same rule.
pub(super) fn is_main(e: &Value) -> bool {
    e["kind"] == super::INTEGRATE
        && [MAIN_KEY, WHY_DEVELOP, WHY_SPENT, WHY_ENDED, WHY_HAND_INS]
            .iter()
            .any(|w| e["why"] == *w)
}

// A `why` `main` entry `e`, where it is open (the module's doc): its id its task, [`MAIN_KEY`] its feature, and for a conflict the
// taking filed, `main` that tip of main.
pub(super) fn main_open(
    known: &Ancestry,
    e: &Value,
    took: &[&Value],
    answered: &dyn Fn(&str) -> bool, // GUARD_EDIT_OK: feature 477 T265 - as hold_open's
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    if answered(id) {
        return None;
    }
    // GUARD_EDIT_OK: feature 477 T257 - the take-main lines handed in, the same lines read
    // 477 T257: `took` is the lane's take-main lines ([`take_mains`]), not the whole lane an entry (136M of a 2.42G-instruction
    // pool-idle Stop, 76 entries each over its 19,000 lines, callgrind 2026-12-09)
    let took = took
        .iter()
        .copied()
        .find(|l| l["event"] == "take-main" && l["repair"] == id && l.get("conflict").is_some());
    let main = took
        .and_then(|l| l["main"].as_str())
        .unwrap_or_default()
        .to_owned();
    if took.is_some() && known.holds(&main, STAGING) {
        return None;
    }
    // 464 T51: develop's snapshot that did not merge clean with main is closed once `staging` holds both ends (the taking merged them)
    // GUARD_EDIT_OK: feature 477 T476 - adding an operation: a stalled taking's entry closed once develop holds its main
    // 477 T476: the lane's entry for a taking of main stalled (`closes` `develop`) is closed once `develop` holds that main - `staging`
    // held both ends when it was filed (r489 closed so while develop stood unmoved 75+ minutes on 2026-12-13)
    let (snapshot, main) = match unmerged_ends(e) {
        Some((_, m)) if on_develop(e) && known.holds(&m, DEVELOP) => return None,
        Some((d, m)) if !on_develop(e) && known.holds(&d, STAGING) && known.holds(&m, STAGING) => {
            return None
        }
        Some((d, m)) => (d, m),
        None => (String::new(), main),
    };
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: MAIN_KEY.to_owned(),
        tasks: vec![id.to_owned()],
        kind: super::INTEGRATE.to_owned(),
        batch: text("batch"),
        why: text("why"),
        units: super::strings(&e["units"]),
        attempt: text("attempt"),
        // GUARD_EDIT_OK: feature 477 T29 - an ended batch's stopped carry names the delta its handout picks
        changes: super::strings(&e["ejected"]),
        main,
        snapshot,
        ..Repair::default()
    })
}

// GUARD_EDIT_OK: feature 477 T426 - a taking a later open taking covers is closed, never offered or said unheld
// A taking's conflicting files, each unit's path: its words before ` (` (the conflict's wording, which a later merge may word
// otherwise for the same file).
fn paths(r: &Repair) -> Vec<&str> {
    r.units
        .iter()
        .map(|u| u.split_once(" (").map_or(u.as_str(), |(p, _)| p))
        .collect()
}

// Whether `r` is a taking of main's conflict ([`main_open`] with its `main` and no `snapshot`, `why` `main`).
fn taking(r: &Repair) -> bool {
    r.why == MAIN_KEY && !r.main.is_empty() && r.snapshot.is_empty()
}

// THE OPEN ENTRIES `open` (in the order filed) LESS EACH TAKING A LATER OPEN TAKING COVERS (477 T426): an earlier taking of main
// whose every conflicting file a later open taking names is closed - the later's merge is of a later main, so its hand-in brings
// the earlier's tip onto `staging` too ([`main_open`]'s own rule then closes it for good). Once the later is answered or closed
// the earlier is read by its own rule again. A taking with no units is never covered. WHY: on 2026-12-12 r476 (21:40, main
// 3a105acb21: `segment/active.rs`) stood open beside r477 (21:44, main 2c16efbc98: the same file and more), whose builder the
// correctness tier's runner owned, so r476 was offered and said `owed with no builder` at 22:10 while r477's merge closed it.
pub(super) fn uncovered(open: Vec<Repair>) -> Vec<Repair> {
    let covered: Vec<bool> = open
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let own = paths(r);
            taking(r)
                && !own.is_empty()
                && open[i + 1..].iter().any(|l| {
                    let theirs = paths(l);
                    taking(l) && own.iter().all(|p| theirs.contains(p))
                })
        })
        .collect();
    open.into_iter()
        .zip(covered)
        .filter_map(|(r, c)| (!c).then_some(r))
        .collect()
}

// The two ends of a `why` `main` entry the lane's `unmerged` filed (464 T51): its `snapshot` and `main` keys, else - an entry filed
// before it named them (r39) - its batch `main-<snapshot>-<main>`, two full shas; none for a red merge's or a taking's batch.
fn unmerged_ends(e: &Value) -> Option<(String, String)> {
    let key = |k: &str| e[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    if let (Some(d), Some(m)) = (key("snapshot"), key("main")) {
        return Some((d, m));
    }
    let full = |s: &str| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let (d, m) = e["batch"]
        .as_str()?
        .strip_prefix("main-")?
        .split_once('-')?;
    (full(d) && full(m)).then(|| (d.to_owned(), m.to_owned()))
}

// The revert that ejected the failing change a `why` `with` entry's `changes` were reverted with: the `to` of the last `revert`
// line whose `with` names one of them; empty where none does.
pub(super) fn revert_of(r: &Repair, lane: &[Value]) -> String {
    if r.why != "with" {
        return String::new();
    }
    let names = |l: &Value| {
        l["with"].as_array().is_some_and(|w| {
            w.iter()
                .filter_map(Value::as_str)
                .any(|c| r.changes.iter().any(|x| x == c))
        })
    };
    lane.iter()
        .rev()
        .find(|l| l["event"] == "revert" && names(l))
        .and_then(|l| l["to"].as_str())
        .unwrap_or_default()
        .to_owned()
}

// The commit [`waits`] asks of `develop` for `r`, where it asks one.
pub(super) fn waits_ask(r: &Repair) -> Option<(&'static str, String)> {
    (r.why == "with").then(|| (DEVELOP, r.revert.clone()))
}

// Why the open entry `r` is not ready yet: a `with` entry whose revert is not on `develop` (a revert no line names never is); or
// (477 T136) the lane's unmerged snapshot (`r.snapshot` set) while a taking of main is open among `open` (`main` set, no
// `snapshot`): the correctness tier owns main's taking, and its hand-in brings main onto `staging`, which closes the snapshot's entry
// or meets it again. WHY: on 2026-12-07 r339 was offered beside the tier's r337 and r340, a builder spent 13 minutes on it and was
// refused at hand-in, r340's merge 287c3263b3 having answered it.
pub(super) fn waits(known: &Ancestry, r: &Repair, open: &[Repair]) -> Option<String> {
    let taking = open
        .iter()
        .find(|t| !t.main.is_empty() && t.snapshot.is_empty());
    if let Some(t) = taking.filter(|_| !r.snapshot.is_empty()) {
        return Some(format!(
            "behind the correctness tier's taking of main {} ({}): its hand-in brings main onto staging, where this snapshot's merge closes or is met again",
            t.main.get(..10).unwrap_or(&t.main),
            t.id
        ));
    }
    if r.why != "with" || known.holds(&r.revert, DEVELOP) {
        return None;
    }
    let named = if r.revert.is_empty() {
        "no revert line names it"
    } else {
        r.revert.get(..10).unwrap_or(&r.revert)
    };
    Some(format!(
        "waits on develop: the revert {named} that ejected its failing change is not on develop yet"
    ))
}

// THE HANDOUT'S APPLY EMPTY (468 T53): at the `staged` hand-in base a repair's handout applies its ejected changes onto `staging`
// uncommitted (464 T139, `make builder-brief`'s `keep=pick:`), and where `staging` already holds every one of them - r117's shape,
// 463 T043's change put back on main by 467 T52 by hand - nothing is applied, and the fresh builder gets a tree with nothing to
// repair (r117 offered first by `make builder-next`, passed on `SCHED_OK` by every handout). Asked as the apply is made: each change
// merged onto `staging` against its own parent (`git merge-tree --write-tree --merge-base=<change>^`, a cherry-pick's merge) leaves
// `staging`'s tree as it is. Each change alone against `staging`: a stack whose first ones apply empty stands at `staging` for the
// next. None - offered - for an integrate entry or a fix-up (their own keep or base), an entry ejecting nothing, another hand-in
// base, or any git read that fails (a conflict is no empty apply). The line names `make repair-moot`, which closes it on
// `staging`'s evidence - so only an entry that command can close is passed over (lane-85's tier review, f135): an arbiter's repair
// whose ruling asks work of the change ([`asks_no_process`] false: an empty apply does not do its fix) and a change that only
// deletes code lines ([`deletions_only`]: `make repair-moot` finds no added line to measure and refuses it) stay offered, their
// handout a tree at `staging` to do the work in - each command would otherwise name the other, the repair never closed.
pub(super) fn empty_apply(common: &Path, r: &Repair) -> Option<String> {
    if r.kind == super::INTEGRATE || r.kind == super::FIXUP || r.changes.is_empty() {
        return None;
    }
    if r.why == "arbiter" && !asks_no_process(&r.units) {
        return None;
    }
    if !matches!(
        crate::tiers::hand_in_base(common),
        Ok(crate::builder_pool::Base::Staged)
    ) {
        return None;
    }
    let read = |args: &[&str]| {
        crate::spawn::output(Command::new("git").arg("-C").arg(common).args(args))
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    };
    let tree = read(&[
        "rev-parse",
        "-q",
        "--verify",
        &format!("{STAGING}^{{tree}}"),
    ])?;
    for c in &r.changes {
        if deletions_only(common, c) {
            return None;
        }
        let base = format!("--merge-base={c}^");
        let merged = read(&["merge-tree", "--write-tree", &base, STAGING, c])?;
        if merged.lines().next() != Some(tree.as_str()) {
            return None;
        }
    }
    let shorts: Vec<&str> = r.changes.iter().map(|c| c.get(..10).unwrap_or(c)).collect();
    Some(format!(
        "its handout's apply is empty: staging already holds {} - close it with make repair-moot R={} REASON=\"<why it is moot, two words or more>\"",
        shorts.join(", "),
        r.id
    ))
}

// A `continue:` ruling asks nothing beyond the resubmit only where it says so in these words (lower-cased): r117's "Resubmit 463
// T043 as r115 with no repair", r19's "make NO code change". A `continue:` that asks work of the change - r116's "fix the hang and
// resubmit" - says neither: the change standing on main shows its unfixed lines, not the fix (lane-75's tier review, f123). The
// phrases are a CONVENTION read from the arbiter's rulings to date, a knob. `make repair-moot` (the lane's `moot.rs`) and
// [`empty_apply`] read the one list (lane-85's tier review, f135).
pub const RESUBMIT_ONLY: [&str; 2] = ["no repair", "no code change"];

// Whether one unit of an arbiter's ruling is answered by its change standing on main or staging: an `accept:`, or a `continue:`
// that asks no more than the resubmit ([`RESUBMIT_ONLY`]).
#[must_use]
pub fn unit_answered_by_its_change(unit: &str) -> bool {
    let t = unit.trim_start();
    t.starts_with("accept:")
        || (t.starts_with("continue:") && {
            let low = t.to_lowercase();
            RESUBMIT_ONLY.iter().any(|p| low.contains(p))
        })
}

// Whether an arbiter's ruling, its `units`, asks nothing its change standing there does not answer (468 T52): some unit, and every
// one [`unit_answered_by_its_change`]. A `process-fault` unit, a `continue:` asking work of the change, or no unit, asks more.
#[must_use]
pub fn asks_no_process(units: &[String]) -> bool {
    !units.is_empty() && units.iter().all(|u| unit_answered_by_its_change(u))
}

// Whether `path` is of the record: under `specs/`, or a review ledger month file (the land crate's `eject_revert::of_record`: a copy, since
// this crate cannot build on the land's).
fn of_record(path: &str) -> bool {
    path.starts_with("specs/") || crate::ledger::folder::is_ledger(path)
}

// Whether the change `sha` changes a file outside the record yet adds no line there that is not blank - deletions only, which
// `make repair-moot` refuses as having no added line to measure (the lane's `moot::on_base`). A git read that fails reads not.
pub(super) fn deletions_only(common: &Path, sha: &str) -> bool {
    let parent = format!("{sha}^");
    let Some(diff) = crate::spawn::output(Command::new("git").arg("-C").arg(common).args([
        "diff",
        "-U0",
        "--no-color",
        "--no-renames",
        &parent,
        sha,
    ]))
    .ok()
    .filter(|o| o.status.success()) else {
        return false;
    };
    let (mut touched, mut added, mut outside) = (false, false, false);
    for l in String::from_utf8_lossy(&diff.stdout).lines() {
        if let Some(rest) = l.strip_prefix("diff --git ") {
            outside = !of_record(rest.rsplit_once(" b/").map_or(rest, |(_, b)| b));
            touched |= outside;
        } else if outside && !l.starts_with("+++") {
            added |= l.strip_prefix('+').is_some_and(|t| !t.trim().is_empty());
        }
    }
    touched && !added
}
