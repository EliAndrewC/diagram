// Would catch a run-list task waiting on a hand brief after its builder ended with uncommitted work in the tree it still holds,
// as at a BLOCKED plan review or its context cap. The runner briefs it again in that tree, on a RESUME line naming its report
// (moved aside, so that its successor's report is its own) and its handoffs, and its end wakes no one. It does not where the
// report says the hand-in was refused (that is the session's), where the tree is no longer its task's, or where the list moved
// on: there its end wakes. Past [`super::super::RESUMES`] restarts a reviewer decides ([`restart`]).

use std::path::{Path, PathBuf};

use karo_lane::lane_wake::take_unread_split;
use karo_lane::tiers::{set, RUN_DISPATCH};
use serde_json::{json, Value};

use super::super::{sweep, DISPATCHED, ENDED, RESUMES};
use super::{moves_named, repo, run_list, Stand, BY, PROGRAM};
use crate::dispatch::builder::FIELD;
use crate::dispatch::stand;
use crate::{log, moves};

// a builder started on an account of its own
mod account;
// a task held, or its tree freed, as its builder ended
mod held;
// `make run-stop`
mod stop;
// the last check its tree keeps, named to the builder after it
mod last_check;
// the handoff its last words name, and the work they leave open
mod last_words;
// the restarts past the runner's own, a reviewer's to decide
mod restart;

const RUN: &str = "2026-12-14T08:00:00Z";

// The clone of a run whose 477 T16 was dispatched into b3, which it still holds: its scratch dir, common dir, tree, report and
// the brief command its dispatch line keeps.
struct Held {
    t: Stand,
    common: PathBuf,
    tree: PathBuf,
    report: PathBuf,
    cmd: String,
    name: &'static str,
}

fn held(tag: &str, state: &str) -> Held {
    held_as(tag, state, "477 T16", "")
}

// [`held`] dispatched under `name`, `first` run before its brief prints its block.
fn held_as(tag: &str, state: &str, name: &'static str, first: &str) -> Held {
    let (t, common) = repo(tag);
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    run_list(&common, &["477 T16"], RUN);
    let tree = t.path().join("b3");
    std::fs::create_dir_all(&tree).unwrap();
    pool(&common, &tree, &["T16"]);
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("477-T16.md");
    std::fs::write(
        &report,
        format!("STATE: {state}\nFOR THE SESSION: brief a fresh builder from the handoff\n"),
    )
    .unwrap();
    let cmd = format!(
        "{first}printf 'BUILDER-BRIEF 477 T16 KIND=fix JOBS=1 TREE={}\\nREPORT to <git common dir>/karo-reports/477-T16.md as x says\\n'",
        tree.display()
    );
    let h = Held {
        t,
        common,
        tree,
        report,
        cmd,
        name,
    };
    dispatch(&h, "/a/1.log", "2026-12-14T08:01:00Z");
    h
}

// The pool's one tree `tree`, held by 477's `tasks` (free where none).
fn pool(common: &Path, tree: &Path, tasks: &[&str]) {
    let pool = json!({"trees": [{"tree": tree, "feature": if tasks.is_empty() { "" } else { "477" }, "tasks": tasks, "since": RUN}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
}

// A dispatch line of `h`'s name under the run, its builder long gone (a pid no fake `/proc` holds).
fn dispatch(h: &Held, out: &str, at: &str) {
    dispatch_with(h, out, at, &json!({}));
}

// [`dispatch`] with the fields of `more` on its line too.
fn dispatch_with(h: &Held, out: &str, at: &str, more: &Value) {
    let mut mv = json!({"move": DISPATCHED, "task": h.name, "run": RUN, "pid": 4242, "agent_log": out, FIELD: h.tree.to_string_lossy(), "marker": "run-477-T16", "report": h.report.to_string_lossy(), "cmd": h.cmd});
    for (k, v) in more.as_object().unwrap() {
        mv[k] = v.clone();
    }
    log::append(&h.common, at, moves::MOVE, &mv).unwrap();
}

// The sweep at a late hour, a stand-in program writing its prompt to its output, a fake `/proc`, its scratch dir for a home.
fn swept(h: &Held) -> Vec<Value> {
    let stub = h.t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\ncat\n");
    let program = stub.to_string_lossy().into_owned();
    let home = h.t.path().to_string_lossy().into_owned();
    let env = |k: &str| match k {
        PROGRAM => Some(program.clone()),
        "HOME" => Some(home.clone()),
        _ => None,
    };
    sweep(
        &h.common,
        &env,
        "2026-12-14T09:00:00Z",
        &h.t.path().join("proc"),
    )
}

// The lines that wake, except the line that the list is running dry, which a world that frees its one tree earns beside its
// builder's end.
fn woke(common: &Path) -> Vec<String> {
    take_unread_split(common)
        .into_iter()
        .filter(|(l, info)| !info && !l.contains("is running dry"))
        .map(|(l, _)| l)
        .collect()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_that_stopped_in_its_held_tree_is_briefed_again_there_from_its_report() {
    let h = held(
        "t522-resume",
        "477 T16; NOT met: plan review BLOCKED (round 2); nothing staged or committed",
    );
    let handoffs = h.common.join("karo-handoffs");
    std::fs::create_dir_all(&handoffs).unwrap();
    let handoff = handoffs.join("T16-a1b2c3.md");
    // written since its dispatch (its clock set: the test runs at any hour), but one before it and another task's
    let at = |p: &Path, secs: u64| {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    for (file, secs) in [
        ("T16-a1b2c3.md", 1_900_000_000),
        ("477-T16-build.md", 1_700_000_000),
        ("T160-ffff.md", 1_900_000_000),
    ] {
        std::fs::write(handoffs.join(file), "what is built\n").unwrap();
        at(&handoffs.join(file), secs);
    }
    let _ = swept(&h);
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), 2, "{d:?}");
    assert_eq!(d[1]["task"], "477 T16");
    assert_eq!(d[1]["resumes"], "/a/1.log");
    assert_eq!(d[1][FIELD], h.tree.to_string_lossy().as_ref());
    assert_eq!(d[1]["cmd"], h.cmd.as_str());
    // its report moved aside and named on the RESUME line, its handoff named, another task's not
    let kept = h.common.join("karo-reports/477-T16-ended-1.md");
    assert!(kept.is_file() && !h.report.exists());
    let out = PathBuf::from(d[1]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t.contains("THE TASK: 477 T16")));
    let text = std::fs::read_to_string(&out).unwrap();
    let resume = text
        .lines()
        .find(|l| l.starts_with("RESUME:"))
        .expect(&text);
    assert!(
        resume.contains(&kept.to_string_lossy().into_owned()),
        "{resume}"
    );
    assert!(
        resume.contains(&handoff.to_string_lossy().into_owned()),
        "{resume}"
    );
    assert!(
        !resume.contains("T160-ffff") && !resume.contains("477-T16-build"),
        "{resume}"
    );
    // its end read once, and woke no one: the runner took it on
    let ends = moves_named(&h.common, ENDED);
    assert_eq!(ends.len(), 1);
    // nor is it left unread: its handoff is the next builder's to read
    assert_eq!(take_unread_split(&h.common), []);
    let said = log::read(&h.common)
        .to_vec()
        .into_iter()
        .find(|l| l["event"] == "owed")
        .unwrap();
    assert!(
        said["line"]
            .as_str()
            .unwrap()
            .contains("the runner briefed it again in its tree (resume 1 of 2)"),
        "{said}"
    );
    let named = format!("; its handoff {}", handoff.display());
    assert!(said["line"].as_str().unwrap().contains(&named), "{said}");
}

// A builder stopped at its context cap writes its handoff and no report: its end stands in the log alone, said by the handoff, and
// never as a report unwritten.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_end_that_left_its_handoff_and_no_report_stands_in_the_log_alone() {
    let h = held("ha-handoff", "unread");
    std::fs::remove_file(&h.report).unwrap();
    let handoffs = h.common.join("karo-handoffs");
    std::fs::create_dir_all(&handoffs).unwrap();
    let handoff = handoffs.join("T16-a1b2c3.md");
    std::fs::write(&handoff, "what is built\n").unwrap();
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
    assert_eq!(take_unread_split(&h.common), []);
    let lines = log::read(&h.common).to_vec();
    let said = lines.iter().find(|l| l["event"] == "owed").unwrap();
    let line = said["line"].as_str().unwrap();
    let want = format!(
        "ended - it wrote its handoff {}; the runner briefed",
        handoff.display()
    );
    assert!(line.contains(&want), "{line}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_s_end_still_wakes_where_its_task_is_not_resumed() {
    // the hand-in refused: the session's
    let h = held(
        "t522-refused",
        "477 T16; STOP POINT met; refused: an owed claims round",
    );
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    assert_eq!(woke(&h.common).len(), 1);
    assert!(h.report.is_file());
    // its tree freed (handed in by hand) or held by another task
    for tasks in [&[][..], &["T17"][..]] {
        let h = held("t522-freed", "477 T16; NOT met: its context cap");
        pool(&h.common, &h.tree, tasks);
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
        assert_eq!(woke(&h.common).len(), 1);
    }
    // its run list set again since
    let h = held("t522-old", "477 T16; NOT met: plan review BLOCKED");
    run_list(&h.common, &["477 T16"], "2026-12-14T08:30:00Z");
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    assert_eq!(woke(&h.common).len(), 1);
}

// Would catch: a builder stopped at its context cap left in its tree until the session briefs it by hand, for an edit refused past the
// cap (S1475) or for a hand-in refused before it (503 T80, both 2026-12-26).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_stopped_at_its_cap_is_briefed_again_whatever_was_refused_before() {
    for state in [
        "477 T16; NOT met: its tests do not compile, the edit refused past the context cap; nothing staged or committed",
        "477 T16; STOP POINT NOT met: the plan review is BLOCKED, and the builder is past its context cap; refused: the hand-in's first pass, a plan review owed; handoff /c/.git/karo-handoffs/477-T16-rule.md",
    ] {
        let h = held("s1916-capped", state);
        let handoffs = h.common.join("karo-handoffs");
        std::fs::create_dir_all(&handoffs).unwrap();
        // written after the dispatch, whose hour is long past
        std::fs::write(handoffs.join("477-T16-rule.md"), "x").unwrap();
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2, "{state}");
        assert!(woke(&h.common).is_empty(), "{state}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_re_brief_that_does_not_start_wakes_the_session_with_its_end() {
    let mut h = held("t522-unstarted", "477 T16; NOT met: plan review BLOCKED");
    h.cmd = "echo 'builder-brief: refused - the memory line'; exit 2".to_owned();
    let mv = json!({"move": ENDED, "task": "477 T16", "agent_log": "/a/1.log", "owes": true});
    log::append(&h.common, "2026-12-14T08:02:00Z", moves::MOVE, &mv).unwrap();
    dispatch(&h, "/a/2.log", "2026-12-14T08:03:00Z");
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
    let w = woke(&h.common);
    assert_eq!(w.len(), 1);
    assert!(w[0].contains("477 T16 ended - ") && w[0].contains("the runner's brief of it again did not start - refused: builder-brief: refused - the memory line"), "{}", w[0]);
    // its report left where it was, for the session's brief
    assert!(h.report.is_file());
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_that_left_no_report_or_handoff_is_briefed_again_on_its_tree_s_changes() {
    let h = held("t522-bare", "477 T16; NOT met: its context cap");
    std::fs::remove_file(&h.report).unwrap();
    let _ = swept(&h);
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), 2, "{d:?}");
    let out = PathBuf::from(d[1]["agent_log"].as_str().unwrap());
    assert!(std::fs::read_to_string(&out).is_ok_and(|t| t.contains("RESUME:")));
    assert!(std::fs::read_to_string(&out).unwrap().contains(
        "it left no report or handoff: read the tree's changes (git status, git diff) first"
    ));
    // its next builder has it, so its end wakes no one, and the log says that it left neither
    assert!(woke(&h.common).is_empty());
    let lost = "ended - it wrote no report and no handoff; the runner briefed it again";
    let lines = log::read(&h.common);
    let said = |l: &&Value| l["line"].as_str().is_some_and(|s| s.contains(lost));
    let end = lines.iter().find(said).unwrap();
    assert_eq!(end["info"], true);
}

// A repair's builder is briefed again under the repair's turn, so that the path that filed it does not dispatch it meanwhile. The
// brief here fails where it can take the turn's lock itself.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_s_builder_is_briefed_again_under_its_turn() {
    let h = held_as(
        "t60-resume",
        "477 T16; NOT met: plan review BLOCKED (round 2); nothing staged or committed",
        "477 T16 (repair r9)",
        "flock -n .git/karo-lane/agents/briefing/repair-r9.lock true && exit 3; ",
    );
    h.t.real_locks();
    let _ = swept(&h);
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), 2, "{d:?}");
    assert_eq!(d[1]["resumes"], "/a/1.log");
    assert!(super::super::one_path::turn(&h.common, "r9", 0.0).is_some());
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Under the weekly soft cap's pause, which briefs no new run-list task, a stopped builder's task is still briefed again in its
// held tree, since the work at hand runs to its end.
#[test]
fn a_builder_stopped_under_the_soft_cap_s_pause_is_briefed_again_in_its_tree() {
    let h = held("499-t10-resume", "477 T16; NOT met: its context cap");
    let z = karo_lane::pool_hold::Pause {
        reason: "the weekly soft cap (100%) is reached".to_owned(),
        utc: RUN.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "499-t10-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
    };
    karo_lane::pool_hold::pause_as(&h.common, &z).unwrap();
    assert!(karo_lane::pool_hold::paused_in(&h.common, None).is_some());
    let _ = swept(&h);
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), 2, "{d:?}");
    assert_eq!(d[1]["resumes"], "/a/1.log");
}

// A dispatch line that keeps no brief command, or an environment with no program to start: the end is the session's, and the
// report stays where it was.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_end_with_no_brief_command_or_no_program_is_the_session_s() {
    use super::super::resume::{again, Again};
    let h = held("t522-no-cmd", "477 T16; NOT met: its context cap");
    let env = crate::dispatch::tests::no_env;
    let sent = moves_named(&h.common, DISPATCHED).pop().unwrap();
    let mut bare = sent.clone();
    bare["cmd"] = Value::Null;
    for d in [&bare, &sent] {
        let got = again(&h.common, &env, "2026-12-14T09:00:00Z", (&[], d), None);
        assert_eq!(got, Again::No);
    }
    assert!(h.report.is_file());
}

// A hand builder's briefs in the hold count too, so a task the runner took over from two of them is reviewed at its next stop.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_briefs_of_a_hold_before_the_runner_s_count_to_the_restart_review() {
    let h = held("t68-before", "477 T16; NOT met: the context cap");
    let count = |lines: &[Value]| super::super::resume::attempted(lines, &lines[lines.len() - 1]);
    let mut lines = log::read(&h.common).to_vec();
    assert_eq!(count(&lines), 1);
    lines[0][super::super::stopped::BEFORE] = json!(RESUMES);
    assert_eq!(count(&lines), RESUMES + 1);
}

// Would catch: a builder outside the designated work started again in its held tree when it stops, its end waking the session, its work
// lost, or a member's own not started again.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_builder_outside_the_designated_work_that_stops_short_is_not_started_again() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let designate = |h: &Held, name: &str| {
        let d = Designated {
            names: vec![name.to_owned()],
            ..Designated::default()
        };
        change(&h.common, |was| *was = Some(d)).unwrap();
    };
    let h = held("531-outside", "477 T16; NOT met: its context cap");
    designate(&h, "477 T99");
    let _ = swept(&h);
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    let ends = moves_named(&h.common, ENDED);
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0][karo_queue::handout::idle::stopped::PUT_OFF], true);
    assert!(woke(&h.common).iter().all(|l| !l.contains("477 T16")));
    assert_eq!(karo_text::builder_pool::read(&h.common)[0].tasks, ["T16"]);
}

// Would catch: a builder under way as its work was taken off left in its tree when it stops at its context cap, as 532 T04's was on
// 2026-12-28.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_builder_whose_work_was_taken_off_under_it_is_started_again_when_it_stops_short() {
    use crate::dispatch::stand::git;
    use karo_lane::pool_hold::designated::{change, Designated};
    let h = held("s2605-finishing", "477 T16; NOT met: its context cap");
    // its line, which the set asks whether it is open
    karo_gate_core::ci::fixtures::tasks(
        h.t.path(),
        "specs/open/features/477-x",
        &["T16 its work", "T99 other work"],
    );
    git(h.t.path(), &["add", "-A"]);
    git(h.t.path(), &["commit", "-qm", "tasks"]);
    git(h.t.path(), &["branch", "-f", "staging"]);
    let d = Designated {
        names: vec!["477 T99".to_owned()],
        finishing: vec!["477 T16".to_owned()],
        ..Designated::default()
    };
    change(&h.common, |was| *was = Some(d)).unwrap();
    // started from the ranking, as a designated task is
    let lane = log::path(&h.common);
    let text = std::fs::read_to_string(&lane).unwrap();
    let run = karo_lane::pool_hold::run::read(&h.common).unwrap().utc;
    std::fs::write(&lane, text.replace(RUN, &run)).unwrap();
    let _ = swept(&h);
    let ends = moves_named(&h.common, ENDED);
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert!(ends[0][karo_queue::handout::idle::stopped::PUT_OFF].is_null());
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
}
