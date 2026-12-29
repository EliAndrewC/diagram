// A builder that waits on a watch that never fires is seen and woken. Its Monitor has ended and the Stop's `background_tasks` no
// longer names it, but no notice reached the builder, and a hold on the feature silences the open-task block.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use serde_json::json;

use super::super::stalls::{stalled, STALL_SECS};
use super::super::{idle_check, idle_check_with, status, Procs};
use super::{append, common, notice, own, world, WAITING};

// The builder's own transcript: its Monitor launched (the tool's own record, `{"taskId": ..., "timeoutMs": ...}`), its turn ended
// on its last line.
fn builder(tr: &Path, id: &str, watch: &str) {
    own(
        tr,
        id,
        &format!(
            r#"{{"isSidechain":true,"agentId":"{id}","toolUseResult":{{"taskId":"{watch}","timeoutMs":1800000,"persistent":false}}}}"#
        ),
    );
    own(tr, id, "not json");
    own(
        tr,
        id,
        &format!(
            r#"{{"isSidechain":true,"agentId":"{id}","type":"assistant","message":{{"role":"assistant","content":[{{"type":"text","text":"The plan section is CLEAR as of round 3. Waiting for the follow-ups session, then closing-checks run again.\nsecond line"}}],"stop_reason":"end_turn"}}}}"#
        ),
    );
}

// Agent `id`'s own transcript and meta, last written `ago` seconds before now.
fn age(tr: &Path, id: &str, ago: u64) {
    aged(tr, id, Duration::from_secs(ago));
}

// [`age`], by any length of time.
fn aged(tr: &Path, id: &str, ago: Duration) {
    let dir = tr.with_extension("").join("subagents");
    let at = SystemTime::now() - ago;
    std::fs::File::options()
        .append(true)
        .open(dir.join(format!("agent-{id}.jsonl")))
        .unwrap()
        .set_modified(at)
        .unwrap();
}

fn meta(tr: &Path, id: &str, description: &str) {
    let dir = tr.with_extension("").join("subagents");
    std::fs::write(
        dir.join(format!("agent-{id}.meta.json")),
        json!({"spawnDepth": 1, "description": description}).to_string(),
    )
    .unwrap();
}

// A held feature, the Stop's list empty after the watch ended, the builder's last word an interim notice and its transcript
// silent past the bound: the idle check names the builder, with its last line and the wake command, through the hold, and says it
// once while unchanged.
#[test]
fn a_builder_whose_watch_ended_unheard_is_named_through_a_hold() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stalled", "no");
    std::fs::write(
        c.join("specs/open/features/385-x/arbiter.jsonl"),
        json!({"trigger": "ask:set-down-385-talk", "kind": "ask", "ruling": "continue",
               "what": "385 starts no new task.", "utc": "2026-11-23T14:42:15Z"})
        .to_string()
            + "\n",
    )
    .unwrap();
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    append(&tr, r#"{"toolUseResult": {"agentId": "a676"}}"#);
    builder(&tr, "a676", "bx5");
    meta(&tr, "a676", "385 T02: size edits never change a claim");
    append(&tr, &notice("a676", WAITING));
    age(&tr, "a676", 2_500);
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(),
                       "session_id": "s-stall", "background_tasks": []});
    let text = idle_check(&input).expect("the stalled builder is named");
    assert!(text.contains("a676"), "{text}");
    assert!(text.contains("385 T02: size edits"), "{text}");
    assert!(
        text.contains("Waiting for the follow-ups session"),
        "its last line: {text}"
    );
    assert!(!text.contains("second line"), "one line: {text}");
    assert!(text.contains("SendMessage to a676"), "{text}");
    assert_eq!(idle_check(&input), None, "said once while unchanged");
    // a second builder stalls: it alone is said, the first not again beside it
    append(&tr, r#"{"toolUseResult": {"agentId": "a7"}}"#);
    builder(&tr, "a7", "bx7");
    meta(&tr, "a7", "385 T03: later");
    append(&tr, &notice("a7", WAITING));
    age(&tr, "a7", 2_000);
    let text = idle_check(&input).expect("the second is named");
    assert!(text.contains("SendMessage to a7"), "{text}");
    assert!(!text.contains("a676"), "{text}");
    assert!(text.starts_with("STALLED: 1 builder(s)"), "{text}");
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// An agent with live work, or one whose transcript moved within the bound, is never named; nor one the Stop lists itself, one that
// ended, or a shell. A child the harness lists, or a child whose transcript moves, is its parent's live work.
#[test]
fn only_an_agent_with_no_live_work_and_a_silent_transcript_is_stalled() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stall-rules", "no");
    let none = std::collections::HashSet::new();
    let bound = Duration::from_secs(STALL_SECS);
    append(&tr, r#"{"toolUseResult": {"agentId": "a1"}}"#);
    builder(&tr, "a1", "w1");
    append(&tr, &notice("a1", WAITING));
    age(&tr, "a1", 100);
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "moved within the bound"
    );
    age(&tr, "a1", STALL_SECS + 60);
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "no meta: no builder"
    );
    meta(&tr, "a1", "385 T01: done already");
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "its task is closed"
    );
    meta(&tr, "a1", "a review of 385 T02");
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "no builder's brief"
    );
    meta(&tr, "a1", "385 T02: build it");
    let named = stalled(&tr, &c, &none, bound).stalls;
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].id, "a1");
    assert_eq!(named[0].description, "385 T02: build it");
    let listed: std::collections::HashSet<String> = ["w1".to_owned()].into();
    assert!(
        stalled(&tr, &c, &listed, bound).stalls.is_empty(),
        "its watch is live"
    );
    let itself: std::collections::HashSet<String> = ["a1".to_owned()].into();
    assert!(
        stalled(&tr, &c, &itself, bound).stalls.is_empty(),
        "listed itself: mid-turn"
    );
    // a child of its own: listed, or moving, is live work; silent and unlisted, none
    own(
        &tr,
        "a1",
        r#"{"isSidechain":true,"agentId":"a1","toolUseResult":{"status":"async_launched","agentId":"k1"}}"#,
    );
    own(&tr, "k1", r#"{"type":"assistant"}"#);
    age(&tr, "a1", STALL_SECS + 60);
    let child: std::collections::HashSet<String> = ["k1".to_owned()].into();
    assert!(
        stalled(&tr, &c, &child, bound).stalls.is_empty(),
        "its child is listed"
    );
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "its child's transcript moves"
    );
    age(&tr, "k1", STALL_SECS + 60);
    assert_eq!(
        stalled(&tr, &c, &none, bound).stalls.len(),
        1,
        "a silent child is no work"
    );
    // ended: a final notice
    append(&tr, &notice("a1", r#"Agent \"build it\" finished"#));
    assert!(stalled(&tr, &c, &none, bound).stalls.is_empty(), "ended");
    // a shell the session launched has no transcript of its own
    append(&tr, r#"{"toolUseResult": {"backgroundTaskId": "b1"}}"#);
    assert!(stalled(&tr, &c, &none, bound).stalls.is_empty(), "a shell");
    assert!(
        stalled(&tr.with_file_name("none.jsonl"), &c, &none, bound)
            .stalls
            .is_empty(),
        "no transcript"
    );
    // a builder's transcript that cannot be read names nothing
    append(&tr, r#"{"toolUseResult": {"agentId": "a3"}}"#);
    append(&tr, &notice("a3", WAITING));
    let dir = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(dir.join("agent-a3.jsonl")).unwrap();
    meta(&tr, "a3", "385 T02: unreadable");
    let at = SystemTime::now() - Duration::from_secs(STALL_SECS + 60);
    std::fs::File::open(dir.join("agent-a3.jsonl"))
        .unwrap()
        .set_modified(at)
        .unwrap();
    assert!(
        stalled(&tr, &c, &none, bound).stalls.is_empty(),
        "unreadable"
    );
}

// The idle check with a run listed still looks for a stalled agent (a builder may sit stuck while another works), but names no
// open task; with no list at all (a harness before the field) live work cannot be told, and no agent is named.
#[test]
fn a_listed_run_still_lets_a_stalled_agent_be_named_but_no_list_names_none() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stall-listed", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    let input = |tasks: Option<serde_json::Value>| {
        let mut i = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-listed"});
        if let Some(t) = tasks {
            i["background_tasks"] = t;
        }
        i
    };
    let other = json!([{"id": "a9", "type": "subagent"}]);
    assert_eq!(
        idle_check(&input(Some(other.clone()))),
        None,
        "a tracked run"
    );
    append(&tr, r#"{"toolUseResult": {"agentId": "a2"}}"#);
    builder(&tr, "a2", "w2");
    meta(&tr, "a2", "385 T03: later");
    append(&tr, &notice("a2", WAITING));
    age(&tr, "a2", STALL_SECS + 60);
    // the bound is the knob's
    karo_text::env::set("KARO_STALL_SECS", "100000");
    assert_eq!(
        idle_check(&input(Some(other.clone()))),
        None,
        "within a wider bound"
    );
    karo_text::env::set("KARO_STALL_SECS", "600");
    let text = idle_check(&input(Some(other))).expect("named beside a live run");
    karo_text::env::unset("KARO_STALL_SECS");
    assert!(text.contains("SendMessage to a2"), "{text}");
    assert!(
        !text.contains("make set-down"),
        "no open task named while a run is listed: {text}"
    );
    assert_eq!(
        idle_check(&input(None)).filter(|t| t.contains("SendMessage")),
        None
    );
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// A stand-in process table: the writers each look sees, in turn (the last repeated), and the waiters on a dead producer. Its
// clock is a stand-in too: a wait asked of it is noted and passes at once, and the time it tells moves on by that much.
pub(super) struct Table {
    looks: Vec<Option<HashMap<String, Vec<u32>>>>,
    seen: Cell<usize>,
    stale: Vec<(u32, String)>,
    // The live command lines, each with its pid.
    cmds: Vec<(u32, String)>,
    // When the table was made, by the machine's clock.
    made: Instant,
    // Each wait the idle check asked for, in order.
    pub(super) waits: RefCell<Vec<Duration>>,
    // What happens while a wait passes, given the whole time waited so far.
    meanwhile: Box<dyn Fn(Duration)>,
}

// The waits past which a stand-in clock fails its test: a check that never stops looking must fail, not spin (a CONVENTION).
const MOST_WAITS: usize = 50;

impl Table {
    fn of(looks: Vec<Option<HashMap<String, Vec<u32>>>>, stale: Vec<(u32, String)>) -> Self {
        Self {
            looks,
            seen: Cell::new(0),
            stale,
            cmds: Vec::new(),
            made: Instant::now(),
            waits: RefCell::new(Vec::new()),
            meanwhile: Box::new(|_| ()),
        }
    }

    // The whole time waited so far.
    fn waited(&self) -> Duration {
        self.waits.borrow().iter().sum()
    }

    // This table, `meanwhile` happening while each of its waits passes.
    pub(super) fn meanwhile(mut self, meanwhile: impl Fn(Duration) + 'static) -> Self {
        self.meanwhile = Box::new(meanwhile);
        self
    }
}

impl Procs for Table {
    fn writers(&self, _: &str) -> Option<HashMap<String, Vec<u32>>> {
        let at = self.seen.get();
        self.seen.set(at + 1);
        self.looks[at.min(self.looks.len() - 1)].clone()
    }
    fn stale(&self) -> Vec<(u32, String)> {
        self.stale.clone()
    }
    fn running(&self, fragment: &str) -> Vec<u32> {
        self.cmds
            .iter()
            .filter(|(_, c)| c.contains(fragment))
            .map(|(p, _)| *p)
            .collect()
    }
    fn now(&self) -> Instant {
        self.made + self.waited()
    }
    fn sleep(&self, time: Duration) {
        self.waits.borrow_mut().push(time);
        let asked = self.waits.borrow().len();
        assert!(asked <= MOST_WAITS, "it never stops looking");
        (self.meanwhile)(self.waited());
    }
}

pub(super) fn table(looks: &[&[(&str, u32)]], stale: &[(u32, &str)]) -> Table {
    Table::of(
        looks
            .iter()
            .map(|l| {
                Some(
                    l.iter()
                        .map(|(id, p)| ((*id).to_owned(), vec![*p]))
                        .collect(),
                )
            })
            .collect(),
        stale.iter().map(|(p, f)| (*p, (*f).to_owned())).collect(),
    )
}

// [`table`], with live command lines.
fn running(mut t: Table, cmds: &[(u32, &str)]) -> Table {
    t.cmds = cmds.iter().map(|(p, c)| (*p, (*c).to_owned())).collect();
    t
}

// A Monitor's watch, which the harness lists as a `shell`, and the command line it runs it by.
const WATCH: &str = "until grep -q '^ALL DONE' /c/.git/page-session.log; do sleep 60; done";
const WATCH_LINE: &str = "/bin/bash -c eval 'until grep -q '\"'\"'^ALL DONE'\"'\"' /c/.git/page-session.log; do sleep 60; done' < /dev/null";

// One builder of 385 T02 waiting on its own shell `bx5`, silent `ago` seconds.
fn waiting_builder(tr: &Path, ago: u64) {
    append(tr, r#"{"toolUseResult": {"agentId": "a676"}}"#);
    builder(tr, "a676", "bx5");
    meta(tr, "a676", "385 T02: size edits never change a claim");
    append(tr, &notice("a676", WAITING));
    age(tr, "a676", ago);
}

// The Stop listed the builder's watch - a Monitor, which the harness lists as a `shell` and whose stream is a pipe - and it ended
// while the idle check waited, with no Stop after. By the list as the Stop gave it the builder has live work and is never named.
// Read again after the wait, no process writes the watch's file and none runs its command, so it has ended and the builder is
// named.
//
// While its command still runs, or a shell still writes its file, the watch is live. A command too short to tell, or a table that
// cannot be read, keeps the entry. An entry typed `monitor` is read the same way.
#[test]
fn a_watch_that_ended_after_the_stop_leaves_its_builder_named_with_no_later_stop() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stall-reread", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    waiting_builder(&tr, 2_500);
    let input = |tasks: serde_json::Value| {
        json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-reread",
               "background_tasks": tasks})
    };
    let watch = json!([{"id": "bx5", "type": "shell", "command": WATCH}]);
    // the list as the Stop gave it: the watch reads as live to the end of the wait, so the builder is not named
    assert_eq!(idle_check(&input(watch.clone())), None);
    let blind = Table::of(vec![None], Vec::new());
    // the watch still live: the builder is not named
    let kept = |said: Option<String>, why: &str| assert_eq!(said, None, "{why}");
    kept(
        idle_check_with(&input(watch.clone()), &blind),
        "an unread table keeps the list",
    );
    kept(
        idle_check_with(&input(watch.clone()), &table(&[&[("bx5", 40)]], &[])),
        "a shell still writing",
    );
    let live = running(table(&[&[]], &[]), &[(41, WATCH_LINE)]);
    kept(
        idle_check_with(&input(watch.clone()), &live),
        "its command still runs",
    );
    let typed = json!([{"id": "bx5", "type": "monitor", "command": WATCH}]);
    kept(
        idle_check_with(&input(typed), &live),
        "typed monitor: read the same",
    );
    let short = json!([{"id": "bx5", "type": "shell", "command": "sleep 60"}]);
    kept(
        idle_check_with(&input(short), &table(&[&[]], &[])),
        "too short to tell",
    );
    let text = idle_check_with(&input(watch), &table(&[&[]], &[]))
        .expect("named once its watch has ended");
    assert!(text.contains("SendMessage to a676"), "{text}");
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// While it waits (`KARO_IDLE_WAIT_SECS`), the idle check looks again: at the moment a quiet builder crosses the bound, and each
// `KARO_IDLE_RECHECK_SECS` while a builder's own run still goes. So a watch that ends after the first look, or a builder that goes
// quiet as the session's last Stop is written, is named with no Stop after. A turn of the session's own during the wait silences
// it, and past the budget it ends and says nothing. The seconds are those of a stand-in clock ([`Table`]): each wait is
// read as asked, and none is waited.
#[test]
fn the_idle_check_looks_again_until_its_budget() {
    // Asserts AGENT_STALL_REPORTED.looks_outlast_a_watch.
    let secs = |waits: &[u64]| -> Vec<Duration> {
        waits.iter().map(|s| Duration::from_secs(*s)).collect()
    };
    let (_dir, c, tr) = world("stall-wait", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    karo_text::env::set("KARO_IDLE_RECHECK_SECS", "1");
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "10");
    waiting_builder(&tr, 2_500);
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-wait",
                       "background_tasks": [{"id": "bx5", "type": "shell", "command": WATCH}]});
    let ends = table(&[&[("bx5", 40)], &[("bx5", 40)], &[]], &[]);
    let text = idle_check_with(&input, &ends).expect("named once its watch ends, a look later");
    assert!(text.contains("a676"), "{text}");
    assert_eq!(ends.seen.get(), 3, "three looks");
    assert_eq!(*ends.waits.borrow(), secs(&[1, 1]), "a recheck apart");
    // the budget is spent with the watch still going: a look each recheck while the next still ends within the budget, so at 0,
    // 1, 2 and 3 s of 3. Then the check ends and wakes nobody, since the builder is at work
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "3");
    let goes_on = table(&[&[("bx5", 40)]], &[]);
    assert_eq!(idle_check_with(&input, &goes_on), None, "no wake");
    assert_eq!(goes_on.seen.get(), 4, "a look each second of its three");
    assert_eq!(*goes_on.waits.borrow(), secs(&[1, 1, 1]));
    // a budget shorter than one recheck: one look, no wait
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "0");
    let short = table(&[&[("bx5", 40)]], &[]);
    assert_eq!(idle_check_with(&input, &short), None);
    assert_eq!((short.seen.get(), short.waits.borrow().len()), (1, 0));
    // a builder that crosses the bound during the wait: looked at again a second past its crossing, and named. The bound is the
    // shipped 600 s, far past any time this test takes on the machine's clock, by which a transcript's silence is read
    let (_dir2, c2, tr2) = world("stall-cross", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c2);
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "1000");
    karo_text::env::set("KARO_STALL_SECS", "600");
    waiting_builder(&tr2, 0);
    let quiet = json!({"transcript_path": tr2.to_string_lossy(), "cwd": c2.to_string_lossy(), "session_id": "s-cross",
                       "background_tasks": []});
    let crosses = {
        let tr2 = tr2.clone();
        table(&[&[]], &[]).meanwhile(move |waited| aged(&tr2, "a676", waited))
    };
    let text = idle_check_with(&quiet, &crosses).expect("named as it crosses the bound");
    assert!(text.contains("silent >600 s"), "{text}");
    let waits = crosses.waits.borrow().clone();
    assert_eq!(waits.len(), 1, "one wait, to its crossing: {waits:?}");
    // what was left of its bound, and a second
    let (bound, past) = (Duration::from_secs(600), Duration::from_secs(601));
    assert!(waits[0] > bound && waits[0] <= past, "{waits:?}");
    // the session's own turn during that wait: silent
    let (_dir3, c3, tr3) = world("stall-turn", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c3);
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "1000");
    waiting_builder(&tr3, 0);
    let turned = json!({"transcript_path": tr3.to_string_lossy(), "cwd": c3.to_string_lossy(), "session_id": "s-turn",
                        "background_tasks": []});
    let turns = {
        let tr3 = tr3.clone();
        table(&[&[]], &[]).meanwhile(move |waited| {
            aged(&tr3, "a676", waited);
            append(
                &tr3,
                r#"{"type":"user","message":{"role":"user","content":"go on"}}"#,
            );
        })
    };
    let said = idle_check_with(&turned, &turns);
    assert_eq!(said, None, "a turn while it waits");
    assert_eq!(turns.waits.borrow().len(), 1);
    for k in [
        "KARO_STALL_SECS",
        "KARO_IDLE_WAIT_SECS",
        "KARO_IDLE_RECHECK_SECS",
        "KARO_IDLE_CHECK_SECS",
        "SET_DOWN_ROOT",
    ] {
        karo_text::env::unset(k);
    }
}

// One check outlasts a builder's work, with no wake to arm another: under the shipped wait, a run that ends after hours has its
// builder named, and so has a builder that writes for hours and then goes quiet. A run that never ends is watched for the day and
// wakes nobody. A look an hour or a bound apart, by the stand-in clock, keeps the looks few.
#[test]
fn one_check_outlasts_hours_of_a_builder_s_work() {
    // Asserts AGENT_STALL_REPORTED.looks_outlast_a_watch.
    let hour = Duration::from_secs(3_600);
    let (_dir, c, tr) = world("stall-hours", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    karo_text::env::set("KARO_IDLE_RECHECK_SECS", "3600");
    karo_text::env::set("KARO_STALL_SECS", "600");
    karo_text::env::unset("KARO_IDLE_WAIT_SECS");
    waiting_builder(&tr, 2_500);
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-hours",
                       "background_tasks": [{"id": "bx5", "type": "shell", "command": WATCH}]});
    let live: &[(&str, u32)] = &[("bx5", 40)];
    let never_ends = table(&[live], &[]);
    assert_eq!(idle_check_with(&input, &never_ends), None, "no wake");
    assert_eq!(never_ends.waited(), hour * 23, "the hours the day holds");
    let ends = table(&[live, live, live, live, live, &[]], &[]);
    let text = idle_check_with(&input, &ends).expect("named after five hours");
    assert!(text.contains("STALLED: 1 builder(s)"), "{text}");
    assert_eq!(ends.waited(), hour * 5);
    // no run of its own, and its transcript moving for three hours
    let (_dir2, c2, tr2) = world("stall-writes", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c2);
    // `world` sets the short wait of the other tests
    karo_text::env::unset("KARO_IDLE_WAIT_SECS");
    waiting_builder(&tr2, 0);
    let writing = json!({"transcript_path": tr2.to_string_lossy(), "cwd": c2.to_string_lossy(), "session_id": "s-writes",
                         "background_tasks": []});
    let quiet_at_last = {
        let tr2 = tr2.clone();
        table(&[&[]], &[])
            .meanwhile(move |waited| aged(&tr2, "a676", waited.saturating_sub(hour * 3)))
    };
    let text = idle_check_with(&writing, &quiet_at_last).expect("named once it goes quiet");
    assert!(text.contains("STALLED: 1 builder(s)"), "{text}");
    let waited = quiet_at_last.waited();
    assert!(waited > hour * 3 && waited < hour * 4, "{waited:?}");
    for k in [
        "KARO_STALL_SECS",
        "KARO_IDLE_RECHECK_SECS",
        "KARO_IDLE_CHECK_SECS",
        "SET_DOWN_ROOT",
    ] {
        karo_text::env::unset(k);
    }
}

// A page session's runner that dies never writes `ALL DONE`, so the wait for that line spins for good. A listed shell whose
// writer waits on a dead producer is named once, with the file and the stop command. It is no live work, so the builder it held
// reads as stalled beside it. A waiter on a dead producer that is not a listed shell of this session is not named.
#[test]
fn a_listed_waiter_on_a_dead_producer_is_named_and_is_no_live_work() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stall-waiter", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    waiting_builder(&tr, 2_500);
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-waiter",
                       "background_tasks": [{"id": "bx5", "type": "shell", "command": WATCH}, {"id": "a9", "type": "subagent"}]});
    let runner_dead = table(
        &[&[("bx5", 300), ("bz", 400)]],
        &[(300, "/c/.git/page-session.log"), (500, "/other.log")],
    );
    let text = idle_check_with(&input, &runner_dead).expect("the waiter is named");
    assert!(
        text.starts_with("A WAITER IS SPINNING ON A DEAD PRODUCER - 1 will never finish:"),
        "{text}"
    );
    assert!(
        text.contains("- task bx5 (pid 300) waits on /c/.git/page-session.log"),
        "{text}"
    );
    assert!(text.contains("then TaskStop bx5."), "{text}");
    assert!(
        text.contains("\nSTALLED: 1 builder(s)") && text.contains("a676"),
        "its builder beside it: {text}"
    );
    assert!(!text.contains("/other.log"), "{text}");
    assert_eq!(
        idle_check_with(&input, &runner_dead),
        None,
        "said once; the sub-agent still listed"
    );
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// A builder past the context cap is resumed only by a fresh dispatch from its handoff, so its line says that and gives no
// `SendMessage`.
#[test]
fn a_builder_past_the_context_cap_is_named_for_a_fresh_dispatch() {
    // Asserts BUILDER_CONTEXT_CAP.idle_shared.
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("stall-capped", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    append(&tr, r#"{"toolUseResult": {"agentId": "a51"}}"#);
    builder(&tr, "a51", "bx1");
    own(
        &tr,
        "a51",
        &format!(
            r#"{{"isSidechain":true,"agentId":"a51","type":"assistant","message":{{"role":"assistant","content":[{{"type":"text","text":"Handoff written."}}],"usage":{{"input_tokens":{}}}}}}}"#,
            karo_lane_facts::context::CAP_TOKENS
        ),
    );
    meta(&tr, "a51", "385 T02: at the cap");
    append(&tr, &notice("a51", WAITING));
    age(&tr, "a51", 2_500);
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-capped",
                       "background_tasks": []});
    let text = idle_check(&input).expect("named");
    assert!(
        text.contains("dispatch a fresh builder from its handoff"),
        "{text}"
    );
    assert!(!text.contains("Wake it"), "{text}");
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// Both waits fit in the timeout of the Idle hook entry, with a minute for the reads: the harness kills a hook that runs past it.
#[test]
fn the_hook_timeout_holds_both_waits() {
    // Asserts AGENT_STALL_REPORTED.looks_outlast_a_watch.
    let settings = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/settings.json");
    let text = std::fs::read_to_string(settings).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let timeout = v["hooks"]["Stop"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| e["hooks"].as_array().into_iter().flatten())
        .find(|h| {
            h["command"]
                .as_str()
                .is_some_and(|c| c.ends_with("karo-hook Idle"))
        })
        .and_then(|h| h["timeout"].as_u64())
        .expect("the Idle entry's timeout");
    let waits = super::super::idle::IDLE_SECS + super::super::idle::WAIT_SECS;
    assert!(
        timeout >= waits + 60,
        "raise the Idle entry's timeout ({timeout} s)"
    );
}

// The status probe reads the list that the session's last Stop gave, kept by the idle check, again now: it says each builder of
// an open task working or stalled, and names each waiter on a dead producer. With no list kept yet, or no clone, it says so.
// Asserts AGENT_STALL_REPORTED.status_on_ask.
#[test]
fn the_status_probe_says_each_builder_working_or_stalled() {
    let (dir, c, tr) = world("stall-status", "no");
    karo_text::env::set("SET_DOWN_ROOT", &c);
    karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-status",
                       "background_tasks": [{"id": "bx5", "type": "shell", "command": WATCH}, {"id": "bw", "type": "shell"}]});
    let none = table(&[&[]], &[]);
    assert!(status(&input, &none).contains("has no Stop list kept yet"));
    waiting_builder(&tr, 2_500);
    append(&tr, r#"{"toolUseResult": {"agentId": "a8"}}"#);
    builder(&tr, "a8", "bx8");
    meta(&tr, "a8", "385 T03: at work");
    append(&tr, &notice("a8", WAITING));
    age(&tr, "a8", 30);
    append(&tr, r#"{"toolUseResult": {"agentId": "a9"}}"#);
    builder(&tr, "a9", "bx9");
    meta(&tr, "a9", "385 T03: at work too");
    append(&tr, &notice("a9", WAITING));
    age(&tr, "a9", 20);
    let _ = idle_check(&input);
    let said = status(&input, &table(&[&[("bw", 7)]], &[(7, "/c/run.log")]));
    assert!(
        said.starts_with("builder-status: the Stop list of "),
        "{said}"
    );
    assert!(
        said.contains("- a8 \"385 T03: at work\": working, its transcript moved"),
        "{said}"
    );
    assert!(
        said.contains("- a676 \"385 T02") && said.contains("Wake it"),
        "{said}"
    );
    assert!(
        said.contains("- task bw (pid 7) waits on /c/run.log"),
        "{said}"
    );
    let busy = status(&input, &table(&[&[("bx5", 9)]], &[]));
    assert!(
        busy.contains("- a676 \"385 T02: size edits never change a claim\": working, its own run"),
        "{busy}"
    );
    karo_text::env::unset("SET_DOWN_ROOT");
    // no clone: the session's mirror and sessions directory are the test's own, never this host's registry of trees or
    // `~/.claude/sessions`, by which a session whose `cwd` is `/` would resolve to the coordinator's tree
    let bare = dir.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    karo_text::env::set("CLONE_MAIN", &bare);
    karo_text::env::set("CLONE_SESSIONS_DIR", &bare);
    let nowhere =
        json!({"transcript_path": tr.to_string_lossy(), "cwd": "/", "session_id": "s-status"});
    assert!(
        status(&nowhere, &none).contains("no clone"),
        "{}",
        status(&nowhere, &none)
    );
    let mut listed = nowhere.clone();
    listed["background_tasks"] = json!([]);
    assert_eq!(idle_check(&listed), None, "no clone: nothing named");
    assert!(
        super::super::idle::Blind.stale().is_empty(),
        "the unread table names no waiter"
    );
    assert!(
        super::super::idle::Blind.running(WATCH).is_empty(),
        "nor a running command"
    );
    karo_text::env::unset("CLONE_MAIN");
    karo_text::env::unset("CLONE_SESSIONS_DIR");
    std::fs::remove_dir_all(c.join("specs")).unwrap();
    karo_text::env::set("SET_DOWN_ROOT", &c);
    assert!(status(&input, &none).ends_with("No builder of an open task reads as running."));
    karo_text::env::unset("KARO_IDLE_CHECK_SECS");
    karo_text::env::unset("SET_DOWN_ROOT");
}

// The ids `stalled` names in the clone `c` for the session's transcript `tr`, nothing listed.
fn named_in(tr: &Path, c: &Path) -> Vec<String> {
    stalled(
        tr,
        c,
        &std::collections::HashSet::new(),
        Duration::from_secs(STALL_SECS),
    )
    .stalls
    .into_iter()
    .map(|s| s.id)
    .collect()
}

// A builder is named only while its task is in progress: started (a `task-starts.jsonl` row, or the active mark) since its last
// landing, not waiting on an open task, not held by name, and its feature not set down since that start. An open task alone is
// not enough, for a builder that ended rightly would then be named. A hold on new work does not count: it holds new tasks, never
// a started one.
#[test]
fn only_a_builder_of_a_task_in_progress_now_is_named() {
    // Asserts AGENT_STALL_REPORTED.stalled_builder_named.
    let (_dir, c, tr) = world("in-progress", "no");
    waiting_builder(&tr, 2_500);
    assert_eq!(named_in(&tr, &c), ["a676"], "started, nothing holds it");
    // its line waits on an open task's landing
    let tasks = c.join("specs/open/features/385-x");
    karo_os::testkit::tasks::put(
        &tasks,
        "- [x] T01 done\n- [ ] T02 (waits: T03 lands) the next thing\n- [ ] T03 later\n",
    );
    assert!(named_in(&tr, &c).is_empty(), "T51's shape: it waits on T03");
    karo_os::testkit::tasks::put(&tasks, super::TASKS);
    // its feature set down after the task's start (T02 started 2026-10-18T23:00:00Z)
    let downs = common(&c).join("set-downs.jsonl");
    std::fs::write(
        &downs,
        "{\"feature\": \"385-x\", \"why\": \"a page session's\", \"utc\": \"2026-10-19T10:34:24Z\"}\n",
    )
    .unwrap();
    assert!(
        named_in(&tr, &c).is_empty(),
        "T158's shape: set down since its start"
    );
    // a set-down before the start holds nothing, nor does a hold on new work
    std::fs::write(
        &downs,
        "{\"feature\": \"385-x\", \"why\": \"a page session's\", \"utc\": \"2026-10-18T22:30:00Z\"}\n{\"feature\": \"449-y\", \"utc\": \"2026-10-20T00:00:00Z\"}\n",
    )
    .unwrap();
    std::fs::write(
        c.join("specs/open/features/385-x/arbiter.jsonl"),
        json!({"trigger": "ask:set-down-385-talk", "kind": "ask", "ruling": "continue",
               "what": "385 starts no new task.", "utc": "2026-11-23T14:42:15Z"})
        .to_string()
            + "\n",
    )
    .unwrap();
    assert_eq!(
        named_in(&tr, &c),
        ["a676"],
        "T184's shape: named through the hold"
    );
    // a binding ruling that holds the task by name
    std::fs::write(
        c.join("specs/open/features/385-x/arbiter.jsonl"),
        json!({"trigger": "ask:set-down-385-later", "kind": "ask", "ruling": "continue",
               "what": "Go on with T03; do not start T02.", "utc": "2026-11-23T15:00:00Z"})
        .to_string()
            + "\n",
    )
    .unwrap();
    assert!(named_in(&tr, &c).is_empty(), "held by name");
    std::fs::remove_file(c.join("specs/open/features/385-x/arbiter.jsonl")).unwrap();
    assert_eq!(named_in(&tr, &c), ["a676"]);
    // landed since its last start: not in progress; started again after: in progress
    let log = common(&c).join("karo-events/385-x.jsonl");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(
        &log,
        "{\"src\":\"land\",\"step\":\"end\",\"landed\":true,\"tasks\":[\"T02\"],\"t1\":\"2026-10-19T01:00:00Z\"}\n",
    )
    .unwrap();
    assert!(named_in(&tr, &c).is_empty(), "landed since its start");
    std::fs::write(
        common(&c).join("active-task"),
        r#"{"feature": "385-x", "task": "T02", "tasks": ["T02"]}"#,
    )
    .unwrap();
    assert_eq!(named_in(&tr, &c), ["a676"], "the active mark names it");
    std::fs::write(
        common(&c).join("active-task"),
        r#"{"feature": "385-x", "task": "T03", "tasks": ["T03"]}"#,
    )
    .unwrap();
    assert!(named_in(&tr, &c).is_empty(), "the mark names another");
    std::fs::write(common(&c).join("active-task"), "not json").unwrap();
    assert!(
        named_in(&tr, &c).is_empty(),
        "an unreadable mark names none"
    );
    std::fs::write(
        common(&c).join("task-starts.jsonl"),
        format!(
            "{}{{\"feature\": \"385-x\", \"task\": \"T02\", \"utc\": \"2026-10-19T02:00:00Z\"}}\n",
            super::START
        ),
    )
    .unwrap();
    assert_eq!(
        named_in(&tr, &c),
        ["a676"],
        "started again after its landing"
    );
    // a task never started is not in progress
    std::fs::write(
        common(&c).join("task-starts.jsonl"),
        "{\"feature\": \"385-x\", \"task\": \"T03\", \"utc\": \"2026-10-18T22:00:00Z\"}\n",
    )
    .unwrap();
    assert!(named_in(&tr, &c).is_empty(), "never started");
}
