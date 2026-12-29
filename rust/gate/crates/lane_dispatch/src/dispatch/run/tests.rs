// The run list taken by the lane's runner. Its pick is taken by name, its brief run as an ordinary one (without the runner's
// marker) and its builder started in the block's tree. A builder's end is read from its report and wakes the session only where
// it owes something, the run list's landing is said once a branch, and nothing happens at the knob's default. No real `claude` is
// ever started: the program is a stand-in that exits by itself.

use std::path::{Path, PathBuf};

use karo_lane::lane_wake::owes as wakes;
use karo_lane::pool_hold::run::Run;
use karo_lane::tiers::{set, By, RUN_DISPATCH};
use karo_queue::builder_queue::{Idle, Unlisted, Verdict};
use serde_json::{json, Value};

use super::empty::PLACES;
use super::launch::BRIEFING_KNOB;
use super::{
    ended, in_flight, landed, listed, marker, next, of_verdict, owes, pick, prompt, report_of,
    sweep, ticked_on, DISPATCHED, ENDED, LANDED, REFUSED,
};
use crate::dispatch::builder::FIELD;
use crate::dispatch::stand::{self, git, lingering, lives, repo, Stand};
use crate::dispatch::PROGRAM;
use crate::{log, moves};

pub(super) const BY: By = By {
    why: "the trial of 477 T416",
    who: "test",
    utc: "2026-12-12T12:00:00Z",
};

// The run list of `names` set under `common` at `utc`.
pub(super) fn run_list(common: &Path, names: &[&str], utc: &str) {
    let names: Vec<(String, Option<u64>)> = names.iter().map(|n| ((*n).to_owned(), None)).collect();
    karo_lane::pool_hold::run::set(common, &names, ("the GM's run", utc), (false, 2, 10)).unwrap();
}

// The work designated by `names`, set at `utc`.
pub(super) fn designate(common: &Path, names: &[&str], utc: &str) {
    let d = karo_lane::pool_hold::designated::Designated {
        names: names.iter().map(|n| (*n).to_owned()).collect(),
        utc: utc.to_owned(),
        ..Default::default()
    };
    karo_lane::pool_hold::designated::change(common, |was| *was = Some(d)).unwrap();
}

// The moves of `common`'s lane log named `m`.
pub(super) fn moves_named(common: &Path, m: &str) -> Vec<Value> {
    log::read(common)
        .to_vec()
        .into_iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == m)
        .collect()
}

fn idle(tasks: &str, command: &str, unlisted: &[(&str, &str)]) -> Idle {
    Idle {
        tree: PathBuf::from("/b1"),
        tasks: tasks.to_owned(),
        command: command.to_owned(),
        why: String::new(),
        unlisted: unlisted
            .iter()
            .map(|(t, c)| Unlisted {
                tasks: (*t).to_owned(),
                kind: "fix".to_owned(),
                command: (*c).to_owned(),
            })
            .collect(),
        next: Vec::new(),
        pick: karo_queue::handout::Pick::default(),
        passed: Vec::new(),
        owed: Vec::new(),
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_pick_is_taken_only_where_the_run_list_names_it_and_its_brief_is_a_builder_brief() {
    let run = Run {
        tasks: vec!["477 T416".to_owned(), "485 T01".to_owned()],
        ..Run::default()
    };
    let brief = "make builder-brief T=T416 F=477 KIND=fix";
    // a pick's brief, one off the list, a repair, and a pick whose command is no brief
    assert_eq!(
        listed(&idle("", "", &[("477 T416", brief)]), &run),
        Some(("477 T416".to_owned(), brief.to_owned()))
    );
    let entry = "make builder-brief T=T01 F=485 KIND=fix";
    assert_eq!(
        listed(&idle("485 T01", entry, &[]), &run),
        Some(("485 T01".to_owned(), entry.to_owned()))
    );
    assert_eq!(listed(&idle("483 T53", entry, &[]), &run), None);
    // a lane repair the walk names is the runner's, by its own name
    let repair = "477 T416 (repair r3), a FRESH builder";
    let fix = "make builder-brief T=T416 F=477 KIND=fix REPAIR=r3";
    let mut r = idle(repair, fix, &[]);
    r.pick.repair = true;
    assert_eq!(
        listed(&r, &run),
        Some(("477 T416 (repair r3)".to_owned(), fix.to_owned()))
    );
    r.command = "make repair-moot R=r3".to_owned();
    assert_eq!(listed(&r, &run), None);
    assert_eq!(
        listed(
            &idle("", "", &[("477 T416", "make repair-moot F=477")]),
            &run
        ),
        None
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_marker_prompt_and_report_are_read_from_the_task_and_its_block() {
    assert_eq!(marker("477 T416"), "run-477-T416");
    assert_eq!(marker("477  T401,T410"), "run-477-T401,T410");
    assert_eq!(marker("477 T455 (repair r492)"), "run-477-r492");
    // a repair is named by its repair alone: named by all its tasks, a fix-up of many would give its output file a name past 255
    // bytes, and its builder would not start
    let many: Vec<String> = (400..443).map(|n| format!("477:T{n}")).collect();
    let name = format!("477 {} (repair r512)", many.join(","));
    assert_eq!(marker(&name), "run-477-r512");
    let p = prompt(
        "BUILDER-BRIEF 477 T416 KIND=fix\nSTOP POINT x\n\n",
        "477 T416",
    );
    assert!(p.starts_with("BUILDER-BRIEF 477 T416 KIND=fix\nSTOP POINT x\nTHE TASK: 477 T416, the run list's next task"));
    let common = Path::new("/g/.git");
    let block = "BUILDER-BRIEF 477 T416\nREPORT to <git common dir>/karo-reports/477-T416.md as x says; final message its headline.\n";
    assert_eq!(
        report_of(common, block),
        Some(PathBuf::from("/g/.git/karo-reports/477-T416.md"))
    );
    assert_eq!(
        report_of(
            common,
            "REPORT to <git common dir>/karo-reports/477-T416, then stop\n"
        ),
        Some(PathBuf::from("/g/.git/karo-reports/477-T416.md"))
    );
    assert_eq!(report_of(common, "BUILDER-BRIEF x\n"), None);
    assert_eq!(report_of(common, "REPORT to the session\n"), None);
    assert_eq!(report_of(common, "REPORT to karo-reports/\n"), None);
}

#[test]
fn a_report_owes_nothing_only_where_it_handed_in_and_says_nothing_owed() {
    assert_eq!(owes(None), Some("it wrote no report".to_owned()));
    let ok = "STATE: 477 T416; STOP POINT met; handed in: task/477-T416 abc\nFOR THE SESSION: nothing owed\nREPORT: x\n";
    assert_eq!(owes(Some(ok)), None);
    let built = "STATE: 477 T9; stopped before building: already built (abc)\nFOR THE SESSION: nothing owed\n";
    assert_eq!(owes(Some(built)), None);
    let item = "STATE: 477 T416; handed in: x\nFOR THE SESSION: tick 483 T15\n";
    assert_eq!(
        owes(Some(item)),
        Some("FOR THE SESSION: tick 483 T15".to_owned())
    );
    let open = "STATE: 477 T416; NOT met: the review\nFOR THE SESSION: nothing owed\n";
    assert_eq!(
        owes(Some(open)),
        Some("STATE: 477 T416; NOT met: the review - FOR THE SESSION: nothing owed".to_owned())
    );
    assert_eq!(
        owes(Some("STATE: 477 T416; handed in: x\n")),
        Some("its report has no FOR THE SESSION line (STATE: 477 T416; handed in: x)".to_owned())
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_run_list_s_pick_is_briefed_without_the_runner_s_marker_and_its_builder_started_in_its_tree()
{
    let (t, common) = repo("t416-next");
    let tree = t.path().join("b3");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\necho \"started $KARO_LANE_AGENT in $PWD: $(cat)\"\nexec sleep 5\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    // the brief refuses where the runner's marker reaches it: the run list's brief is an ordinary one
    let brief = format!(
        "[ -z \"$KARO_LANE_AGENT\" ] || exit 2; printf 'BUILDER-BRIEF 477 T416 KIND=fix JOBS=1 TREE={}\\nREPORT to <git common dir>/karo-reports/477-T416.md as x says\\n'",
        tree.display()
    );
    let pick = || Some(("477 T416".to_owned(), brief.clone()));
    let now = "2026-12-12T20:00:00Z";
    // no run list, no pick, or no program: nothing
    assert!(next(&common, &env, now, pick()).is_empty());
    run_list(&common, &["477 T416", "485 T01"], "2026-12-12T19:45:13Z");
    assert!(next(&common, &env, now, None).is_empty());
    assert!(next(&common, &|_: &str| None, now, pick()).is_empty());
    assert!(log::read(&common).to_vec().is_empty());
    let made = next(&common, &env, now, pick());
    assert_eq!(made.len(), 1);
    let d = &made[0];
    assert_eq!(d["move"], DISPATCHED);
    assert_eq!(d["task"], "477 T416");
    assert_eq!(d["run"], "2026-12-12T19:45:13Z");
    assert_eq!(d["marker"], "run-477-T416");
    assert_eq!(d[FIELD], tree.to_string_lossy().as_ref());
    assert_eq!(
        d["report"],
        common
            .join("karo-reports/477-T416.md")
            .to_string_lossy()
            .as_ref()
    );
    // the dispatch wakes no one; the builder runs in its tree with the run's marker on the block and the task
    assert!(stand::unread(&common).is_empty());
    let out = PathBuf::from(d["agent_log"].as_str().unwrap());
    let want = format!(
        "started run-477-T416 in {}: BUILDER-BRIEF 477 T416",
        tree.display()
    );
    let said = std::fs::read_to_string(&out).unwrap();
    assert!(said.contains(&want) && said.contains("THE TASK: 477 T416"));
    // alive, it holds the runner's clock; ended, it no longer does
    let proc = &t.proc();
    assert!(in_flight(&common, proc));
    stand::end(u32::try_from(d["pid"].as_u64().unwrap()).unwrap());
    assert!(!in_flight(&common, proc));
}

// The runner's brief of a task runs under the task's briefing lock, held until its dispatch line is written and then let go: a
// hand brief made in between is refused on it (`run_held::enter`).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_run_list_s_brief_runs_under_the_task_s_briefing_lock_let_go_after_its_dispatch() {
    let (t, common) = repo("t611-briefing");
    t.real_locks();
    let tree = t.path().join("b2");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\ncat >/dev/null\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let lock = karo_gate_task_base::run_held::briefing_path(&common, "485", "T126");
    // the brief fails where it can take the lock itself, so it ran under the runner's
    let brief = format!(
        "flock -n {} true && exit 3; printf 'BUILDER-BRIEF 485 T126 KIND=fix JOBS=1 TREE={}\\n'",
        lock.display(),
        tree.display()
    );
    run_list(&common, &["485 T126"], "2026-12-16T08:40:17Z");
    let made = next(
        &common,
        &env,
        "2026-12-16T08:44:26Z",
        Some(("485 T126".to_owned(), brief)),
    );
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], DISPATCHED, "{made:?}");
    assert_eq!(
        std::fs::read_to_string(&lock).unwrap(),
        format!("{} the lane's runner's brief of it", std::process::id())
    );
    // let go; waited for, since it reads held a moment longer while a child another test's thread forked holds its file
    assert!(karo_os::tool::flock_within(&lock, 10.0).unwrap().is_some());
}

// A brief whose task's lock another command still holds past the wait (a hand brief running) is not run.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_pick_whose_briefing_lock_a_hand_brief_holds_is_not_briefed() {
    use karo_gate_task_base::run_held::{briefing_within, BRIEFED};
    let (t, common) = repo("t72-hand-brief");
    t.real_locks();
    run_list(&common, &["495 T55"], "2026-12-20T08:00:00Z");
    // the lock is asked for once, with no wait
    let env = |k: &str| match k {
        PROGRAM => Some("/no/such/claude".to_owned()),
        BRIEFING_KNOB => Some("0".to_owned()),
        _ => None,
    };
    let ran = t.path().join("ran");
    let _hand = briefing_within(&common, "495 T55", (4343, BRIEFED), 0.0);
    let pick = Some(("495 T55".to_owned(), format!("touch {}", ran.display())));
    let made = next(&common, &env, "2026-12-20T09:00:08Z", pick);
    assert_eq!(made[0]["move"], REFUSED, "{made:?}");
    let said = made[0]["said"].as_str().unwrap();
    assert!(said.starts_with("another command holds its briefing lock (a hand"));
    assert!(!ran.exists());
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refused_brief_writes_its_move_alone_and_a_failed_start_is_said() {
    let (t, common) = repo("t416-refused");
    let tree = t.path().join("b3");
    run_list(&common, &["477 T416", "485 T01"], "2026-12-12T19:45:13Z");
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let now = "2026-12-12T20:00:00Z";
    let refusing = "echo 'builder-brief: refused - the memory line'; echo 'make it so'; exit 2";
    let pick = Some(("477 T416".to_owned(), refusing.to_owned()));
    let made = next(&common, &env, now, pick.clone());
    // one refusal asks nothing of the session, since the runner tries it again
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], REFUSED);
    assert_eq!(
        made[0]["said"],
        "refused: builder-brief: refused - the memory line"
    );
    assert_eq!(next(&common, &env, now, pick.clone()).len(), 1);
    assert!(stand::unread(&common).is_empty());
    // a new list tries it again; a brief that printed nothing is said so
    run_list(&common, &["477 T416"], "2026-12-12T21:00:00Z");
    let silent = Some(("477 T416".to_owned(), "exit 3".to_owned()));
    let made = next(&common, &env, now, silent);
    assert!(made[0]["said"]
        .as_str()
        .unwrap()
        .starts_with("refused: no output"));
    // a brief that took its tree, then a builder that did not start: the tree named as held
    run_list(&common, &["477 T416"], "2026-12-12T22:00:00Z");
    let block = format!(
        "printf 'BUILDER-BRIEF 477 T416 KIND=fix JOBS=1 TREE={}\\n'",
        tree.display()
    );
    assert_eq!(
        next(&common, &env, now, Some(("477 T416".to_owned(), block))).len(),
        2
    );
    let said = stand::unread(&common);
    assert!(said[0].contains(&format!(
        "its brief took the pool tree {} but the builder did not start (/no/such/claude could not start: ",
        tree.display()
    )), "{}", said[0]);
    assert_eq!(moves_named(&common, REFUSED).len(), 4);
}

#[test]
fn a_builder_s_end_wakes_the_session_only_where_its_report_owes_it_something_and_once() {
    let (t, common) = repo("t416-ended");
    let proc = t.path().join("proc");
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let dispatched = |task: &str, file: &str, report: &Path| {
        let mv = json!({"move": DISPATCHED, "task": task, "run": "u", "pid": 4242, "agent_log": file, FIELD: "/pool/b3", "marker": "run-x", "report": report.to_string_lossy()});
        log::append(&common, "2026-12-12T20:00:00Z", moves::MOVE, &mv).unwrap();
    };
    let quiet = reports.join("477-T1.md");
    std::fs::write(
        &quiet,
        "STATE: 477 T1; handed in: x\nFOR THE SESSION: NOTE: T9 is half built\n",
    )
    .unwrap();
    let owing = reports.join("477-T2.md");
    std::fs::write(
        &owing,
        "STATE: 477 T2; handed in: y\nFOR THE SESSION: tick 483 T15\n",
    )
    .unwrap();
    dispatched("477 T1", "/a/1.log", &quiet);
    dispatched("477 T2", "/a/2.log", &owing);
    dispatched("477 T3", "/a/3.log", &reports.join("477-T3.md"));
    let mv = json!({"move": DISPATCHED, "task": "477 T4", "run": "u", "pid": 4243, "agent_log": "/a/4.log", "marker": "run-y"});
    log::append(&common, "2026-12-12T20:00:00Z", moves::MOVE, &mv).unwrap();
    let env = crate::dispatch::tests::no_env;
    let made = ended(&common, &env, "2026-12-12T21:00:00Z", &proc);
    assert_eq!(made.len(), 8);
    assert_eq!(moves_named(&common, ENDED).len(), 4);
    // the quiet one owes nothing: written info, no wake
    let owed: Vec<Value> = log::read(&common)
        .to_vec()
        .into_iter()
        .filter(|l| l["event"] == "owed")
        .collect();
    assert_eq!(owed[0]["info"], true);
    assert!(owed[0]["line"]
        .as_str()
        .unwrap()
        .contains("477 T1 handed in, nothing owed, noted: T9 is half built (its report"));
    // the three that owe wake; the quiet one is read as info, waking nothing
    let split = karo_lane::lane_wake::take_unread_split(&common);
    assert_eq!(split.iter().filter(|(_, info)| *info).count(), 1);
    let woke: Vec<String> = split
        .into_iter()
        .filter(|(_, info)| !info)
        .map(|(l, _)| l)
        .collect();
    assert_eq!(woke.len(), 3);
    assert!(woke[0].starts_with("lane: the runner's run-list builder for 477 T2 ended - FOR THE SESSION: tick 483 T15 (its report"));
    assert!(woke[0].contains("its output: /a/2.log, its stderr /a/2.log.err; its tree /pool/b3"));
    assert!(woke[1].contains("477 T3 ended - it wrote no report"));
    assert!(woke[2].contains("477 T4 ended - it wrote no report"));
    // read once
    assert!(ended(
        &common,
        &crate::dispatch::tests::no_env,
        "2026-12-12T22:00:00Z",
        &proc
    )
    .is_empty());
    assert!(!in_flight(&common, &proc));
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn the_run_list_ticked_whole_is_said_once_on_develop_and_once_on_main() {
    let (t, common) = repo("t416-landed");
    let now = "2026-12-12T23:00:00Z";
    // no run list: nothing
    assert!(landed(&common, now).is_empty());
    // a run list of repairs alone names no task
    run_list(&common, &["r224"], "u0");
    assert!(landed(&common, now).is_empty());
    let spec = t.path().join("specs/open/features/477-lane");
    std::fs::create_dir_all(spec.join("archive")).unwrap();
    karo_gate_core::ci::fixtures::tasks(t.path(), "specs/open/features/477-lane", &["T417 b"]);
    karo_gate_core::ci::fixtures::tasks_done(
        t.path(),
        "specs/open/features/477-lane",
        &["T416 a", "T418 c"],
    );
    let withdrawn = spec.join("tasks/closed/F477.T418.md");
    let why = "2026-12-12: a duplicate";
    karo_records::features::task_view::set_field(&withdrawn, "withdrawn", why).unwrap();
    std::fs::write(spec.join("archive/tasks-done.md"), "- [x] T1 c\n").unwrap();
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-q", "-m", "tasks"]);
    git(t.path(), &["branch", "develop"]);
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD~1"],
    );
    // a withdrawn task is a ticked box, so it counts as settled
    run_list(
        &common,
        &["477 T416", "477 T1", "477 T418", "477 T416", "r224"],
        "u1",
    );
    assert!(ticked_on(
        &common,
        "develop",
        "477",
        &["T416".to_owned(), "T1".to_owned()]
    ));
    assert!(!ticked_on(&common, "develop", "477", &["T417".to_owned()]));
    assert!(!ticked_on(
        &common,
        "no-such-branch",
        "477",
        &["T1".to_owned()]
    ));
    let made = landed(&common, now);
    assert_eq!(made.len(), 2);
    // the standing list ticked whole on develop asks the session for its next list, so it wakes
    assert!(wakes(&common));
    let woke = stand::unread(&common);
    assert_eq!(woke, ["lane: the run list set u1 is ticked whole on develop (3 tasks) - make pool-run lists it; a new list, CLEAR=1 or make pool-resume ends it"]);
    assert!(landed(&common, now).is_empty());
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", "develop"],
    );
    assert_eq!(landed(&common, now).len(), 2);
    // the same list landing on origin/main asks nothing more, so it is information
    assert!(!wakes(&common));
    assert!(stand::unread(&common)[0].contains("ticked whole on origin/main"));
    assert!(landed(&common, now).is_empty());
    assert_eq!(moves_named(&common, LANDED).len(), 2);
    // a list with a task not ticked says nothing
    run_list(&common, &["477 T417"], "u2");
    assert!(landed(&common, now).is_empty());
}

// Catches a run list of tasks with files of their own never said to have landed (S1817).
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_finished_task_with_a_file_of_its_own_counts_as_ticked() {
    let (t, common) = repo("s1817-landed");
    for (dir, id) in [
        ("open/features/477-lane/tasks", "F477.T1"),
        ("open/features/477-lane/tasks/closed", "F477.T2"),
        ("open/standalone-tasks", "S3"),
        ("closed/standalone-tasks", "S4"),
    ] {
        let dir = t.path().join("specs").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = format!("---\nid: {id}\ntitle: a\ntype: Lane\n---\n");
        std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
    }
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-q", "-m", "tasks"]);
    git(t.path(), &["branch", "develop"]);
    let on = |key: &str, id: &str| ticked_on(&common, "develop", key, &[id.to_owned()]);
    assert!(on("477", "T2"));
    assert!(on("standalone", "S4"));
    assert!(!on("477", "T1"));
    assert!(!on("standalone", "S3"));
    run_list(&common, &["standalone S4", "477 T2"], "u1");
    assert_eq!(landed(&common, "2026-12-25T23:00:00Z").len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_list_set_again_before_it_lands_keeps_its_landing_owed() {
    let (t, common) = repo("t468-replaced");
    let now = "2026-12-13T12:00:00Z";
    karo_gate_core::ci::fixtures::tasks(t.path(), "specs/open/features/477-lane", &["T450 a"]);
    karo_gate_core::ci::fixtures::tasks_done(t.path(), "specs/open/features/477-lane", &["T451 b"]);
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-q", "-m", "tasks"]);
    git(t.path(), &["branch", "develop"]);
    // a list whose T450 is open, seen by a sweep and then set again with T451 alone
    run_list(&common, &["477 T450", "477 T451"], "u1");
    assert!(landed(&common, now).is_empty());
    assert!(landed(&common, now).is_empty());
    run_list(&common, &["477 T451"], "u2");
    assert_eq!(landed(&common, now).len(), 2);
    assert!(stand::unread(&common)[0].contains("the run list set u2 is ticked whole on develop"));
    // T450 settles: the replaced list's landing is said, once, on develop
    karo_gate_core::ci::fixtures::tick(t.path(), "specs/open/features/477-lane", &["T450"]);
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-q", "-m", "tick"]);
    git(t.path(), &["branch", "-f", "develop"]);
    let made = landed(&common, now);
    assert_eq!(made.len(), 2);
    assert_eq!(made[1]["run"], "u1");
    // a list set again since asks nothing of the session, so it is information
    assert!(!wakes(&common));
    assert_eq!(
        stand::unread(&common),
        ["lane: the run list set u1 (set again since) is ticked whole on develop (2 tasks)"]
    );
    assert!(landed(&common, now).is_empty());
    // a list cleared before it was seen with a task is never said; one seen is recorded once while its names stand
    let listed: Vec<Value> = moves_named(&common, super::LISTED);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["tasks"], json!(["477 T450", "477 T451"]));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn nothing_is_swept_at_the_knob_s_default_and_the_sweep_runs_at_runner() {
    let (t, common) = repo("t416-sweep");
    let env = |_: &str| None;
    // no program named: the sweep starts no builder, so what it says is its end read alone
    assert_eq!(env(PROGRAM), None::<String>);
    let proc = t.path().join("proc");
    let mv = json!({"move": DISPATCHED, "task": "477 T1", "run": "u", "pid": 4242, "agent_log": "/a/1.log", "marker": "run-x"});
    log::append(&common, "2026-12-12T20:00:00Z", moves::MOVE, &mv).unwrap();
    assert!(sweep(&common, &env, "2026-12-12T21:00:00Z", &proc).is_empty());
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    // its end read; no run list, no pick
    assert_eq!(sweep(&common, &env, "2026-12-12T21:00:00Z", &proc).len(), 2);
    // a run list and a pool tree: the pick is asked once, and with no program named nothing is dispatched
    run_list(&common, &["477 T1"], "u");
    let pool =
        json!({"trees": [{"tree": t.path().join("b1"), "feature": "", "tasks": [], "since": ""}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    let swept = || -> Vec<Value> {
        let made = sweep(&common, &env, "2026-12-12T21:00:00Z", &proc);
        made.iter().map(|l| l["move"].clone()).collect()
    };
    // the empty places are said, once for each reason
    assert_eq!(swept(), [PLACES]);
    assert!(swept().is_empty());
    // a wind-down briefs no listed task: the sweep reads the ends and stops before the pick
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-12-17T16:14:00Z".to_owned(),
        reason: "the GM's cutover".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    assert_eq!(swept(), [PLACES]);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_pick_is_none_with_no_run_list_no_free_tree_or_no_idle_verdict() {
    let (_t, common) = repo("t416-pick");
    assert_eq!(pick(&common, &[], false), None);
    run_list(&common, &["477 T416"], "u");
    // no pool on disk: no free tree, so no verdict
    assert_eq!(pick(&common, &[], false), None);
    let run = Run {
        tasks: vec!["477 T416".to_owned()],
        ..Run::default()
    };
    let brief = "make builder-brief T=T416 F=477 KIND=fix";
    let v = Verdict::Idle(idle("477 T416", brief, &[]));
    assert_eq!(
        of_verdict(Some(v), &run),
        Some(("477 T416".to_owned(), brief.to_owned()))
    );
    assert_eq!(of_verdict(Some(Verdict::Quiet), &run), None);
    assert_eq!(of_verdict(None, &run), None);
}

mod built;
mod complaints;
mod draft;
mod dry;
mod early;
mod empty;
mod finished;
mod launch;
mod misses;
mod open;
mod owed;
mod pace;
mod resume;
mod retry;
mod trials;
// what is asked before a start with no run list standing
mod room;
mod sized;
mod step_readers;
mod tools_red;
mod twice;
mod withdrawn;
// an account refused before the brief
mod account;

// A run-list builder whose report is unwritten but whose output holds its final message (`reap::ran_out`, its stderr file beside
// it) is ended past the grace too, its move saying that its run ended.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_run_builder_whose_output_holds_its_final_message_is_ended_as_run_out() {
    let (t, common) = repo("t509-ran-out");
    let proc = &t.proc();
    let c = lingering("run-477-T3");
    let out = t.path().join("3.log");
    std::fs::write(&out, "{\"type\": \"result\"}\n").unwrap();
    std::fs::write(crate::dispatch::stderr_of(&out), "").unwrap();
    let report = common.join("karo-reports/477-T3.md");
    let mv = json!({"move": DISPATCHED, "task": "477 T3", "run": "u", "pid": c, "agent_log": out.to_string_lossy(), FIELD: "/pool/b1", "marker": "run-477-T3", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-13T12:00:00Z", moves::MOVE, &mv).unwrap();
    let late = "2030-01-01T00:00:00Z";
    let made = super::outlived(&common, late, proc, crate::dispatch::reap::REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["pid"], c);
    assert_eq!(made[0]["why"], crate::dispatch::reap::RAN_OUT);
}

// Would catch a builder that a Stop hook's waiter keeps alive after its report holding its tree, its end never read. A run-list
// builder whose report is written and whose process outlives it past the grace is ended by the runner (`reap` moves, keyed by its
// output), and its end's line says so; one whose report is unwritten, or written within the grace, is left.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_run_builder_that_outlives_its_report_is_ended_and_its_end_says_so() {
    let (t, common) = repo("t509-outlived");
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let proc = &t.proc();
    let a = lingering("run-477-T1");
    let b = lingering("run-477-T2");
    let report = reports.join("477-T1.md");
    let out = t.path().join("1.log");
    let dispatched = |task: &str, pid: u32, out: &Path, mark: &str, report: &Path| {
        let mv = json!({"move": DISPATCHED, "task": task, "run": "u", "pid": pid, "agent_log": out.to_string_lossy(), FIELD: "/pool/b1", "marker": mark, "report": report.to_string_lossy()});
        log::append(&common, "2026-12-13T12:00:00Z", moves::MOVE, &mv).unwrap();
    };
    dispatched("477 T1", a, &out, "run-477-T1", &report);
    // its report not yet written: at work, left
    dispatched(
        "477 T2",
        b,
        &t.path().join("2.log"),
        "run-477-T2",
        &reports.join("477-T2.md"),
    );
    std::fs::write(
        &report,
        "STATE: 477 T1; handed in: x\nFOR THE SESSION: nothing owed\n",
    )
    .unwrap();
    // its task handed in from its tree, since a report alone may be a draft
    let done = json!({"utc": "2026-12-13T12:30:00Z", "event": "done", "tree": "/pool/b1", "detail": "477 T1"});
    std::fs::write(common.join(karo_text::names::POOL_LOG), format!("{done}\n")).unwrap();
    // its report just written: within the grace, left
    let now = karo_gate_core::record::repo::utc_now();
    assert!(super::outlived(&common, &now, proc, crate::dispatch::reap::REAP_S).is_empty());
    assert!(super::outlived(&common, "later", proc, 0.0).is_empty());
    let late = "2030-01-01T00:00:00Z";
    let made = super::outlived(&common, late, proc, crate::dispatch::reap::REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["move"], crate::dispatch::reap::REAP);
    assert_eq!(made[0]["pid"], a);
    assert_eq!(made[0]["why"], super::REPORTED);
    assert_eq!(made[0]["agent_log"], out.to_string_lossy().as_ref());
    assert!(!lives(a, "run-477-T1") && lives(b, "run-477-T2"));
    // its end read once it is gone: the line says the runner ended it
    let ends = ended(&common, &crate::dispatch::tests::no_env, late, proc);
    assert_eq!(ends.len(), 2, "{ends:?}");
    assert!(
        ends[0]["line"]
            .as_str()
            .unwrap()
            .contains("477 T1 handed in, nothing owed (its report")
            && ends[0]["line"]
                .as_str()
                .unwrap()
                .contains("its process outlived its report and the runner ended it")
    );
}

// Would catch: the designated work done with nobody told, said at each sweep, or never said again once more was added and done; a week's
// reset not written by the first reading, or a set past it left standing.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn the_designated_work_is_said_done_once_for_each_time_it_is_set_and_ends_at_the_reset() {
    use super::landing::designation_kept;
    use karo_lane::pool_hold::designated::{change, read, recorded, Designated};
    let (t, common) = repo("t531-designated-done");
    let now = karo_os::iso::utc(karo_os::iso::now() as u64);
    let dir = "specs/open/features/477-lane";
    let tree = crate::git::pool_tree(&common);
    karo_gate_core::ci::fixtures::tasks(&tree, dir, &["T416 a"]);
    karo_gate_core::ci::fixtures::tasks_done(&tree, dir, &["T417 b"]);
    let designate = |name: &str, changed: &str| {
        let d = Designated {
            names: vec![name.to_owned()],
            changed: changed.to_owned(),
            ..Designated::default()
        };
        change(&common, |was| *was = Some(d)).unwrap();
    };
    designate("477 T416", "u1");
    assert!(landed(&common, &now).is_empty());
    designate("477", "u1");
    assert!(landed(&common, &now).is_empty());
    designate("477 T417", "u2");
    assert_eq!(landed(&common, &now).len(), 2);
    let woke = stand::unread(&common);
    assert!(woke[0].contains("the designated work is done (477 T417)"));
    assert!(landed(&common, &now).is_empty());
    designate("477 T417", "u3");
    assert_eq!(landed(&common, &now).len(), 2);
    // the reset
    let caps = t.path().join("caps");
    let env = |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.to_string_lossy().into_owned());
    designation_kept(&common, &env, &now);
    assert_eq!(read(&common).unwrap().reset, None);
    std::fs::create_dir_all(&caps).unwrap();
    let v = json!({"seven_day": 40.0, "seven_day_resets_at": 4_000_000_000_u64, "account": {"uuid": "a", "name": "n"}});
    std::fs::write(caps.join("latest-s.json"), v.to_string()).unwrap();
    designation_kept(&common, &env, &now);
    assert_eq!(read(&common).unwrap().reset, Some(4_000_000_000));
    change(&common, |d| d.as_mut().unwrap().reset = Some(1)).unwrap();
    designation_kept(&common, &env, &now);
    assert!(recorded(&common).is_none());
    let log = std::fs::read_to_string(common.join("builder-pool.log")).unwrap();
    assert!(log.contains("\"ended\""), "{log}");
}
