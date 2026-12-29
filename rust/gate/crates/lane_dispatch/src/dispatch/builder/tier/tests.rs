// The correctness tier's repair builder: nothing briefed at the knob's default; at `runner` the very command `make builder-next`
// prints for the open entry run, and the builder started in its tree with the snapshot's and repair's marker on the pinned
// prompt; a builder that ended with nothing handed in written again unmoved, once, and none once its hand-in answers the entry.
// No real `claude` is ever started.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_lane::lane_log::write::{file, Entry};
use karo_lane::lane_wake::take_unread;
use karo_lane::tiers::{set, By, LANE_DISPATCH};
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{brief_of, marker, owe, prompt, stranded, wake, BRIEF};
use crate::dispatch::builder::{CLAIMED, FIELD, SHELL};
use crate::dispatch::stand::{self, Stand};
use crate::dispatch::PROGRAM;
use crate::log;

pub(super) const BY: By = By {
    why: "the trial of 468 T98",
    who: "test",
    utc: "2026-12-03T12:00:00Z",
};

// A described repository at a scratch directory, one commit made, with repair `r1` filed for 468 T5 and ejected: the directory and its
// common directory.
pub(super) fn repo(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = stand::repo(tag);
    let e = Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T5".to_owned()],
        kind: "fix".to_owned(),
        ejected: vec!["abc".to_owned()],
        batch: "check-7".to_owned(),
        why: "red".to_owned(),
        units: Vec::new(),
        attempt: "a.log".to_owned(),
    };
    assert_eq!(file(&common, "2026-12-03T10:00:00Z", &e).unwrap(), "r1");
    let eject = json!({"repair": "r1", "change": "abc", "branch": "staging", "batch": "check-7"});
    log::append(&common, "2026-12-03T10:00:01Z", "eject", &eject).unwrap();
    (t, common)
}

// The runner's environment naming `program` and `sh`, nothing else.
pub(super) fn env_of(program: String, sh: String) -> impl Fn(&str) -> Option<String> {
    move |k: &str| match k {
        PROGRAM => Some(program.clone()),
        SHELL => Some(sh.clone()),
        _ => None,
    }
}

#[test]
fn the_environment_names_nothing_but_the_program_and_the_shell() {
    let env = env_of("p".to_owned(), "s".to_owned());
    assert_eq!(env("HOME"), None);
}

// A shell stand-in for `make builder-brief`: it records the command it was given in `asked` and prints a block naming `tree`.
pub(super) fn shell(dir: &Path, asked: &Path, tree: &Path) -> String {
    let stub = dir.join("shell");
    let body = format!(
        "#!/bin/sh\nprintf '%s' \"$2\" > {}\nprintf 'BUILDER-BRIEF 468 T5 KIND=fix JOBS=1 TREE={}\\nSTOP POINT (fix): x\\n'\n",
        asked.display(),
        tree.display()
    );
    stand::script(&stub, &body);
    stub.to_string_lossy().into_owned()
}

#[test]
fn the_prompt_marker_and_brief_are_the_tier_s_own() {
    assert_eq!(marker("check-7", "r1"), "check-7-r1");
    let p = prompt("BUILDER-BRIEF x\nSTOP\n\n", ("check-7", "r1"), "lane: red");
    assert_eq!(p, "BUILDER-BRIEF x\nSTOP\nTHE TASK: the correctness tier's repair r1 (snapshot check-7), started headless by the tier's runner (468 T98): no session reads your final message - your report file is the record, and an end with nothing handed in wakes the coordinator. Mend:\n- lane: red\n");
    let (_t, common) = repo("t98-brief");
    assert_eq!(
        brief_of(&common, "r1").as_deref(),
        Some("make builder-brief T=T5 F=468 KIND=fix REPAIR=r1")
    );
    assert_eq!(brief_of(&common, "r2"), None);
}

#[test]
fn nothing_is_briefed_at_the_default_and_the_builder_starts_in_its_tree_at_runner() {
    let (t, common) = repo("t98-owe");
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let sh = shell(t.path(), &asked, &tree);
    let stub = t.path().join("claude");
    stand::script(
        &stub,
        "#!/bin/sh\necho \"started $KARO_LANE_AGENT in $PWD: $(cat)\"\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let env = env_of(program.clone(), sh.clone());
    let fields = json!({"id": "check-7", "snapshot": "s", "why": "red", "repair": "r1", "line": "lane: check-7 red"});
    // the default: the line the session's, the tier's, its repair named, nothing briefed
    assert_eq!(owe(&common, &env, &fields), Ok(None));
    assert!(!asked.exists());
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last["tier"], "check");
    assert_eq!(last["repair"], "r1");
    assert!(last.get("moved").is_none() && last.get(BRIEF).is_none());
    assert_eq!(take_unread(&common), ["lane: check-7 red"]);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    assert_eq!(built.tree, tree);
    assert_eq!(
        std::fs::read_to_string(&asked).unwrap(),
        "make builder-brief T=T5 F=468 KIND=fix REPAIR=r1"
    );
    let lines = log::read(&common).to_vec();
    let owed = &lines[lines.len() - 2];
    assert_eq!(owed["moved"], true);
    assert_eq!(owed["tier"], "check");
    assert_eq!(owed[FIELD], tree.to_string_lossy().as_ref());
    assert_eq!(
        owed[BRIEF],
        "make builder-brief T=T5 F=468 KIND=fix REPAIR=r1"
    );
    let mv = &lines[lines.len() - 1];
    assert_eq!(
        (&mv["move"], &mv["batch"], &mv["repair"]),
        (&json!("dispatch"), &json!("check-7"), &json!("r1"))
    );
    assert!(take_unread(&common).is_empty());
    let want = format!(
        "started check-7-r1 in {}: BUILDER-BRIEF 468 T5",
        tree.display()
    );
    assert!(std::fs::read_to_string(&built.sent.log).is_ok_and(|t| t.contains(&want)));
    // a live builder is not stranded
    assert!(stranded(&common, &crate::dispatch::proc()).is_empty());
    stand::end(built.sent.pid);
    // a live builder is restarted or ridden by its repair's next owed line, and the lines below are to find none
    assert!(!super::running(&common, &crate::dispatch::proc()));
    // no repair, or one no longer open: nothing briefed, the session's line
    let none = json!({"id": "check-8", "line": "lane: check-8 red"});
    assert_eq!(owe(&common, &env, &none), Ok(None));
    let closed = json!({"id": "check-8", "repair": "r9", "line": "lane: r9"});
    assert_eq!(owe(&common, &env, &closed), Ok(None));
    assert_eq!(take_unread(&common), ["lane: check-8 red", "lane: r9"]);
    // a start that fails once the brief claimed its tree: the line unmoved, naming that tree
    let gone = env_of("/no/such/claude".to_owned(), sh.clone());
    assert_eq!(owe(&common, &gone, &fields), Ok(None));
    let head = format!("lane: check-7 red - the runner's brief claimed the pool tree {} but its builder did not start (/no/such/claude could not start: ", tree.display());
    let said = take_unread(&common);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(&head), "{said:?}");
    let tail = said[0].ends_with("): that tree is held for this repair");
    assert!(tail, "{said:?}");
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last[CLAIMED], tree.to_string_lossy().as_ref());
}

#[test]
fn a_builder_ended_with_nothing_handed_in_wakes_once_and_a_hand_in_wakes_none() {
    let (t, common) = repo("t98-wake");
    t.real_locks();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let sh = shell(t.path(), &asked, &tree);
    let env = env_of("true".to_owned(), sh.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let fields = json!({"id": "check-7", "repair": "r1", "line": "lane: check-7 red"});
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    let proc = &crate::dispatch::proc();
    assert!(!stranded(&common, proc).is_empty());
    // the repair's turn held by the tier's own restart of it: left to that
    let held = crate::dispatch::run::one_path::turn(&common, "r1", 0.0);
    assert!(held.is_some());
    assert!(wake(&common, "2026-12-03T10:59:00Z", proc).is_empty());
    drop(held);
    let made = wake(&common, "2026-12-03T11:00:00Z", proc);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], "woke");
    assert_eq!(made[0]["repair"], "r1");
    let want = format!(
        "lane: the correctness tier's repair builder ended with its repair still open - nothing handed in, or a task a later ejection joined left (468 T200) (its output: {}, its stderr {}; its tree {}; its brief then: make builder-brief T=T5 F=468 KIND=fix REPAIR=r1; make builder-next briefs the entry as it now stands) - lane: check-7 red",
        built.sent.log.display(),
        crate::dispatch::stderr_of(&built.sent.log).display(),
        tree.display()
    );
    assert_eq!(take_unread(&common), [want]);
    let again = log::read(&common).to_vec();
    let owed = &again[again.len() - 2];
    assert_eq!(owed["tier"], "check");
    assert!(owed.get("moved").is_none() && owed.get(FIELD).is_none());
    // once: its last line is now unmoved
    assert!(wake(&common, "2026-12-03T11:01:00Z", proc).is_empty());
    // a second builder whose hand-in answered the entry wakes none
    let _ = owe(&common, &env, &fields).unwrap().unwrap();
    let pool = common.join(karo_text::names::POOL_LOG);
    let done =
        json!({"event": "done", "repair_of": "r1", "commit": "def", "utc": "2026-12-03T11:02:00Z"});
    std::fs::write(&pool, format!("{done}\n")).unwrap();
    assert!(stranded(&common, proc).is_empty());
    assert!(wake(&common, "2026-12-03T11:03:00Z", proc).is_empty());
}

#[test]
fn a_started_builder_runs_until_its_process_ends() {
    let (t, common) = repo("t99-running");
    let proc = &crate::dispatch::proc();
    assert!(!super::running(&common, proc));
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let sh = shell(t.path(), &t.path().join("asked"), &tree);
    let stub = t.path().join("claude");
    stand::script(&stub, "#!/bin/sh\nsleep 30\n");
    let program = stub.to_string_lossy().into_owned();
    let env = env_of(program.clone(), sh.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let fields = json!({"id": "check-7", "repair": "r1", "line": "lane: check-7 red"});
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    assert!(super::running(&common, proc));
    // a later ejection joined to its repair while it runs restarts it on the entry as it now stands, in its tree, no wake
    let asked = t.path().join("asked");
    std::fs::remove_file(&asked).unwrap();
    let _ = take_unread(&common);
    let joined =
        json!({"id": "check-8", "repair": "r1", "line": "lane: check-8 red, joined repair r1"});
    let again = owe(&common, &env, &joined).unwrap().unwrap();
    assert_ne!(again.sent.pid, built.sent.pid);
    assert_eq!(again.tree, tree);
    // the builder briefed before the join stopped (its pid the one this test's owe spawned)
    assert!(!karo_lane_facts::agent::lives(
        proc,
        u64::from(built.sent.pid),
        "check-7-r1"
    ));
    assert_eq!(
        std::fs::read_to_string(&asked).unwrap(),
        "make builder-brief T=T5 F=468 KIND=fix REPAIR=r1"
    );
    let lines = log::read(&common).to_vec();
    let owed = &lines[lines.len() - 2];
    assert_eq!(owed["line"], format!("lane: check-8 red, joined repair r1 - the runner's builder of repair r1, briefed before this join, was stopped and restarted in its tree {} on the entry as it now stands (468 T201): the tree's uncommitted edits are its earlier run's work, carried on, not undone; hand in each task on its own, `make builder-done T=<that task>` (468 T202) - each hand-in commits the whole tree, so set the other tasks' changes aside first; the earlier line: lane: check-7 red", tree.display()));
    assert_eq!(owed["moved"], true);
    assert_eq!(owed["pid"], again.sent.pid);
    assert_eq!(owed[FIELD], tree.to_string_lossy().as_ref());
    assert_eq!(lines[lines.len() - 1]["move"], "dispatch");
    assert!(take_unread(&common).is_empty());
    assert!(super::running(&common, proc));
    crate::dispatch::builder::stop(&[again.sent.pid]);
    assert!(!super::running(&common, proc));
}

// A builder whose hand-in runs under it is never cut: the joined line rides its own, no wake.
#[test]
fn a_joined_ejection_rides_a_builder_handing_in() {
    let (t, common) = repo("t201-rides");
    let proc = &crate::dispatch::proc();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let sh = shell(t.path(), &asked, &tree);
    let stub = t.path().join("claude");
    stand::script(
        &stub,
        "#!/bin/sh\nsh -c 'sleep 30; :' builder-done &\nwait\n",
    );
    let env = env_of(stub.to_string_lossy().into_owned(), sh);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let fields = json!({"id": "check-7", "repair": "r1", "line": "lane: check-7 red"});
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    let pid = built.sent.pid;
    assert!(crate::dispatch::builder::descendants(proc, pid)
        .iter()
        .any(|p| std::fs::read(proc.join(p.to_string()).join("cmdline"))
            .unwrap_or_default()
            .windows(12)
            .any(|w| w == b"builder-done")));
    std::fs::remove_file(&asked).unwrap();
    let _ = take_unread(&common);
    let joined =
        json!({"id": "check-8", "repair": "r1", "line": "lane: check-8 red, joined repair r1"});
    assert_eq!(owe(&common, &env, &joined), Ok(None));
    assert!(!asked.exists());
    let rode = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(rode["line"], "lane: check-8 red, joined repair r1");
    assert_eq!(rode["moved"], true);
    assert_eq!(rode["pid"], pid);
    assert_eq!(rode[FIELD], tree.to_string_lossy().as_ref());
    assert_eq!(
        rode[BRIEF],
        "make builder-brief T=T5 F=468 KIND=fix REPAIR=r1"
    );
    assert!(take_unread(&common).is_empty());
    assert!(super::running(&common, proc));
    crate::dispatch::builder::stop(&[pid]);
    assert!(!super::running(&common, proc));
}

// A restart waits for the builder it stopped to end - read alive at first, then a zombie - and returns once it has, long before
// its bound.
#[test]
fn a_restart_waits_for_the_stopped_builder_to_end() {
    let t = TempDir::new("t201-ended");
    let at = t.path().join("proc").join("4242");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("environ"), "KARO_LANE_AGENT=m\0HOME=/h").unwrap();
    std::fs::write(at.join("stat"), "4242 (claude) S 1 4242 0").unwrap();
    let live = json!({"pid": 4242, super::AGENT: "m"});
    let stat = at.join("stat");
    let dies = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(10));
        std::fs::write(stat, "4242 (claude) Z 1 4242 0").unwrap();
    });
    let t0 = std::time::Instant::now();
    super::ended(&t.path().join("proc"), &live);
    dies.join().unwrap();
    assert!(t0.elapsed() >= Duration::from_millis(10));
    assert!(t0.elapsed() < Duration::from_millis(super::ENDED_MS));
}

// Repair r1's builder started at `runner` (the knob set) on a stub that lingers as a `claude -p` held by a Stop hook's waiter
// does: `sh` with a `sleep` under it, never exiting by itself.
fn lingering(t: &Stand, common: &Path) -> super::super::Built {
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let sh = shell(t.path(), &t.path().join("asked"), &tree);
    let stub = t.path().join("claude");
    stand::script(&stub, "#!/bin/sh\necho 'Plugin \"frontend-design\" is enabled in project settings but isn'\\''t installed.' >&2\nsleep 300 & wait\n");
    let env = env_of(stub.to_string_lossy().into_owned(), sh);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let fields = json!({"id": "check-7", "repair": "r1", "line": "lane: check-7 red"});
    let built = owe(common, &env, &fields).unwrap().unwrap();
    let pid = built.sent.pid;
    assert!(!crate::dispatch::builder::descendants(&crate::dispatch::proc(), pid).is_empty());
    built
}

// The pool's log `lines`, one JSON line each.
pub(super) fn pool(common: &Path, lines: &[serde_json::Value]) {
    let text = lines
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n");
    std::fs::write(common.join(karo_text::names::POOL_LOG), text).unwrap();
}

// Its hand-in of 468 T5, answering repair r1.
fn handed_in() -> serde_json::Value {
    json!({"utc": "2026-12-03T11:02:00Z", "event": "done", "repair_of": "r1", "commit": "fix1", "detail": "468 T5"})
}

// The tier's repair builder handed in and lingers on: the lane's sweep ends it past its grace and logs the reap, as it does the
// lane's own agents.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_repair_builder_lingering_after_its_hand_in_is_reaped_by_the_sweep() {
    let (t, common) = repo("t09-reap-red");
    let built = lingering(&t, &common);
    let pid = built.sent.pid;
    let alive =
        || karo_lane_facts::agent::lives(&crate::dispatch::proc(), u64::from(pid), "check-7-r1");
    assert!(alive());
    pool(&common, &[handed_in()]);
    let made = crate::moves::sweep(&common, "2099-01-01T00:00:00Z");
    let ended = !alive();
    // ended here too by the pid this test's owe spawned, so a sweep that left it leaves no process behind
    crate::dispatch::builder::stop(&[pid]);
    assert!(ended, "the builder still lives after the sweep: {made:?}");
    let reap = made.iter().find(|l| l["move"] == "reap").unwrap();
    assert_eq!(reap["pid"], pid);
    assert_eq!(reap["repair"], "r1");
    assert_eq!(reap["signal"], "TERM");
}

// A later ejection joins repair r1 after its builder handed in its own task and lingers on. It does not ride that builder, which
// has stopped working: at the knob's default the line is the session's, waking it, not left to wait on that builder.
#[test]
fn a_joined_ejection_rides_no_builder_that_handed_in_its_tasks() {
    let (t, common) = repo("t09-rides-red");
    let built = lingering(&t, &common);
    let pid = built.sent.pid;
    // the change of 468 T6 ejected under r1 (joined), its own hand-in and T5's on the pool's log; the builder's hand-in of T5
    let eject = json!({"repair": "r1", "change": "def", "branch": "staging", "batch": "check-8"});
    log::append(&common, "2026-12-03T11:00:00Z", "eject", &eject).unwrap();
    pool(
        &common,
        &[
            json!({"utc": "2026-12-03T09:00:00Z", "event": "done", "commit": "abc", "detail": "468 T5"}),
            json!({"utc": "2026-12-03T09:30:00Z", "event": "done", "commit": "def", "detail": "468 T6"}),
            handed_in(),
        ],
    );
    assert_eq!(
        brief_of(&common, "r1").as_deref(),
        Some("make builder-brief T=T6 F=468 KIND=fix REPAIR=r1")
    );
    set(t.path(), LANE_DISPATCH, "session", BY).unwrap();
    let _ = take_unread(&common);
    let joined =
        json!({"id": "check-8", "repair": "r1", "line": "lane: check-8 red, joined repair r1"});
    let owed = owe(
        &common,
        &env_of("true".to_owned(), "true".to_owned()),
        &joined,
    );
    let last = log::read(&common).to_vec().pop().unwrap();
    let woke = take_unread(&common);
    crate::dispatch::builder::stop(&[pid]);
    assert_eq!(owed, Ok(None));
    let unmoved = last.get("moved").is_none() && last.get("pid").is_none();
    assert!(unmoved, "{last}");
    assert_eq!(woke, ["lane: check-8 red, joined repair r1"]);
}

// The reap leaves a builder still at its tasks, and one whose output was written within its grace; past it, the one that handed
// in is sent TERM, keyed by its repair, the `sleep` under it counted - and once gone, nothing more.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_repair_builder_is_reaped_only_past_its_grace_after_its_hand_in() {
    let (t, common) = repo("t09-reap");
    let built = lingering(&t, &common);
    let pid = built.sent.pid;
    let proc = &crate::dispatch::proc();
    let late = "2099-01-01T00:00:00Z";
    assert!(super::reap(&common, "later", proc, 0.0).is_empty());
    // its entry open on the task its brief names: at work
    assert!(super::reap(&common, late, proc, 0.0).is_empty());
    pool(&common, &[handed_in()]);
    // its output written at its start, within the grace
    let now = karo_gate_core::record::repo::utc_now();
    assert!(super::reap(&common, &now, proc, 600.0).is_empty());
    let made = super::reap(&common, late, proc, 600.0);
    let ended = !karo_lane_facts::agent::lives(proc, u64::from(pid), "check-7-r1");
    crate::dispatch::builder::stop(&[pid]);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(ended);
    let r = &made[0];
    assert_eq!(
        (&r["move"], &r["repair"], &r["why"]),
        (&json!("reap"), &json!("r1"), &json!(super::HANDED_IN))
    );
    assert_eq!((&r["signal"], &r["below"]), (&json!("TERM"), &json!(1)));
    assert_eq!(log::read(&common).to_vec().last(), Some(r));
    assert!(super::reap(&common, late, proc, 600.0).is_empty());
}

// What reads a builder's tasks as handed in - its brief's `T=` tasks none left open on its entry - and the moment it did.
#[test]
fn a_builder_has_handed_in_once_no_task_its_brief_names_is_left_open() {
    let (_t, common) = repo("t09-handed-in");
    let open = karo_queue::builder_queue::repairs::open(&common);
    let line = |brief: &str| json!({"repair": "r1", BRIEF: brief});
    let briefed = line("make builder-brief T=T5 F=468 KIND=fix REPAIR=r1");
    // no repair named; a task its brief names open; a brief naming no task while its entry is open
    assert_eq!(super::handed_in(&common, &json!({}), &open), None);
    assert_eq!(super::handed_in(&common, &briefed, &open), None);
    assert_eq!(super::handed_in(&common, &line(""), &open), None);
    // its entry read closed with no line answering it (an empty or unreadable repairs file reads so too): not handed in
    assert_eq!(super::handed_in(&common, &briefed, &[]), None);
    // a moot line answering it, after a done line of another repair: the moot's moment
    pool(
        &common,
        &[
            json!({"utc": "2026-12-03T11:00:00Z", "event": "moot", "repair_of": "r1"}),
            json!({"utc": "2026-12-03T11:05:00Z", "event": "done", "repair_of": "r2"}),
        ],
    );
    let at = karo_os::iso::parse("2026-12-03T11:00:00Z");
    assert_eq!(super::handed_in(&common, &briefed, &[]), at);
    // only a joined task left open: its own are in
    let joined = karo_queue::builder_queue::repairs::Repair {
        id: "r1".to_owned(),
        tasks: vec!["T6".to_owned()],
        ..Default::default()
    };
    assert_eq!(super::handed_in(&common, &briefed, &[joined]), at);
}

// A repair builder whose run ended with nothing handed in, held open by a hook's waiter - its output holding its final message -
// is reaped past its grace from that write, its entry still open.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_repair_builder_whose_run_ended_with_nothing_handed_in_is_reaped() {
    let (t, common) = repo("477-t12-tier-ran-out");
    let built = lingering(&t, &common);
    let pid = built.sent.pid;
    let proc = &crate::dispatch::proc();
    // with only its startup stderr line written (beside its output, which stays empty), quiet past any grace, it is at work
    let err = crate::dispatch::stderr_of(&built.sent.log);
    assert!(std::fs::metadata(&err).is_ok_and(|m| m.len() > 0));
    assert_eq!(std::fs::metadata(&built.sent.log).unwrap().len(), 0);
    assert!(super::reap(&common, "2099-01-01T00:00:00Z", proc, 0.0).is_empty());
    assert!(karo_lane_facts::agent::lives(
        proc,
        u64::from(pid),
        "check-7-r1"
    ));
    std::fs::write(&built.sent.log, "nothing handed in\n").unwrap();
    let made = super::reap(&common, "2099-01-01T00:00:00Z", proc, 600.0);
    let ended = !karo_lane_facts::agent::lives(proc, u64::from(pid), "check-7-r1");
    crate::dispatch::builder::stop(&[pid]);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(ended);
    assert_eq!(made[0]["why"], crate::dispatch::reap::RAN_OUT);
}

// The repair's prompt carries a bounded part of a long lane line, the rest said to be in the lane's log.
#[test]
fn a_long_line_is_carried_cut_with_where_the_whole_one_stands() {
    let long = format!("lane: red ({})", "crate_b/m.rs (why); ".repeat(20_000));
    let p = prompt("BUILDER-BRIEF x\nSTOP\n\n", ("check-7", "r1"), &long);
    assert!(p.len() < 8_000, "{}", p.len());
    assert!(p.contains("- lane: red (crate_b/m.rs (why); "), "{p}");
    let cut = "bytes more cut; the whole line is the `owed` line of the lane's log";
    assert!(p.contains(cut), "{p}");
}

// A stand-in builder that lives until ended.
pub(super) fn living(dir: &Path) -> String {
    let stub = dir.join("living");
    stand::script(&stub, "#!/bin/sh\nsleep 30\n");
    stub.to_string_lossy().into_owned()
}

// The run list of repair r1 set, and its pick: the name and the command the walk gives it.
fn run_list_pick(common: &Path) -> (String, String) {
    let names = [("468 T5".to_owned(), None)];
    let at = "2026-12-18T08:54:32Z";
    karo_lane::pool_hold::run::set(common, &names, ("the run", at), (false, 2, 10)).unwrap();
    let cmd = brief_of(common, "r1").unwrap();
    ("468 T5 (repair r1)".to_owned(), cmd)
}

// The run list's pick of a repair, read before the correctness tier started its builder, is dispatched by no second path, which
// would put two builders on one repair. Nothing briefed, nothing written.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_run_list_dispatches_no_repair_the_tier_has_started() {
    use crate::dispatch::run::{next, one_path};
    let (t, common) = repo("t60-tier-first");
    t.real_locks();
    let tree = t.path().join("b2");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let env = env_of(living(t.path()), shell(t.path(), &asked, &tree));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let pick = Some(run_list_pick(&common));
    let now = "2026-12-18T15:10:10Z";
    // while the tier dispatches it, its turn held
    let turn = one_path::turn(&common, "r1", 0.0).unwrap();
    assert_eq!(next(&common, &env, now, pick.clone()), Vec::<Value>::new());
    assert!(!asked.exists());
    drop(turn);
    // and once it has
    let fields = json!({"id": "check-3124", "why": "check-red", "repair": "r1", "line": "lane: check-3124 red"});
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    std::fs::remove_file(&asked).unwrap();
    let made = next(&common, &env, now, pick);
    stand::end(built.sent.pid);
    assert_eq!(made, Vec::<Value>::new());
    assert!(!asked.exists());
}

// The other order: the run list's builder works the repair when the tier owes it, so the tier briefs nothing and its line names
// that builder and wakes no session; its end is the run list's to say.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_tier_dispatches_no_repair_the_run_list_s_builder_works() {
    use crate::dispatch::run::{next, DISPATCHED};
    let (t, common) = repo("t60-run-first");
    let tree = t.path().join("b2");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let env = env_of(living(t.path()), shell(t.path(), &asked, &tree));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let pick = Some(run_list_pick(&common));
    let first = next(&common, &env, "2026-12-18T15:10:10Z", pick);
    assert_eq!(first[0]["move"], DISPATCHED, "{first:?}");
    std::fs::remove_file(&asked).unwrap();
    let pid = first[0]["pid"].as_u64().unwrap();
    let fields = json!({"id": "check-3124", "why": "check-red", "repair": "r1", "line": "lane: check-3124 red"});
    let owed = owe(&common, &env, &fields);
    stand::end(u32::try_from(pid).unwrap());
    assert_eq!(owed, Ok(None));
    assert!(!asked.exists());
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last[karo_lane::lane_wake::INFO], true, "{last}");
    let line = last["line"].as_str().unwrap();
    let want =
        format!("lane: check-3124 red - the run list's builder run-468-r1 (pid {pid}, output ");
    assert!(line.starts_with(&want), "{line}");
}

// A line that names no marker: its builder is known by its own snapshot's.
#[test]
fn a_line_with_no_marker_is_read_by_its_own_snapshot_s() {
    let t = TempDir::new("t201-old-line");
    let at = t.path().join("4242");
    std::fs::create_dir_all(&at).unwrap();
    let env = format!(
        "KARO_LANE_AGENT={}\0HOME=/h",
        super::marker("check-7", "r1")
    );
    std::fs::write(at.join("environ"), env).unwrap();
    std::fs::write(at.join("stat"), "4242 (claude) S 1 4242 0").unwrap();
    let line = |id: &str| json!({"id": id, "repair": "r1", "pid": 4242});
    assert!(super::alive(t.path(), &line("check-7")));
    assert!(!super::alive(t.path(), &line("check-8")));
}

// At `runner`, an account that refuses the start - a key account with no secrets file - briefs nothing: the line stays the
// session's.
#[test]
fn a_refused_account_briefs_the_tier_s_repair_nothing() {
    let (t, common) = repo("t26-tier-account");
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let sh = shell(t.path(), &asked, &tree);
    let env = env_of("/no/such/claude".to_owned(), sh);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    set(t.path(), karo_lane::tiers::BUILDER_ACCOUNT, "eli", BY).unwrap();
    let fields = json!({"id": "check-7", "snapshot": "s", "why": "red", "repair": "r1", "line": "lane: check-7 red"});
    assert_eq!(owe(&common, &env, &fields), Ok(None));
    assert!(!asked.exists());
    assert_eq!(take_unread(&common), ["lane: check-7 red"]);
}

// The cgroup of a container in `dir`: 10 GiB its limit, `mib` MiB of it in use, nothing stalled.
fn in_use(dir: &Path, mib: u64) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("memory.max"), format!("{}\n", 10_u64 << 30)).unwrap();
    std::fs::write(dir.join("memory.stat"), format!("anon {}\n", mib << 20)).unwrap();
}

// A repair owed at `runner` in a container of `cg`: its clone, the brief's record of what it was asked, and the environment.
struct Short {
    t: Stand,
    common: PathBuf,
    asked: PathBuf,
    cg: PathBuf,
}

impl Short {
    fn new(tag: &str) -> Self {
        let (t, common) = repo(tag);
        let (asked, cg) = (t.path().join("asked"), t.path().join("cg"));
        std::fs::create_dir_all(t.path().join("b2")).unwrap();
        set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
        in_use(&cg, 9000);
        Self {
            t,
            common,
            asked,
            cg,
        }
    }

    fn env(&self) -> impl Fn(&str) -> Option<String> {
        let sh = shell(self.t.path(), &self.asked, &self.t.path().join("b2"));
        let named = env_of(living(self.t.path()), sh);
        let cg = self.cg.to_string_lossy().into_owned();
        move |k: &str| {
            let own = (k == crate::dispatch::run::CGROUP).then(|| cg.clone());
            own.or_else(|| named(k))
        }
    }

    fn owe(&self, line: &str) -> Option<super::super::Built> {
        let fields = json!({"id": "check-7", "why": "red", "repair": "r1", "line": line});
        owe(&self.common, &self.env(), &fields).unwrap()
    }
}

// Catches a red promotion's repair builder started into a container short of memory, and one refused so that is lost, wakes the
// session, is offered to it too, or is started twice.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_with_no_room_waits_as_the_runner_s_and_is_briefed_once_there_is() {
    use super::{held, unheld, HELD};
    let s = Short::new("t20-room");
    assert!(s.owe("lane: check-7 red").is_none());
    assert!(!s.asked.exists());
    let waits = held(&s.common);
    assert_eq!(waits.len(), 1);
    assert_eq!(waits[0]["line"], "lane: check-7 red - no builder started: the container has no room in memory for one more (start-room-mib, start-stall-pct of make tiers); the runner briefs it once there is, ahead of any new pick");
    assert!(take_unread(&s.common).is_empty());
    let owned = karo_queue::builder_queue::repairs::runner_owned(&s.common);
    assert_eq!(owned, ["r1"]);
    assert!(stranded(&s.common, &crate::dispatch::proc()).is_empty());
    s.t.real_locks();
    // still no room, then another path at the repair: it waits on
    assert!(unheld(&s.common, &s.env()).is_empty());
    in_use(&s.cg, 1000);
    let turn = crate::dispatch::run::one_path::turn(&s.common, "r1", 0.0).unwrap();
    assert!(unheld(&s.common, &s.env()).is_empty());
    drop(turn);
    let made = unheld(&s.common, &s.env());
    let again = unheld(&s.common, &s.env());
    stand::end(u32::try_from(made[0]["pid"].as_u64().unwrap()).unwrap());
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["line"], "lane: check-7 red");
    assert!(made[0].get(HELD).is_none() && s.asked.exists());
    assert!(again.is_empty() && held(&s.common).is_empty());
}

// Catches a joined ejection that stops the repair's builder and, for want of memory, starts none in its place.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_restarted_for_a_joined_ejection_asks_no_memory() {
    let s = Short::new("t20-joined");
    in_use(&s.cg, 1000);
    let first = s.owe("lane: check-7 red").unwrap();
    in_use(&s.cg, 9000);
    let second = s.owe("lane: check-7 red again");
    stand::end(first.sent.pid);
    let second = second.unwrap();
    stand::end(second.sent.pid);
    assert_ne!(first.sent.pid, second.sent.pid);
}

// A repair that waits is briefed under no wind-down, is the session's once it dispatches the builders, and is owed no more once
// its entry is answered.
#[test]
fn a_waiting_repair_follows_the_wind_down_the_knob_and_its_entry() {
    use super::{held, unheld};
    let s = Short::new("t20-knob");
    let _ = s.owe("lane: check-7 red");
    in_use(&s.cg, 1000);
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-12-23T12:00:00Z".to_owned(),
        reason: "winding".to_owned(),
        who: "test".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&s.common, &hold).unwrap();
    assert!(unheld(&s.common, &s.env()).is_empty());
    karo_lane::lane_hold::remove(&s.common).unwrap();
    in_use(&s.cg, 9000);
    set(s.t.path(), LANE_DISPATCH, "session", BY).unwrap();
    assert_eq!(unheld(&s.common, &s.env()).len(), 1);
    assert_eq!(take_unread(&s.common), ["lane: check-7 red"]);
    // answered while it waits
    set(s.t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let _ = s.owe("lane: check-7 red");
    assert_eq!(held(&s.common).len(), 1);
    pool(&s.common, &[handed_in()]);
    assert!(held(&s.common).is_empty());
}

// Catches promotion's step standing through the brief of a repair it files, and the earlier words of a repair lost where a second ejection
// joins it before that brief: the line is written at once, waking no session, and the thread beside briefs it with both.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_filed_with_a_thread_beside_is_left_to_it_and_briefed_on_all_its_words() {
    use super::{held, unheld, Beside, HELD, STARTING};
    let s = Short::new("t09-beside");
    s.t.real_locks();
    in_use(&s.cg, 1000);
    let beside = Beside::of(&s.common);
    assert!(s.owe("lane: check-7 red").is_none());
    assert!(s.owe("lane: check-7 red again").is_none());
    assert!(!s.asked.exists() && take_unread(&s.common).is_empty());
    let waits = held(&s.common);
    assert_eq!(waits.len(), 1);
    assert_eq!(waits[0]["line"], "lane: check-7 red again; the earlier line: lane: check-7 red - the runner starts its builder beside promotion's step");
    let owned = karo_queue::builder_queue::repairs::runner_owned(&s.common);
    assert_eq!(owned, ["r1"]);
    let made = unheld(&s.common, &s.env());
    drop(beside);
    // no thread beside any more: the next one is briefed by its own filer, the builder at work restarted
    let own = s.owe("lane: check-7 red a third time");
    let first = u32::try_from(made[0]["pid"].as_u64().unwrap()).unwrap();
    stand::end(first);
    let own = own.unwrap().sent.pid;
    stand::end(own);
    assert_ne!(first, own);
    assert_eq!(
        made[0]["line"],
        "lane: check-7 red again; the earlier line: lane: check-7 red"
    );
    assert!(made[0].get(HELD).is_none() && made[0].get(STARTING).is_none());
}

// Catches a joined ejection left to the thread beside that hides the builder at work: it still runs for the runner, its end before the
// restart wakes no session, and the thread restarts it.
#[test]
fn a_joined_ejection_left_to_the_thread_beside_restarts_the_builder_at_work() {
    use super::{at_work, held, unheld, Beside};
    let s = Short::new("t09-joined");
    s.t.real_locks();
    in_use(&s.cg, 1000);
    let proc = &crate::dispatch::proc();
    let first = s.owe("lane: check-7 red").unwrap().sent.pid;
    let _beside = Beside::of(&s.common);
    let left = s.owe("lane: check-7 red again").is_none();
    let works = at_work(&s.common, proc).len();
    let made = unheld(&s.common, &s.env());
    let second = u32::try_from(made[0]["pid"].as_u64().unwrap()).unwrap();
    // one more join, and the builder ends before the thread comes to it
    let third = s.owe("lane: check-7 red a third time").is_none();
    stand::end(first);
    stand::end(second);
    assert!(left && third);
    assert_eq!(works, 1);
    assert_ne!(first, second);
    let line = made[0]["line"].as_str().unwrap();
    let restarted = line.contains("was stopped and restarted in its tree");
    assert!(restarted, "{line}");
    assert!(stranded(&s.common, proc).is_empty());
    assert_eq!(held(&s.common).len(), 1);
}

// Catches a repair left to the thread beside that is passed over where memory is short with its line still saying its builder starts.
#[test]
fn a_repair_left_to_the_thread_beside_with_no_room_says_it_waits_for_memory() {
    use super::{held, unheld, Beside, STARTING};
    let s = Short::new("t09-room");
    s.t.real_locks();
    let _beside = Beside::of(&s.common);
    assert!(s.owe("lane: check-7 red").is_none());
    let made = unheld(&s.common, &s.env());
    let waits = held(&s.common);
    assert_eq!((made.len(), waits.len()), (1, 1));
    assert!(waits[0].get(STARTING).is_none() && !s.asked.exists());
    let line = waits[0]["line"].as_str().unwrap();
    let short = "lane: check-7 red - no builder started: the container has no room";
    assert!(line.starts_with(short), "{line}");
}

// Catches a repair of tests alone whose builder promotion starts on the session's model, untold of when to give it back, or whose
// dispatch line does not keep what it ran on.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_repair_of_tests_alone_is_started_on_sonnet_and_its_dispatch_line_keeps_it() {
    use crate::dispatch::model::mends::tests::{filed, set as list, TESTS_RED};
    let (t, common) = stand::repo("s2860-tier");
    let id = filed(t.path(), &common, TESTS_RED);
    list(t.path(), "sonnet");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let sh = shell(t.path(), &t.path().join("asked"), &tree);
    let stub = t.path().join("claude");
    stand::script(&stub, "#!/bin/sh\necho \"given $*: $(cat)\"\n");
    let env = env_of(stub.to_string_lossy().into_owned(), sh);
    let fields =
        json!({"id": "check-7", "snapshot": "s", "why": "red", "repair": id, "line": "lane: red"});
    let built = owe(&common, &env, &fields).unwrap().unwrap();
    let said = std::fs::read_to_string(&built.sent.log).unwrap();
    assert!(said.contains(" --effort high --model sonnet"), "{said}");
    assert!(said.contains("THIS RED IS READ AS ONE OF TESTS"), "{said}");
    let mv = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(
        (&mv["model"], &mv["effort"]),
        (&json!("sonnet"), &json!("high"))
    );
}
