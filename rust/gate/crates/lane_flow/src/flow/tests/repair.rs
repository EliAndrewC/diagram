// AN EJECTED TASK'S REPAIR HANDED IN FROM THE TREE ITS TASK HOLDS: T01 is handed in and ejected from `staging` (its repair filed), then its
// repair is built in a pool tree held as 900 T01 whose last brief names `REPAIR=<the repair>`, as `make builder-brief T=T01 F=900 KIND=fix
// REPAIR=` leaves it. It hands in under `T=T01 F=900` and its tick takes T01: that hand-in is the repair's. A tick of an ejected task is
// otherwise refused, being its repair's alone, so without this such a repair could not be handed in at all. A tree whose brief names no
// repair is refused, the refusal naming the brief and the hand-in that land the repair, and `T=<the repair> F=main` names the tree that
// holds it.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::Reply;
use karo_gate_land_carry::eject_revert::{eject, Ejected, Ejection};
use karo_text::builder_pool;
use serde_json::json;

use super::{handed, World, DEVELOP, FEATURE, STAGING};

// T01 handed in and ejected from `staging` by a revert: the repair the ejection filed.
pub(super) fn ejected(w: &World) -> String {
    ejected_for(w, ("red", "notes/flow.txt"))
}

// The same, ejected for `why`, the repair asking `unit`.
fn ejected_for(w: &World, (why, unit): (&str, &str)) -> String {
    w.review_t01();
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.ticked_at(STAGING, "T01"));
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", &change]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-1".to_owned(),
        why: why.to_owned(),
        units: vec![unit.to_owned()],
        ..Ejection::default()
    };
    let out = eject(&lane, "2026-12-16T16:10:24Z", &e).unwrap();
    assert!(matches!(out, Ejected::Reverted { .. }), "{out:?}");
    assert!(!w.ticked_at(STAGING, "T01"));
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    entries[0]["repair"].as_str().unwrap().to_owned()
}

// The pool tree held again as 900 T01 at `staging`'s tip, its last brief naming `repair` (none: a brief with no `REPAIR=`).
fn held_as_task(w: &World, repair: Option<&str>) {
    held_as(w, (FEATURE, "T01"), repair);
}

// The pool tree held again as `feature`'s `task` at `staging`'s tip, its last brief naming `repair`.
pub(super) fn held_as(w: &World, (feature, task): (&str, &str), repair: Option<&str>) {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let mut trees = builder_pool::read_all(&w.common);
    trees.retain(|t| t.tree != w.tree);
    trees.push(builder_pool::Tree {
        tree: w.tree.clone(),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let tree = w.tree.to_string_lossy();
    let detail = format!("{feature} {task}");
    let mut brief = json!({"utc": "2026-12-16T16:28:31Z", "event": "brief", "tree": tree, "detail": detail, "kind": "fix"});
    if let Some(r) = repair {
        brief["repair"] = json!(r);
    }
    let take =
        json!({"utc": "2026-12-16T16:28:30Z", "event": "take", "tree": tree, "detail": detail});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{take}\n{brief}\n")).unwrap();
}

// `make builder-done T=<task> F=<feature>` from the pool tree, T01's work written again.
pub(super) fn hand_in_as(w: &World, task: &str, feature: &str) -> Reply {
    karo_gate_core::ci::fixtures::put(&w.tree, super::WORK, "the flow's work\n");
    let args = [task.to_owned(), feature.to_owned()];
    let var = |name: &str| match name {
        "MSG" => super::MSG.to_owned(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&args, &w.tree, &var)
}

// The file whose lack turns the crate `notes` red.
pub(super) const MENDED: &str = "notes/mended.txt";

// `file` committed on `staging`'s tip: a later hand-in.
fn onto_staging(w: &World, file: &str) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::put(&lane, file, "later\n");
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", &format!("900: {file}")]);
    let tip = git(&lane, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
}

// The exit of a check of `notes` in `tree`: red while it lacks [`MENDED`], the snapshot's run writing its red Phase line.
pub(super) fn notes_red(w: &World, tree: &Path, target: &str) -> i32 {
    if tree.join(MENDED).exists() {
        return 0;
    }
    if target == "rust-test" {
        let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
        let line = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
            "clone": tree.to_string_lossy(), "crates": ["notes"]});
        karo_gate_core::ci::fixtures::put(
            &w.common,
            "karo-events/_unassigned.jsonl",
            &format!("{line}\n"),
        );
    }
    2
}

// The pool tree held as `main <repair>` at `staging`'s tip, its work [`MENDED`], handed in.
fn repair_handed_in(w: &World, repair: &str) {
    held_as(w, ("main", repair), Some(repair));
    karo_gate_core::ci::fixtures::put(&w.tree, MENDED, "mended\n");
    handed(&hand_in_as(w, repair, "main"));
}

// DEVELOP'S REPAIR HANDED IN WHILE A LATER SNAPSHOT'S SAME RED IS READ: the tier's red, `develop`'s own, files r1; during the next
// snapshot's red r1's hand-in reaches `staging`, so the red joins it - no second repair - and the snapshot after that, which holds the
// hand-in, is green and moves `develop`.
#[test]
fn develop_s_repair_handed_in_while_its_red_is_read_again_is_joined_and_the_next_snapshot_is_green()
{
    let w = World::new("flow-repair-since");
    handed(&w.hand_in());
    assert!(w.promote());
    onto_staging(&w, "notes/one.txt");
    assert!(w.promote_by(&|tree, target| notes_red(&w, tree, target)));
    let repairs = || karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(repairs().len(), 1, "{:?}", repairs());
    assert_eq!(repairs()[0]["why"], "develop");
    onto_staging(&w, "notes/two.txt");
    // once, though the red is run on the tip and then on develop
    let once = std::cell::Cell::new(false);
    assert!(w.promote_by(&|tree, target| {
        if target != "rust-test" && !once.replace(true) {
            repair_handed_in(&w, "r1");
        }
        notes_red(&w, tree, target)
    }));
    assert_eq!(repairs().len(), 1, "{:?}", repairs());
    assert!(w.promote_by(&|tree, target| notes_red(&w, tree, target)));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{MENDED}")]);
}

// The one walk of an ejected task's repair, each way it can be handed in asked in turn: no tree holds the task, a tree holds it briefed
// with no repair, and a tree holds it briefed with the repair, whose hand-in ticks the task.
#[test]
fn an_ejected_task_s_repair_is_refused_by_name_until_its_tree_is_briefed_with_it_and_ticks_the_task(
) {
    let w = World::new("flow-repair");
    let repair = ejected(&w);
    refused_with_no_tree(&w, &repair);
    // a hold with no repair named builds on no ejected change: its task branch is the carry's, gone as a landing leaves it
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    held_as_task(&w, None);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    held_as_task(&w, Some(&repair));
    let there = format!(
        "{} is held as 900 T01, its last brief naming REPAIR={repair}: make builder-done T=T01 F=900 there is {repair}'s hand-in",
        w.tree.display()
    );
    refused_by_id(&w, &repair, &there);
    let said = hand_in_as(&w, "T01", FEATURE);
    handed(&said);
    assert!(
        w.ticked_at(STAGING, "T01"),
        "{}\n{}",
        said.stdout,
        said.stderr
    );
}

// T01 EJECTED WHILE ITS BUILDER WORKS: the builder the runner launched into the tree is told of the repair as the tier owes it, with no second one
// started and the watchdog calling the repair waiting. It is refused its hand-in, runs the brief that refusal
// names on its own tree, keeps the tree and its work, and hands in the repair, which ticks T01. No second builder is briefed.
#[test]
fn a_builder_whose_task_is_ejected_takes_up_the_repair_in_its_tree_and_hands_it_in() {
    let w = World::new("flow-taken-up");
    let repair = ejected(&w);
    held_as_task(&w, None);
    let base = w.tip(STAGING);
    let start = "staging".to_owned();
    builder_pool::set_started(&w.common, &w.tree, &builder_pool::Started { start, base }).unwrap();
    // its task branch is the carry's, gone as a landing leaves it, for the refusal to be the tick's
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    let home = w.root.parent().unwrap();
    let env = karo_gate_task_tree::builder_tree::Env {
        lane_agent: true,
        ..karo_gate_task_tree::world::staged(home)
    };
    let put = karo_gate_core::ci::fixtures::put;
    // the tier reads the kernel's own processes, so its builder is a real one that sleeps
    let mut at_work = std::process::Command::new("sleep")
        .arg("60")
        .env("KARO_LANE_AGENT", "run-900-T01")
        .spawn()
        .unwrap();
    let pid = at_work.id();
    let line = json!({"utc": "2026-12-26T07:07:35Z", "tree": w.tree, "pid": pid, "marker": "run-900-T01", "agent_log": "/l/a.log"});
    put(
        &w.common,
        "karo-lane/agents/launched.jsonl",
        &format!("{line}\n"),
    );
    told_of(&w, &repair);
    at_work.kill().unwrap();
    at_work.wait().unwrap();
    put(
        &env.proc,
        &format!("{pid}/stat"),
        &format!("{pid} (claude) S 1 1\n"),
    );
    put(
        &env.proc,
        &format!("{pid}/environ"),
        "KARO_LANE_AGENT=run-900-T01\0",
    );
    let me = std::process::id();
    put(
        &env.proc,
        &format!("{me}/stat"),
        &format!("{me} (karo-gate) S {pid} 1\n"),
    );
    let ask = ["T01", FEATURE, "fix", "", "", "", "", "", &repair].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    let stands = karo_gate_lane_watch::watchdog::idle::live::repair(&w.common, &repair);
    assert_eq!(stands, karo_gate_lane_watch::watchdog::idle::Repair::Worked);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
}

// The tier owes `repair` while the run list's builder works on T01 in the tree: that builder is left the word with the brief to run, no
// session is woken, and the watchdog reads the repair as waiting for it.
fn told_of(w: &World, repair: &str) {
    use karo_gate_lane_dispatch::dispatch::builder::tier::owe;
    let sent = json!({"utc": "2026-12-26T07:07:35Z", "event": "move", "move": "run-dispatch", "task": "900 T01", "agent_log": "/l/a.log", "builder": w.tree});
    let log = karo_text::names::lane_dir(&w.common).join(karo_text::names::LANE_LOG);
    let was = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{was}{sent}\n")).unwrap();
    let fields = json!({"id": "check-1", "why": "check-red", "repair": repair, "line": "red"});
    assert_eq!(owe(&w.common, &|_| None, &fields), Ok(None));
    let owed = karo_lane::lane_log::lines_of(&log).pop().unwrap();
    assert_eq!(owed[karo_lane::lane_wake::INFO], true, "{owed}");
    let note = std::fs::read_to_string(karo_lane_facts::repair_note::file(&w.common, "900 T01"));
    let note: serde_json::Value = serde_json::from_str(&note.unwrap()).unwrap();
    assert_eq!(note["marker"], "run-900-T01");
    let brief = note["brief"].as_str().unwrap();
    assert!(brief.ends_with(&format!("REPAIR={repair}")), "{brief}");
    let stands = karo_gate_lane_watch::watchdog::idle::live::repair(&w.common, repair);
    let said = format!("{stands:?}");
    assert!(
        said.contains("Unworked(\"it waits for the builder of 900 T01 in "),
        "{said}"
    );
}

// T01 EJECTED, ITS RUN-LIST BUILDER ENDED WITH THE HAND-IN REFUSED, its work left uncommitted in the tree: once the runner logs that end the
// repair is offered, its brief takes the tree up with the work, and its hand-in ticks T01. Nobody frees the tree.
#[test]
fn an_ejected_task_s_repair_takes_up_the_tree_its_ended_builder_left_and_hands_it_in() {
    let w = World::new("flow-left");
    let repair = ejected(&w);
    held_as_task(&w, None);
    // its task branch is the carry's, gone as a landing leaves it, for the refusal to be the tick's
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        "2026-12-16T16:28:30Z".clone_into(&mut t.since);
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let base = w.tip(STAGING);
    let start = "staging".to_owned();
    builder_pool::set_started(&w.common, &w.tree, &builder_pool::Started { start, base }).unwrap();
    let put = karo_gate_core::ci::fixtures::put;
    put(&w.tree, "notes/left.txt", "left\n");
    let ready = || {
        let offer = karo_queue::builder_queue::repairs::offer(&w.common, &trees);
        offer.ready.iter().any(|r| r.id == repair)
    };
    let log = "karo-lane/lane.jsonl";
    let more = |line: serde_json::Value| {
        let was = std::fs::read_to_string(w.common.join(log)).unwrap();
        put(&w.common, log, &format!("{was}{line}\n"));
    };
    more(
        json!({"utc": "2026-12-16T16:28:32Z", "event": "move", "move": "run-dispatch", "task": format!("{FEATURE} T01"), "agent_log": "/l/a.log", "builder": w.tree}),
    );
    assert!(!ready());
    more(
        json!({"utc": "2026-12-16T17:00:00Z", "event": "move", "move": "run-ended", "agent_log": "/l/a.log"}),
    );
    assert!(ready());
    let env = karo_gate_task_tree::world::staged(w.root.parent().unwrap());
    let ask = ["T01", FEATURE, "fix", "", "", "", "", "", &repair].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
    git(
        &w.root,
        &["cat-file", "-e", &format!("{STAGING}:notes/left.txt")],
    );
}

// `T=<the repair> F=main` refused, its refusal holding `words`.
fn refused_by_id(w: &World, repair: &str, words: &str) {
    let said = hand_in_as(w, repair, "main");
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(words), "{}", said.stderr);
}

// The repair's id, where no tree holds its task, names the handout.
fn refused_with_no_tree(w: &World, repair: &str) {
    let handout = format!("{repair} is 900 T01's repair and no tree holds it: make builder-next hands one out (make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}), carry in the work a stopped hand-in kept at refs/karo/hand-in/900-T01, then make builder-done T=T01 F=900 from it");
    refused_by_id(w, repair, &handout);
}

// The tree held as the task with no repair in its brief is refused, naming the commands that land it, and the repair's own id names the
// tree that holds its task, and the hand-in to run there.
fn refused_unbriefed(w: &World, repair: &str) {
    let said = hand_in_as(w, "T01", FEATURE);
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let brief = format!("make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}");
    assert!(said.stderr.contains(&brief), "{}", said.stderr);
    assert!(
        said.stderr
            .contains("refs/karo/hand-in/900-T01, then make builder-done T=T01 F=900"),
        "{}",
        said.stderr
    );
    assert!(!w.ticked_at(STAGING, "T01"));
    let there = format!(
        "{} is held as 900 T01: brief it with REPAIR={repair} (make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}), then make builder-done T=T01 F=900 there",
        w.tree.display()
    );
    refused_by_id(w, repair, &there);
}

// DEVELOP'S OWN RED THAT A KEPT GREEN HIDES: the stand-in answers a run of one crate from its kept green unless it is asked fresh, as the
// real tool would for a test that turned red from the host's own state. The probe asks fresh, so the red is owed as `develop`'s one repair
// and the hand-in on `staging` is not ejected.
#[test]
fn develop_s_own_red_is_found_by_a_fresh_probe_and_no_hand_in_is_blamed() {
    let w = World::new("flow-repair-kept");
    handed(&w.hand_in());
    assert!(w.promote());
    onto_staging(&w, "notes/one.txt");
    let staged = w.tip(STAGING);
    assert!(w.promote_by(&|tree, target| {
        let kept = target.contains("CRATE=") && !target.contains("KARO_RUST_FRESH=1");
        i32::from(!kept) * notes_red(&w, tree, target)
    }));
    let repairs = karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(w.tip(STAGING), staged, "nothing ejected");
}

// DEVELOP'S OWN RED MENDED BEFORE ITS REPAIR IS FILED: the mend reaches `staging` while `develop` is probed, so the repair's red test
// passes on `staging`'s tip, and the repair is answered with no builder.
#[test]
fn a_repair_whose_red_staging_already_mended_is_closed_with_no_builder() {
    let w = World::new("flow-repair-mended");
    handed(&w.hand_in());
    assert!(w.promote());
    onto_staging(&w, "notes/one.txt");
    let mended = std::cell::Cell::new(false);
    assert!(w.promote_by(&|tree, target| {
        let code = notes_red(&w, tree, target);
        if target.contains("CRATE=") && !mended.replace(true) {
            onto_staging(&w, MENDED);
        }
        code
    }));
    let repairs = karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
}

// `line` appended to the pool's log.
fn pool_line(w: &World, line: &serde_json::Value) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{text}{line}\n")).unwrap();
}

// The correctness tier's ejection of `change`, red in snapshot `batch`.
fn red(change: &str, batch: &str) -> Ejection {
    Ejection {
        branch: STAGING.to_owned(),
        change: change.to_owned(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: change.to_owned(),
        batch: batch.to_owned(),
        why: "red".to_owned(),
        units: vec!["notes/flow.txt".to_owned()],
        ..Ejection::default()
    }
}

// A DEPENDENT WHOSE DEPENDENCY'S REPAIR WAS EJECTED ONCE `develop` HELD IT is promoted: that ejection reverts nothing (it files a repair
// on top), so the work the dependent was built on is there. Read as gone, it held promotion until a moot by hand (2026-12-24).
#[test]
fn a_dependent_is_promoted_past_a_repair_ejected_once_develop_holds_it() {
    let w = World::new("flow-repair-stands");
    let r = ejected(&w);
    let change = karo_lane::lane_log::write::repairs(&w.common)[0]["ejected"][0].clone();
    held_as_task(&w, Some(&r));
    handed(&hand_in_as(&w, "T01", FEATURE));
    let repair = w.tip(STAGING);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), repair);
    let out = eject(&w.lane(), "2026-12-24T16:43:49Z", &red(&repair, "check-2")).unwrap();
    assert!(!matches!(out, Ejected::Reverted { .. }), "{out:?}");
    onto_staging(&w, "notes/dependent.txt");
    let dependent = w.tip(STAGING);
    let done = json!({"utc": "2026-12-24T16:50:00Z", "event": "done", "handed_in": true, "base": "staged",
        "detail": "900 T02", "commit": dependent, "built_on": [change]});
    pool_line(&w, &done);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), dependent);
}

// A DEPENDENT WHOSE DEPENDENCY'S REPAIR WAS EJECTED AND REVERTED waits for the repair of that repair and is promoted with it. Both are
// handed in under their repair's id (`main r<n>`), so neither names a task of the dependency.
#[test]
fn a_dependent_is_promoted_once_the_repair_of_an_ejected_repair_is_on_staging() {
    let w = World::new("flow-repair-of-repair");
    let r = ejected(&w);
    let change = karo_lane::lane_log::write::repairs(&w.common)[0]["ejected"][0].clone();
    let answers = |file: &str, repair: &str| {
        onto_staging(&w, file);
        let done = json!({"utc": "2026-12-24T16:40:00Z", "event": "done", "base": "staged",
            "detail": format!("main {repair}"), "repair_of": repair, "commit": w.tip(STAGING)});
        pool_line(&w, &done);
        w.tip(STAGING)
    };
    let first = answers("notes/first.txt", &r);
    git(&w.lane(), &["checkout", "-q", "--detach", &first]);
    let out = eject(&w.lane(), "2026-12-24T16:43:49Z", &red(&first, "check-2")).unwrap();
    assert!(matches!(out, Ejected::Reverted { .. }), "{out:?}");
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    let next = entries.last().unwrap()["repair"].as_str().unwrap();
    assert_ne!(next, r);
    onto_staging(&w, "notes/dependent.txt");
    let dependent = w.tip(STAGING);
    let done = json!({"utc": "2026-12-24T16:50:00Z", "event": "done", "handed_in": true, "base": "staged",
        "detail": "900 T02", "commit": dependent, "built_on": [change]});
    pool_line(&w, &done);
    w.promote();
    assert_ne!(w.tip(DEVELOP), dependent);
    assert!(!w.promote(), "nothing more to promote while it waits");
    let mend = answers("notes/mend.txt", next);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), mend);
}

// A CHANGE HELD FOR THE ROUND ARBITER WHOSE REVERT CANNOT BE MADE stays on `staging`: nothing behind it is promoted until the repair that
// its ruling files is in, and then all of it is.
#[test]
fn a_held_change_whose_revert_cannot_be_made_is_promoted_with_its_ruling_s_repair() {
    use karo_gate_core::ci::fixtures::put;

    let w = World::new("flow-repair-held-stands");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, "notes/flow.txt", "red\n");
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900 T01: red"]);
    let change = git(&lane, &["rev-parse", "HEAD"]);
    put(&lane, "notes/flow.txt", "main's own\n");
    git(&lane, &["commit", "-qam", "main's own"]);
    let own = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["checkout", "-q", "--detach", &change]);
    git(&lane, &["merge", "-q", "--no-ff", "-m", "take main", &own]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    let before = w.tip(DEVELOP);
    let e = Ejection {
        hold: Some("ask:lane-900-T01".to_owned()),
        ..red(&change, "check-2")
    };
    let out = eject(&lane, "2026-12-24T16:43:49Z", &e).unwrap();
    assert!(matches!(out, Ejected::Held { .. }), "{out:?}");
    assert!(karo_lane::lane_log::write::repairs(&w.common).is_empty());
    onto_staging(&w, "notes/behind.txt");
    w.promote();
    assert_eq!(w.tip(DEVELOP), before);
    // the ruling recorded, its repair filed by the lane's step as one on top, and handed in
    let stop = json!({"batch": "check-2", "why": "arbiter", "trigger": "ask:lane-900-T01", "spec": "900-flow", "tasks": ["T01"], "held": [change]});
    karo_lane::lane_log::write::append(&w.common, "2026-12-24T16:44:00Z", "stop", &stop).unwrap();
    let ruling = json!({"trigger": "ask:lane-900-T01", "kind": "ask", "unit": "", "asked": "q", "ruling": "continue", "why": "w", "what": "fix it"});
    let rulings = format!("{}/arbiter.jsonl", super::SPEC);
    put(&w.coordinator, &rulings, &format!("{ruling}\n"));
    let l = karo_gate_lane_batch::run::Lane {
        common: &w.common,
        now: &|| 0.0,
        env: &|_| None,
        moved: &std::cell::RefCell::default(),
    };
    assert_eq!(karo_gate_lane_batch::run::file_ruled(&l), Ok(true));
    let entry = karo_lane::lane_log::write::repairs(&w.common).remove(0);
    assert_eq!(
        (&entry["kind"], &entry["why"]),
        (&json!("integrate"), &json!("arbiter"))
    );
    let repair = &entry["repair"];
    onto_staging(&w, "notes/mend.txt");
    let mend = w.tip(STAGING);
    let done = json!({"utc": "2026-12-24T16:50:00Z", "event": "done", "base": "staged", "detail": "main r9", "repair_of": repair,
        "commit": mend});
    pool_line(&w, &done);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), mend);
}

// A REPAIR THE SESSION BUILT ON `staging` ON THE ARBITER'S WORD (S1181): its commit names the repair and cites the ruling, and the repair's
// builder answers it already built. The repair closes and the tree is freed, and T01 stays open, its change being on no `origin/main` yet.
// Catches T01 ticked as standing on origin/main.
#[test]
fn a_repair_answered_by_a_ruling_s_commit_on_staging_closes_and_leaves_its_task_open() {
    let w = World::new("flow-repair-cited");
    let asked = "continue: Put T01's change back, and in the same change register its constant.";
    let repair = ejected_for(&w, ("arbiter", asked));
    let ruling = json!({"trigger": "ask:900-land", "kind": "ask", "unit": "", "asked": "apply it?", "ruling": "continue", "why": "It is built.", "what": "Apply it."});
    let rulings = format!("{}/arbiter.jsonl", super::SPEC);
    karo_gate_core::ci::fixtures::put(&w.coordinator, &rulings, &format!("{ruling}\n"));
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::put(&lane, super::WORK, "the flow's work, registered\n");
    git(&lane, &["add", "-A"]);
    let subject = format!("900: the change re-landed ({repair}), by the ruling ask:900-land");
    git(&lane, &["commit", "-qm", &subject]);
    let built = git(&lane, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &built]);
    held_as(&w, ("main", &repair), Some(&repair));
    let args = [repair.clone(), "main".to_owned()];
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "applied on staging by the ruling".to_owned(),
        _ => String::new(),
    };
    let hand = crate::hold::Hand {
        common: Some(w.common.clone()),
        cwd: w.tree.clone(),
        start: &|| unreachable!("no hold is lifted here"),
        wait_s: 0.0,
        say: &|_| {},
        placed: None.into(),
    };
    let said = karo_gate_land::hand_in_held(&args, &w.tree, &var, &hand);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stdout.contains("cited by"), "{}", said.stdout);
    assert_eq!(w.tip(STAGING), built, "{}", said.stdout);
    assert!(!w.ticked_at(STAGING, "T01"));
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
    assert_eq!(builder_pool::holding(&w.common, "main", &repair), None);
}
