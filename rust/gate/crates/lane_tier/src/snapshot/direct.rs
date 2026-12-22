// THE BLOCKING CLASS'S DIRECT ROUTE (feature 461 T232, T228's part 3; the GM 2026-11-29: "if there are e.g. test failures, future
// runs will catch them and this is blocking EVERYTHING"): where the correctness tier moves `develop` (a green snapshot, or a green
// prefix of a bisection) over a hand-in of a `[blocking]` task, main is fast-forwarded to `develop`'s new tip at once, not left for
// the develop-to-main batch. This is what the coordinating session did by hand on 2026-11-29/30 under those words.
//
// 1. THE BLOCKING HAND-INS of the move: each commit of the first-parent chain `from`..`to` that a hand-in of the pool's log names
//    (its `done` line, `handed_in`), whose feature's tasks as `to` holds them tag one of its tasks `[blocking]`
//    (`l7r_queue::builder_queue::policy::blocking`, T228's tag). None: nothing is done and nothing written.
// 2. `origin/main` FETCHED (a failure is no stop: the last fetched is read) and asked: already holding `to`, or holding every
//    blocking change `develop` holds that it lacks, nothing is done; naming no commit, NO PUSH - a `direct` line with `pushed` false
//    and its `why`, the batch landing it. Never forced, never a merge: main takes `develop`'s tip, a pick of the blocking changes
//    alone (WHAT MAIN TAKES, below; also where main moved since `staging` took it, so is no ancestor of the tip), or nothing.
// 3. THE PUSH, `git push origin <to>:refs/heads/main` in the tier's tree (not forced, so origin itself refuses anything but a
//    fast-forward - a push that loses a race to the lane's own is refused there and recorded, the batch's to land), then THE MIRROR
//    REFRESHED (`Tier::mirror`; in production `scripts/sync-with-main.sh mirror`, its `mirror_refresh`, 464 T106), and ONE `direct`
//    line: `tier`, `id`, `develop` (`to`), `main` (what it stood at), `tasks` (`<feature> <tasks>` a blocking hand-in), `pushed`,
//    and `why` where it did not push, `mirror` (whether the refresh ended clean) where it did.
//
// NO TICKS (486 T06, plan D3; spec US1 scenario 3, FR-003): a hand-in's commit holds its task's tick (486 T05), so main takes
// the tick with the work, whether it takes `develop`'s tip or a pick of the hand-in. Before 486 T06 the route ticked every hand-in it
// put on main in a tick commit of its own pushed after it (461 T233), and a pick's task whose box main lacked on `develop` (468
// T278): the `direct` line's `ticked`, `tick_why` and `carried` and its `direct-tick` owed line are gone with them.
//
// AN OPEN BATCH AWAITING ITS FIX-UP does not hold the route (468 T61, `docs/process/process-decisions.md`, "The direct route lands over a
// batch awaiting its fix-up"): main takes `develop`'s tip, the lane ends that batch as superseded, and the next fix-up it asks
// folds the superseded one's reds and parks its commit as a head start (468 T58, `lane_batch/src/run/fixup/fold.rs`). Waiting would hold a
// blocking hand-in - often the carry of the batch before - for the fix-up's rest and one more gate.
//
// WHAT MAIN TAKES (468 T199): `develop`'s whole tip only where that carries no change but blocking ones - every hand-in of
// `origin/main..<to>` (as a develop-to-main batch forms, less those superseded, ejected or held by main by the carried rule) is
// blocking - and main is an ancestor of the tip. Else main takes THE BLOCKING CHANGES ALONE: each such blocking hand-in picked onto
// `origin/main` in chain order (`git cherry-pick`, which keeps the author's time and subject, so `builder_done::held_by` reads main
// as holding it and the next batch drops it), that pick pushed, the `direct` line naming it `picked` and the changes it
// left `left` - those stay on `develop` for the next develop-to-main batch, its gate and its tier review. A pick that stops (the
// blocking change built on a change it left) pushes nothing: `why` says so and the batch lands it. WHY: on 2026-12-05 468 T198's
// hand-in (check-1199) fast-forwarded main over 463 T194, which reached main with no gate and no batch review, and lane-208, gating
// it, was ended as superseded with its review owed no more. A move with no blocking change of its own still pushes nothing.
//
// PROCESS: COVERAGE_FLOOR_FULL.direct_route_unasked
// WHAT THE ROUTE'S GATE RAN (477 T32): the correctness tier's checks alone, and on `develop`'s tip, not on what main takes - the
// tests of the crates whose own files changed (`rust test --own develop`; not the crates built on them) and the changed guards'
// suites. No coverage, no lint and no dependent crate run before main moves: the GM's ruling that files the route accepts it
// ("if there are e.g. test failures, future runs will catch them", 461 T232). The cost: check-1504 (2026-12-06 23:49:57Z) picked
// 477 T22 onto main as dd2ebaec16 with `features/tasks.rs` line 110 uncovered, and every batch after it went red in its cover-run
// (lane-253 landed nothing; 477 T28 covered the line). The later run that catches such a red is the next batch's gate, which since
// 477 T30 names it the base's (`lane_snapshot/src/run/snapshot/red.rs`'s `base_red`: one repair keyed `main-<tip>`, no batch blamed). Gating the route
// on coverage would be the GM's to rule, as it reverses that acceptance: a coverage run of the picked changes' crates on the pick,
// before the push, at each blocking hand-in's cost in minutes.

use std::path::Path;
use std::process::Command;

use l7r_gate_land_base::branches::{self, short, MAIN};
use l7r_gate_land_carry::pick_copy;
use l7r_queue::builder_queue::policy::on_main;
use serde_json::{json, Value};

use super::{chain, Tier};
use crate::log;
use crate::tier::line;

// The lane log's event of a direct landing (data-model.md's row).
pub const EVENT: &str = "direct";

// git in `tree`: its exit 0 and its stdout and stderr joined.
pub(super) fn git(tree: &Path, args: &[&str]) -> (bool, String) {
    let done = l7r_gate_core::spawn::output(Command::new("git").arg("-C").arg(tree).args(args));
    done.map_or((false, String::new()), |o| {
        let mut said = String::from_utf8_lossy(&o.stdout).into_owned();
        said.push_str(&String::from_utf8_lossy(&o.stderr));
        (o.status.success(), said)
    })
}

// The title of task `id` in a feature's tasks text: the line after `- [ ] <id> ` (or `- [x] `), "" where none is.
fn title<'a>(text: &'a str, id: &str) -> &'a str {
    entry(text, id).unwrap_or("")
}

// The rest of task `id`'s box line in a feature's tasks text, open or ticked; none where it has no box.
fn entry<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|l| {
            ["- [ ] ", "- [x] ", "- [X] "]
                .iter()
                .find_map(|b| l.strip_prefix(b))
        })
        .find_map(|rest| {
            let (head, after) = rest.split_once(' ').unwrap_or((rest, ""));
            (head == id).then_some(after)
        })
}

// Step 1: each hand-in of `chain` whose tasks, as `to` holds them, tag one `[blocking]` - `<feature> <tasks>` and its commit.
pub(super) fn blocking(
    tree: &Path,
    to: &str,
    chain: &[String],
    hand_ins: &[log::HandIn],
) -> Vec<(String, String)> {
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut out = Vec::new();
    for c in chain {
        let Some(h) = hand_ins.iter().rev().find(|h| log::names(&h.commit, c)) else {
            continue;
        };
        // each task's title in its own feature's tasks.md (464 T129)
        let mut any = false;
        for (f, t) in h.owned() {
            if !texts.iter().any(|(g, _)| *g == f) {
                let text = l7r_records::features::tasks::all_text_at(tree, to, &f);
                texts.push((f.clone(), text));
            }
            let text = texts
                .iter()
                .find(|(g, _)| *g == f)
                .map_or("", |(_, x)| x.as_str());
            any |= l7r_queue::builder_queue::policy::blocking(title(text, &t));
        }
        if any {
            out.push((format!("{} {}", h.feature, h.tasks.join(",")), c.clone()));
        }
    }
    out
}

// The production push (step 3): `git push origin <to>:refs/heads/main` in `tree`, never forced; `Err` its last line.
//
// # Errors
//
// The push's refusal or failure, its last line.
pub fn push(tree: &Path, to: &str) -> Result<(), String> {
    let (ok, said) = git(
        tree,
        &["push", "-q", "origin", &format!("{to}:refs/heads/main")],
    );
    if ok {
        return Ok(());
    }
    let last = said
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("git push failed");
    Err(last.trim().to_owned())
}

// The production mirror refresh (step 3): `scripts/sync-with-main.sh mirror` in `tree` (its `mirror_refresh`, 464 T106); `Err`
// its last line.
//
// # Errors
//
// The refresh's failure, its last line.
// PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
pub fn mirror(tree: &Path) -> Result<(), String> {
    let done = Command::new(tree.join("scripts/sync-with-main.sh"))
        .arg("mirror")
        .current_dir(tree)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if done.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&done.stderr).into_owned();
    Err(err
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("the mirror refresh failed")
        .trim()
        .to_owned())
}

// The hand-ins of `chain` (newest hand-in a commit), less those superseded or ejected, in chain order.
pub(super) fn on_chain<'h>(
    common: &Path,
    chain: &[String],
    hand_ins: &'h [log::HandIn],
) -> Vec<&'h log::HandIn> {
    let found: Vec<&log::HandIn> = chain
        .iter()
        .filter_map(|c| hand_ins.iter().rev().find(|h| log::names(&h.commit, c)))
        .filter(|h| !log::superseded(h, hand_ins))
        .collect();
    let commits = found.iter().map(|h| h.commit.clone()).collect();
    let kept = l7r_lane::lane_log::less_ejected(commits, &log::read(common));
    found
        .into_iter()
        .filter(|h| kept.contains(&h.commit))
        .collect()
}

// `h` with only the tasks its commit's message completes (461 T247, `l7r_gate_land_hand_in::completed`): a measurement's
// `Leaves open:` task is never ticked from its done line; a message `dir` cannot read leaves the done line's tasks, as before. A
// task the message builds inside it (`Built here: T<n>`, 451 T307's form, which `make builder-done ALSO=` writes, 468 T161) is
// completed by it too, whatever its `Completes:` line names (477 T198: the promotion's tick adds such tasks to the hand-in's own).
// So is a task its `Leaves open: X -> Y` lines leave open only to rests `dir`'s HEAD holds closed (477 T298,
// `policy::completes::closed_rests`, the reading `make builder-next`'s owed list takes): 477 T01, left open to T270, stood open
// after T270 was withdrawn, the lane's owed tick dropping it here.
#[must_use]
pub fn completed(dir: &Path, h: &log::HandIn) -> log::HandIn {
    let (read, message) = git(dir, &["show", "-s", "--format=%B", &h.commit]);
    let tasks = if read {
        let kept = l7r_gate_land_hand_in::completed(&h.feature, &h.tasks, &message);
        let inside = on_main::inside(&h.feature, &message);
        let built = |t: &String| {
            let (f, id) = l7r_base::names::own(&h.feature, t);
            inside.iter().any(|(g, u, _)| g == f && u == id)
        };
        // 477 T298: or left open only to rests the tree's HEAD holds closed (ticked, or withdrawn), read only when one is asked
        let open =
            std::cell::RefCell::new(std::collections::BTreeMap::<String, Vec<String>>::new());
        let is_open = |(k, t): &(String, String)| {
            open.borrow_mut()
                .entry(k.clone())
                .or_insert_with(|| open_ids(dir, k))
                .contains(t)
        };
        let rest_closed = |t: &String| {
            let (f, id) = l7r_base::names::own(&h.feature, t);
            let own = (f.to_owned(), id.to_owned());
            l7r_queue::builder_queue::policy::completes::closed_rests(
                &h.feature, &own, &message, &is_open,
            )
            .is_some()
        };
        h.tasks
            .iter()
            .filter(|t| kept.contains(t) || built(t) || rest_closed(t))
            .cloned()
            .collect()
    } else {
        h.tasks.clone()
    };
    log::HandIn { tasks, ..h.clone() }
}

// The open task ids of feature `key` as `dir`'s HEAD holds them (477 T298): none where its directory is missing.
fn open_ids(dir: &Path, key: &str) -> Vec<String> {
    l7r_records::features::tasks::all_text_at(dir, "HEAD", key)
        .lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(l7r_records::features::tasks::line_id)
        .map(str::to_owned)
        .collect()
}

// The hand-ins `to` holds that `main` lacks (`git rev-list --topo-order --reverse main..to`, as a develop-to-main batch forms), less
// those superseded or ejected and those `main` holds by the carried rule, split (WHAT MAIN TAKES): the blocking ones, to pick, and
// the rest, left for the batch - each in chain order.
fn split<'h>(
    common: &Path,
    tree: &Path,
    (main, to): (&str, &str),
    hand_ins: &'h [log::HandIn],
) -> (Vec<&'h log::HandIn>, Vec<&'h log::HandIn>) {
    let span: Vec<String> = git(
        tree,
        &[
            "rev-list",
            "--topo-order",
            "--reverse",
            &format!("{main}..{to}"),
        ],
    )
    .1
    .lines()
    .map(str::to_owned)
    .collect();
    let on = on_chain(common, &span, hand_ins);
    let names: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = l7r_gate_task_base::held::held_by(tree, main, &names);
    let blocking: Vec<String> = blocking(tree, to, &span, hand_ins)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    on.into_iter()
        .filter(|h| !held.contains(&h.commit))
        .partition(|h| blocking.iter().any(|c| log::names(&h.commit, c)))
}

// `<feature> <tasks>` of each hand-in.
fn named(hs: &[&log::HandIn]) -> Vec<String> {
    hs.iter()
        .map(|h| format!("{} {}", h.feature, h.tasks.join(",")))
        .collect()
}

// THE BLOCKING CHANGES ALONE (WHAT MAIN TAKES): `tree` detached at `main` and each of `picks` picked onto it in turn by `land`'s
// `pick_copy`, no box main holds laid again (477 T186) - its new HEAD, or why a pick stopped (aborted, the tree reset).
pub(super) fn pick(tree: &Path, main: &str, picks: &[&log::HandIn]) -> Result<String, String> {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", main]);
    for h in picks {
        // a box main already holds is not laid again where git's merge would append it (477 T186, `land`'s `pick_copy`)
        if !matches!(pick_copy(tree, &h.commit), Ok(Some(_))) {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard"]);
            return Err(format!(
                "the blocking change {} ({} {}) does not apply to {MAIN} ({}) without the change(s) develop holds ahead of it",
                short(&h.commit),
                h.feature,
                h.tasks.join(","),
                short(main)
            ));
        }
    }
    Ok(git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned())
}

// The direct route over `develop`'s move `from` -> `to` of snapshot `id` (the module's doc): true where main was pushed (to `to`, or a pick of its blocking changes).
//
// # Errors
//
// A line that could not be written.
pub(super) fn after(t: &Tier, tree: &Path, id: &str, from: &str, to: &str) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::lines_of(&t.common.join(l7r_base::names::POOL_LOG)));
    let found = blocking(tree, to, &chain(tree, from, to), &hand_ins);
    if found.is_empty() {
        return Ok(false);
    }
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    let main = branches::tip(tree, MAIN)?.unwrap_or_default();
    let ancestor = |a: &str, b: &str| git(tree, &["merge-base", "--is-ancestor", a, b]).0;
    if !main.is_empty() && ancestor(to, &main) {
        return Ok(false);
    }
    let (picks, left) = if main.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        split(t.common, tree, (&main, to), &hand_ins)
    };
    // main holds every blocking change develop holds that it lacks (picked there by another route): nothing to do
    if !main.is_empty() && picks.is_empty() {
        return Ok(false);
    }
    let tasks: Vec<&str> = found.iter().map(|(t, _)| t.as_str()).collect();
    let mut fields = json!({"id": id, "develop": to, "main": main, "tasks": tasks});
    let refused = |e: String| format!("the push was refused or failed: {e} - left to the batch");
    // what main took: `develop`'s tip, or a pick of its blocking changes
    let pushed = if main.is_empty() {
        Err(format!(
            "{MAIN} names no commit - nothing to fast-forward; left to the batch"
        ))
    } else if left.is_empty() && ancestor(&main, to) {
        (t.push)(tree, to).map_err(refused)
    } else {
        fields["left"] = json!(named(&left));
        pick(tree, &main, &picks)
            .map_err(|e| format!("{e} - left to the batch"))
            .and_then(|head| {
                fields["picked"] = Value::from(head.as_str());
                (t.push)(tree, &head).map_err(refused)
            })
    };
    fields["pushed"] = Value::from(pushed.is_ok());
    match &pushed {
        // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
        // each hand-in's commit holds its tick (486 T05): main takes it with the work, and the route ticks nothing (486 T06)
        Ok(()) => {
            // PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
            let refreshed = (t.mirror)(tree);
            fields["mirror"] = Value::from(refreshed.is_ok());
            if let Err(e) = refreshed {
                fields["mirror_why"] = Value::from(e);
            }
        }
        Err(why) => fields["why"] = Value::from(why.as_str()),
    }
    line(t.common, EVENT, &fields)?;
    Ok(pushed.is_ok())
}
