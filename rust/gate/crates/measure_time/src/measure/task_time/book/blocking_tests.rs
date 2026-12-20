// The waits and the blocking of `make task-time`'s booking: a wait past the depth bound, a command by what it runs, a wait with
// nothing in flight, a page session's blocking, the defaults and clues, each task's piece, and a landing named (split out of
// `tests.rs` at the 1,000-line bar, 471 T17).

use std::collections::HashMap;

use serde_json::json;

use super::super::super::where_time::columns;
use super::tests::{line, run};
use super::*;

#[test]
fn a_wait_past_the_depth_bound_is_booked_to_its_fallback() {
    let runs = Runs::default();
    let commands = HashMap::new();
    let world = World {
        stream: &[],
        runs: &runs,
        commands: &commands,
        agents: &[],
        pages: &[],
        window: (0.0, 10.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let ix = Ix::new(&world);
    let key = ("451-x".to_owned(), "T1".to_owned());
    let seg = Seg {
        t0: 0.0,
        t1: 4.0,
        key: key.clone(),
        who: String::new(),
        what: What::Wait(Vec::new(), NOTHING.to_owned()),
    };
    let mut l = Ledger::default();
    ix.book_seg(&mut l, &seg, (1.0, 3.0), Some(&seg.key), 8);
    let c = &l.cells[&(key, NOTHING.to_owned(), String::new())];
    assert!((c.block - 2.0).abs() < 1e-9 && c.min.abs() < 1e-9);
}

#[test]
fn a_command_books_what_it_runs_not_what_it_mentions() {
    // a run its log line names no target of, whose command runs one the table books: booked by the table, as a logged one is
    // and one the table leaves unbooked, listed by name
    let cmd = HashMap::from([
        ("y".to_owned(), "cd /c && make rust-test CRATE=x".to_owned()),
        (
            "u".to_owned(),
            "cd /c && ap(){ make apply-edits FROM=x; }; ap a".to_owned(),
        ),
        ("v".to_owned(), "make -s reserve KIND=registry".to_owned()),
    ]);
    for (id, want) in [
        ("y", ("tests", "make rust-test")),
        ("u", (BOOKED_ELSEWHERE, "make apply-edits")),
        ("v", (BOOKED_ELSEWHERE, "make reserve")),
    ] {
        assert_eq!(
            run_cat(&run("other", &[], id), &cmd),
            (want.0.to_owned(), want.1.to_owned())
        );
    }
}

#[test]
fn a_wait_with_nothing_in_flight_is_classed_by_what_came_before_and_after_it() {
    let runs = Runs::default();
    let commands = HashMap::new();
    let key = ("451-x".to_owned(), "T1".to_owned());
    // a detached page session ran 4-6 s, nothing tracking it
    let pages = [Page {
        t0: 4.0,
        t1: 6.0,
        key: key.clone(),
        sid: "p".to_owned(),
        blocks: String::new(),
    }];
    let world = World {
        stream: &[],
        runs: &runs,
        commands: &commands,
        agents: &[],
        pages: &pages,
        window: (0.0, 10.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let ix = Ix::new(&world);
    let stop =
        line(&json!({"t": "2026-11-25T10:00:00Z", "sid": "s", "ev": "Stop", "inflight": []}));
    let next =
        |ev: &str| line(&json!({"t": "2026-11-25T10:00:10Z", "sid": "s", "ev": ev, "gm": false}));
    let class = |ev: &str, c: &str| {
        assert_eq!(
            ix.after_stop("s:s", &stop, &next(ev), 10.0),
            What::Wait(Vec::new(), c.to_owned())
        );
    };
    class("UserPromptSubmit", NOTHING_WOKEN);
    class("SessionStart", NOTHING_RESTART);
    // what the data does not yet class is named so, with the line that ended it
    class(
        "PreToolUse",
        "waiting: nothing in flight - unexplained, then a PreToolUse line",
    );
    // the gap's piece under the page session is the page session's class, the rest its own
    let seg = Seg {
        t0: 0.0,
        t1: 10.0,
        key: key.clone(),
        who: String::new(),
        what: What::Wait(Vec::new(), NOTHING_WOKEN.to_owned()),
    };
    let mut l = Ledger::default();
    ix.book_seg(&mut l, &seg, (0.0, 10.0), Some(&seg.key), 0);
    let block = |c: &str| l.cells[&(key.clone(), c.to_owned(), String::new())].block;
    // the piece under the page session blocks what it blocks: its brief names nothing, so nothing (451 T243)
    assert!(
        (l.free[NOTHING_PAGES] - 2.0).abs() < 1e-9 && (block(NOTHING_WOKEN) - 8.0).abs() < 1e-9
    );
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "seconds summed from whole-second times, exact"
)]
fn a_page_session_blocks_only_the_task_its_brief_names() {
    let runs = Runs::default();
    let commands = HashMap::new();
    let key = ("451-x".to_owned(), "T1".to_owned());
    // a page session ran 0-10 s beside a plan review the session waited on, 0-4 s
    let page = Page {
        t0: 0.0,
        t1: 10.0,
        key: key.clone(),
        sid: "p".to_owned(),
        blocks: String::new(),
    };
    let agents = [columns::Agent {
        aid: "R".to_owned(),
        kind: "spec-fidelity".to_owned(),
        spans: vec![(0.0, 4.0)],
        ..columns::Agent::default()
    }];
    let seg = Seg {
        t0: 0.0,
        t1: 10.0,
        key: key.clone(),
        who: String::new(),
        what: What::Wait(vec![Cand::Agent(0), Cand::Pages], MONITOR.to_owned()),
    };
    let booked = |pages: &[Page]| {
        let world = World {
            stream: &[],
            runs: &runs,
            commands: &commands,
            agents: &agents,
            pages,
            window: (0.0, 10.0),
            batches: &[],
            carried: &HashMap::new(),
            lanes: &[],
        };
        let ix = Ix::new(&world);
        let mut l = Ledger::default();
        ix.book_seg(&mut l, &seg, (0.0, 10.0), Some(&seg.key), 0);
        l.at_once = at_once(&world, &ix, &[], &std::collections::HashSet::new());
        l
    };
    let block = |l: &Ledger, c: &str| {
        l.cells
            .iter()
            .filter(|((_, cat, _), _)| cat == c)
            .map(|(_, v)| v.block)
            .sum::<f64>()
    };
    // no `Blocks:` line: the page session blocks nothing though it ends last; the review blocks the waiter's task, 4 s
    let free = booked(std::slice::from_ref(&page));
    assert_eq!(
        (block(&free, "plan review: agents"), block(&free, PAGES)),
        (4.0, 0.0)
    );
    assert_eq!(free.free[PAGES], 6.0);
    // `Blocks: T7`: the page session blocks T7 its whole 10 s, and the review, the waiter's T1's, keeps its own 4 s beside it (each task
    // its own piece, round 5's L4b): 14 s of blocking over a 10 s clock
    let named = booked(&[Page {
        blocks: "T7".to_owned(),
        ..page
    }]);
    assert_eq!(
        named.cells[&(key.clone(), "plan review: agents".to_owned(), String::new())].block,
        4.0
    );
    assert_eq!(
        named.cells[&(
            ("451-x".to_owned(), "T7".to_owned()),
            PAGES.to_owned(),
            String::new()
        )]
            .block,
        10.0
    );
    assert!(named.free.is_empty());
    // two actors at once 0-4 s, one 4-10 s
    assert_eq!(named.at_once, [0.0, 6.0, 4.0, 0.0]);
}

// The defaults where no clue is given, and a clue over each (451 T243, the GM 2026-11-25: "if we need to decide which of two
// implementations to perform, and ... that research must complete prior to us beginning our implementation work, then that research is
// blocking"; "it doesn't have to be 100% exact").
#[test]
#[expect(
    clippy::float_cmp,
    reason = "seconds summed from whole-second times, exact"
)]
fn blocking_follows_each_default_and_each_clue() {
    let commands = HashMap::new();
    let mut r = run("tests", &["rust-test"], "x9");
    (r.t0, r.t1, r.bg) = (0.0, 10.0, true);
    let mut r2 = run("tests", &["rust-test"], "x8");
    (r2.t0, r2.t1, r2.bg) = (0.0, 10.0, true);
    let runs = Runs {
        runs: vec![r, r2],
        ..Runs::default()
    };
    let agent = |aid: &str, kind: &str, task: &str| columns::Agent {
        aid: aid.to_owned(),
        kind: kind.to_owned(),
        task: task.to_owned(),
        spans: vec![(0.0, 10.0)],
        ..columns::Agent::default()
    };
    let agents = [
        agent("P", "research-pass", ""),
        agent("Q", "research-pass", ""),
        agent("C", "spec-fidelity", ""),
        agent("B", "general-purpose", "T8"),
    ];
    // the clues as the event log writes them: a dispatch's on its Agent lines, a command's on its call's
    let stream = [
        line(&json!({"ev": "PostToolUse", "tool": "Agent", "id": "q", "aid": "Q", "blocks": "T4"})),
        line(
            &json!({"ev": "PostToolUse", "tool": "Agent", "id": "c", "aid": "C", "blocks": "none"}),
        ),
        line(&json!({"ev": "PostToolUse", "tool": "Agent", "id": "b", "aid": "B"})),
        line(&json!({"ev": "PreToolUse", "tool": "Bash", "id": "x9", "blocks": "451 T9"})),
    ];
    let world = World {
        stream: &stream,
        runs: &runs,
        commands: &commands,
        agents: &agents,
        pages: &[],
        window: (0.0, 10.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let ix = Ix::new(&world);
    let waiter = ("451-x".to_owned(), "T1".to_owned());
    let mut l = Ledger::default();
    for c in [
        Cand::Agent(0),
        Cand::Agent(1),
        Cand::Agent(2),
        Cand::Agent(3),
        Cand::Run(0),
        Cand::Run(1),
    ] {
        ix.descend(&mut l, &[c], (0.0, 10.0), Some(&waiter), MONITOR, 0);
    }
    let at = |task: &str, cat: &str| {
        l.cells
            .get(&(
                ("451-x".to_owned(), task.to_owned()),
                cat.to_owned(),
                if cat == "tests" { "make rust-test" } else { "" }.to_owned(),
            ))
            .map_or(0.0, |c| c.block)
    };
    // a research pass with no clue blocks nothing; with `Blocks: T4`, T4
    assert_eq!((l.free[PAGES], at("T4", PAGES)), (10.0, 10.0));
    // a review agent `Blocks: none` blocks nothing
    assert_eq!(l.free["plan review: agents"], 10.0);
    // a builder its own task (its brief's), its time no line of its covers
    assert_eq!(at("T8", UNLINED), 10.0);
    // a background run `L7R_BLOCKS=451:T9` that task; with none, the waiter's
    assert_eq!((at("T9", "tests"), at("T1", "tests")), (10.0, 10.0));
    // and a clue's words read: none, a task alone under the work's own feature, a feature's number as the feature it opens
    let k = |f: &str, t: &str| Some((f.to_owned(), t.to_owned()));
    assert_eq!(ix.resolve("none", Some(&waiter), "451-x"), None);
    assert_eq!(ix.resolve("T5", None, "451-x"), k("451-x", "T5"));
    assert_eq!(ix.resolve("451 T5", None, ""), k("451-x", "T5"));
    assert_eq!(ix.resolve("999 T5", None, ""), k("999", "T5"));
}

// Two tasks' blocking work in flight in one session at once (451 T243 round 5's L4b; the GM 2026-11-25: "that research would be blocking
// even if there was a different unrelated task happening in a different subagent at the same time"): each task gets its own piece, so
// the tasks' blocking may sum past the clock, and work blocking no task counts only where no task-blocking work is in flight.
#[test]
fn each_task_with_blocking_work_in_flight_gets_its_own_piece() {
    let (runs, commands) = (Runs::default(), HashMap::new());
    let agent = |aid: &str, kind: &str, task: &str, end: f64| columns::Agent {
        aid: aid.to_owned(),
        kind: kind.to_owned(),
        task: task.to_owned(),
        spans: vec![(0.0, end)],
        ..columns::Agent::default()
    };
    // a T5 builder 0-10 s; research passes `Blocks: T4` 0-4, 0-6 and 0-3 s (T4's critical one, 0-6, met after a shorter and before
    // one); a research pass with no clue 0-8 s - all the session's
    let agents = [
        agent("B", "general-purpose", "T5", 10.0),
        agent("Q2", "research-pass", "", 4.0),
        agent("Q", "research-pass", "", 6.0),
        agent("Q3", "research-pass", "", 3.0),
        agent("R", "research-pass", "", 8.0),
        agent("R2", "research-pass", "", 5.0),
    ];
    let stream = [
        line(&json!({"ev": "PostToolUse", "tool": "Agent", "id": "b", "aid": "B"})),
        line(
            &json!({"ev": "PostToolUse", "tool": "Agent", "id": "q2", "aid": "Q2", "blocks": "T4"}),
        ),
        line(&json!({"ev": "PostToolUse", "tool": "Agent", "id": "q", "aid": "Q", "blocks": "T4"})),
        line(
            &json!({"ev": "PostToolUse", "tool": "Agent", "id": "q3", "aid": "Q3", "blocks": "T4"}),
        ),
        line(&json!({"ev": "PostToolUse", "tool": "Agent", "id": "r", "aid": "R"})),
    ];
    let world = World {
        stream: &stream,
        runs: &runs,
        commands: &commands,
        agents: &agents,
        pages: &[],
        window: (0.0, 10.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let ix = Ix::new(&world);
    let t5 = ("451-x".to_owned(), "T5".to_owned());
    let all = [
        Cand::Agent(0),
        Cand::Agent(1),
        Cand::Agent(2),
        Cand::Agent(3),
        Cand::Agent(4),
    ];
    let tasks = |l: &Ledger, task: &str| {
        l.cells
            .iter()
            .filter(|((k, _, _), _)| k.1 == task)
            .map(|(_, c)| c.block)
            .sum::<f64>()
    };
    // the session WAITS on all of them, 0-10 s: the builder blocks T5 all 10 s, T4's passes block T4 its critical one's 6 s beside it,
    // once (the ends-last pick within one task's work)
    let mut waited = Ledger::default();
    let seg = Seg {
        t0: 0.0,
        t1: 10.0,
        key: t5.clone(),
        who: "s:".to_owned(),
        what: What::Wait(all.to_vec(), MONITOR.to_owned()),
    };
    ix.book_seg(&mut waited, &seg, (0.0, 10.0), Some(&t5), 0);
    assert_eq!((tasks(&waited, "T5"), tasks(&waited, "T4")), (10.0, 6.0));
    // the unclued pass blocks no task, and counts so nowhere: task-blocking work was in flight its whole span
    assert!(waited.free.is_empty());
    // the session in its OWN T5 turn, 0-10 s: its turn blocks T5, and its T4 passes in flight still block T4, 6 s
    let mut turn = Ledger::default();
    let own = Seg {
        what: What::Own(tool_cat("main session", "Read")),
        ..seg
    };
    ix.book_seg(&mut turn, &own, (0.0, 10.0), Some(&t5), 0);
    assert_eq!((tasks(&turn, "T5"), tasks(&turn, "T4")), (10.0, 6.0));
    assert!(turn.free.is_empty());
    // the session waits on the two unclued passes alone: no task-blocking work in flight, so the one ending last is booked apart, 8 s
    let mut apart = Ledger::default();
    ix.descend(
        &mut apart,
        &[Cand::Agent(5), Cand::Agent(4)],
        (0.0, 8.0),
        Some(&t5),
        MONITOR,
        0,
    );
    assert!(apart.cells.is_empty() && (apart.free[PAGES] - 8.0).abs() < 1e-9);
    // the clock identity, restated: the tasks' blocking and the free time sum to the clock or past it
    for l in [&waited, &turn] {
        let sum: f64 =
            l.cells.values().map(|c| c.block).sum::<f64>() + l.free.values().sum::<f64>();
        assert!(sum >= 10.0);
    }
}

// A landing is a landing whatever its command line ran first, and the first tier's and the pool's targets are named (451 T298).
#[test]
fn a_landing_the_first_tier_and_the_pool_are_named() {
    for (bucket, makes, want) in [
        (
            "review",
            &["claims-owed", "land"][..],
            ("landing", "make land"),
        ),
        ("tests", &["format", "land"][..], ("landing", "make land")),
        (
            "other",
            &["builder-checks"][..],
            ("tests", "make builder-checks"),
        ),
        ("other", &["builder-tree"][..], (POOL, "make builder-tree")),
        (
            "other",
            &["builder-tree-release", "builder-tree"][..],
            (POOL, "make builder-tree-release"),
        ),
        ("other", &["carry"][..], (CARRY, "make carry")),
        (
            "other",
            &["guard-edit"][..],
            (BOOKED_ELSEWHERE, "make guard-edit"),
        ),
    ] {
        let got = run_cat(&run(bucket, makes, "z"), &HashMap::new());
        assert_eq!(got, (want.0.to_owned(), want.1.to_owned()));
    }
}

// 494 T89: what no run held of a slot wait is minutes of its tree's task, its side by side spans counted once and cut to the window,
// and never blocking.
#[test]
fn a_placed_slot_wait_is_its_task_s_minutes_and_blocks_nothing() {
    let key = ("451-x".to_owned(), "T9".to_owned());
    let runs = Runs {
        placed: vec![
            (key.clone(), (-5.0, 4.0)),
            (key.clone(), (2.0, 6.0)),
            (("451-x".to_owned(), "T8".to_owned()), (20.0, 30.0)),
        ],
        ..Runs::default()
    };
    let world = World {
        stream: &[],
        runs: &runs,
        commands: &HashMap::new(),
        agents: &[],
        pages: &[],
        window: (0.0, 10.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let l = book(&world).unwrap();
    assert_eq!(l.cells.len(), 1);
    let c = l.cells[&(key, columns::SLOT_WAIT.to_owned(), String::new())];
    assert!((c.min - 6.0).abs() < 1e-9 && c.block.abs() < 1e-9, "{c:?}");
}
