// THE STAGED SETTING'S INTEGRATE REPAIRS, AS THE QUEUE READS THEM: what the lane's tools could not merge, revert or land by themselves
// goes to a fresh builder, never into the coordinator's context. Most of these entries have no `eject` line in the lane's log, because
// nothing was ejected, so the general rules (`repairs.rs`'s opening comment, rules 1-4) would never offer them; each such kind has its
// own rule here. By the entry's `why`:
//
// - `main`, open by [`main_open`]. Four kinds are filed:
//   - by the taking of main (`rust/gate/crates/land_carry/src/take_main.rs`), for a merge the rules cannot finish. Its `batch` is
//     `main-<origin/main's tip>`, and a `take-main` line names the entry. It is closed once `staging` holds that tip, which a later
//     taking or the repair's own merge brings, or while a later open taking names every file it conflicts in ([`uncovered`]);
//   - for a red that main brings, found by a bisection of the correctness tier (`main_red` in the lane's
//     `lane_tier/src/snapshot/red.rs`) or of the landing's (`main_repair` in `lane_snapshot/src/run/snapshot/red.rs`). No `take-main`
//     line names it and nothing left to merge would close it, so only an answer does;
//   - by the lane's `unmerged`, for a snapshot of develop that does not merge clean with `origin/main`. It is closed once `staging`
//     holds both ends, which its `snapshot` and `main` keys name, or its `batch` `main-<snapshot>-<main>` where it lacks them;
//   - for a taking of main that `staging` holds and `develop` does not (the lane's `snapshot/stalled.rs`). It is closed once `develop`
//     holds that main ([`CLOSES_ON_DEVELOP`]).
//   Such an entry is no task's work, and a feature it names says only where it was filed. So its id stands as its task and [`MAIN_KEY`]
//   as its feature: the pool holds its tree under those two, and frees it at the hand-in, there being no `tasks.md` to tick.
// - `revert` (`cannot` in `rust/gate/crates/land_carry/src/eject_revert.rs`): an `eject` line names it, so rules 1-4 read it. It is briefed
//   as a fix, read from the revert's output and the paths it stopped at ([`Repair::read`]).
// - [`WHY_ON_TOP`] (`on_top` in the same file): a change that is mended on top and not reverted, because its revert would have reached
//   past its own files or because `develop` holds it already. Its `eject` line opens it as a `revert` entry's does, and it is handed out
//   at `staging`'s tip with no change picked onto it.
// - `with`: a change that was reverted together with a failing one, and whose carry back stopped. Nothing files this kind now, but the
//   log holds some. It is open by rules 1-4 and READY only once the revert that ejected its failing change is on `develop`: its builder
//   branches from `develop`, and would otherwise meet the failing change's lines. That revert is the `revert` line whose `with` names
//   the change (its `to`), found by [`revert_of`]; [`waits`] asks `develop` for it.
// - `hold` (the lane's `lane_snapshot/src/run/snapshot.rs`), for a first-pass hold that kept ending batches past `HOLD_WAIT_S`: open by
//   [`hold_open`]. It has no `eject` line by design, since the held change failed nothing and stays in the chain, and
//   `lane_log::less_ejected` would read such a line as taking it out. Its feature and tasks are the held change's; it is briefed as a
//   fix, read from the first pass's output with the rows and the commands they name ([`Repair::read`]).

use std::path::Path;
use std::process::Command;

use karo_base::diff::{rows, Row};
use serde_json::Value;

use super::Repair;
pub use karo_lane::repair_type::{
    MAIN_KEY, WHY_DEVELOP, WHY_ENDED, WHY_HAND_INS, WHY_HOLD, WHY_ON_TOP, WHY_SPENT, WHY_UNNAMED,
};
use karo_text::names::STAGING;

// The branch a `with` entry's revert must be on before it is ready.
const DEVELOP: &str = "refs/heads/develop";
// Where the clone last fetched main: a `hold` entry whose held change is on it has landed. A clone without it reads the change as not
// landed.
// NAMES MAIN: whether a change a validation held landed
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";
// The `closes` value of the entry the lane files for a stalled taking of main (`snapshot/stalled.rs`). Its ends are `snapshot` and
// `main` as an unmerged snapshot's are, but `staging` holds both already when it is filed, so it is closed once `develop` holds that main.
pub const CLOSES_ON_DEVELOP: &str = "develop";

// Whether `e` is closed by `develop` holding its main ([`CLOSES_ON_DEVELOP`]).
fn on_develop(e: &Value) -> bool {
    e["closes"] == CLOSES_ON_DEVELOP
}

// Whether `sha` is an ancestor of (or is) `branch` in `common`'s repository; a name git cannot read is not.
fn holds(common: &Path, sha: &str, branch: &str) -> bool {
    !sha.is_empty()
        && karo_os::spawn::output(Command::new("git").arg("-C").arg(common).args([
            "merge-base",
            "--is-ancestor",
            sha,
            branch,
        ]))
        .is_ok_and(|o| o.status.success())
}

// THE ANCESTRY THE OPEN ENTRIES ASK, ONE READ FOR ALL: every commit a reading will ask of a branch is gathered first and answered by
// `facts::held_by_each` together, since a `git merge-base --is-ancestor` for each entry was a fifth of the git starts of a
// `make builder-next`. A commit that was not gathered is asked alone, so no answer comes from a set that did not ask for it.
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

// The commits [`hold_open`] and [`main_open`] will ask of the entry `e`, each with its branch; none for one that `answered` says a done
// or moot line answers. `took` is the lane's `take-main` lines, in its order ([`take_mains`]).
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
        let took = took
            .iter()
            .filter(|l| {
                l["event"] == "take-main" && l["repair"] == id && l.get("conflict").is_some()
            })
            .filter_map(|l| l["main"].as_str());
        out.extend(took.take(1).map(|m| (STAGING, m.to_owned())));
        if let Some((d, m)) = unmerged_ends(e) {
            if on_develop(e) {
                out.push((DEVELOP, m));
            } else {
                out.extend([(STAGING, d), (STAGING, m)]);
            }
        }
    }
}

// The `take-main` lines of `lane`, in its order. [`asks`] and [`main_open`] read nothing else of the lane, whose thousands of lines are
// too many to walk again for each entry.
pub(super) fn take_mains(lane: &[Value]) -> Vec<&Value> {
    lane.iter().filter(|l| l["event"] == "take-main").collect()
}

// Whether `e` is a `hold` entry.
pub(super) fn is_hold(e: &Value) -> bool {
    e["kind"] == super::INTEGRATE && e["why"] == WHY_HOLD
}

// The `hold` entry `e` as a repair, where it is open: not answered, and its held change not on `origin/main`. `answered` says whether a
// done or `moot` line answers a repair's id.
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
        key: karo_text::names::key_of(feature),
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

// Whether `e` is a `main` entry, or one of the `why`s read by the same rule: [`WHY_DEVELOP`], [`WHY_SPENT`], [`WHY_ENDED`] and
// [`WHY_HAND_INS`].
pub(super) fn is_main(e: &Value) -> bool {
    e["kind"] == super::INTEGRATE
        && [MAIN_KEY, WHY_DEVELOP, WHY_SPENT, WHY_ENDED, WHY_HAND_INS]
            .iter()
            .any(|w| e["why"] == *w)
}

// The `main` entry `e` as a repair, where it is open (the module's doc): its id its task, [`MAIN_KEY`] its feature, and, for a conflict
// the taking filed, `main` that tip of main. `took` and `answered` are [`asks`]'s.
pub(super) fn main_open(
    known: &Ancestry,
    e: &Value,
    took: &[&Value],
    answered: &dyn Fn(&str) -> bool,
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    if answered(id) {
        return None;
    }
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
    // a snapshot that did not merge clean is closed once `staging` holds both ends; a stalled taking, whose ends `staging` holds from the
    // start, once `develop` holds its main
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
        // an ended batch's stopped carry names here the delta its handout picks
        changes: super::strings(&e["ejected"]),
        main,
        snapshot,
        ..Repair::default()
    })
}

// A taking's conflicting files, the path of each unit: its words before ` (`, since a later merge may word the conflict otherwise for the
// same file.
fn paths(r: &Repair) -> Vec<&str> {
    r.units
        .iter()
        .map(|u| u.split_once(" (").map_or(u.as_str(), |(p, _)| p))
        .collect()
}

// Whether `r` is the conflict of a taking of main ([`main_open`] with its `main` and no `snapshot`, `why` `main`).
fn taking(r: &Repair) -> bool {
    r.why == MAIN_KEY && !r.main.is_empty() && r.snapshot.is_empty()
}

// The open entries `open` (in the order filed), less each taking of main that a later open taking covers, by naming every file it
// conflicts in. The later one merges a later main, so its hand-in brings the earlier's tip onto `staging` too, and
// [`main_open`]'s own rule then closes the earlier for good; without this the earlier was offered to a second builder for the same
// conflict. If the later is answered or closed first, the earlier is read by its own rule again. A taking with no units is never covered.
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

// The two ends of an entry the lane's `unmerged` filed: its `snapshot` and `main` keys, or, where it lacks them, its batch
// `main-<snapshot>-<main>`, two full shas; none for a red merge's or a taking's batch.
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

// Why the open entry `r` is not ready yet, in one of two cases:
// - a `with` entry whose revert is not on `develop`; one that no `revert` line names never is;
// - a snapshot that did not merge (`r.snapshot` set) while a taking of main is open among `open` (`main` set, no `snapshot`). The
//   correctness tier owns the taking, and its hand-in brings main onto `staging`, which closes the snapshot's entry or meets the
//   conflict again; a builder on the snapshot meanwhile would do work that merge already answers, and be refused at its hand-in.
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.one_conflict_one_repair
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

// Why the handout of `r` would give its builder nothing to repair, where that is so. A repair's handout
// applies its ejected changes onto `staging`, and where `staging` already holds them all, as after a hand put one back, nothing is
// applied. Asked as the apply is made: each change merged onto `staging` against its own parent, as a cherry-pick does, leaves
// `staging`'s tree as it is. Each is asked against `staging` alone, since a stack whose first changes apply empty still stands at
// `staging` for the next.
//
// The line names `make repair-moot`, so only an entry that command can close is passed over. It refuses an arbiter's repair whose ruling
// asks work of the change ([`asks_no_process`]) and a change that only deletes lines of code ([`deletions_only`]), so both stay
// offered: otherwise each command would name the other and the repair would never close. None too for a fix-up or an integrate entry,
// which have their own base (but for the ruling's on a change nothing reverted, asked as any arbiter's is), for an entry that ejects
// nothing, and for a git read that fails, a conflict being one.
pub(super) fn empty_apply(common: &Path, r: &Repair) -> Option<String> {
    let own_base = r.kind == super::INTEGRATE && !r.ruled_on_top();
    if own_base || r.kind == super::FIXUP || r.changes.is_empty() {
        return None;
    }
    if r.why == "arbiter" && !asks_no_process(&r.units) {
        return None;
    }
    let read = |args: &[&str]| {
        karo_os::spawn::output(Command::new("git").arg("-C").arg(common).args(args))
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    };
    // staging's commit and its tree are asked once for all the repairs of a reading, and each merge is made onto that same commit
    let staging = karo_os::ref_tips::pinned(common, STAGING);
    let tree = karo_os::ref_tips::id(common, &format!("{staging}^{{tree}}"))?;
    for c in &r.changes {
        if deletions_only(common, c) {
            return None;
        }
        let base = format!("--merge-base={c}^");
        let merged = read(&["merge-tree", "--write-tree", &base, &staging, c])?;
        if merged.lines().next() != Some(tree.as_str()) {
            return None;
        }
    }
    let shorts: Vec<&str> = r.changes.iter().map(|c| c.get(..10).unwrap_or(c)).collect();
    Some(format!(
        "its handout's apply is empty: staging already holds {} - close it with make repair-moot R={} REASON=\"<why it is moot: 2+ words, 8+ characters>\"",
        shorts.join(", "),
        r.id
    ))
}

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done
// The words, in lower case, by which a `continue:` ruling asks nothing beyond the resubmit ("resubmit it with no repair", "make NO code
// change"). A `continue:` with neither asks work of the change ("fix the hang and resubmit"), and the change standing on main shows its
// unfixed lines, not the fix. The phrases are a convention read from the arbiter's rulings so far, so another wording may have to be
// added. `make repair-moot` (the lane's `moot.rs`) and [`empty_apply`] read this one list.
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

// Whether an arbiter's ruling, its `units`, asks nothing that its change standing there does not answer: it has a unit, and every one is
// [`unit_answered_by_its_change`]. A `process-fault` unit, a `continue:` asking work of the change, or no unit, asks more.
#[must_use]
pub fn asks_no_process(units: &[String]) -> bool {
    !units.is_empty() && units.iter().all(|u| unit_answered_by_its_change(u))
}

// Whether `path` is of the record: under `specs/`, or a review ledger's month file. A copy of the land crate's
// `eject_revert::of_record`, since this crate cannot build on the land's.
fn of_record(path: &str) -> bool {
    path.starts_with("specs/") || karo_records::ledger::folder::is_ledger(path)
}

// Whether the change `sha` changes a file outside the record yet adds no line there that is not blank - deletions only, which
// `make repair-moot` refuses as having no added line to measure (the lane's `moot::on_base`). A git read that fails reads not.
pub(super) fn deletions_only(common: &Path, sha: &str) -> bool {
    let parent = format!("{sha}^");
    let Some(diff) = karo_os::spawn::output(Command::new("git").arg("-C").arg(common).args([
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
    for row in rows(&String::from_utf8_lossy(&diff.stdout)) {
        match row {
            Row::File(rest) => {
                outside = !of_record(rest.rsplit_once(" b/").map_or(rest, |(_, b)| b));
                touched |= outside;
            }
            Row::Added(_, text) => added |= outside && !text.trim().is_empty(),
            _ => {}
        }
    }
    touched && !added
}
