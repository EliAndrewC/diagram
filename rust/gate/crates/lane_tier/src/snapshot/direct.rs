// The direct route of the blocking class: where the correctness tier moves `develop` (a green snapshot, or a green prefix of a
// bisection) over a hand-in of a `[blocking]` task, main takes the blocking work at once and does not wait for the
// develop-to-main batch. Such a task holds up all other work, which costs more than a red that a later run would catch.
//
// 1. The blocking hand-ins of the move: each commit of the first-parent chain `from`..`to` that a hand-in of the pool's log names
//    (its `done` line, `handed_in`), where the feature's tasks as `to` holds them tag one of its tasks `[blocking]`
//    (`karo_queue::builder_queue::policy::blocking`). Where there is none, nothing is done and nothing written.
// 2. `origin/main` is fetched and read; where the fetch fails, the last one fetched is read, and a push from a stale one is
//    refused by origin. Where main already holds `to`, or every blocking change `develop` holds, nothing is done. Where it names
//    no commit there is no push: a `direct` line with `pushed` false and its `why`, and the batch lands the work.
// 3. The push, `git push origin <commit>:refs/heads/main` in the tier's tree. It is not forced, so origin refuses anything but a
//    fast-forward: a push that loses a race to the lane's own is refused there and recorded, and the batch lands the work. Then
//    the mirror is refreshed (`Tier::mirror`; in production `scripts/sync-with-main.sh mirror`), and one `direct` line written:
//    `tier`, `id`, `develop` (`to`), `main` (what it stood at), `tasks` (`<feature> <tasks>` for each blocking hand-in),
//    `pushed`, `why` where it did not push, and `mirror` (whether the refresh ended clean) where it did.
//
//    Before the push the audit register's delta check is asked of what main would take ([`audited`]), since no landing asks it on
//    this road. A change it refuses is not pushed: the line says the check's first finding, and the batch, whose push table asks
//    again, lands the work or sends it back.
//
// The route ticks nothing: a hand-in's commit holds its task's tick, so main takes the tick with the work, whether it takes
// `develop`'s tip or a pick of the hand-in.
//
// An open batch that awaits its fix-up does not hold the route (`docs/process/process-decisions.md`, "The direct route lands over
// a batch awaiting its fix-up"). Main moves, the lane ends that batch as superseded, and the next fix-up it asks for folds in the
// superseded one's reds and parks its commit as a head start (`lane_batch/src/run/fixup/fold.rs`). Waiting would hold a blocking
// hand-in, often the carry of the batch before, for the rest of the fix-up and one more gate.
//
// What main takes: `develop`'s whole tip only where main is an ancestor of it and every hand-in of `origin/main..<to>` is
// blocking, less those superseded, ejected or already held by main. Otherwise main takes the blocking changes alone, since any
// other change would reach main with no gate and no batch review. Each is picked onto `origin/main` in chain order with
// `pick_copy`, which keeps the author's time and subject, so that `held::held_by` reads main as holding it and the next batch
// drops it. The `direct` line names that pick `picked` and the changes it left `left`; those stay on `develop` for the next
// develop-to-main batch, its gate and its tier review. A change that does not apply, because it was built on one left behind, is
// passed over: the others are picked, the line names it in `stuck`, and it is not tried again while main stands where the route saw
// or put it. One the audit register refuses is passed over too, its reason in `refused`. Nothing is pushed only where none is left,
// and `why` says so. The batch lands each one passed over.
//
// PROCESS: COVERAGE_FLOOR_FULL.direct_route_unasked
// What has run before main moves is the correctness tier's checks alone, and on `develop`'s tip, not on what main takes: the
// tests of the crates whose own files changed and of those naming what they altered (`rust test --own develop`), and the changed
// guards' suites. No coverage, no lint and no other dependent crate runs. So a pick can put an uncovered line on main, and the next
// batch's gate goes red on it. That gate names the red as the base's (`base_red` in `lane_snapshot/src/run/snapshot/red.rs`: one
// repair keyed `main-<tip>`, no batch blamed). This is accepted, because a coverage run of the picked changes' crates before the
// push would cost each blocking hand-in minutes.

use std::path::Path;
use std::process::Command;

use karo_gate_land_base::branches::{self, short, MAIN};
use karo_gate_land_carry::pick_copy;
use karo_gate_land_filing::file_staged::register;
use karo_queue::builder_queue::policy::on_main;
use serde_json::{json, Value};

use super::{chain, Tier};
use crate::log;
use crate::tier::line;

// The lane log's event of a direct landing.
pub const EVENT: &str = "direct";

// git in `tree`: its exit 0 and its stdout and stderr joined.
pub(super) fn git(tree: &Path, args: &[&str]) -> (bool, String) {
    let done = karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(tree).args(args));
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
        // each task's title in its own feature's tasks.md
        let mut any = false;
        for (f, t) in h.owned() {
            if !texts.iter().any(|(g, _)| *g == f) {
                let text = karo_records::features::tasks::all_text_at(tree, to, &f);
                texts.push((f.clone(), text));
            }
            let text = texts
                .iter()
                .find(|(g, _)| *g == f)
                .map_or("", |(_, x)| x.as_str());
            any |= karo_queue::builder_queue::policy::blocking(title(text, &t));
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

// The production mirror refresh (step 3): `scripts/sync-with-main.sh mirror`, the tree's or the running build's, in `tree`; `Err`
// its last line.
//
// # Errors
//
// The refresh's failure, its last line.
// PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
pub fn mirror(tree: &Path) -> Result<(), String> {
    let script = karo_os::kept_build::script(tree, "scripts/sync-with-main.sh");
    let done = Command::new(script)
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
    let kept = karo_lane::lane_log::less_ejected(commits, &log::read(common));
    found
        .into_iter()
        .filter(|h| kept.contains(&h.commit))
        .collect()
}

// `h` with only the tasks its commit's message completes (`karo_gate_land_hand_in::completed`), so that a task a message leaves
// open, as a measurement's `Leaves open:` does, is not ticked from the `done` line. Where `dir` cannot read the message, the
// `done` line's tasks stand.
//
// Two kinds of task count as completed as well. One is a task the message says was built inside it (`Built here: T<n>`, which
// `make builder-done ALSO=` writes), whatever its `Completes:` line names. The other is a task its `Leaves open: X -> Y` lines
// leave open only to rests that `dir`'s HEAD holds closed (`policy::completes::closed_rests`, the reading that `make
// builder-next`'s owed list takes): left out here, it would stay open for good once its last rest was withdrawn.
#[must_use]
pub fn completed(dir: &Path, h: &log::HandIn) -> log::HandIn {
    let (read, message) = git(dir, &["show", "-s", "--format=%B", &h.commit]);
    let tasks = if read {
        let kept = karo_gate_land_hand_in::completed(&h.feature, &h.tasks, &message);
        let inside = on_main::inside(&h.feature, &message);
        let built = |t: &String| {
            let (f, id) = karo_text::names::own(&h.feature, t);
            inside.iter().any(|(g, u, _)| g == f && u == id)
        };
        // or left open only to rests the tree's HEAD holds closed (ticked, or withdrawn); a feature's open tasks are read only
        // when one is asked for
        let open =
            std::cell::RefCell::new(std::collections::BTreeMap::<String, Vec<String>>::new());
        let is_open = |(k, t): &(String, String)| {
            open.borrow_mut()
                .entry(k.clone())
                .or_insert_with(|| open_ids(dir, k))
                .contains(t)
        };
        let rest_closed = |t: &String| {
            let (f, id) = karo_text::names::own(&h.feature, t);
            let own = (f.to_owned(), id.to_owned());
            karo_queue::builder_queue::policy::completes::closed_rests(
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

// The open task ids of feature `key` as `dir`'s HEAD holds them: none where its directory is missing.
fn open_ids(dir: &Path, key: &str) -> Vec<String> {
    karo_records::features::tasks::all_text_at(dir, "HEAD", key)
        .lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(karo_records::features::tasks::line_id)
        .map(str::to_owned)
        .collect()
}

// The hand-ins `to` holds that `main` lacks (`git rev-list --topo-order --reverse main..to`, as a develop-to-main batch forms),
// less those superseded or ejected and those `main` already holds, split in two: the blocking ones, to pick, and the rest, left
// for the batch. Each is in chain order.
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
    let held = karo_gate_task_base::held::held_by(tree, main, &names);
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

// What [`pick`] made: `head` the commit main would take, `took` the changes in it, and `stuck` the commit of each that does not apply.
#[derive(Debug)]
pub(super) struct Picked<'h> {
    pub(super) head: String,
    pub(super) took: Vec<&'h log::HandIn>,
    pub(super) stuck: Vec<String>,
}

// The blocking changes alone (the module's doc, what main takes): `tree` detached at `main` and each of `picks` picked onto it in
// turn, but those `known` not to apply. One that does not apply is taken back out and joins `stuck`, and the next is picked on what
// the others made: were the first to fail the end, it would keep back every later one until a batch lands (S2458). Where none
// applied, `took` is empty and `head` is `main`.
pub(super) fn pick<'h>(
    tree: &Path,
    main: &str,
    picks: &[&'h log::HandIn],
    known: &[String],
) -> Picked<'h> {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", main]);
    let (mut took, mut stuck) = (Vec::new(), Vec::new());
    for h in picks {
        // below, `pick_copy` and no plain cherry-pick: git's merge would append a second time a task line that main already holds
        if known.contains(&h.commit) {
            stuck.push(h.commit.clone());
        } else if matches!(pick_copy(tree, &h.commit), Ok(Some(_))) {
            took.push(*h);
        } else {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard"]);
            stuck.push(h.commit.clone());
        }
    }
    let head = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    Picked { head, took, stuck }
}

// The changes the last `direct` line of `lines` found not to apply, where `main` is the one it read or the one it pushed. They are
// not tried again: what such a change is built on stands before it in the chain, so it was tried or left before it, and no later
// pick brings it. Each try costs seconds, 356 s for 74 of them (measured 2026-12-28), and promotion waits for the route.
pub(super) fn known(lines: &[Value], main: &str) -> Vec<String> {
    let last = lines.iter().rfind(|l| l["event"] == EVENT);
    last.filter(|l| l["main"] == main || (l["pushed"] == true && l["picked"] == main))
        .and_then(|l| l["stuck"].as_array())
        .map_or_else(Vec::new, |all| {
            all.iter()
                .filter_map(|c| c.as_str().map(str::to_owned))
                .collect()
        })
}

// Why nothing was picked: how many changes do not apply, and by name those tried now, not `known` before.
fn none_applies(main: &str, picks: &[&log::HandIn], known: &[String]) -> String {
    let tried: Vec<String> = picks
        .iter()
        .filter(|h| !known.contains(&h.commit))
        .map(|h| format!("{} ({} {})", short(&h.commit), h.feature, h.tasks.join(",")))
        .collect();
    format!(
        "none of {} blocking change(s) applies to {MAIN} ({}) without the change(s) develop holds ahead of it; tried now: {}",
        picks.len(),
        short(main),
        tried.join(", ")
    )
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
// What of `made` the audit register passes: its commit, and why each change left out of it was refused. The whole is asked first.
// Where it is refused and holds several changes, each is picked and asked in turn, and a refused one is left out, so that it
// does not keep back the rest. `Err` where no change passes.
fn vouched(tree: &Path, main: &str, made: &Picked) -> Result<(String, Vec<String>), String> {
    let Err(whole) = audited(tree, main, &made.head) else {
        return Ok((made.head.clone(), Vec::new()));
    };
    if made.took.len() == 1 {
        return Err(whole);
    }
    let (mut at, mut refused) = (main.to_owned(), Vec::new());
    for h in &made.took {
        let one = pick(tree, &at, &[h], &[]);
        let asked = if one.took.is_empty() {
            Err("built on a refused change".to_owned())
        } else {
            audited(tree, main, &one.head)
        };
        match asked {
            Ok(()) => at = one.head,
            Err(e) => refused.push(format!("{} {}: {e}", h.feature, h.tasks.join(","))),
        }
    }
    if at == main {
        return Err(refused.join("; "));
    }
    Ok((at, refused))
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
// Whether the audit register's delta check passes `commit`, what main at `main` would take: `Err` its first finding. The check reads a
// tree's files, so `tree` is brought to `commit` first; where that or the check's own git fails, nothing has vouched for the commit
// and it is refused too.
pub(super) fn audited(tree: &Path, main: &str, commit: &str) -> Result<(), String> {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let (at, said) = git(tree, &["checkout", "-q", "--detach", commit]);
    let found = if at {
        register::asked(tree, main, commit).map(|said| said.refused)
    } else {
        Err(said.trim().to_owned())
    };
    let found = found.map_err(|e| format!("the audit register could not be asked: {e}"))?;
    // a finding opens the refusal only where there are several, and always closes it (`adder_named_last`); between them is the advice
    let first = found.iter().find(|l| l.contains("REFUSED"));
    first.or(found.last()).map_or(Ok(()), |l| Err(l.clone()))
}

// PROCESS: COVERAGE_FLOOR_FULL.direct_route_unasked
// The commit main takes where it cannot take `develop`'s tip: the changes of `picks` that apply and that the audit register passes.
// `fields` gets `picked` that commit, `stuck` those that do not apply and `refused` why the register left one out.
fn picked(
    common: &Path,
    tree: &Path,
    main: &str,
    picks: &[&log::HandIn],
    fields: &mut Value,
) -> Result<String, String> {
    let known = known(&log::read(common), main);
    let made = pick(tree, main, picks, &known);
    if !made.stuck.is_empty() {
        fields["stuck"] = json!(made.stuck);
    }
    if made.took.is_empty() {
        return Err(none_applies(main, picks, &known));
    }
    fields["picked"] = Value::from(made.head.as_str());
    let (head, refused) = vouched(tree, main, &made)?;
    if !refused.is_empty() {
        fields["picked"] = Value::from(head.as_str());
        fields["refused"] = json!(refused);
    }
    Ok(head)
}

// The direct route over `develop`'s move `from` -> `to` of snapshot `id` (the module's doc): true where main was pushed (to `to`, or a pick of its blocking changes).
//
// # Errors
//
// A line that could not be written.
pub(super) fn after(t: &Tier, tree: &Path, id: &str, from: &str, to: &str) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::pool(t.common));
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
    let push = |commit: &str| {
        (t.push)(tree, commit).map_err(|e| format!("the push was refused or failed: {e}"))
    };
    // what main took: `develop`'s tip, or a pick of its blocking changes
    let pushed = if main.is_empty() {
        Err(format!("{MAIN} names no commit - nothing to fast-forward"))
    } else if left.is_empty() && ancestor(&main, to) {
        audited(tree, &main, to).and_then(|()| push(to))
    } else {
        fields["left"] = json!(named(&left));
        picked(t.common, tree, &main, &picks, &mut fields).and_then(|head| push(&head))
    }
    .map_err(|e| format!("{e} - left to the batch"));
    fields["pushed"] = Value::from(pushed.is_ok());
    match &pushed {
        // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
        // each hand-in's commit holds its tick: main takes it with the work, and the route ticks nothing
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
