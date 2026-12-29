// `pool-idle-hooks`: the coordinator's Stop held by the lane, its owed dispatch, its stall and its hold, and each case where it
// must not be held - a subagent, no clone, a running wait, the escapes. That a free tree holds no Stop is the case of `retired`.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge_lane, lane_refusal, Lane, GUARD};
use karo_hooks::protocol::{run, Event};
use karo_os::tempdir::TempDir;
use karo_os::testkit::git::{dated, run as git_run};

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The spec that makes a feature one whose open tasks are offered.
const OPEN_SPEC: &str = "**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n";

// A clone whose pool has one tree held (by task T5 of feature 451) and one free, and whose feature 451, its spec `spec`, holds T3.
fn world(tag: &str, spec: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-{tag}"));
    let clone = dir.join("c");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 rust/guard\n",
    );
    put(&clone.join("specs/open/features/451-x/spec.md"), spec);
    std::fs::create_dir_all(dir.join("c-b1")).unwrap();
    let pool = json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""},
    ]});
    git_run(&clone.to_string_lossy(), &["init", "-q"]);
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    (dir, clone)
}

fn stop(message: &str) -> Value {
    json!({"hook_event_name": "Stop", "last_assistant_message": message})
}

// A clone (no pool) whose lane's log holds an open batch, and a `/proc` with no process.
fn lane_world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-lane-{tag}"));
    let clone = dir.join("c");
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::create_dir_all(&clone).unwrap();
    git_run(&clone.to_string_lossy(), &["init", "-q"]);
    put(
        &clone.join(".git/karo-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

// A process of the fake `/proc`: its argv and working directory.
fn process(proc: &Path, pid: &str, argv: &str, cwd: &Path) {
    let at = proc.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv).unwrap();
    let link = at.join("cwd");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(cwd, &link).unwrap();
}

// The coordinator's stop while the lane holds an open batch and no `make lane-wait` of its clone runs is held with the one
// command. The wait running in the clone (its `make`, or `karo-gate lane wait` itself) quiets it; one elsewhere, or a process that
// is no wait, does not.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_stop_over_an_open_batch_with_no_lane_wait_is_held_with_the_command() {
    let (_dir, clone, proc) = lane_world("held");
    let said = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert_eq!(
        said,
        Lane::Held {
            why: "batch 461-1 is open".to_owned(),
            clone: clone.clone()
        }
    );
    let want = format!("pool-idle: batch 461-1 is open on the lane, and no watchdog of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} watchdog\nOr start a line of your final message with: LANE_WAIT_OK: <why not: 2+ words, 8+ characters>\n", clone.display());
    assert_eq!(lane_refusal(&said), Some(want));
    // no wait: another process, a wait of another clone
    process(&proc, "10", "make\0static\0", &clone);
    process(
        &proc,
        "11",
        "/x/karo-gate\0lane\0wait\0",
        Path::new("/elsewhere"),
    );
    std::fs::create_dir_all(proc.join("self")).unwrap();
    assert!(matches!(
        judge_lane(&stop("done"), Some(&clone), &proc),
        Lane::Held { .. }
    ));
    // The wait's make, or the wait itself, in the clone, with `-s` beside `-C` and its value in either order.
    for argv in [
        "make\0-C\0/c\0lane-wait\0",
        "make\0-C\0/c\0-s\0lane-wait\0",
        "make\0-s\0--directory\0/c\0lane-wait\0",
        "/x/karo-gate\0lane\0wait\0",
    ] {
        process(&proc, "12", argv, &clone.join("sub"));
        assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_subagent_no_clone_a_quiet_lane_and_the_lane_s_escape_pass() {
    let (_dir, clone, proc) = lane_world("quiet");
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(judge_lane(&sub, Some(&clone), &proc), Lane::Quiet);
    assert_eq!(judge_lane(&stop("done"), None, &proc), Lane::Quiet);
    let escaped = judge_lane(
        &stop("Stopping.\nLANE_WAIT_OK: the GM asked to stop"),
        Some(&clone),
        &proc,
    );
    assert_eq!(escaped, Lane::Escaped("the GM asked to stop".to_owned()));
    assert_eq!(lane_refusal(&escaped), None);
    let bare = judge_lane(&stop("LANE_WAIT_OK: later"), Some(&clone), &proc);
    assert_eq!(bare, Lane::NoReason);
    assert!(lane_refusal(&bare)
        .unwrap()
        .starts_with("pool-idle: LANE_WAIT_OK with no reason. Start a line with: LANE_WAIT_OK: <"));
    // the batch landed: nothing held, the escape not asked
    put(
        &clone.join(".git/karo-lane/lane.jsonl"),
        "{\"event\": \"batch\", \"batch\": \"461-1\"}\n{\"event\": \"landed\", \"batch\": \"461-1\"}\n",
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

// A free tree and a READY entry beside an open batch: the lane's block alone, no task named.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_free_tree_beside_an_open_batch_holds_the_stop_for_the_lane_alone() {
    karo_os::log::quiet();
    let (_dir, clone) = world("both", OPEN_SPEC);
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::create_dir_all(&clone).unwrap();
    git_run(&clone.to_string_lossy(), &["init", "-q"]);
    put(
        &clone.join(".git/karo-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    let lane = ask("done");
    assert!(!lane.contains("builder-brief") && lane.contains("watchdog"));
    assert!(ask("LANE_WAIT_OK:").contains("LANE_WAIT_OK with no reason"));
    assert_eq!(ask("LANE_WAIT_OK: the GM asked to stop"), "");
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
}

// The time of the hold in these tests, 2026-11-28T19:00:00Z in seconds since the epoch.
const HELD_AT: f64 = 1_795_892_400.0;

// A real repository (no pool) whose lane is held since [`HELD_AT`], with `waiting` hand-ins queued under the hold.
fn hold_world(tag: &str, waiting: bool) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-hold-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&str]| {
        let said = git_run(&clone.to_string_lossy(), args);
        assert!(said.ok(), "{args:?}");
        said.out
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "one"]);
    let sha = git(&["rev-parse", "HEAD"]);
    if waiting {
        git(&["update-ref", "refs/karo/done/461-T12", &sha]);
        let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T19:05:00Z"});
        put(&clone.join(".git/builder-pool.log"), &format!("{done}\n"));
    }
    let hold = json!({"utc": "2026-11-28T19:00:00Z", "reason": "the hand landing of T101", "who": "the tree c"});
    put(&clone.join(".git/karo-lane/hold.json"), &hold.to_string());
    (dir, clone)
}

// A reading that outlives the closure that makes it, as the `Standing` read from it borrows it.
fn leaked(common: std::path::PathBuf) -> &'static karo_lane::lane_wake::Reading {
    Box::leak(Box::new(karo_lane::lane_wake::Reading::new(common)))
}

// The coordinator's Stop reads a standing hold - its age, holder, reason and the hand-ins that wait under it - while a subagent,
// no clone or no hold reads none. The reminder is due past `DELIBERATE_STOP_REMIND_S`, or with hand-ins waiting past
// `LANE_HOLD_STALE_S` where no pause silences that rule.
// Asserts LANE_HOLD_RELEASED.stale_bound.
// Asserts LANE_HOLD_RELEASED.reminded_once.
#[test]
fn a_standing_hold_is_read_for_the_coordinator_alone_and_reminded_once_when_due() {
    let (_dir, clone) = hold_world("named", true);
    let read = |input: &Value, c: Option<&Path>, now: f64| {
        let r = c.map(|c| leaked(super::common_of(c)));
        super::deliberate::read(input, c, r, now)
    };
    let s = read(&stop("done"), Some(&clone), HELD_AT + 754.0).unwrap();
    assert_eq!(s.said, "12 min, by the tree c: the hand landing of T101");
    assert_eq!(s.waiting(), 1);
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert!(read(&sub, Some(&clone), HELD_AT).is_none());
    assert!(read(&stop("done"), None, HELD_AT).is_none());
    let common = clone.join(".git");
    // young, and stale only where the stale bound is read: no reminder under a pause's silence, one once read
    assert_eq!(
        super::deliberate::remind(&clone, &common, Some(&clone), &s, None),
        None
    );
    let said = super::deliberate::remind(&clone, &common, Some(&clone), &s, Some(600.0)).unwrap();
    let want = format!("pool-idle: a deliberate stop has stood past its reminder bound: the lane is HELD (12 min, by the tree c: the hand landing of T101), 1 hand-in(s) waiting under it - no runner starts until: make -C {} lane-release. Said once: if it is over, release it; if not, end the turn again\n", clone.display());
    assert_eq!(said, want);
    assert_eq!(
        super::deliberate::remind(&clone, &common, Some(&clone), &s, Some(600.0)),
        None
    );
    std::fs::remove_file(clone.join(".git/karo-lane/hold.json")).unwrap();
    assert!(read(&stop("done"), Some(&clone), HELD_AT + 7200.0).is_none());
}

// A passing Stop says a hold of the GM's own to the coordinator alone; a session standing in another tree is told nothing.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_hold_of_the_gm_s_is_said_at_a_passing_stop_of_the_coordinator_s_alone() {
    let (_dir, clone) = hold_world("gms", true);
    let common = clone.join(".git");
    let hold = json!({"utc": "2026-02-01T00:00:00Z", "reason": "the GM's wind-down", "who": "the coordinator"});
    put(&common.join("karo-lane/hold.json"), &hold.to_string());
    let trees =
        json!({"trees": [{"tree": clone, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    put(&common.join("builder-pool.json"), &trees.to_string());
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    let s = super::deliberate::read(&stop("done"), Some(&clone), Some(&r), HELD_AT).unwrap();
    let at = |here: &Path| super::deliberate::passing(&clone, &common, Some(here), &s);
    assert_eq!(at(&clone.join("elsewhere")), None);
    assert!(at(&clone).unwrap().0.contains("the GM's wind-down"));
}

// Through the guard's own run: a hand-in waits under a months-old hold with no `make lane-wait` running. The lane rule's `Held`
// is not asked, since the hold stops every runner. The Stop is held ONCE with the reminder, no escape asked, and passes after
// that, printing the hold's one line. A new hold is reminded of afresh; released, the lane rule holds the Stop again.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
// Asserts LANE_HOLD_RELEASED.reminded_once.
// Asserts LANE_HOLD_RELEASED.stale_bound.
#[test]
fn a_stale_hold_holds_the_stop_once_with_its_reminder_and_the_lane_rule_not_at_all() {
    karo_os::log::quiet();
    let (_dir, clone) = hold_world("run", true);
    let hold = json!({"utc": "2026-01-01T00:00:00Z", "reason": "the hand landing of T101", "who": "the tree c"});
    put(&clone.join(".git/karo-lane/hold.json"), &hold.to_string());
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    let once = ask("done");
    assert!(once.contains("\"decision\":\"block\""), "{once}");
    let reminded =
        once.contains("a deliberate stop has stood past its reminder bound: the lane is HELD (");
    assert!(reminded, "{once}");
    let no_lane_rule = !once.contains("watchdog") && !once.contains("LANE_HOLD_OK");
    assert!(no_lane_rule, "{once}");
    let passed = ask("done");
    assert!(!passed.contains("\"decision\""), "{passed}");
    let line = passed.contains("pool-idle: a deliberate stop: the lane is HELD (");
    assert!(line, "{passed}");
    // a new hold, young by the reminder's knob: reminded afresh once hand-ins wait past the stale bound
    karo_text::env::set("DELIBERATE_STOP_REMIND_S", "4e9");
    let hold = json!({"utc": "2026-02-01T00:00:00Z", "reason": "the GM's wind-down", "who": "the coordinator"});
    put(&clone.join(".git/karo-lane/hold.json"), &hold.to_string());
    karo_text::env::set("LANE_HOLD_STALE_S", "4e9");
    assert!(!ask("done").contains("\"decision\""));
    // a knob that is no number is the default's: stale
    karo_text::env::set("LANE_HOLD_STALE_S", "soon");
    assert!(ask("done").contains("the GM's wind-down"));
    karo_text::env::unset("LANE_HOLD_STALE_S");
    karo_text::env::unset("DELIBERATE_STOP_REMIND_S");
    // released: the waiting hand-in with no wait running holds the Stop again
    std::fs::remove_file(clone.join(".git/karo-lane/hold.json")).unwrap();
    assert!(ask("done").contains("watchdog"));
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
}

// A lane whose open batch 464-1 awaits its tier review (its `owed` line naming `bundle`), a `make lane-wait` of the clone running.
fn owed_world(tag: &str, bundle: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, clone, proc) = lane_world(tag);
    let batch = json!({"event": "batch", "batch": "464-1", "changes": ["abcdef1"]});
    let owed = json!({"event": "owed", "batch": "464-1", "line": format!("lane: batch 464-1 waits - its tier review is owed: dispatch ONE `spec-fidelity` agent, its prompt `MODE 4, batched: read {bundle} and reply as it says`"), "review": bundle});
    put(
        &clone.join(".git/karo-lane/lane.jsonl"),
        &format!("{batch}\n{owed}\n"),
    );
    process(&proc, "12", "/x/karo-gate\0lane\0wait\0", &clone);
    (dir, clone, proc)
}

// The Stop's input with `message` and a transcript at `transcript`.
fn stop_in(message: &str, transcript: &Path) -> Value {
    let mut s = stop(message);
    s["transcript_path"] = json!(transcript);
    s
}

// While the lane's open batch awaits a tier review or fix-up check that this session has not dispatched, its Stop is held, naming
// the dispatch, whether or not a lane-wait runs. `LANE_WAIT_OK` passes it only with a reason that names a stop the GM asked for
// or the soft cap's set-down.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_stop_with_a_review_dispatch_owed_and_not_made_is_held_save_the_gm_s_stop_or_the_soft_cap() {
    let bundle = "/c/.git/karo-lane/reviews/464-1.md";
    let (dir, clone, proc) = owed_world("owed", bundle);
    let transcript = dir.join("t.jsonl");
    put(
        &transcript,
        "{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n",
    );
    let said = judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc);
    assert!(matches!(&said, Lane::Owed(line) if line.contains(bundle)));
    // The whole hook blocks the stop on it.
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let mut event = Event {
        name: "Stop".to_owned(),
        input: stop_in("Waiting.", &transcript),
    };
    let out = run(&mut event, &[GUARD]).stdout;
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
    assert!(
        out.contains("\"decision\":\"block\"") && out.contains("a tier review dispatch is owed")
    );
    let block = lane_refusal(&said).unwrap();
    let head = "pool-idle: a tier review dispatch is owed on the lane";
    assert!(block.starts_with(head), "{block}");
    assert!(block.contains("MODE 4, batched: read"), "{block}");
    // the lane's escape on another ground does not pass it
    let busy = "Waiting.\nLANE_WAIT_OK: the runner wakes me later";
    assert!(matches!(
        judge_lane(&stop_in(busy, &transcript), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    // a stop the GM asked for, or the soft cap's set-down, does
    for why in [
        "the GM asked to stop for tonight",
        "the soft cap fired, setting down",
    ] {
        let said = judge_lane(
            &stop_in(&format!("LANE_WAIT_OK: {why}"), &transcript),
            Some(&clone),
            &proc,
        );
        assert_eq!(said, Lane::Escaped(why.to_owned()));
    }
    // dispatched in this session: quiet
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Agent", "input": {"subagent_type": "spec-fidelity", "prompt": format!("MODE 4, batched: read {bundle} and reply as it says")}}]}});
    put(&transcript, &format!("{call}\n"));
    assert_eq!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Quiet
    );
}

// The reply recorded (`reviewed`; a fix-up check's `fixed` or `voided` under its commit) owes no dispatch; a fix-up check's owed line
// still owed holds as the review's does.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_recorded_reply_owes_no_dispatch_and_a_fix_up_check_owed_holds() {
    let bundle = "/c/.git/karo-lane/reviews/464-1-check.md";
    let (_dir, clone, proc) = owed_world("check", bundle);
    let findings = clone.join(".git/karo-lane/findings.jsonl");
    put(
        &findings,
        "{\"event\": \"reviewed\", \"batch\": \"464-1\"}\n",
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&lane).unwrap();
    let check = json!({"event": "owed", "batch": "464-1", "line": "its fix-up c0ffee is owed its check", "review": bundle, "fixup": "c0ffee"});
    text.push_str(&check.to_string());
    text.push('\n');
    put(&lane, &text);
    assert!(matches!(
        judge_lane(&stop("done"), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    let fixed = "{\"event\": \"fixed\", \"batch\": \"464-1\", \"commit\": \"c0ffee\"}\n";
    put(
        &findings,
        &format!("{{\"event\": \"reviewed\", \"batch\": \"464-1\"}}\n{fixed}"),
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

// A dispatch that this session's transcript does not hold - made before a resume, by another session, or by an agent the session
// dispatched - is read from the lasting mark that every session's event log carries: an Agent call's launch line (`PostToolUse`)
// whose `bundle` names the owed bundle, at or after the owed line. A call refused before launch (its `PreToolUse` alone), another
// bundle, or one made before the owed line does not count.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_dispatch_in_the_event_log_and_not_this_transcript_passes_the_owed_rule() {
    let bundle = "/c/.git/karo-lane/reviews/464-1-fixup.md";
    let (dir, clone, proc) = owed_world("logged", bundle);
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap().replace(
        "\"event\":\"owed\"",
        "\"utc\":\"2026-11-30T02:06:53Z\",\"event\":\"owed\"",
    );
    put(&lane, &text);
    let transcript = dir.join("t.jsonl");
    put(&transcript, "");
    let events = karo_text::layout::log_path(&clone, "464-x");
    let row = |t: &str, ev: &str, b: &str| {
        json!({"t": t, "sid": "other", "ev": ev, "tool": "Agent", "agent": "spec-fidelity", "bundle": b, "by": "a84"}).to_string()
    };
    let held = [
        row("2026-11-30T02:07:00.000Z", "PreToolUse", bundle),
        row(
            "2026-11-30T02:07:00.000Z",
            "PostToolUse",
            "/c/.git/karo-lane/reviews/464-2.md",
        ),
        row("2026-11-30T01:00:00.000Z", "PostToolUse", bundle),
    ];
    put(&events, &format!("{}\n", held.join("\n")));
    assert!(matches!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    let made = row(
        "2026-11-30T02:07:01.000Z",
        "PostToolUse",
        ".git/karo-lane/reviews/464-1-fixup.md",
    );
    put(&events, &format!("{}\n{made}\n", held.join("\n")));
    assert_eq!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Quiet
    );
}

// A clone whose `origin/main` and `develop` last moved at `date` (their commits and reflog entries; `None` is now), `develop` one
// commit ahead of main. Its `staging` is one commit ahead of `develop`, made then: a promotion not taken. The lane's log is
// empty, and `/proc` has no process.
fn stalled_world(tag: &str, date: Option<&str>) -> (TempDir, PathBuf, PathBuf) {
    let date = date.and_then(|d| u64::try_from(karo_os::iso::moment(d)?.0 / 1_000_000).ok());
    let dir = TempDir::new(&format!("guard-pool-idle-stall-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&str]| {
        let said = dated(date, || git_run(&clone.to_string_lossy(), args));
        assert!(said.ok(), "{args:?}");
        said.out
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &main]);
    git(&["commit", "-q", "--allow-empty", "-m", "file-staged"]);
    let develop = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/develop", &develop]);
    git(&["commit", "-q", "--allow-empty", "-m", "validated"]);
    let staging = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/staging", &staging]);
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

// The lane's work kept from `develop` past the heartbeat's ceiling - here `staging` ahead of it - holds the coordinator's Stop
// where no `make lane-wait` of the clone runs, naming what the lane waits on. It does so even with no batch open and no hand-in
// waiting, where the lane rule is otherwise quiet. `LANE_WAIT_OK` passes it only on the GM's stop or the soft cap's set-down,
// never on a claim that the runners will wake the session. A wait running passes it, since it wakes the session each ceiling the
// stall lasts. Work within the ceiling is quiet, and so is nothing ahead of `develop`, though `origin/main` stands still behind
// it.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn work_kept_from_develop_past_the_ceiling_holds_the_stop_until_a_lane_wait_runs() {
    let (_dir, clone, proc) = stalled_world("old", Some("2026-11-30T12:26:00Z"));
    let said = judge_lane(
        &stop("Handed out; the runners will wake me."),
        Some(&clone),
        &proc,
    );
    let block = lane_refusal(&said).unwrap_or_default();
    assert!(block.contains("to reach develop"), "{block}");
    assert!(block.contains("has waited"), "{block}");
    let ahead = block.contains("staging 1 commit(s) ahead of develop");
    assert!(ahead, "{block}");
    assert!(block.contains("the runner is not running"), "{block}");
    let wait = block.contains(&format!("make -C {} watchdog", clone.display()));
    assert!(wait, "{block}");
    // a claim that the runners will wake it is refused while the line stands
    let claim = "Waiting.\nLANE_WAIT_OK: the runners will wake me when the batch lands";
    let said = judge_lane(&stop(claim), Some(&clone), &proc);
    let held = lane_refusal(&said).is_some_and(|b| b.contains("has waited"));
    assert!(held, "{said:?}");
    // the GM's stop, or the soft cap's set-down, passes it
    let gm = "LANE_WAIT_OK: the GM asked to stop for tonight";
    assert_eq!(
        judge_lane(&stop(gm), Some(&clone), &proc),
        Lane::Escaped("the GM asked to stop for tonight".to_owned())
    );
    // a lane-wait of the clone running passes it: the wait wakes the session each ceiling
    process(&proc, "12", "/x/karo-gate\0lane\0wait\0", &clone);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // And so does a `LANE_WAIT_OK` of any reason while it runs: the stop is never told to start the wait that already runs.
    assert_eq!(
        judge_lane(&stop(claim), Some(&clone), &proc),
        Lane::Escaped("the runners will wake me when the batch lands".to_owned())
    );
    // work made within the ceiling: quiet
    let (_d2, fresh, proc2) = stalled_world("fresh", None);
    assert_eq!(judge_lane(&stop("done"), Some(&fresh), &proc2), Lane::Quiet);
    // `staging` taken: an `origin/main` long unmoved behind a `develop` ahead of it holds nothing.
    let (_d3, level, proc3) = stalled_world("level", Some("2026-11-30T12:26:00Z"));
    let taken = ["update-ref", "refs/heads/staging", "refs/heads/develop"];
    assert!(git_run(&level.to_string_lossy(), &taken).ok());
    assert_eq!(judge_lane(&stop("done"), Some(&level), &proc3), Lane::Quiet);
}

// The Stop that a stall holds SHOWS its line, so it records that ceiling's `owed` heartbeat line as shown, keyed by the clock's
// start and the ceiling's count, and no reader takes it. The `make lane-wait` that the block asks for then finds the ceiling said
// and stays quiet until the next one; otherwise it would return at once and the next Stop would be held again. It is recorded
// once a ceiling: a second held Stop writes no second line.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_held_stall_records_its_ceiling_as_shown_so_the_wait_it_asks_for_stays_quiet() {
    let (_dir, clone, proc) = stalled_world("shown", Some("2026-11-30T12:26:00Z"));
    let common = clone.join(".git");
    let said = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(said, Lane::Stalled { .. }), "{said:?}");
    let log = karo_lane::lane_log::lines_of(&karo_lane::lane_log::write::path(&common));
    let beats: Vec<&Value> = log.iter().filter(|l| l["why"] == "heartbeat").collect();
    assert_eq!(beats.len(), 1, "{log:?}");
    assert_eq!(beats[0]["event"], "owed");
    assert_eq!(beats[0]["shown"], true);
    let s = karo_lane::lane_wake::heartbeat::stall(
        &common,
        karo_os::iso::now(),
        karo_lane::lane_wake::heartbeat::bound(),
    )
    .unwrap();
    assert!(s.quiet.said(&log), "{log:?}");
    // never taken: the prompt hook and the wait show nothing the block already showed
    assert!(karo_lane::lane_wake::take_unread(&common).is_empty());
    // held again with no wait running, the ceiling not written twice
    let again = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(again, Lane::Stalled { .. }), "{again:?}");
    let log = karo_lane::lane_log::lines_of(&karo_lane::lane_log::write::path(&common));
    assert_eq!(log.iter().filter(|l| l["why"] == "heartbeat").count(), 1);
}

// The whole hook over a stall: the Stop is blocked, naming the work kept from `develop`.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn the_guard_blocks_a_stop_over_a_stall() {
    karo_os::log::quiet();
    let (_dir, clone, proc) = stalled_world("run", Some("2026-11-30T12:26:00Z"));
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let mut event = Event {
        name: "Stop".to_owned(),
        input: stop("done"),
    };
    let out = run(&mut event, &[GUARD]).stdout;
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
    let held = out.contains("\"decision\":\"block\"") && out.contains("has waited");
    assert!(held, "{out}");
}

// In the develop branch layout the coordinator's tree is `<checkout>/.worktrees/coordinator`, its `.git` a FILE. The lane's
// records are in the common directory, which the layout resolver names - never `.git` joined onto the tree. A clone under no
// repository reads the `.git` beside it.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn the_coordinator_s_tree_of_the_new_layout_reads_the_lane_of_the_common_directory() {
    let checkout = karo_os::testkit::new_layout("guard-pool-idle-layout", true);
    let tree = checkout.join(".worktrees/coordinator");
    let batch = json!({"event": "batch", "batch": "463-1", "changes": ["abcdef1"]});
    put(
        &checkout.join(".git/karo-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let hold = json!({"utc": "2026-11-28T19:00:00Z", "reason": "the hand landing of T21", "who": "the tree c"});
    put(
        &checkout.join(".git/karo-lane/hold.json"),
        &hold.to_string(),
    );
    let proc = checkout.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    assert!(matches!(
        judge_lane(&stop("done"), Some(&tree), &proc),
        Lane::Held { why, .. } if why == "batch 463-1 is open"
    ));
    let held = |c: &Path| {
        let r = leaked(super::common_of(c));
        super::deliberate::read(&stop("done"), Some(c), Some(r), HELD_AT + 754.0)
    };
    assert!(held(&tree).is_some_and(|s| s.said.contains("the hand landing of T21")));
    let nowhere = Path::new("/no/such/clone");
    assert_eq!(judge_lane(&stop("done"), Some(nowhere), &proc), Lane::Quiet);
    assert!(held(nowhere).is_none());
}

// A session that the lane's runner started (its environment marker set) is not the coordinator: the Stop that would hold the
// coordinator over the owed dispatch passes it, as it passes a subagent.
// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
#[test]
fn a_session_the_lane_s_runner_started_is_never_held() {
    let bundle = "/c/.git/karo-lane/reviews/468-1.md";
    let (dir, clone, proc) = owed_world("runner-agent", bundle);
    let transcript = dir.join("t.jsonl");
    put(
        &transcript,
        "{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n",
    );
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let stop = |event_input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: event_input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    assert!(stop(stop_in("Waiting.", &transcript)).contains("\"decision\":\"block\""));
    karo_text::env::set(karo_lane_facts::agent::ENV, "468-1");
    let out = stop(stop_in("Waiting.", &transcript));
    karo_text::env::unset(karo_lane_facts::agent::ENV);
    // Nor is a child session (`claude -p --agent builder`), which carries no runner's marker.
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = stop(stop_in("Waiting.", &transcript));
    drop(builder);
    // The main session, whose hooks carry `CLAUDE_CODE_CHILD_SESSION` as a child's do though its own process does not, is judged
    // as the coordinator.
    let main = karo_lane_facts::agent::testkit::hook(false);
    let own = stop(stop_in("Waiting.", &transcript));
    drop(main);
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
    assert!(!out.contains("\"decision\":\"block\""), "{out}");
    assert!(!child.contains("\"decision\":\"block\""), "{child}");
    assert!(own.contains("\"decision\":\"block\""), "{own}");
}

// A coordinator's Stop at 250k tokens is held by no handover rule, paused or not, and is still noted for
// `make coordinator-handover`; a `SessionStart` after `/clear` is handed no handover file. The session compacts by itself, so it
// never needs to `/clear` and restart.
// Asserts COORDINATOR_HANDOVER_NOTE.handover_by_hand.
// Asserts COORDINATOR_HANDOVER_NOTE.stop_noted.
#[test]
fn a_coordinator_stop_past_200k_is_held_by_no_handover_rule_and_still_noted() {
    karo_os::log::quiet();
    let (dir, clone) = world("handover", "");
    let transcript = dir.join("t.jsonl");
    let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": 250_000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0}}});
    put(&transcript, &format!("{row}\n"));
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |name: &str, input: Value| {
        let mut event = Event {
            name: name.to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "transcript_path": transcript, "last_assistant_message": "done"});
    let common = clone.join(".git");
    let unpaused = ask("Stop", stop.clone());
    let seen = karo_lane::handover::seen(&common);
    karo_lane::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    let paused = ask("Stop", stop);
    // A handover written just now, which a `/clear` could be handed.
    let file = dir.join("20261204T100000Z.md");
    put(&file, "# handover");
    let line = json!({"session": "s1", "tokens": 250_000, "file": file});
    karo_lane::handover::logged(&common, &line).unwrap();
    let start = json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"});
    let started = ask("SessionStart", start);
    karo_text::env::unset("POOL_IDLE_ROOT");
    assert_eq!(unpaused, "");
    assert_eq!(paused, "");
    assert_eq!(
        seen.map(|s| (s.session, s.tokens)),
        Some(("s1".to_owned(), 250_000))
    );
    assert_eq!(started, "");
}

// The session's own tree is the work tree its `cwd` stands in, from a subdirectory too, and none for an empty `cwd` or one with
// no `.git` above it.
#[test]
fn the_sessions_own_tree_is_the_work_tree_its_cwd_stands_in() {
    let dir = TempDir::new("guard-pool-idle-own-tree");
    let tree = dir.join("coordinator");
    put(&tree.join(".git"), "gitdir: /x\n");
    let sub = tree.join("rust/guard");
    std::fs::create_dir_all(&sub).unwrap();
    assert_eq!(super::own_tree(&sub.display().to_string()), Some(tree));
    assert_eq!(super::own_tree(""), None);
    assert_eq!(super::own_tree("/proc/self"), None);
}

mod unwoken;

mod watched;

mod pause;

mod retired;

mod deliberate;
