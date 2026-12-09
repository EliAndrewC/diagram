//! A LANDING OF SEVERAL FEATURES (461 T101, `groups.rs`): one gate, one claims wait and one push, each feature's rows, hold and ticks
//! its own - on the fixture's scratch clone, whose gates, `make` and `sync-with-main.sh` are the stub and whose ticks, commits and
//! put-backs are real.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use super::{fx, has, push_call, tasks, Fx, Group, NOTE, PLAN, PLAN_SHA, TASKS};

/// The fixture with further features beside `449-x`, each holding the same `T1` and `T2`, its plan reviewed CLEAR, on origin/main.
fn several(tag: &str, names: &[&str]) -> Fx {
    let fx = fx(tag);
    for name in names {
        let d = format!("specs/{name}");
        put(&fx.root, &format!("{d}/tasks.md"), TASKS);
        put(&fx.root, &format!("{d}/plan.md"), PLAN);
        let review = format!(
            "{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n"
        );
        put(&fx.root, &format!("{d}/plan-review.json"), &review);
    }
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "further features"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx
}

/// The groups of `pairs`, each a feature's number and its tasks, as `main` forms them.
fn groups(fx: &Fx, pairs: &[(&str, &[&str])]) -> Vec<Group> {
    let found = pairs
        .iter()
        .map(|(f, t)| {
            let d = l7r_gate_task::tick::spec_dir(&fx.root, f).unwrap();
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

#[test]
fn two_features_land_from_one_gate_and_one_push_each_ticked_in_its_own_commit() {
    let fx = several("mixed-clean", &["450-y"]);
    // the push's environment, as the stub met it
    fx.answer(
        PUSH,
        "sh",
        "echo \"$SPECIFY_FEATURE [$L7R_LAND_TICKS] [$L7R_LAND_READY]\" > \"$STUB_DIR/pushed\"\n",
    );
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.landing_of(&both, NOTE, SystemTime::now()), Ok(0));
    let (out, err) = fx.said();
    assert_eq!(err, "");
    has(&out, "land: 449:T1 450:T1 landed and ticked\n");
    // ONE gate, ONE table of the push's checks, ONE push
    let log = fx.log();
    assert_eq!(count(&log, "stamp --check origin/main"), 1, "{log}");
    assert_eq!(count(&log, "push-checks"), 1, "{log}");
    assert_eq!(count(&log, PUSH), 1, "{log}");
    // each feature's T1 ticked in its own tasks file, its T2 left open, by a commit of its own in the subject its readers parse
    for name in ["449-x", "450-y"] {
        has(
            &read(&fx, &format!("specs/{name}/tasks-done.md")),
            "- [x] T1 one\n      verify: DONE. landed in batch 449:T1+450:T1: checked\n",
        );
        let open = read(&fx, &format!("specs/{name}/tasks.md"));
        assert!(open.ends_with("\n- [ ] T2 two\n") && !open.contains("T1 one"));
        has(&fx.subjects(), &format!("{name}: T1 ticked (make land)"));
    }
    let files = git(&fx.root, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(!files.contains("449-x"), "{files}");
    // the push names the first feature where no group rests on the ready ruling
    assert_eq!(
        std::fs::read_to_string(fx.stub.join("pushed")).unwrap(),
        "449-x [T1] []\n"
    );
    // each group asked its own hold and its own ledger rows, by its own plain ids
    let asked = fx.answers.asked.borrow().join("\n");
    has(&asked, "specs/449-x [T1]");
    has(&asked, "specs/450-y [T1]");
    has(&asked, "--refuse --landing 450-y --tasks T1");
    has(&asked, "ledger --write specs/450-y/ ");
    // the landing's lines are the filing feature's, its tasks its own then the other's as `T=` named them
    let events = read(&fx, ".git/l7r-events/449-x.jsonl");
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
    assert_eq!(read(&fx, "specs/449-x/tasks.md"), TASKS);
}

#[test]
fn a_hold_on_one_feature_names_its_task_and_its_directory_is_no_other_feature_in_progress() {
    let fx = several("mixed-hold", &["450-y"]);
    // the delta touches 450's directory, and a started task of it holds
    fx.in_delta("specs/450-y/note.md", "a note\n");
    let held = "T9 nine  <- the active task".to_owned();
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), held);
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(2));
    let err = fx.said().1;
    // the lane's attribution reads this clause (`lane/src/attribute.rs`, `held_tasks`): 450's change waits, 449's is not named
    has(&err, "\n  held by T9 nine  <- the active task - and 450:T1 cannot land beside it (451 T101): T1 was never started in this clone (make task-start F=450 T=T1)");
    // ...and the group's own directory is asked by its own hold, never as another feature in progress (`parity.rs`)
    assert!(!err.contains("has a task IN PROGRESS"), "{err}");
    let asked = fx.answers.asked.borrow().join("\n");
    assert!(!asked.contains("specs/450-y []"), "{asked}");
}

/// Both features' tasks started in the clone, so each is ready beside a started task (its plan `decided` by the stub, no file of the
/// delta another task's).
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
    fx.answer(
        PUSH,
        "sh",
        "echo \"$SPECIFY_FEATURE [$L7R_LAND_TICKS] [$L7R_LAND_READY]\" > \"$STUB_DIR/pushed\"\n",
    );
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
    two.answer(
        PUSH,
        "sh",
        "echo \"$SPECIFY_FEATURE [$L7R_LAND_TICKS] [$L7R_LAND_READY]\" > \"$STUB_DIR/pushed\"\n",
    );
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
fn an_open_research_box_is_its_own_feature_s_task_s() {
    let mut fx = several("mixed-boxes", &["450-y"]);
    put(
        &fx.root,
        "specs/450-y/tasks.md",
        "- [ ] T1 one\n      research: physical\n      - [ ] research pass\n- [ ] T2 two\n",
    );
    git(&fx.root, &["commit", "-qam", "a physical task"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx.land.boxes = true;
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(0));
    assert_eq!(*fx.land.box_open.borrow(), vec!["450-y T1".to_owned()]);
    has(
        &read(&fx, "specs/450-y/tasks-done.md"),
        "      - [x] research pass\n",
    );
}

#[test]
fn a_tick_refused_in_one_feature_puts_every_feature_s_ticks_back() {
    let fx = several("mixed-tick", &["450-y"]);
    // 450's plan moves after the first pass asked it, in T1's own section (477 T311: the tick asks no block outside it): its tick's
    // plan gate refuses, 449's T1 already ticked
    fx.answer(
        &push_call(&fx),
        "sh",
        "printf '\\n## T1 one\\n\\nmore\\n' >> specs/450-y/plan.md; git commit -qam 'the plan moved'\n",
    );
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(2));
    let (out, err) = fx.said();
    has(&out, "ticked - [x] T1 one");
    has(
        &err,
        "land: 450:T1 refused its tick (above) - nothing landed, nothing ticked",
    );
    for name in ["449-x", "450-y"] {
        assert_eq!(read(&fx, &format!("specs/{name}/tasks.md")), TASKS);
        assert!(!fx.root.join(format!("specs/{name}/tasks-done.md")).exists());
    }
    assert_eq!(git(&fx.root, &["status", "--porcelain"]), "");
    assert!(!fx.log().contains(PUSH));
}

/// A pre-commit hook refusing any commit that stages `dir`'s tasks file.
fn refuse_the_commit_of(fx: &Fx, dir: &str) {
    std::fs::create_dir_all(fx.root.join(".git/hooks")).unwrap();
    let hook = format!("#!/bin/sh\ngit diff --cached --name-only | grep -q {dir}/tasks.md || exit 0\necho 'the hook refuses' >&2\nexit 1\n");
    write_executable(&fx.root.join(".git/hooks/pre-commit"), &hook);
}

#[test]
fn a_tick_commit_that_fails_puts_back_the_later_ticks_and_reverts_the_earlier_commit() {
    let fx = several("mixed-commit", &["450-y", "451-z"]);
    refuse_the_commit_of(&fx, "specs/450-y");
    let three = groups(&fx, &[("449", &["T1"]), ("450", &["T1"]), ("451", &["T1"])]);
    assert_eq!(fx.land.land_groups(&three, NOTE), Ok(2));
    let err = fx.said().1;
    has(&err, "land: the tick's commit failed (git commit: the hook refuses) - its ticks put back, nothing staged, nothing landed; the tick commit ");
    has(&err, " before it: its ticks reverted, nothing landed; fix it and run make land again; land again");
    for name in ["449-x", "450-y", "451-z"] {
        assert_eq!(read(&fx, &format!("specs/{name}/tasks.md")), TASKS);
        assert!(!fx.root.join(format!("specs/{name}/tasks-done.md")).exists());
    }
    assert_eq!(git(&fx.root, &["status", "--porcelain"]), "");
    let subjects = fx.subjects();
    has(&subjects, "Revert \"449-x: T1 ticked (make land)\"");
    assert!(!subjects.contains("451-z"), "{subjects}");
    assert!(!fx.log().contains(PUSH));
}

#[test]
fn a_failed_push_reverts_every_feature_s_tick_commit() {
    let fx = several("mixed-push", &["450-y"]);
    fx.answer(PUSH, "rc", "1");
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(1));
    has(&fx.said().1, "land: the push failed (exit 1) - its ticks reverted, nothing landed; fix it and run make land again\n");
    let subjects = fx.subjects();
    has(&subjects, "Revert \"449-x: T1 ticked (make land)\"");
    has(&subjects, "Revert \"450-y: T1 ticked (make land)\"");
    for name in ["449-x", "450-y"] {
        assert_eq!(read(&fx, &format!("specs/{name}/tasks.md")), TASKS);
    }
}

#[test]
fn main_reads_several_features_and_refuses_a_task_of_none_or_a_feature_it_cannot_find() {
    let fx = several("mixed-main", &["450-y"]);
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let env = || l7r_shared::env::Rooted::with(".", &[]);
    let main = |a: &[&str]| super::super::main(&args(a), &fx.root, NOTE, &scripts, &|| {}, &env());
    // a task naming no feature, and a feature with no directory: refused before the landing, each `end` filed in the first feature's log
    assert_eq!(main(&["449 450", "449:T1 T1"]), Ok(2));
    assert_eq!(main(&["449 7", "449:T1 7:T1"]), Ok(2));
    assert_eq!(fx.log(), "");
    let events = read(&fx, ".git/l7r-events/449-x.jsonl");
    assert_eq!(count(&events, "\"step\":\"end\""), 2, "{events}");
    // ...and both features' groups reach the landing: 450's unreadable tasks file raises in the first pass, 449's being read first
    super::super::route::tests::adopt(&fx.root, &fx.root);
    std::fs::write(fx.root.join("specs/450-y/tasks.md"), [0xff]).unwrap();
    let raised = main(&["449 450", "449:T1 450:T1"]).unwrap_err();
    has(&raised, "450-y");
}

/// 468 T198: lane-205's batch (470 T128, 463 T193) was green, but each feature's tick took the one note of every subject, so 470's
/// tasks-done.md quoted 463 T193's requirement id and spec-lint refused the push twice; each feature's note now carries its own
/// subjects, the lane's batch tail on every one, and text no feature prefix owns on each.
#[test]
fn a_two_feature_batch_note_gives_each_feature_only_its_own_subjects() {
    let fx = several("mixed-note", &["450-y"]);
    let both = groups(&fx, &[("449", &["T1"]), ("450", &["T1"])]);
    let note = "449 T1: the first thing; 450 T1: cites FR-007's counts; and more - landed by the lane, batch lane-9";
    assert_eq!(fx.land.landing_of(&both, note, SystemTime::now()), Ok(0));
    let x = read(&fx, "specs/449-x/tasks-done.md");
    has(&x, "verify: DONE. landed in batch 449:T1+450:T1: 449 T1: the first thing - landed by the lane, batch lane-9\n");
    assert!(!x.contains("FR-007"), "{x}");
    let y = read(&fx, "specs/450-y/tasks-done.md");
    has(&y, "landed in batch 449:T1+450:T1: 450 T1: cites FR-007's counts; and more - landed by the lane, batch lane-9\n");
}

#[test]
fn a_note_is_split_only_at_a_feature_prefix_and_kept_whole_where_none_is_found() {
    use super::super::ticks::note_for;
    let lane = " - landed by the lane, batch lane-1";
    let note = format!("lead; 449 T1, T2: a; b; 450 T3: c{lane}");
    assert_eq!(
        note_for(&note, "449-x"),
        format!("lead; 449 T1, T2: a; b{lane}")
    );
    assert_eq!(note_for(&note, "450-y"), format!("lead; 450 T3: c{lane}"));
    assert_eq!(note_for(&note, "451-z"), format!("lead{lane}"));
    // a hand note of no feature prefix, or no lane tail, is every feature's whole
    assert_eq!(note_for("checked", "449-x"), "checked");
    assert_eq!(note_for("449 T1: a; 450 T2: b", "450-y"), "450 T2: b");
}
