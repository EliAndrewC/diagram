// A run-list builder stopping past the runner's own [`RESUMES`] restarts is reviewed by a fresh agent on a bundle of every
// attempt, not ended at the count, where its work may be built with a short list left. CONTINUE restarts it with the notes;
// SPLIT, STOP or no verdict wakes the session, whose override is one command with its reason.

use super::super::super::restart::over;
use super::*;

const ASKED: &str = "restart-review";
const VERDICT: &str = "restart-verdict";
const OVERRIDE: &str = "restart-override";

// `h`'s task stopped [`RESUMES`] + 1 times: its earlier dispatches ended, their reports moved aside, its tree carrying a change.
fn spent(tag: &str) -> Held {
    let h = held(tag, "477 T16; NOT met: 2 tests of the parser still red");
    spend(&h);
    h
}

fn spend(h: &Held) {
    for n in 1..=RESUMES {
        let mv = json!({"move": ENDED, "task": h.name, "agent_log": format!("/a/{n}.log"), "owes": true});
        log::append(&h.common, "2026-12-14T08:02:00Z", moves::MOVE, &mv).unwrap();
        let aside = h.common.join(format!("karo-reports/477-T16-ended-{n}.md"));
        let of = format!("/a/{n}.log");
        let resumed = json!({"resumes": of, "kept": aside.to_string_lossy()});
        dispatch_with(
            h,
            &format!("/a/{}.log", n + 1),
            "2026-12-14T08:03:00Z",
            &resumed,
        );
        std::fs::write(aside, format!("STATE: attempt {n}, {} tests red\n", 9 - n)).unwrap();
    }
    std::fs::write(h.tree.join("parser.rs"), "fn parse() {}\n").unwrap();
    karo_gate_core::ci::fixtures::tasks(
        &h.tree,
        "specs/open/features/477-lane",
        &["T15 another", "T16 the parser reads every form"],
    );
}

// One sweep whose reviewer replies `reply` (a builder writes its prompt to its output, as [`swept`]'s).
fn reviewed(h: &Held, reply: &str) -> Vec<Value> {
    reviewed_at(h, reply, "2026-12-14T09:00:00Z")
}

fn reviewed_at(h: &Held, reply: &str, now: &str) -> Vec<Value> {
    std::fs::write(h.t.path().join("reply"), reply).unwrap();
    let stub = h.t.path().join("stub");
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in *'--agent restart-review'*) cat '{}';; *) cat;; esac\n",
        h.t.path().join("reply").display()
    );
    stand::script(&stub, &script);
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    sweep(&h.common, &env, now, &h.t.path().join("proc"))
}

// The review asked in one sweep, its reply `reply` whole in its output, then read by the next.
fn verdict(h: &Held, reply: &str) -> Value {
    let _ = reviewed(h, reply);
    let asked = moves_named(&h.common, ASKED);
    assert_eq!(asked.len(), 1, "no review was asked");
    let out = PathBuf::from(asked[0]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t == reply));
    let _ = reviewed_at(h, reply, "2026-12-14T09:01:00Z");
    asked[0].clone()
}

fn overrule(h: &Held, vars: &[(&str, &str)]) -> karo_gate_core::Reply {
    let env = |k: &str| {
        vars.iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| (*v).to_owned())
    };
    over::overrule(&h.common, &env, &karo_gate_core::record::repo::utc_now())
}

fn restart_override(h: &Held, task: &str, reason: &str) -> karo_gate_core::Reply {
    let vars = [("T", task), ("F", "477"), ("REASON", reason)];
    overrule(h, &vars)
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_third_stop_is_reviewed_on_every_attempt_and_continued_with_the_reviewer_s_notes() {
    let h = spent("t98-continue");
    let handoffs = h.common.join("karo-handoffs");
    std::fs::create_dir_all(&handoffs).unwrap();
    std::fs::write(handoffs.join("T16-a1.md"), "left: the quoted form\n").unwrap();
    let reply = "VERDICT: CONTINUE\nWHY: 8, then 7, then 2 tests red.\nNOTES: the quoted form alone is left.\n";
    let asked = verdict(&h, reply);
    let bundle = std::fs::read_to_string(asked["bundle"].as_str().unwrap()).unwrap();
    for held in [
        "the parser reads every form",
        "attempt 1, 8 tests red",
        "attempt 2, 7 tests red",
        "2 tests of the parser still red",
        "left: the quoted form",
        "parser.rs",
    ] {
        assert!(bundle.contains(held), "{held} is not in:\n{bundle}");
    }
    assert!(!bundle.contains(" another\n"));
    let v = moves_named(&h.common, VERDICT);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0]["verdict"], "CONTINUE");
    // stamped by the sweep that read it, not by the one that asked
    assert_eq!(v[0]["utc"], "2026-12-14T09:01:00Z");
    // restarted in its tree, the notes on its RESUME line, and no one woken
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), RESUMES + 2, "{d:?}");
    let out = PathBuf::from(d[RESUMES + 1]["agent_log"].as_str().unwrap());
    assert!(
        std::fs::read_to_string(&out).is_ok_and(|t| t.contains("the quoted form alone is left."))
    );
    assert!(woke(&h.common).is_empty());
    // its next stop (read by the same sweep, the fake `/proc` holding no process) is reviewed again: no fixed maximum, and no
    // restart unreviewed
    let asked = moves_named(&h.common, ASKED);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[1]["n"], RESUMES + 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_split_or_a_stop_wakes_the_session_with_the_reasons_its_tree_held() {
    for word in ["SPLIT", "STOP"] {
        let h = spent("t98-stop");
        let _ = verdict(
            &h,
            &format!("VERDICT: {word}\nWHY: the same test is red in all three.\n"),
        );
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
        assert_eq!(moves_named(&h.common, VERDICT)[0]["verdict"], word);
        let w = woke(&h.common);
        assert_eq!(w.len(), 1, "{w:?}");
        for said in [
            word,
            "the same test is red in all three.",
            "make restart-override T=T16 F=477 REASON=",
        ] {
            assert!(w[0].contains(said), "{said}: {}", w[0]);
        }
        assert!(!karo_text::builder_pool::read(&h.common)[0].free());
        // said once
        let _ = reviewed(&h, "");
        assert!(woke(&h.common).is_empty());
    }
}

// The review replies `reply`, in which no verdict is read: the session woken, nothing restarted.
fn unread(reply: &str) {
    let h = spent("t98-none");
    let _ = verdict(&h, reply);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
    assert_eq!(moves_named(&h.common, VERDICT)[0]["verdict"], "NONE");
    let w = woke(&h.common);
    let told = w.len() == 1 && w[0].contains("make restart-override");
    assert!(told, "{w:?}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_review_with_no_verdict_wakes_the_session_and_never_restarts() {
    unread("");
    unread("I think it should go on.\n");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_review_whose_verdict_cannot_be_read_wakes_the_session_and_never_restarts() {
    unread("VERDICT: CONTINUE\nVERDICT: STOP\nWHY: both\n");
    unread("VERDICT: CONTINUE\n");
    unread("VERDICT: PERHAPS\nWHY: unsure\n");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_review_that_does_not_start_wakes_the_session_and_never_restarts() {
    // no program, or no bundle to read
    for blocked in [false, true] {
        let h = spent("t98-unstarted");
        if blocked {
            std::fs::write(h.common.join("karo-lane/restarts"), "a file\n").unwrap();
        }
        let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
        let _ = sweep(
            &h.common,
            &env,
            "2026-12-14T09:00:00Z",
            &h.t.path().join("proc"),
        );
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
        assert_eq!(moves_named(&h.common, VERDICT)[0]["verdict"], "NONE");
        let w = woke(&h.common);
        let told = w.len() == 1 && w[0].contains("make restart-override");
        assert!(told, "{w:?}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_session_overrides_a_stop_with_a_recorded_reason_and_make_counts_it() {
    let h = spent("t98-override");
    let reason = "the failure was the machine's, not the task's";
    assert_eq!(restart_override(&h, "T16", reason).code, 1);
    let _ = verdict(&h, "VERDICT: STOP\nWHY: the same test is red.\n");
    assert_eq!(restart_override(&h, "T16", "go").code, 2);
    assert_eq!(restart_override(&h, "T17", reason).code, 1);
    let r = restart_override(&h, "T16", reason);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(moves_named(&h.common, OVERRIDE)[0]["reason"], reason);
    // recorded once, and carried out by the next sweep
    assert_eq!(restart_override(&h, "T16", reason).code, 1);
    let _ = reviewed(&h, "");
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), RESUMES + 2);
    let out = PathBuf::from(d[RESUMES + 1]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t.contains(reason)));
    let count = over::count(&h.common);
    assert!(
        count
            .stdout
            .contains("1 review: 0 CONTINUE, 0 SPLIT, 1 STOP, 0 with no verdict; 1 overridden"),
        "{}",
        count.stdout
    );
    assert!(count.stdout.contains(reason));
}

const GO: &str = "**VERDICT: CONTINUE**\nWHY: two tests fewer each time.\n";

// The review asked, its reply [`GO`] written and not yet read.
fn asked(h: &Held) {
    let _ = reviewed(h, GO);
    let out = PathBuf::from(
        moves_named(&h.common, ASKED)[0]["agent_log"]
            .as_str()
            .unwrap(),
    );
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t == GO));
}

// A CONTINUE that `change`, made while it was reviewed, keeps from being carried out: the session woken with `why`.
fn ungranted(change: &dyn Fn(&Held), why: &str) {
    let h = spent("t98-ungranted");
    asked(&h);
    change(&h);
    let _ = reviewed_at(&h, GO, "2026-12-14T09:01:00Z");
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
    let w = woke(&h.common);
    assert!(w.len() == 1 && w[0].contains(why), "{why}: {w:?}");
    // said once, not at every sweep
    let _ = reviewed(&h, GO);
    assert!(woke(&h.common).is_empty());
    let count = over::count(&h.common).stdout;
    assert!(count.contains("1 granted but not started"), "{count}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_continue_whose_run_list_changed_wakes_the_session_with_why() {
    ungranted(
        &|h| run_list(&h.common, &["477 T16"], "2026-12-14T08:30:00Z"),
        "the run list was set again while it was reviewed",
    );
    ungranted(
        &|h| std::fs::remove_file(karo_lane::pool_hold::path(&h.common)).unwrap(),
        "no run list stands",
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_continue_whose_tree_was_taken_or_briefed_by_hand_wakes_the_session_with_why() {
    ungranted(
        &|h| pool(&h.common, &h.tree, &[]),
        "is no longer its task's",
    );
    let by_hand = |h: &Held| {
        let l = json!({"utc": "2026-12-14T09:00:30Z", "event": "brief", "tree": h.tree});
        std::fs::write(h.common.join(karo_text::names::POOL_LOG), format!("{l}\n")).unwrap();
    };
    ungranted(&by_hand, "was briefed by hand since its builder ended");
}

// The same where its brief is refused, and the report is put back.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_continue_whose_brief_is_refused_wakes_the_session_with_why() {
    let mut h = held("t98-refused", "477 T16; NOT met: 2 tests still red");
    h.cmd = "echo 'builder-brief: refused - the memory line'; exit 2".to_owned();
    spend(&h);
    asked(&h);
    let _ = reviewed_at(&h, GO, "2026-12-14T09:01:00Z");
    let w = woke(&h.common);
    assert!(w.len() == 1 && w[0].contains("the memory line"), "{w:?}");
    assert!(h.report.is_file());
}

// A task's attempts are counted across the run lists they ran under: an override carried out under a list set again since does not
// hand the runner its own restarts afresh.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_override_under_a_list_set_again_keeps_the_count_and_the_next_stop_is_reviewed() {
    let h = spent("t98-lists");
    let _ = verdict(&h, "VERDICT: SPLIT\nWHY: too much left.\n");
    run_list(&h.common, &["477 T16"], "2026-12-14T09:30:00Z");
    assert_eq!(
        restart_override(&h, "T16", "one builder finishes it").code,
        0
    );
    // a sweep with no program to start carries nothing out, and loses nothing
    let _ = sweep(
        &h.common,
        &|_| None,
        "2026-12-14T09:31:00Z",
        &h.t.path().join("proc"),
    );
    let _ = reviewed(&h, "");
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), RESUMES + 2);
    assert_eq!(d[RESUMES + 1]["run"], "2026-12-14T09:30:00Z");
    let _ = reviewed(&h, "");
    let asked = moves_named(&h.common, ASKED);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[1]["n"], RESUMES + 2);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 2);
    // the override and the verdict before it stand in the second bundle, and an attempt with no report says so
    let bundle = std::fs::read_to_string(asked[1]["bundle"].as_str().unwrap()).unwrap();
    for said in [
        "SPLIT - WHY: too much left.",
        "SPLIT OVERRIDDEN - one builder finishes it",
        "It left no report.",
    ] {
        assert!(bundle.contains(said), "{said} is not in:\n{bundle}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_s_restarts_are_reviewed_under_its_own_name() {
    let h = held_as(
        "t98-repair",
        "477 T16; NOT met: the gate still red",
        "477 T16 (repair r9)",
        "",
    );
    spend(&h);
    std::fs::remove_dir_all(h.tree.join("specs")).unwrap();
    let lane = h.common.join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let entry = json!({"id": "r9", "feature": "477", "tasks": ["T16"], "kind": "fix", "units": ["the lint of lane"]});
    std::fs::write(lane.join("repairs.jsonl"), format!("{entry}\n")).unwrap();
    let asked = verdict(&h, "VERDICT: STOP\nWHY: the same lint each time.\n");
    let bundle = std::fs::read_to_string(asked["bundle"].as_str().unwrap()).unwrap();
    assert!(bundle.contains("the lint of lane"), "{bundle}");
    assert!(woke(&h.common)
        .iter()
        .any(|w| w.contains("make restart-override T=r9 F=477")));
    assert_eq!(
        restart_override(&h, "r9", "the lint rule was mended").code,
        0
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_override_is_refused_where_there_is_nothing_for_it_to_restart() {
    let why = "it has one test left";
    let refused = |h: &Held, said: &str| {
        let r = restart_override(h, "T16", why);
        assert!(
            r.code == 1 && r.stderr.contains(said),
            "{said}: {}",
            r.stderr
        );
        assert!(moves_named(&h.common, OVERRIDE).is_empty());
    };
    // its review still running
    let h = spent("t98-nothing");
    asked(&h);
    refused(&h, "still running");
    // a stop: a builder's own word over it, its tree freed, no list to serve
    let h = spent("t98-unserved");
    let _ = verdict(&h, "VERDICT: STOP\nWHY: nothing moved.\n");
    let vars = [
        ("T", "T16"),
        ("F", "477"),
        ("REASON", why),
        ("KARO_LANE_AGENT", "run-477-T16"),
    ];
    let own = overrule(&h, &vars);
    assert!(own.code == 1 && own.stderr.contains("the coordinating session alone"));
    pool(&h.common, &h.tree, &["T17"]);
    refused(&h, "no longer its task's");
    pool(&h.common, &h.tree, &["T16"]);
    set(h.t.path(), RUN_DISPATCH, "session", BY).unwrap();
    refused(&h, "serves no run list");
    set(h.t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    dispatch(&h, "/a/9.log", "2026-12-14T09:02:00Z");
    refused(&h, "restarted since");
}

// A reviewer that replies `reply` and stays: ended past its bound, its verdict read as `given`.
fn hung(reply: &str, given: &str) {
    let h = spent("t98-hung");
    std::fs::write(h.t.path().join("reply"), reply).unwrap();
    let stub = h.t.path().join("stub");
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in *'--agent restart-review'*) cat '{}'; sleep 300;; *) cat;; esac\n",
        h.t.path().join("reply").display()
    );
    stand::script(&stub, &script);
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| match k {
        PROGRAM => Some(program.clone()),
        "LANE_RESTART_REVIEW_S" => Some("60".to_owned()),
        _ => None,
    };
    let proc = &crate::dispatch::proc();
    let _ = sweep(&h.common, &env, "2026-12-14T09:00:00Z", proc);
    let asked = moves_named(&h.common, ASKED);
    assert!(super::super::super::in_flight(&h.common, proc));
    let out = PathBuf::from(asked[0]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t == reply));
    // under its bound nothing is sent, and nothing read
    let _ = sweep(&h.common, &env, "2026-12-14T09:00:30Z", proc);
    assert!(moves_named(&h.common, "reap").is_empty());
    assert!(moves_named(&h.common, VERDICT).is_empty());
    let _ = sweep(&h.common, &env, "2099-01-01T00:00:00Z", proc);
    assert_eq!(moves_named(&h.common, "reap").len(), 1);
    assert!(!super::super::super::in_flight(&h.common, proc));
    // a CONTINUE's builder ends at once here and asks the next review: that reviewer ends by itself
    stand::script(&stub, "#!/bin/sh\ncat\n");
    let _ = sweep(&h.common, &env, "2099-01-01T00:00:05Z", proc);
    assert_eq!(moves_named(&h.common, VERDICT)[0]["verdict"], given);
}

// A reviewer past its bound, or held alive after its final message, is ended by the runner: the first gives no verdict, the second
// its own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_reviewer_that_does_not_end_is_ended_and_its_reply_read() {
    hung(GO, "CONTINUE");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_reviewer_that_does_not_end_is_ended_and_wakes_the_session() {
    hung("", "NONE");
}

// Catches a restart judged without the words of a task that has a file of its own (S1817; S128's restart review, 2026-12-25).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_bundle_says_the_line_of_a_task_with_a_file_of_its_own() {
    let h = spent("s1817-own-file");
    for (dir, id) in [
        ("open/features/478-lane/tasks", "F478.T2"),
        ("open/standalone-tasks", "S3"),
        ("closed/standalone-tasks", "S4"),
    ] {
        let dir = h.tree.join("specs").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = format!("---\nid: {id}\ntitle: the words of {id}\ntype: Lane\n---\n");
        std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
    }
    let said = |name: &str| super::super::super::restart::task_lines(&h.common, &h.tree, name);
    assert!(said("478 T2").ends_with("the words of F478.T2"));
    assert!(said("standalone S3").ends_with("the words of S3"));
    assert!(said("standalone S4").ends_with("the words of S4"));
    // and one that is a line of a list still is
    assert!(said("477 T16").contains("T16"));
    assert!(!said("477 T16").contains("was not found"));
    assert!(said("standalone S5").contains("was not found"));
}

// The bundle of a task whose line its tree does not hold says so, another feature's tasks never read for it, and an attempt the
// runner ended says why.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_bundle_says_a_line_it_cannot_find_and_why_the_runner_ended_an_attempt() {
    let h = spent("t98-no-line");
    std::fs::remove_dir_all(h.tree.join("specs/open/features/477-lane")).unwrap();
    karo_gate_core::ci::fixtures::tasks(
        &h.tree,
        "specs/open/features/468-lane",
        &["T16 another feature's"],
    );
    let mv = json!({"move": crate::dispatch::reap::REAP, "agent_log": "/a/1.log", "why": "its run ended"});
    log::append(&h.common, "2026-12-14T08:02:30Z", moves::MOVE, &mv).unwrap();
    let asked = verdict(&h, "VERDICT: STOP\nWHY: no line.\n");
    let bundle = std::fs::read_to_string(asked["bundle"].as_str().unwrap()).unwrap();
    for said in [
        "477 T16: its line was not found in feature 477's tasks files in the tree",
        ", ended by the runner: its run ended",
    ] {
        assert!(bundle.contains(said), "{said} is not in:\n{bundle}");
    }
    assert!(!bundle.contains("another feature's"), "{bundle}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_override_under_a_live_runner_asks_no_start() {
    let h = spent("t98-live");
    let _ = verdict(&h, "VERDICT: STOP\nWHY: the same test is red.\n");
    h.t.real_locks();
    let lane = karo_text::names::lane_dir(&h.common);
    let lock = lane.join(karo_lane::lane_wake::CHECK_LOCK);
    let lock = karo_os::tool::flock_within(&lock, 5.0).unwrap();
    assert!(lock.is_some());
    let r = restart_override(&h, "T16", "the failure was the machine's");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stdout.contains("no runner lives now"), "{}", r.stdout);
    drop(lock);
}

// A held task is not reviewed at its stop, and one held while its restart was reviewed is not briefed on the CONTINUE.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_is_neither_reviewed_nor_restarted_on_its_review() {
    let hold = |h: &Held| {
        let name = ["477 T16".to_owned()];
        let at = "2026-12-14T08:30:00Z";
        karo_lane::pool_hold::set(&h.common, &name, "waits for the GM", at).unwrap();
    };
    let reply = "VERDICT: CONTINUE\nWHY: near done.\n";
    let h = spent("t49-unreviewed");
    hold(&h);
    let _ = reviewed(&h, reply);
    assert!(moves_named(&h.common, ASKED).is_empty());
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
    assert!(woke(&h.common)[0].contains("477 T16 is held (make pool-hold"));
    let h = spent("t49-reviewed");
    let _ = reviewed(&h, reply);
    let asked = moves_named(&h.common, ASKED);
    let out = PathBuf::from(asked[0]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t == reply));
    hold(&h);
    let _ = reviewed_at(&h, reply, "2026-12-14T09:01:00Z");
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), RESUMES + 1);
    let w = woke(&h.common);
    assert!(
        w.iter()
            .any(|l| l.contains("not briefed again") && l.contains("477 T16 is held")),
        "{w:?}"
    );
}

// Would catch a restart review that misses, and a CONTINUE that writes over, the report of a task the runner took over from a
// builder briefed by hand: the move aside counted that builder and the two readers did not (S1662).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_taken_over_from_a_stopped_builder_keeps_every_report_through_its_reviews() {
    let h = held("s1662", "477 T16; NOT met: the first report");
    let taken_over = json!({"before": 1});
    let log = h.common.join("karo-lane/lane.jsonl");
    std::fs::write(&log, "").unwrap();
    dispatch_with(&h, "/a/1.log", "2026-12-14T08:01:00Z", &taken_over);
    let reply = h.t.path().join("reply");
    std::fs::write(&reply, "VERDICT: CONTINUE\nWHY: less is left each time.\n").unwrap();
    let stub = h.t.path().join("stub");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    for minute in 0..9 {
        if moves_named(&h.common, ASKED).len() == 2 {
            break;
        }
        // each builder leaves a report of its own, which names the sweep that started it
        let script = format!(
            "#!/bin/sh\ncase \"$*\" in *'--agent restart-review'*) cat '{}'; exit;; esac\ncat\necho 'STATE: 477 T16; NOT met: started by sweep {minute}' > '{}'\n",
            reply.display(),
            h.report.display()
        );
        stand::script(&stub, &script);
        let now = format!("2026-12-14T09:0{minute}:00Z");
        let _ = sweep(&h.common, &env, &now, &h.t.path().join("proc"));
        // an output is named by the second it started in, which two builders of one test share: each is given its own name
        let sent = moves_named(&h.common, DISPATCHED).pop().unwrap();
        let out = sent["agent_log"].as_str().unwrap();
        if !out.contains("-sweep") {
            let own = format!("{out}-sweep{minute}");
            std::fs::rename(out, &own).unwrap();
            let lines = std::fs::read_to_string(&log).unwrap();
            let (from, to) = (format!("\"{out}\""), format!("\"{own}\""));
            std::fs::write(&log, lines.replace(&from, &to)).unwrap();
        }
    }
    let asked = moves_named(&h.common, ASKED);
    assert_eq!(asked.len(), 2);
    let bundle = |a: &Value| std::fs::read_to_string(a["bundle"].as_str().unwrap()).unwrap();
    let (first, second) = (bundle(&asked[0]), bundle(&asked[1]));
    assert!(second.contains("the first report"), "{second}");
    assert!(second.contains("started by sweep 0"), "{second}");
    assert!(second.contains("started by sweep 2"), "{second}");
    assert!(first.contains("the first report"), "{first}");
    // the builder before the runner's first is counted, and said to be left out
    assert_eq!(asked[0]["n"], RESUMES + 1);
    assert_eq!(asked[1]["n"], RESUMES + 2);
    assert!(
        first.contains("\n1 of its builders came before the runner"),
        "{first}"
    );
}

// Would catch a report moved onto one of an earlier run list, whose count started at 1 as this one's does.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_report_is_never_moved_onto_an_earlier_one() {
    let h = held("s1662-free", "477 T16; NOT met: this list's");
    let old = h.common.join("karo-reports/477-T16-ended-1.md");
    std::fs::write(&old, "an earlier list's").unwrap();
    let _ = swept(&h);
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "an earlier list's");
    let kept = h.common.join("karo-reports/477-T16-ended-2.md");
    assert!(std::fs::read_to_string(&kept).is_ok_and(|t| t.contains("this list's")));
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d[1]["kept"], kept.to_string_lossy().as_ref());
}
