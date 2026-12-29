// The wait on `develop` on a bare directory's log, the answer of the re-check given.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::no_repo;

use super::*;
use crate::lines::MODE;
use crate::run::fixup::tests::{lane, of, phase, reds, row, strings};

const ROW: &str = "first-pass entry-gate.sh: RECORD GATE: the delta owes";

// Snapshot batch `id` formed over d1 and refused at attempt 1 on [`ROW`]: its stop.
fn refused(l: &Lane, id: &str) -> String {
    let fields = json!({"batch": id, "mode": MODE, "snapshot": "d1", "changes": ["c1"]});
    l.append("batch", &fields).unwrap();
    l.append(
        "run",
        &json!({"batch": id, "n": 1, "set": ["c1"], "code": 2}),
    )
    .unwrap();
    let lines = log::read(l.common);
    waits(l, (id, "d1", 1), &strings(&[ROW]), "at", &lines)
        .err()
        .unwrap()
}

// The lines that wake the session.
fn wakes(l: &Lane) -> usize {
    let info = karo_lane::lane_wake::INFO;
    of(l.common, "owed")
        .iter()
        .filter(|x| x[info] != true)
        .count()
}

fn last(l: &Lane) -> Batch {
    log::batches(&log::read(l.common)).pop().unwrap()
}

// The last batch asked at `develop`'s tip `tip`, whose re-check `passed`.
fn asked(l: &Lane, tip: &str, passed: bool) -> Result<bool, String> {
    let b = last(l);
    let wait = state(&b).unwrap();
    polled(l, &b, wait, tip, &|rows, _| {
        assert_eq!(rows, [ROW]);
        Ok((passed, "recheck.log".to_owned()))
    })
}

fn owed(l: &Lane) -> Vec<String> {
    let line = |x: &Value| x["line"].as_str().unwrap_or_default().to_owned();
    of(l.common, "owed").iter().map(line).collect()
}

// The batch waits while `develop` stands, then ends to form again on the tip that answers its row.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_pathless_row_waits_for_develop_and_the_tip_that_answers_it_re_forms_the_batch() {
    let dir = no_repo("lane-develop-answers");
    let l = lane(dir.path());
    let stop = refused(&l, "lane-1");
    assert!(stop.contains("waits for develop to move past its snapshot"));
    // the one line that wakes carries the session's route
    assert!(stop.contains("`make lane-end BATCH=lane-1`"), "{stop}");
    assert_eq!(wakes(&l), 1);
    assert!(held(&last(&l)));
    // no tip of `develop` read here: nothing asked
    assert_ne!(poll(&l, &last(&l)), Ok(true));
    assert_eq!(asked(&l, "d2", true), Ok(true));
    let reformed = &of(dir.path(), REFORMED)[0];
    assert_eq!(
        (&reformed["develop"], &reformed["rows"]),
        (&json!("d2"), &json!([ROW]))
    );
    let said = owed(&l).pop().unwrap();
    assert!(said.contains("develop's tip d2 answers it"), "{said}");
    assert!(said.contains("re-forms on it by itself"), "{said}");
    // Catches an end that owes the session nothing waking it.
    assert_eq!(wakes(&l), 1);
    assert!(!last(&l).open());
    assert!(of(dir.path(), "eject").is_empty());
}

// `develop`'s tip refuses the rows too: the runner stops on a line that wakes no one, the wait's first line having woken the
// session, and each later tip is asked quietly. Catches a second wake for the one refusal.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_tip_refusing_the_row_too_stops_the_runner_quietly_and_the_batch_waits_on() {
    let dir = no_repo("lane-develop-refuses");
    let l = lane(dir.path());
    refused(&l, "lane-1");
    let stop = asked(&l, "d2", false).unwrap_err();
    assert!(stop.contains("develop's tip d2 refuses it too"), "{stop}");
    assert!(stop.contains("`make arbiter-ask`"), "{stop}");
    assert_eq!(wakes(&l), 1);
    // still the runner's own stop, so no death line follows it
    let line = of(dir.path(), "owed").pop().unwrap();
    assert_eq!(line[crate::lines::STOPPED], true);
    let n = owed(&l).len();
    assert_eq!(asked(&l, "d3", false), Ok(true));
    assert_eq!(owed(&l).len(), n);
    let waits = of(dir.path(), WAIT);
    let line = waits.last().unwrap();
    assert_eq!(
        (&line["develop"], &line["state"]),
        (&json!("d3"), &json!("refused"))
    );
    assert!(last(&l).open() && of(dir.path(), REFORMED).is_empty());
    assert_eq!(asked(&l, "d4", true), Ok(true));
    assert!(!last(&l).open());
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_re_formed_batch_refused_again_is_not_re_formed_twice_and_its_answer_wakes_the_session_once() {
    let dir = no_repo("lane-develop-rebuilt");
    let l = lane(dir.path());
    refused(&l, "lane-1");
    asked(&l, "d2", true).unwrap();
    let stop = refused(&l, "lane-2");
    assert!(stop.contains("not re-formed again"), "{stop}");
    let n = owed(&l).len();
    // a later tip refusing it: quiet
    assert_eq!(asked(&l, "d3", false), Ok(true));
    assert_eq!(owed(&l).len(), n);
    let before = wakes(&l);
    assert_eq!(asked(&l, "d4", true), Ok(true));
    assert_eq!(wakes(&l), before + 1);
    let woke = owed(&l).pop().unwrap();
    assert!(woke.contains("`make lane-end BATCH=lane-2`"), "{woke}");
    assert_eq!(of(dir.path(), REFORMED).len(), 1);
    // answered: no tip is asked again, and no attempt of it runs
    let b = last(&l);
    assert_eq!(state(&b).unwrap()["state"], ANSWERED);
    assert_eq!(poll(&l, &b), Ok(false));
    assert!(b.open() && held(&b));
    // the session's ruling acted on ends the wait
    l.append(crate::lines::EVENT, &json!({"batch": "lane-2"}))
        .unwrap();
    assert!(!held(&last(&l)));
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_re_check_passes_only_where_it_was_read_and_none_of_the_rows_checks_refused() {
    let rows = strings(&[ROW]);
    let other = reds(&[], &row("plan-gate.sh: PLAN GATE: none current"));
    let same = reds(&[], &row("entry-gate.sh: RECORD GATE: another unit"));
    assert!(passed(0, &[], &rows) && passed(2, &other, &rows));
    assert!(!passed(2, &same, &rows));
    // no exit code, or no row read
    assert!(!passed(-1, &other, &rows) && !passed(2, &[], &rows));
}

// The re-check on a tree no git answers in: the tip does not merge, so it is refused; the first pass alone where no `Makefile` is.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_re_check_whose_tip_does_not_merge_is_refused_and_a_first_pass_that_cannot_run_is_no_0() {
    let dir = no_repo("lane-develop-recheck");
    let l = lane(dir.path());
    let tree: PathBuf = dir.path().join("tree");
    std::fs::create_dir_all(tree.join("specs/open/features/461-x")).unwrap();
    let (is, at) = recheck(&l, ("lane-1", &tree), "d2", &strings(&[ROW]), &[]).unwrap();
    assert!(!is && at.ends_with("lane-1-develop-d2.log"), "{at}");
    let h = HandIn {
        feature: "461".to_owned(),
        tasks: strings(&["T01"]),
        commit: "c1".to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let (_, file, err) = attempt_named(&l, "first.log").unwrap();
    assert_ne!(first_pass(&tree, "lane-1", &[&h], (file, err)), Ok(0));
}

// Each tip past the snapshot is asked once; the re-check's tree no pool makes here, which stops the poll.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_poll_asks_the_tip_develop_has_moved_to() {
    let dir = no_repo("lane-develop-poll");
    let l = lane(dir.path());
    refused(&l, "lane-1");
    for still in ["", "d1"] {
        assert_eq!(asked(&l, still, true), Ok(false));
    }
    let b = last(&l);
    let wait = state(&b).unwrap();
    let ask = |rows: &[String], set: &[HandIn]| brought(&l, "lane-1", "d2", rows, set);
    assert!(polled(&l, &b, wait, "d2", &ask).is_err());
    assert!(last(&l).open() && of(dir.path(), REFORMED).is_empty());
    asked(&l, "d2", false).unwrap_err();
    assert_eq!(asked(&l, "d2", true), Ok(false));
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_re_check_red_in_a_crate_beside_another_row_still_passes_the_check() {
    let rows = strings(&[ROW]);
    let other = row("plan-gate.sh: PLAN GATE: none current");
    let read = reds(&[phase("lint", "lib")], &other);
    assert_eq!(read.len(), 2);
    assert!(passed(2, &read, &rows));
}
