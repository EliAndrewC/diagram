// The repair entries the queue offers: offered only once an `eject` line names one, its changes those lines', closed by a done line's
// `repair_of` or a later hand-in of its task, passed over in flight, an `integrate` one briefed as a fix, and offered by the
// idle rule before an open task.

use std::path::{Path, PathBuf};

use super::super::{idle, Idle, Verdict};
use super::*;
use karo_os::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const ENTRIES: &str = concat!(
    r#"{"utc": "2026-11-28T03:00:00Z", "repair": "r1", "feature": "461-landing-lane", "tasks": ["T13"], "kind": "fix", "ejected": ["aaa"], "batch": "461-7", "why": "red", "units": ["rust/gate/crates/land test", "rust/a rust/b rust/c (+2 more) cover-build", "tests/hooks/test-x.sh"], "attempt": "/c/.git/karo-lane/attempts/461-7-2.log"}"#,
    "\n",
    r#"{"utc": "2026-11-28T03:00:01Z", "repair": "r2", "feature": "461-landing-lane", "tasks": ["T14", "T15"], "kind": "fix", "ejected": ["bbb", "ccc"], "batch": "461-8", "why": "unplaced", "units": [], "attempt": "/a2.log"}"#,
    "\n",
    r#"{"utc": "2026-11-28T03:00:02Z", "repair": "r3", "feature": "461-landing-lane", "tasks": ["T16"], "kind": "integrate", "ejected": ["ddd"], "batch": "461-9", "why": "push", "units": [], "attempt": "/a3.log"}"#,
    "\n",
    r#"{"utc": "2026-11-28T03:00:03Z", "repair": "r4", "feature": "461-landing-lane", "tasks": ["T17"], "kind": "fix", "ejected": ["eee"], "batch": "461-9", "why": "red", "units": [], "attempt": "/a4.log"}"#,
    "\n",
    "{torn\n",
);

// r1, r2 (only `bbb` ejected: `ccc` landed on a resume), r3 ejected; r4 filed and never ejected.
const LANE: &str = concat!(
    r#"{"utc": "2026-11-28T03:00:05Z", "event": "eject", "batch": "461-7", "change": "aaa", "repair": "r1", "why": "red"}"#,
    "\n",
    r#"{"utc": "2026-11-28T03:00:06Z", "event": "eject", "batch": "461-8", "change": "bbb", "repair": "r2", "why": "unplaced"}"#,
    "\n",
    r#"{"utc": "2026-11-28T03:00:07Z", "event": "eject", "batch": "461-9", "change": "ddd", "repair": "r3", "why": "push"}"#,
    "\n",
);

const DONES: &str = concat!(
    r#"{"utc": "2026-11-28T02:00:00Z", "event": "done", "detail": "461 T13", "commit": "aaa", "handed_in": true}"#,
    "\n",
    r#"{"utc": "2026-11-28T02:00:01Z", "event": "done", "detail": "461 T14", "commit": "bbb", "handed_in": true}"#,
    "\n",
);

// The coordinator's tree of the develop branch layout whose common directory is `common` (`<checkout>/.git`): where the readers
// of its files - an arbiter's rulings, the switches - read them, never the checkout.
pub(super) fn coordinator(common: &Path) -> PathBuf {
    common.parent().unwrap().join(".worktrees/coordinator")
}

// The registry's entries naming `common`'s coordinator's tree and `free` trees beside.
pub(super) fn registry(common: &Path, free: &[&str]) {
    let tree = |t: PathBuf, holder: &str| Tree {
        tree: t,
        feature: String::new(),
        tasks: [holder]
            .iter()
            .filter(|h| !h.is_empty())
            .map(|h| (*h).to_owned())
            .collect(),
        since: String::new(),
    };
    let mut trees = vec![tree(
        coordinator(common),
        karo_text::builder_pool::COORDINATOR,
    )];
    let checkout = common.parent().unwrap();
    trees.extend(
        free.iter()
            .map(|r| tree(checkout.join(".worktrees").join(r), "")),
    );
    std::fs::create_dir_all(common).unwrap();
    karo_text::builder_pool::write(common, &trees).unwrap();
}

// A lane's repairs, ejects and done lines in the develop branch layout: the checkout `karo` holds the common directory, the
// registry naming the coordinator's tree.
fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("builder-queue-repairs-{tag}"));
    crate::testkit::no_repository(dir.path());
    let common = dir.join("karo/.git");
    put(&common.join("karo-lane/repairs.jsonl"), ENTRIES);
    put(&common.join("karo-lane/lane.jsonl"), LANE);
    put(&common.join("builder-pool.log"), DONES);
    registry(&common, &[]);
    (dir, common)
}

fn ids(rs: &[Repair]) -> Vec<&str> {
    rs.iter().map(|r| r.id.as_str()).collect()
}

#[test]
fn an_entry_is_open_once_ejected_its_changes_and_tasks_the_eject_lines() {
    let (_dir, common) = world("open");
    let all = open(&common);
    // r4 has no eject line: never offered
    assert_eq!(ids(&all), ["r1", "r2", "r3"]);
    // r2's changes are its eject lines', its tasks their done lines' - not the entry's `ejected` or `tasks`
    assert_eq!(
        (all[1].changes.clone(), all[1].tasks.clone()),
        (vec!["bbb".to_owned()], vec!["T14".to_owned()])
    );
    // r3's change has no done line: the entry's tasks
    assert_eq!(all[2].tasks, ["T16"]);
    let r1 = &all[0];
    assert_eq!(
        (r1.key.as_str(), r1.batch.as_str(), r1.why.as_str()),
        ("461", "461-7", "red")
    );
    assert_eq!(r1.attempt, "/c/.git/karo-lane/attempts/461-7-2.log");
    assert_eq!(r1.name(), "461 T13 (repair r1)");
    // a red repair's builder reads the gate's output first
    assert_eq!(
        r1.read(),
        "the gate's output /c/.git/karo-lane/attempts/461-7-2.log"
    );
    // a crate a unit's dirs, the family's `(+k more)` cut, a suite naming none
    assert_eq!(
        r1.crates(),
        ["rust/gate/crates/land", "rust/a", "rust/b", "rust/c"]
    );
    assert_eq!(
        r1.command(),
        "make builder-brief T=T13 F=461 KIND=fix CRATE=\"rust/gate/crates/land rust/a rust/b rust/c\" REPAIR=r1"
    );
    assert_eq!(
        all[1].command(),
        "make builder-brief T=T14 F=461 KIND=fix REPAIR=r2"
    );
    // no file: none
    assert!(open(&common.join("nowhere")).is_empty());
}

#[test]
fn a_repair_is_closed_by_its_answer_or_a_later_hand_in_of_its_task() {
    let (_dir, common) = world("closed");
    let log = common.join("builder-pool.log");
    let more = concat!(
        // r1 answered by a done line naming it
        r#"{"utc": "2026-11-28T04:00:00Z", "event": "done", "detail": "461 T13", "commit": "fff", "repair_of": "r1"}"#,
        "\n",
        // a hand-in of T14 BEFORE that of r2's change (`bbb`, 02:00:01) closes nothing; nor does a done line that is no hand-in, or
        // another feature's T14
        r#"{"utc": "2026-11-28T01:59:59Z", "event": "done", "detail": "461 T14", "commit": "ggg", "handed_in": true}"#,
        "\n",
        r#"{"utc": "2026-11-28T05:00:00Z", "event": "done", "detail": "461 T14", "commit": "hhh"}"#,
        "\n",
        r#"{"utc": "2026-11-28T05:00:00Z", "event": "done", "detail": "451 T14", "commit": "iii", "handed_in": true}"#,
        "\n",
    );
    put(&log, &(DONES.to_owned() + more));
    assert_eq!(ids(&open(&common)), ["r2", "r3"]);
    // a later hand-in of T14, briefed without REPAIR=, supersedes r2, though made while r2's batch was open, before its eject at
    // 03:00:06: it waited for that batch, and replaces what the batch ejected
    let later = r#"{"utc": "2026-11-28T03:00:03Z", "event": "done", "detail": "461 T14,T20", "commit": "jjj", "handed_in": true}"#;
    put(&log, &(DONES.to_owned() + more + later + "\n"));
    assert_eq!(ids(&open(&common)), ["r3"]);
}

use crate::testkit::git;

// An entry whose every task `origin/main` ticks - in tasks.md, or archived in a part of tasks-done.md - is landed, so closed: a task
// landed by hand would otherwise leave its repair offered with nothing to repair. One task of a bundle still open there, the ticks of
// the checkout's own HEAD alone, and an arbiter's entry close nothing.
#[test]
fn a_repair_whose_tasks_origin_main_all_ticks_is_closed() {
    let (_dir, common) = world("landed");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let spec = checkout.join("specs/open/features/461-landing-lane");
    karo_os::testkit::tasks::put(
        &spec,
        "- [x] T13 one\n- [x] T14 two\n- [ ] T15 three\n- [ ] T16 four\n",
    );
    put(
        &spec.join("archive/index.json"),
        r#"{"parts": {"tasks-done.md": ["tasks-done/001.md"]}}"#,
    );
    put(
        &spec.join("archive/tasks-done/001.md"),
        "# part\n\n- [x] T17 five\n",
    );
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ticks"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    // r4 ejected too, its T17 archived in a part; r2 is T14 and T15, one still open
    // r5, an arbiter's repair of T13, whose ruling may ask a repair of the process: never closed by the ticks
    let lane = format!(
        "{LANE}{}\n{}\n",
        r#"{"utc": "2026-11-28T03:00:08Z", "event": "eject", "batch": "461-9", "change": "eee", "repair": "r4", "why": "red"}"#,
        r#"{"utc": "2026-11-28T03:00:09Z", "event": "eject", "of_batch": "461-10", "change": "kkk", "repair": "r5", "why": "arbiter"}"#
    );
    put(&common.join("karo-lane/lane.jsonl"), &lane);
    let entries = ENTRIES.replace(
        r#""tasks": ["T14", "T15"], "kind": "fix", "ejected": ["bbb", "ccc"]"#,
        r#""tasks": ["T14", "T15"], "kind": "fix", "ejected": ["bbb"]"#,
    ) + r#"{"utc": "2026-11-28T03:00:09Z", "repair": "r5", "feature": "461-landing-lane", "tasks": ["T13"], "kind": "fix", "ejected": ["kkk"], "batch": "461-10", "why": "arbiter", "units": ["continue: fix the hook"], "attempt": "ask:lane-T13"}"#
        + "\n";
    put(&common.join("karo-lane/repairs.jsonl"), &entries);
    put(
        &common.join("builder-pool.log"),
        &DONES.replace(r#""detail": "461 T14""#, r#""detail": "461 T14,T15""#),
    );
    assert_eq!(ids(&open(&common)), ["r2", "r3", "r5"]);
    // ticked on the checkout's own HEAD alone: still open
    karo_os::testkit::tasks::put(
        &spec,
        "- [x] T13 one\n- [x] T14 two\n- [x] T15 three\n- [x] T16 four\n",
    );
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ticked here"]);
    assert_eq!(ids(&open(&common)), ["r2", "r3", "r5"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert_eq!(ids(&open(&common)), ["r5"]);
    // r6, filed by an eject that found T16 already ticked, by its promotion onto develop: the tick stood before the eject, so it answers
    // nothing and the entry stays open
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &(entries.clone()
            + r#"{"utc": "2026-11-28T03:00:10Z", "repair": "r6", "feature": "461-landing-lane", "tasks": ["T16"], "kind": "fix", "ejected": ["lll"], "batch": "461-11", "why": "refusal", "units": [], "attempt": "/a6.log", "ticked": "T16"}"#
            + "\n"),
    );
    put(
        &common.join("karo-lane/lane.jsonl"),
        &(lane.clone()
            + r#"{"utc": "2026-11-28T03:00:11Z", "event": "eject", "batch": "461-11", "change": "lll", "repair": "r6", "why": "refusal"}"#
            + "\n"),
    );
    assert_eq!(ids(&open(&common)), ["r5", "r6"]);
    // r7, filed with no `ticked`, then JOINED by a later eject whose line found T16 ticked: the entry never gets the field, so its joined
    // eject line's own `ticked` keeps it open; an empty `ticked` on a joined line, as on every eject that found nothing ticked, leaves it
    // closed
    let entries = entries
        + r#"{"utc": "2026-11-28T03:00:10Z", "repair": "r6", "feature": "461-landing-lane", "tasks": ["T16"], "kind": "fix", "ejected": ["lll"], "batch": "461-11", "why": "refusal", "units": [], "attempt": "/a6.log", "ticked": "T16"}"#
        + "\n"
        + r#"{"utc": "2026-11-28T03:00:12Z", "repair": "r7", "feature": "461-landing-lane", "tasks": ["T16"], "kind": "fix", "ejected": ["mmm"], "batch": "461-12", "why": "red", "units": [], "attempt": "/a7.log"}"#
        + "\n";
    put(&common.join("karo-lane/repairs.jsonl"), &entries);
    let lane = lane
        + r#"{"utc": "2026-11-28T03:00:11Z", "event": "eject", "batch": "461-11", "change": "lll", "repair": "r6", "why": "refusal"}"#
        + "\n"
        + r#"{"utc": "2026-11-28T03:00:13Z", "event": "eject", "batch": "461-12", "change": "mmm", "repair": "r7", "why": "red", "ticked": ""}"#
        + "\n";
    put(&common.join("karo-lane/lane.jsonl"), &lane);
    assert_eq!(ids(&open(&common)), ["r5", "r6"]);
    let joined = r#"{"utc": "2026-11-28T03:00:14Z", "event": "eject", "batch": "check-3", "change": "nnn", "repair": "r7", "why": "red", "ticked": ""}"#;
    put(
        &common.join("karo-lane/lane.jsonl"),
        &(lane.clone() + joined + "\n"),
    );
    assert_eq!(ids(&open(&common)), ["r5", "r6"]);
    put(
        &common.join("karo-lane/lane.jsonl"),
        &(lane + &joined.replace(r#""ticked": """#, r#""ticked": "T16""#) + "\n"),
    );
    assert_eq!(ids(&open(&common)), ["r5", "r6", "r7"]);
}

// An arbiter's repair (`attempt` the trigger, `units` the ruling's words) reads the ruling's row in `specs/open/features/<spec>/arbiter.jsonl` of the
// coordinator's tree, the one the registry names - the last holding its trigger - and the batch `stop` line's attempts, and names no
// crate.
#[test]
fn an_arbiter_s_repair_reads_its_ruling_s_row_and_the_stop_line_s_attempts() {
    let dir = TempDir::new("builder-queue-repairs-arbiter");
    crate::testkit::no_repository(dir.path());
    let common = dir.join("karo/.git");
    registry(&common, &[]);
    let entry = |id: &str, batch: &str| {
        format!("{{\"repair\": \"{id}\", \"feature\": \"461-landing-lane\", \"tasks\": [\"T13\"], \"kind\": \"fix\", \"batch\": \"{batch}\", \"why\": \"arbiter\", \"units\": [\"continue: fix the test\"], \"attempt\": \"ask:lane-T13\"}}\n")
    };
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &(entry("r1", "461-3") + &entry("r2", "461-4")),
    );
    let lane = concat!(
        r#"{"event": "stop", "pid": 7, "why": "idle"}"#,
        "\n",
        r#"{"event": "stop", "batch": "461-3", "why": "arbiter", "trigger": "ask:lane-T13-3", "attempts": "/x.log"}"#,
        "\n",
        r#"{"event": "stop", "batch": "461-3", "why": "arbiter", "trigger": "ask:lane-T13", "attempts": "/a/461-1-2.log /b/461-3-1.log"}"#,
        "\n",
        r#"{"event": "eject", "of_batch": "461-3", "change": "aaa", "repair": "r1", "why": "arbiter"}"#,
        "\n",
        r#"{"event": "eject", "of_batch": "461-4", "change": "bbb", "repair": "r2", "why": "arbiter"}"#,
        "\n",
    );
    put(&common.join("karo-lane/lane.jsonl"), lane);
    let coord = coordinator(&common);
    let rulings = coord.join("specs/open/features/461-landing-lane/arbiter.jsonl");
    let rows = "{\"trigger\": \"ask:lane-T13\", \"ruling\": \"accept\"}\n{\"trigger\": \"ask:other\"}\n{\"trigger\": \"ask:lane-T13\", \"ruling\": \"continue\"}\n";
    put(&rulings, rows);
    // a stale copy at the checkout, the mirror, is not the record
    put(
        &dir.join("karo/specs/open/features/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:other\"}\n",
    );
    let all = open(&common);
    let (r1, r2) = (&all[0], &all[1]);
    // paths outside the coordinator's tree, and an attempt in another directory than the first's, named whole
    assert_eq!(r1.clone, coord.display().to_string());
    assert_eq!(r1.read(), format!("the ruling of ask:lane-T13 and the red attempts, in {}: specs/open/features/461-landing-lane/arbiter.jsonl line 3, /a/461-1-2.log /b/461-3-1.log", coord.display()));
    assert!(r1.crates().is_empty());
    assert_eq!(
        r1.command(),
        "make builder-brief T=T13 F=461 KIND=fix REPAIR=r1"
    );
    // a batch no stop line names reads no attempts; where no row holds the trigger the feature is named alone
    assert!(r2.attempts.is_empty());
    put(&rulings, "{\"trigger\": \"ask:other\"}\n");
    assert_eq!(
        open(&common)[0].ruling,
        "specs/open/features/461-landing-lane"
    );
}

// A `make lane-eject` repair is filed under the ejected change's feature, but its lane ask's ruling is recorded under the lane's feature
// (`checks::arbiter::asked_feature`): it is read there, where the writer files it, never the change's file with no row line.
#[test]
fn a_lane_ask_s_ruling_is_read_in_the_lane_s_feature_not_the_change_s() {
    let dir = TempDir::new("builder-queue-repairs-lane-ask");
    crate::testkit::no_repository(dir.path());
    let common = dir.join("karo/.git");
    registry(&common, &[]);
    put(
        &common.join("karo-lane/repairs.jsonl"),
        "{\"repair\": \"r9\", \"feature\": \"454-distance-and-traded-goods-prices\", \"tasks\": [\"T17\"], \"kind\": \"fix\", \"batch\": \"lane-292\", \"why\": \"arbiter\", \"units\": [\"eject 454 T17\"], \"attempt\": \"ask:lane-292-record-gate\"}\n",
    );
    put(
        &common.join("karo-lane/lane.jsonl"),
        "{\"event\": \"eject\", \"of_batch\": \"lane-292\", \"change\": \"ccc\", \"repair\": \"r9\", \"why\": \"arbiter\"}\n",
    );
    let coord = coordinator(&common);
    put(
        &coord.join("specs/open/features/454-distance-and-traded-goods-prices/arbiter.jsonl"),
        "{\"trigger\": \"ask:other\"}\n",
    );
    put(
        &coord.join("specs/open/features/477-lane-builder-followups/arbiter.jsonl"),
        "{\"trigger\": \"ask:x\"}\n{\"trigger\": \"ask:lane-292-record-gate\", \"ruling\": \"continue: eject 454 T17\"}\n",
    );
    assert_eq!(
        open(&common)[0].ruling,
        "specs/open/features/477-lane-builder-followups/arbiter.jsonl line 2"
    );
}

#[test]
fn in_flight_is_passed_over_and_an_integrate_entry_is_briefed_as_a_fix() {
    let (_dir, common) = world("offer");
    let held = vec![Tree {
        tree: common.parent().unwrap().join(".worktrees/b0"),
        feature: "461".to_owned(),
        tasks: vec!["T13".to_owned()],
        since: String::new(),
    }];
    let o = offer(&common, &held);
    // r3 is an integrate repair, whose own kind no brief takes: ready, since it is briefed as a fix
    assert_eq!(ids(&o.ready), ["r2", "r3"]);
    assert_eq!(o.passed.len(), 1);
    let (r1, why) = &o.passed[0];
    assert_eq!(r1.id, "r1");
    assert!(why.starts_with("in flight (461 T13 holds "), "{why}");
    // another feature's hold of T13 holds nothing back
    let other = vec![Tree {
        feature: "451".to_owned(),
        ..held[0].clone()
    }];
    assert_eq!(ids(&offer(&common, &other).ready), ["r1", "r2", "r3"]);
}

// Would catch: a repair left unoffered behind the tree its task's run-list builder ended in, until someone frees the tree by hand (r729,
// 2026-12-26).
#[test]
fn a_repair_is_offered_once_the_run_list_builder_that_held_its_task_s_tree_has_ended() {
    let (_dir, common) = world("offer-left");
    let tree = common.parent().unwrap().join(".worktrees/b0");
    let held = vec![Tree {
        tree: tree.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T13".to_owned()],
        since: "2026-11-28T02:30:00Z".to_owned(),
    }];
    let brief = serde_json::json!({"utc": "2026-11-28T02:30:01Z", "event": "brief", "tree": tree, "detail": "461 T13"});
    put(
        &common.join("builder-pool.log"),
        &format!("{DONES}{brief}\n"),
    );
    let sent = serde_json::json!({"utc": "2026-11-28T02:30:02Z", "event": "move", "move": crate::handout::idle::DISPATCHED, "task": "461 T13", "agent_log": "/l/a.log", "builder": tree});
    let lane = common.join("karo-lane/lane.jsonl");
    put(&lane, &format!("{LANE}{sent}\n"));
    assert_eq!(ids(&offer(&common, &held).ready), ["r2", "r3"]);
    let end = serde_json::json!({"utc": "2026-11-28T03:30:00Z", "event": "move", "move": crate::handout::idle::ENDED, "agent_log": "/l/a.log"});
    put(&lane, &format!("{LANE}{sent}\n{end}\n"));
    assert_eq!(ids(&offer(&common, &held).ready), ["r1", "r2", "r3"]);
}

// A kind that no brief takes (no writer files one) is passed over with why, never offered as a command that refuses.
#[test]
fn a_kind_no_brief_takes_is_passed_over() {
    let (_dir, common) = world("no-kind");
    let entry = r#"{"utc": "2026-11-28T03:00:09Z", "repair": "r5", "feature": "461-landing-lane", "tasks": ["T18"], "kind": "mystery", "ejected": ["fff"], "batch": "461-9", "why": "red", "units": [], "attempt": "/a5.log"}"#;
    let eject = r#"{"utc": "2026-11-28T03:00:10Z", "event": "eject", "batch": "461-9", "change": "fff", "repair": "r5", "why": "red"}"#;
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!("{ENTRIES}{entry}\n"),
    );
    put(
        &common.join("karo-lane/lane.jsonl"),
        &format!("{LANE}{eject}\n"),
    );
    let o = offer(&common, &[]);
    let (r5, why) = o.passed.last().unwrap();
    assert_eq!(r5.id, "r5");
    assert_eq!(
        why,
        "kind mystery is no kind make builder-brief takes: brief its builder by hand"
    );
}

// An `integrate` entry is a fix's brief, since its own kind is no brief's. It names no crate from its units, which are files or the
// carry's lines, and is read first from the carry's log or the push's output.
#[test]
fn an_integrate_entry_is_briefed_as_a_fix_with_its_log_and_its_conflicting_files() {
    let (_dir, common) = world("integrate");
    let r3 = open(&common).into_iter().find(|r| r.id == "r3").unwrap();
    assert_eq!((r3.kind.as_str(), r3.brief_kind()), ("integrate", "fix"));
    assert_eq!(
        r3.command(),
        "make builder-brief T=T16 F=461 KIND=fix REPAIR=r3"
    );
    assert_eq!(r3.read(), "the push's output /a3.log");
    let at = |why: &str, units: &[&str]| Repair {
        why: why.to_owned(),
        kind: "integrate".to_owned(),
        units: units.iter().map(|u| (*u).to_owned()).collect(),
        attempt: "/l/9-carry-abc.log".to_owned(),
        ..r3.clone()
    };
    // a conflicting file whose path ends as a step's word names no crate, nor does a carry's stop line
    let conflict = at("conflict", &["rust/x/src/a.rs", "rust/y build"]);
    assert!(conflict.crates().is_empty());
    assert_eq!(
        conflict.read(),
        "the carry's log /l/9-carry-abc.log; in conflict: rust/x/src/a.rs rust/y build"
    );
    let many: Vec<String> = (1..=7).map(|i| format!("f{i}")).collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(
        at("conflict", &refs).read(),
        "the carry's log /l/9-carry-abc.log; in conflict: f1 f2 f3 f4 f5 (+2 more, in the log)"
    );
    let carry = at("carry", &["carry: refused - nothing carried: test"]);
    assert!(carry.crates().is_empty());
    assert_eq!(carry.read(), "the carry's log /l/9-carry-abc.log");
}

// The coordinator's tree of a develop branch layout whose pool has one free tree (`.worktrees/b1`), an open feature with one
// open task, and the lane's repair entries; answered with the common directory.
pub(super) fn coordinator_with_task(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, common) = world(tag);
    let coord = coordinator(&common);
    karo_os::testkit::worktree(&common, &coord, "coordinator");
    karo_os::testkit::tasks::put(&coord.join("specs/open/features/451-x"), "- [ ] T3 open\n");
    put(
        &coord.join("specs/open/features/451-x/spec.md"),
        crate::testkit::OPEN_SPEC,
    );
    std::fs::create_dir_all(common.parent().unwrap().join(".worktrees/b1")).unwrap();
    registry(&common, &["b1"]);
    // no `.git` repository is needed: the done refs read as none
    (dir, coord, common)
}

#[test]
// An owed repair ranks first of all, over another feature's open task.
fn a_free_tree_is_idle_over_an_open_repair_where_the_policy_ranks_it() {
    let (_dir, clone, common) = coordinator_with_task("idle");
    // two `share` features: 461's owed repair stands before 451's open task, though 451 is first by name
    let want = Idle {
        tree: common.parent().unwrap().join(".worktrees/b1"),
        tasks: "461 T13 (repair r1), a FRESH builder".to_owned(),
        command: "make builder-brief T=T13 F=461 KIND=fix CRATE=\"rust/gate/crates/land rust/a rust/b rust/c\" REPAIR=r1".to_owned(),
        why: "an owed repair (r1) first of all, then share".to_owned(),
        unlisted: Vec::new(),
        next: ["461 T14", "461 T16", "451 T3"].map(str::to_owned).to_vec(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::handout::Pick {
            key: "461".to_owned(),
            tasks: vec!["T13".to_owned()],
            repair: true,
        },
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(want.clone()));
    // a repair whose task is held for the GM's go is offered all the same: `make pool-hold` holds a task's own work, and a lane repair
    // holds up the lane
    karo_lane::pool_hold::set(&common, &["461 T13".to_owned()], "the GM's go", "t").unwrap();
    assert_eq!(idle(&clone, 3), Verdict::Idle(want.clone()));
    assert_eq!(karo_lane::pool_hold::clear(&common, &[]), ["461 T13"]);
    // with no task open, the repair still
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [x] T3 landed\n",
    );
    let want = Idle {
        next: ["461 T14", "461 T16"].map(str::to_owned).to_vec(),
        ..want
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(want));
}

// The lane reads a crate's red `format` line as a unit (`attribute::STEPS`), so an entry whose unit is one names its crate here
// too - else its offered command would carry no `CRATE=`.
#[test]
fn a_format_red_s_unit_names_its_crate() {
    let r = Repair {
        why: "red".to_owned(),
        kind: "fix".to_owned(),
        units: vec!["rust/x format".to_owned(), "rust/y lint".to_owned()],
        ..Repair::default()
    };
    assert_eq!(r.crates(), ["rust/x", "rust/y"]);
}

fn sha(at: &Path, rev: &str) -> String {
    crate::testkit::git(at, &["rev-parse", rev])
}

// A batch's fix-up entry (kind `fixup`, never ejected) is offered while its batch awaits its fix-up and the batch's ref still stands
// at the `fixup` line's base, and the batch's OWN hand-ins, which rule 3 would read as later ones, close nothing. It is
// closed by its answer, by the fix-up's commit on the ref, and by a batch that moved on. Its tasks are the entry's, a second
// feature's qualified, and a file the cover step lists names its crate.
#[test]
fn a_fixup_entry_is_offered_while_its_batch_awaits_it_at_its_base() {
    let dir = TempDir::new("builder-queue-repairs-fixup");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = |m: &str| {
        git(
            &clone,
            &[&who[..], &["commit", "-q", "--allow-empty", "-m", m]].concat(),
        );
    };
    commit("the batch as carried");
    let base = sha(&clone, "HEAD");
    let at = "refs/karo/batch/461-12";
    git(&clone, &["update-ref", at, &base]);
    let common = clone.join(".git");
    let entry = |id: &str, batch: &str| {
        format!(
            r#"{{"utc": "2026-11-28T05:00:00Z", "repair": "{id}", "feature": "461-landing-lane", "tasks": ["461:T20", "462:T3"], "kind": "fixup", "ejected": [], "batch": "{batch}", "why": "fixup", "units": ["rust/gate/crates/lane/src/wake.rs cover-run", "rust/x lint", "rust/gate/crates/lane format"], "attempt": "/a7.log"}}"#
        )
    };
    // r8 has no id's fix-up line, r9 no batch, the last no id: none of them is an entry to offer
    let entries = format!(
        "{}\n{}\n{}\n{}\n",
        entry("r7", "461-12"),
        entry("r8", "461-12"),
        entry("r9", "461-12").replace(r#""batch": "461-12", "#, ""),
        entry("", "461-12")
    );
    put(&common.join("karo-lane/repairs.jsonl"), &entries);
    let asked = format!(
        r#"{{"utc": "2026-11-28T05:00:01Z", "event": "fixup", "batch": "461-12", "n": 1, "repair": "r7", "base": "{base}", "ref": "{at}", "units": [], "carried": ["aaa", "bbb"]}}"#
    );
    let formed = r#"{"utc": "2026-11-28T04:50:00Z", "event": "batch", "batch": "461-12", "changes": ["aaa", "bbb"]}"#;
    let lane = common.join("karo-lane/lane.jsonl");
    put(&lane, &format!("{formed}\n{asked}\n"));
    // the batch's own hand-ins: rule 3 would read them as later hand-ins of the entry's tasks
    let own = concat!(
        r#"{"utc": "2026-11-28T04:40:00Z", "event": "done", "detail": "461 T20", "commit": "aaa", "handed_in": true}"#,
        "\n",
        r#"{"utc": "2026-11-28T04:41:00Z", "event": "done", "detail": "462 T3", "commit": "bbb", "handed_in": true}"#,
        "\n",
    );
    let pool = common.join("builder-pool.log");
    put(&pool, own);
    let all = open(&common);
    assert_eq!(ids(&all), ["r7"]);
    let r = &all[0];
    assert_eq!(
        (r.key.as_str(), r.kind.as_str(), r.batch.as_str()),
        ("461", "fixup", "461-12")
    );
    assert_eq!((r.base.as_str(), r.at.as_str()), (base.as_str(), at));
    assert_eq!(r.tasks, ["461:T20", "462:T3"]);
    assert_eq!(r.changes, ["aaa", "bbb"]);
    assert_eq!(r.crates(), ["rust/gate/crates/lane", "rust/x"]);
    assert_eq!(
        r.command(),
        "make builder-brief T=461:T20,462:T3 F=461 KIND=fixup CRATE=\"rust/gate/crates/lane rust/x\" REPAIR=r7"
    );
    assert_eq!(r.read(), "the gate's output /a7.log");
    // a brief's kind: ready, never passed over
    assert_eq!(ids(&offer(&common, &[]).ready), ["r7"]);
    // a fix-up line that names no base is no entry to hand a tree out at
    put(
        &lane,
        &format!("{formed}\n{}\n", asked.replace(r#""base""#, r#""was""#)),
    );
    assert!(open(&common).is_empty());
    put(&lane, &format!("{formed}\n{asked}\n"));
    // the fix-up's commit on the ref: taken, the entry no longer offered
    commit("the fix-up");
    git(&clone, &["update-ref", at, &sha(&clone, "HEAD")]);
    assert!(open(&common).is_empty());
    git(&clone, &["update-ref", at, &base]);
    assert_eq!(ids(&open(&common)), ["r7"]);
    // the batch moved on (its next attempt's carry): no longer awaiting
    let carried = r#"{"utc": "2026-11-28T05:10:00Z", "event": "carry", "batch": "461-12", "change": "aaa", "code": 0}"#;
    put(&lane, &format!("{formed}\n{asked}\n{carried}\n"));
    assert!(open(&common).is_empty());
    put(&lane, &format!("{formed}\n{asked}\n"));
    // answered: its builder's done line names it
    let answer = r#"{"utc": "2026-11-28T05:20:00Z", "event": "done", "detail": "461 461:T20,462:T3", "commit": "fff", "repair_of": "r7"}"#;
    put(&pool, &format!("{own}{answer}\n"));
    assert!(open(&common).is_empty());
}

// An integrate repair's REST line: the change carried through make, never the gate binary itself.
#[test]
fn a_rest_line_carries_its_change_through_make() {
    assert_eq!(rest_line("abc123"), "make carry-stacked COMMIT=abc123");
}

mod alone;
// a closed feature's repairs read through the task map, its removed directory no reopening
mod closed_feature;
// a repair with no feature held under main and briefed by REPAIR= alone
mod featureless;
// a repair held, set aside or waiting on a tooling fix
mod held;
// a joined lane repair's hand-in gives its own entry's tasks, never a `:r<n>` with no feature
mod joined_lane;
// a named path's unit names the crates holding its failing files, never its words
mod named;
mod runner;
mod staged;

// A `moot` line of the pool's log (`make repair-moot`) answers its entry as a done line's `repair_of` does - a fix's, a
// `why` `main` entry's (filed with no eject line) alike - and one naming another repair, or naming none, closes nothing.
#[test]
fn a_moot_line_answers_its_repair() {
    let (_dir, common) = world("moot");
    let main = r#"{"utc": "2026-11-28T03:00:09Z", "repair": "r5", "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-1111111111111111111111111111111111111111", "why": "main", "units": [], "attempt": "/a5.log"}"#;
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &(ENTRIES.to_owned() + main + "\n"),
    );
    assert_eq!(ids(&open(&common)), ["r1", "r2", "r3", "r5"]);
    let moot = concat!(
        r#"{"utc": "2026-11-28T06:00:00Z", "event": "moot", "repair_of": "r1", "moot": "its code is on origin/main", "changes": ["aaa"]}"#,
        "\n",
        r#"{"utc": "2026-11-28T06:00:01Z", "event": "moot", "repair_of": "r5", "moot": "its merge is on origin/main"}"#,
        "\n",
        r#"{"utc": "2026-11-28T06:00:02Z", "event": "moot", "repair_of": "r9", "moot": "another's"}"#,
        "\n",
        r#"{"utc": "2026-11-28T06:00:03Z", "event": "moot", "moot": "naming none"}"#,
        "\n",
    );
    put(&common.join("builder-pool.log"), &(DONES.to_owned() + moot));
    assert_eq!(ids(&open(&common)), ["r2", "r3"]);
}

// A repair whose ejected changes span features is filed under the first change's feature. A task of a change whose done line is
// another feature's is named `<feature>:<task>`, so its brief does not name 464's T82 as 462's - and a
// later hand-in of that task under its own feature supersedes it as one of the entry's own does.
#[test]
fn a_repair_spanning_features_names_another_feature_s_task_with_its_feature() {
    let (_dir, common) = world("span");
    let entries = concat!(
        r#"{"utc": "2026-11-29T03:00:00Z", "repair": "r9", "feature": "462-x", "tasks": ["T621"], "kind": "fix", "ejected": ["p1", "p2"], "batch": "lane-9", "why": "red", "units": [], "attempt": "/a9.log"}"#,
        "\n",
    );
    let lane = concat!(
        r#"{"utc": "2026-11-29T03:00:05Z", "event": "eject", "batch": "lane-9", "change": "p1", "repair": "r9", "why": "red"}"#,
        "\n",
        r#"{"utc": "2026-11-29T03:00:05Z", "event": "eject", "batch": "lane-9", "change": "p2", "repair": "r9", "why": "red"}"#,
        "\n",
    );
    let dones = concat!(
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "462 T621", "commit": "p1", "handed_in": true}"#,
        "\n",
        r#"{"utc": "2026-11-29T02:00:01Z", "event": "done", "detail": "464 T82", "commit": "p2", "handed_in": true}"#,
        "\n",
    );
    put(&common.join("karo-lane/repairs.jsonl"), entries);
    put(&common.join("karo-lane/lane.jsonl"), lane);
    put(&common.join("builder-pool.log"), dones);
    let all = open(&common);
    assert_eq!(ids(&all), ["r9"]);
    assert_eq!(all[0].tasks, ["T621", "464:T82"]);
    // landed is asked of 464's own tasks for 464's T82: 462's T82 ticked closes nothing, 464's closes it
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    karo_os::testkit::tasks::put(
        &checkout.join("specs/open/features/462-x"),
        "- [x] T621 a\n- [x] T82 b\n",
    );
    karo_os::testkit::tasks::put(&checkout.join("specs/open/features/464-y"), "- [ ] T82 c\n");
    git(checkout, &["add", "specs"]);
    git(checkout, &["commit", "-qm", "ticks"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert_eq!(ids(&open(&common)), ["r9"]);
    karo_os::testkit::tasks::put(&checkout.join("specs/open/features/464-y"), "- [x] T82 c\n");
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ticked"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert!(open(&common).is_empty());
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD~1"],
    );
    assert_eq!(
        all[0].command(),
        "make builder-brief T=T621,464:T82 F=462 KIND=fix REPAIR=r9"
    );
    // a later hand-in of 464's T82 supersedes it; one of 462's T82 does not
    let other = r#"{"utc": "2026-11-29T04:00:00Z", "event": "done", "detail": "462 T82", "commit": "q1", "handed_in": true}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{dones}{other}\n"),
    );
    assert_eq!(ids(&open(&common)), ["r9"]);
    let own = r#"{"utc": "2026-11-29T04:00:01Z", "event": "done", "detail": "464 T82", "commit": "q2", "handed_in": true}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{dones}{other}\n{own}\n"),
    );
    assert!(open(&common).is_empty());
}

// A repair whose ejected change no done line names and whose entry names no task - a session's hand carry - is held as a `why`
// `main` entry is, its id its task and `main` its feature, so its command can run; the hand-in that answers it closes it as any
// repair's does.
#[test]
fn a_taskless_repair_is_held_under_main_with_its_id_its_task() {
    let (_dir, common) = world("taskless");
    let entry = r#"{"utc": "2026-12-02T03:20:36Z", "repair": "r7", "feature": "", "tasks": [], "kind": "fix", "ejected": ["fff"], "batch": "check-589", "why": "red", "units": ["hooks-changed"], "attempt": "/a7.log"}"#;
    let eject = r#"{"utc": "2026-12-02T03:20:36Z", "event": "eject", "batch": "check-589", "change": "fff", "repair": "r7", "why": "red"}"#;
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    put(&common.join("karo-lane/lane.jsonl"), &format!("{eject}\n"));
    let all = open(&common);
    assert_eq!(ids(&all), ["r7"]);
    let r = &all[0];
    assert_eq!(
        (r.key.as_str(), r.tasks.clone()),
        ("main", vec!["r7".to_owned()])
    );
    assert_eq!(r.changes, ["fff"]);
    assert_eq!(r.command(), "make builder-brief REPAIR=r7");
    assert_eq!(r.name(), "main r7 (repair r7)");
    let done = r#"{"utc": "2026-12-02T04:00:00Z", "event": "done", "detail": "main r7", "commit": "ggg", "repair_of": "r7", "base": "staged"}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{DONES}{done}\n"),
    );
    assert!(open(&common).is_empty());
}

// A repair's handout applies its ejected changes onto `staging`. Where `staging` already holds every one of them, as after
// a hand put them back, that apply is empty, so the offer passes the entry over naming `make repair-moot`. It is offered while
// `staging` holds the change only reverted.
#[test]
fn a_repair_whose_changes_staging_already_holds_is_passed_over_naming_repair_moot() {
    let dir = TempDir::new("builder-queue-repairs-empty-apply");
    let checkout = dir.join("karo");
    std::fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q", "-b", "main"]);
    git(&checkout, &["config", "user.email", "t@t"]);
    git(&checkout, &["config", "user.name", "t"]);
    put(&checkout.join("rust/a.rs"), "fn a() {}\n");
    put(&checkout.join("rust/b.rs"), "fn b() {}\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-qm", "base"]);
    put(&checkout.join("rust/a.rs"), "fn a() {\n    one();\n}\n");
    git(&checkout, &["commit", "-qam", "the change"]);
    let change = sha(&checkout, "HEAD");
    git(&checkout, &["revert", "--no-edit", &change]);
    // a later edit of another file: the apply is asked by merge, not by the tip's own files
    put(&checkout.join("rust/b.rs"), "fn b() {\n    bee();\n}\n");
    git(&checkout, &["commit", "-qam", "later work"]);
    git(&checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    let common = checkout.join(".git");
    let entry = format!(
        r#"{{"utc": "2026-12-02T03:00:00Z", "repair": "r9", "feature": "463-x", "tasks": ["T43"], "kind": "fix", "ejected": ["{change}"], "batch": "lane-75", "why": "arbiter", "units": ["continue: resubmit with no repair"], "attempt": "ask:lane-463-T43"}}"#
    );
    let eject = format!(
        r#"{{"utc": "2026-12-02T03:00:01Z", "event": "eject", "of_batch": "lane-75", "change": "{change}", "repair": "r9", "why": "arbiter"}}"#
    );
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    put(&common.join("karo-lane/lane.jsonl"), &format!("{eject}\n"));
    // staging holds the change only reverted, so its apply brings it back: offered, before the registry names a tree
    assert_eq!(ids(&offer(&common, &[]).ready), ["r9"]);
    // the registry names the coordinator's tree
    registry(&common, &[]);
    // and offered alike once it does
    assert_eq!(ids(&offer(&common, &[]).ready), ["r9"]);
    // put back on staging by hand: the apply is empty - passed over, naming the command that closes it
    put(&checkout.join("rust/a.rs"), "fn a() {\n    one();\n}\n");
    git(&checkout, &["commit", "-qam", "the change put back"]);
    git(&checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    let o = offer(&common, &[]);
    assert!(o.ready.is_empty(), "{o:?}");
    let (r, why) = &o.passed[0];
    assert_eq!(r.id, "r9");
    assert!(why.contains("its handout's apply is empty"), "{why}");
    assert!(why.contains(&change[..10]), "{why}");
    assert!(why.contains("make repair-moot R=r9 REASON="), "{why}");
    // the ruling's repair of a change nothing reverted, of the kind `integrate`, is passed over alike
    let on_top = entry.replace(r#""kind": "fix""#, r#""kind": "integrate""#);
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!("{on_top}\n"),
    );
    let o = offer(&common, &[]);
    assert!(o.ready.is_empty(), "{o:?}");
    assert!(o.passed[0].1.contains("make repair-moot R=r9 REASON="));
}

// Only an entry `make repair-moot` can close is passed over for an empty apply. An arbiter's repair whose ruling asks work of the
// change, and a change that only deletes code lines, stay offered though `staging` holds them - else the offer names
// `make repair-moot`, which refuses each and names `make builder-next`, and the repair is never closed.
#[test]
fn an_empty_apply_repair_moot_would_refuse_stays_offered() {
    let dir = TempDir::new("builder-queue-repairs-empty-apply-refused");
    let checkout = dir.join("karo");
    std::fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q", "-b", "main"]);
    git(&checkout, &["config", "user.email", "t@t"]);
    git(&checkout, &["config", "user.name", "t"]);
    put(&checkout.join("rust/a.rs"), "fn a() {}\n");
    put(&checkout.join("rust/b.rs"), "fn b() {\n    bee();\n}\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-qm", "base"]);
    put(&checkout.join("rust/a.rs"), "fn a() {\n    one();\n}\n");
    git(&checkout, &["commit", "-qam", "the change"]);
    let adds = sha(&checkout, "HEAD");
    // deletions only (a record file's added line counts for nothing)
    put(&checkout.join("rust/b.rs"), "fn b() {\n}\n");
    karo_os::testkit::tasks::put(&checkout.join("specs/open/features/463-x"), "- [ ] T44\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-qm", "the deletion"]);
    let deletes = sha(&checkout, "HEAD");
    git(&checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    let common = checkout.join(".git");
    // the registry names the coordinator's tree
    registry(&common, &[]);
    let entry = |id: &str, task: &str, change: &str, why: &str, unit: &str| {
        format!(
            r#"{{"utc": "2026-12-02T03:00:00Z", "repair": "{id}", "feature": "463-x", "tasks": ["{task}"], "kind": "fix", "ejected": ["{change}"], "batch": "lane-75", "why": "{why}", "units": ["{unit}"], "attempt": "ask:lane-463-{task}"}}"#
        )
    };
    let eject = |id: &str, change: &str, why: &str| {
        format!(
            r#"{{"utc": "2026-12-02T03:00:01Z", "event": "eject", "of_batch": "lane-75", "change": "{change}", "repair": "{id}", "why": "{why}"}}"#
        )
    };
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &[
            entry(
                "r1",
                "T41",
                &adds,
                "arbiter",
                "continue: fix the hang and resubmit",
            ),
            entry("r2", "T42", &adds, "arbiter", "accept: the change stands"),
            entry("r3", "T43", &deletes, "red", "rust/guard/shared test"),
        ]
        .map(|l| l + "\n")
        .concat(),
    );
    put(
        &common.join("karo-lane/lane.jsonl"),
        &[
            eject("r1", &adds, "arbiter"),
            eject("r2", &adds, "arbiter"),
            eject("r3", &deletes, "red"),
        ]
        .map(|l| l + "\n")
        .concat(),
    );
    let (o, asks) = crate::testkit::branch_asks(|| offer(&common, &[]));
    // Would catch: a branch, or `staging`'s tree, asked of git once for each repair it is held against (r2 and r3 here)
    let tree = sha(&checkout, "refs/heads/staging") + "^{tree}";
    assert_eq!(asks, ["refs/heads/develop", "refs/heads/staging", &tree]);
    // r1's ruling asks work, r3 only deletes: offered; r2's accept is answered by the change on staging: passed over
    assert_eq!(ids(&o.ready), ["r1", "r3"]);
    assert_eq!(o.passed.len(), 1, "{o:?}");
    assert_eq!(o.passed[0].0.id, "r2");
    // a change git cannot diff against its parent (a root commit) reads as no deletion
    let root = sha(&checkout, "HEAD~2");
    assert!(!super::staged::deletions_only(&common, &root));
    assert!(super::staged::deletions_only(&common, &deletes));
    assert!(!super::staged::deletions_only(&common, &adds));
    // an added line that opens as a diff's header does is an added line
    put(&checkout.join("rust/b.rs"), "fn b() {\n++ x\n}\n");
    git(&checkout, &["commit", "-qam", "a line of plus signs"]);
    let plus = sha(&checkout, "HEAD");
    assert!(!super::staged::deletions_only(&common, &plus));
}

// An entry a later ejection joined (two eject lines, two tasks) is answered task by task: a hand-in naming one task leaves it open
// for the other, its brief that task alone; the second closes it; a done line naming no task answers it whole.
#[test]
fn a_joined_repair_is_answered_task_by_task() {
    let (_dir, common) = world("joined");
    let entries = concat!(
        r#"{"utc": "2026-12-05T03:00:00Z", "repair": "r9", "feature": "462-x", "tasks": ["T621"], "kind": "fix", "ejected": ["p1"], "batch": "check-9", "why": "red", "units": [], "attempt": "/a9.log"}"#,
        "\n",
    );
    let lane = concat!(
        r#"{"utc": "2026-12-05T03:00:05Z", "event": "eject", "batch": "check-9", "change": "p1", "repair": "r9", "why": "red"}"#,
        "\n",
        r#"{"utc": "2026-12-05T03:10:05Z", "event": "eject", "batch": "check-10", "change": "p2", "repair": "r9", "why": "red"}"#,
        "\n",
    );
    let dones = concat!(
        r#"{"utc": "2026-12-05T02:00:00Z", "event": "done", "detail": "462 T621", "commit": "p1", "handed_in": true}"#,
        "\n",
        r#"{"utc": "2026-12-05T02:00:01Z", "event": "done", "detail": "464 T82", "commit": "p2", "handed_in": true}"#,
        "\n",
    );
    put(&common.join("karo-lane/repairs.jsonl"), entries);
    put(&common.join("karo-lane/lane.jsonl"), lane);
    let log = common.join("builder-pool.log");
    let first = r#"{"utc": "2026-12-05T04:00:00Z", "event": "done", "detail": "462 T621", "commit": "f1", "repair_of": "r9", "handed_in": true}"#;
    put(&log, &format!("{dones}{first}\n"));
    let all = open(&common);
    assert_eq!(ids(&all), ["r9"]);
    assert_eq!(all[0].tasks, ["464:T82"]);
    assert_eq!(
        all[0].command(),
        "make builder-brief T=464:T82 F=462 KIND=fix REPAIR=r9"
    );
    let second = r#"{"utc": "2026-12-05T04:10:00Z", "event": "done", "detail": "462 464:T82", "commit": "f2", "repair_of": "r9", "handed_in": true}"#;
    put(&log, &format!("{dones}{first}\n{second}\n"));
    assert!(open(&common).is_empty());
    // a done line naming no task answers the entry whole
    let bare =
        r#"{"utc": "2026-12-05T04:00:00Z", "event": "done", "commit": "f3", "repair_of": "r9"}"#;
    put(&log, &format!("{dones}{bare}\n"));
    assert!(open(&common).is_empty());
    // a done line naming none of its tasks answers it whole: no entry is left open for good
    let stray = r#"{"utc": "2026-12-05T04:00:00Z", "event": "done", "detail": "462 T09", "commit": "f4", "repair_of": "r9"}"#;
    put(&log, &format!("{dones}{stray}\n"));
    assert!(open(&common).is_empty());
}
