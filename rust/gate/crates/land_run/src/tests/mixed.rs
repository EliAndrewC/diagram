// A landing of several features (`groups.rs`): one gate, one claims wait and one push, each feature's rows and hold its own, none
// ticked - on the fixture's scratch clone, whose gates, `make` and `sync-with-main.sh` are the stub and whose commits are real.

use std::path::Path;
use std::time::SystemTime;

use karo_gate_core::ci::fixtures::{git, put};

use super::{fx, given, has, listed, tasks, Fx, Group, NOTE, OPEN, PLAN, PLAN_SHA, TASKS};

// The fixture with further features beside `449-x`, each holding the same `T1` and `T2`, its plan reviewed CLEAR, on origin/main.
fn several(tag: &str, names: &[&str]) -> Fx {
    let fx = fx(tag);
    for name in names {
        let d = format!("specs/open/features/{name}");
        karo_gate_core::ci::fixtures::tasks(&fx.root, &d, &OPEN);
        put(&fx.root, &format!("{d}/plan.md"), PLAN);
        let review = format!(
            "{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n"
        );
        karo_records::features::testkit::review(&fx.root.join(&d), &review);
    }
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "further features"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx
}

// The groups of `pairs`, each a feature's number and its tasks, as `main` forms them.
fn groups(fx: &Fx, pairs: &[(&str, &[&str])]) -> Vec<Group> {
    let found = pairs
        .iter()
        .map(|(f, t)| {
            let d = karo_gate_task_base::place::spec_dir(&fx.root, f).unwrap();
            ((*f).to_owned(), tasks(t), d)
        })
        .collect();
    super::super::groups::of(found)
}

fn read(fx: &Fx, rel: &str) -> String {
    std::fs::read_to_string(fx.root.join(rel)).unwrap_or_default()
}

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

const PUSH: &str = "sync-with-main.sh done";

// The push writes the environment it is given to the stub directory's `pushed`.
fn tells(fx: &Fx) {
    let to = fx.stub.join("pushed");
    fx.does(PUSH, move |cmd| {
        let told = |name| given(cmd, name);
        let (feature, ticks) = (told("SPECIFY_FEATURE"), told("KARO_LAND_TICKS"));
        let ready = told("KARO_LAND_READY");
        std::fs::write(&to, format!("{feature} [{ticks}] [{ready}]\n")).unwrap();
        String::new()
    });
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn two_features_land_from_one_gate_and_one_push_neither_ticked() {
    let fx = several("mixed-clean", &["450-y"]);
    // the push's environment, as the stub met it
    tells(&fx);
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.landing_of(&both, NOTE, SystemTime::now()), Ok(0));
    let (out, err) = fx.said();
    assert_eq!(err, "");
    has(
        &out,
        "land: 449:T1, 450:T1 not ticked - a landing ticks nothing",
    );
    has(&out, "land: 449:T1 450:T1 landed, nothing ticked\n");
    // ONE gate, ONE table of the push's checks, ONE push
    let log = fx.log();
    assert_eq!(count(&log, "stamp --check origin/main"), 1, "{log}");
    assert_eq!(count(&log, "push-checks"), 1, "{log}");
    assert_eq!(count(&log, PUSH), 1, "{log}");
    // neither feature's T1 ticked, no tick commit made
    for name in ["449-x", "450-y"] {
        assert_eq!(
            listed(&fx.root, &format!("specs/open/features/{name}")),
            TASKS
        );
        assert!(!fx
            .root
            .join(format!("specs/open/features/{name}/tasks-done.md"))
            .exists());
    }
    assert!(!fx.subjects().contains("ticked (make land)"));
    // the push names the first feature where no group rests on the ready ruling
    assert_eq!(
        std::fs::read_to_string(fx.stub.join("pushed")).unwrap(),
        "449-x [T1] []\n"
    );
    // each group asked its own hold and its own ledger rows, by its own plain ids
    let asked = fx.answers.asked.borrow().join("\n");
    has(&asked, "specs/open/features/449-x [T1]");
    has(&asked, "specs/open/features/450-y [T1]");
    has(&asked, "--refuse --landing 450-y --tasks T1");
    // ...and writes none of them
    assert!(!asked.contains("ledger --write"), "{asked}");
    // the landing's lines are the filing feature's, its tasks its own then the other's as `T=` named them
    let events = read(&fx, ".git/karo-events/449-x.jsonl");
    has(&events, "\"tasks\":[\"T1\",\"450:T1\"]");
}

#[test]
fn a_row_names_each_task_as_t_named_it_and_nothing_runs() {
    let fx = several("mixed-rows", &["450-y"]);
    // 450's T7 is no task of it, and 449's T1 is: one row, naming 450's task alone
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T7", "T8"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(2));
    let err = fx.said().1;
    has(&err, "\n  450:T7: ");
    has(&err, "\n  450:T8: ");
    assert!(!err.contains("449:T1"), "{err}");
    assert!(!fx.log().contains("stamp --check"));
    assert_eq!(listed(&fx.root, "specs/open/features/449-x"), TASKS);
}

#[test]
fn a_hold_on_one_feature_names_its_task_and_its_directory_is_no_other_feature_in_progress() {
    let fx = several("mixed-hold", &["450-y"]);
    // the delta touches 450's directory, and a started task of it holds
    fx.in_delta("specs/open/features/450-y/note.md", "a note\n");
    let held = "T9 nine  <- the active task".to_owned();
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), held);
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(2));
    let err = fx.said().1;
    // the lane's attribution reads this clause (`held_tasks` in `rust/gate/crates/lane_base/src/attribute.rs`): 450's change waits,
    // 449's is not named
    has(&err, "\n  held by T9 nine  <- the active task - and 450:T1 cannot land beside it (451 T101): T1 was never started in this clone (make task-start F=450 T=T1)");
    // ...and the group's own directory is asked by its own hold, never as another feature in progress (`parity.rs`)
    assert!(!err.contains("has a task IN PROGRESS"), "{err}");
    let asked = fx.answers.asked.borrow().join("\n");
    assert!(!asked.contains("specs/open/features/450-y []"), "{asked}");
}

// Both features' tasks started in the clone, so each is ready beside a started task (its plan `decided` by the stub, no file of the
// delta another task's).
fn started(fx: &Fx) {
    let rows = ["449-x", "450-y"].map(|f| {
        format!("{{\"feature\": \"{f}\", \"task\": \"T2\", \"utc\": \"2026-11-21T00:00:00Z\"}}\n")
    });
    put(&fx.root, ".git/task-starts.jsonl", &rows.concat());
}

#[test]
fn the_push_names_the_group_ruled_ready_and_is_told_every_ready_group_s_ruling() {
    let fx = several("mixed-ready", &["450-y"]);
    started(&fx);
    tells(&fx);
    // only 450's hold stands: it is ruled ready, and the push names it
    let held = "T9 nine  <- the active task".to_owned();
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), held.clone());
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T2"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(0));
    has(&fx.said().0, "land: 450:T2 ready beside the active task");
    assert_eq!(
        std::fs::read_to_string(fx.stub.join("pushed")).unwrap(),
        "450-y [T2] [T2]\n"
    );
    // both held and both ready: BOTH land in the one push, which names the first and is told the second's ruling by its feature
    let two = several("mixed-ready-two", &["450-y"]);
    started(&two);
    tells(&two);
    *two.answers.holding.borrow_mut() = held;
    let both = groups(&two, &[("449", &["T2"]), ("450", &["T2"])]);
    assert_eq!(two.land.land_groups(&both, NOTE), Ok(0));
    let out = two.said().0;
    has(&out, "land: 449:T2 ready beside the active task");
    has(&out, "land: 450:T2 ready beside the active task");
    assert_eq!(
        std::fs::read_to_string(two.stub.join("pushed")).unwrap(),
        "449-x [T2] [T2 450-y:T2]\n"
    );
}

#[test]
fn main_reads_several_features_and_refuses_a_task_of_none_or_a_feature_it_cannot_find() {
    let fx = several("mixed-main", &["450-y"]);
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let env = || karo_text::env::Rooted::with(".", &[]);
    let main = |a: &[&str]| super::super::main(&args(a), &fx.root, NOTE, &scripts, &|| {}, &env());
    // a task naming no feature, and a feature with no directory: refused before the landing, each `end` filed in the first feature's log
    assert_eq!(main(&["449 450", "449:T1 T1"]), Ok(2));
    assert_eq!(main(&["449 7", "449:T1 7:T1"]), Ok(2));
    assert_eq!(fx.log(), "");
    let events = read(&fx, ".git/karo-events/449-x.jsonl");
    assert_eq!(count(&events, "\"step\":\"end\""), 2, "{events}");
    // ...and both features' groups reach the landing: 450's unreadable tasks file raises in the first pass, 449's being read first
    super::super::route::tests::adopt(&fx.root, &fx.root);
    std::fs::write(fx.root.join("specs/open/features/450-y/tasks.md"), [0xff]).unwrap();
    let raised = main(&["449 450", "449:T1 450:T1"]).unwrap_err();
    has(&raised, "450-y");
}

// Catches the standalone tasks' home passed over for its want of a `tasks.md`: a delta with one of their files, closed or open, is refused
// while a started one holds.
#[test]
fn a_started_standalone_task_refuses_a_push_that_touches_their_home() {
    let fx = fx("parity-standalone");
    fx.in_delta(
        "specs/closed/standalone-tasks/S2.md",
        "---\nid: S2\ntitle: two\ntype: Lane\n---\n",
    );
    let d = fx.root.join("specs/open/features/449-x");
    let ask = || fx.land.others_in_progress(&[&d]).unwrap();
    assert_eq!(ask(), Vec::<String>::new());
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("standalone-tasks".to_owned(), "S3 three\n".to_owned());
    let stops = ask();
    assert_eq!(stops.len(), 1, "{stops:?}");
    let want = "specs/open/standalone-tasks has a task IN PROGRESS";
    assert!(stops[0].contains(want) && stops[0].contains("S3 three"));
}
