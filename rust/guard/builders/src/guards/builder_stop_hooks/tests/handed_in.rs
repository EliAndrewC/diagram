// A builder's stop once its task is handed in: passed where the hand-in completed the task or was the builder's own build half.

use super::*;

// A builder whose task was handed in since its latest start (`make builder-done`'s `done` line, `handed_in`, in the pool's log)
// stops unasked, the hand-in's tick having judged its section; the clone may still hold the task's unfilled stub, for which the
// gate would hold it. Another task's hand-in, another feature's, or one before a later start of the task does not free this stop.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_task_handed_in_since_its_start_stops_unasked() {
    let w = World::new("handed-in");
    let held = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let log = w.common.join(karo_text::names::POOL_LOG);
    let done = |detail: &str, utc: &str, commit: &str| {
        format!("{{\"utc\":\"{utc}\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"{detail}\",\"commit\":\"{commit}\",\"handed_in\":true}}\n")
    };
    // another task's and another feature's hand-in, and a done line that is no hand-in: held still
    let not_ours = format!(
        "{}{}{}",
        done("451 T83", "2026-12-19T16:46:31Z", "c1"),
        done("452 T84", "2026-12-19T16:46:31Z", "c2"),
        "{\"utc\":\"2026-12-19T16:46:31Z\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"451 T84\",\"commit\":\"c3\"}\n"
    );
    put(&log, &not_ours);
    assert!(matches!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Held(..)
    ));
    // its own hand-in, a bundle's too: passed, recorded with the commit
    put(
        &log,
        &format!(
            "{not_ours}{}",
            done("451 T84,T85", "2026-12-19T16:46:31Z", "e3ef")
        ),
    );
    assert_eq!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Passed("handed-in", "451 T84: e3ef".to_owned())
    );
    // started again after the hand-in (a repair): held
    put(
        &w.common.join("task-starts.jsonl"),
        "{\"feature\": \"451-x\", \"task\": \"T84\", \"utc\": \"2026-12-19T16:45:03Z\"}\n{\"feature\": \"451-x\", \"task\": \"T84\", \"utc\": \"2026-12-19T17:00:00Z\"}\n",
    );
    assert!(matches!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Held(..)
    ));
}

// A hand-in that left the task open ticked nothing, so its builder is held as any other of an open task: one whose commit's message has
// the task on a `Leaves open:` line, whose rest the builder of a fix or a measurement left.
// One whose message completes the task passes, and so does an older one where a later left it open again.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_hand_in_that_left_the_task_open_holds_the_stop() {
    let w = World::new("left-open");
    let main = w.common.parent().unwrap().to_owned();
    let git = |args: &[&str]| {
        let said = karo_os::testkit::git::run(&main.to_string_lossy(), args);
        assert!(said.ok(), "{args:?}: {}", said.err);
        said.out.trim().to_owned()
    };
    git(&["init", "-q"]);
    let commit = |message: &str| {
        git(&["commit", "-q", "--allow-empty", "-m", message]);
        git(&["rev-parse", "HEAD"])
    };
    let log = w.common.join(karo_text::names::POOL_LOG);
    let done = |commit: &str| {
        format!("{{\"utc\":\"2026-12-19T16:46:31Z\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"451 T84,T85\",\"commit\":\"{commit}\",\"handed_in\":true}}\n")
    };
    let gate = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let stops = |lines: &str| {
        put(&log, lines);
        judge(&w.input("done"), &w.tree, None, &gate)
    };
    let passed = |c: &str| Said::Passed("handed-in", format!("451 T84: {c}"));
    let rest = commit("a part\n\nCompletes: T85\nLeaves open: T84 -> T90\n");
    assert!(matches!(stops(&done(&rest)), Said::Held(..)));
    // a fix's message has neither line and completes each of its tasks
    let fix = commit("the stop\n");
    assert_eq!(stops(&done(&fix)), passed(&fix));
    let whole = commit("measured\n\nCompletes: T84\nLeaves open: T85 -> T91\n");
    let both = format!("{}{}", done(&whole), done(&rest));
    assert_eq!(stops(&both), passed(&whole));
    // a commit git cannot read: the log's own line has it completed
    let gone = "0123456789012345678901234567890123456789";
    assert_eq!(stops(&done(gone)), passed(gone));
}

// A build half's hand-in leaves its task open and its section to its closing half, so the builder that made it, launched before it, stops
// unasked, whether or not git can read the commit. The closing half's builder, launched after it with no new start on record, is held
// until its section is decided, as is one of a build half that has not handed in, or that began again after an earlier half's hand-in.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held, PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_s_builder_stops_once_its_half_is_handed_in_and_its_closing_half_s_does_not() {
    let w = World::new("build-half");
    let main = w.common.parent().unwrap().to_owned();
    let git = |args: &[&str]| {
        let said = karo_os::testkit::git::run(&main.to_string_lossy(), args);
        assert!(said.ok(), "{args:?}: {}", said.err);
        said.out.trim().to_owned()
    };
    git(&["init", "-q"]);
    git(&[
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "a half\n\nLeaves open: T84, T85\n",
    ]);
    let half = git(&["rev-parse", "HEAD"]);
    let log = w.common.join(karo_text::names::POOL_LOG);
    let gate = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let stops = |launched: &str, lines: &str| {
        put(&w.own, &format!("{}\n", json!({"timestamp": launched})));
        put(&log, lines);
        judge(&w.input("done"), &w.tree, None, &gate)
    };
    let brief = "{\"utc\":\"2026-12-19T16:40:00Z\",\"event\":\"brief\",\"tree\":\"/t\",\"detail\":\"451 T84,T85\",\"kind\":\"build-half\"}\n";
    let (before, after) = ("2026-12-19T16:40:09.120Z", "2026-12-19T16:47:02.300Z");
    for commit in [half.as_str(), "0123456789012345678901234567890123456789"] {
        let lines = format!("{brief}{{\"utc\":\"2026-12-19T16:46:31Z\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"451 T84,T85\",\"commit\":\"{commit}\",\"handed_in\":true}}\n");
        let passed = Said::Passed("handed-in", format!("451 T84: {commit}"));
        assert_eq!(stops(before, &lines), passed);
        assert!(matches!(stops(after, &lines), Said::Held(..)));
    }
    assert!(matches!(stops(before, brief), Said::Held(..)));
}
