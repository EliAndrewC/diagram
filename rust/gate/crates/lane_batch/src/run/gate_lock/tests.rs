// The gate lock's refusal, answered with a holder held in memory: no repository, no `make`, and no second of waiting.

use super::super::bare::{bare, ID};
use super::*;

const LINE: &str =
    "GATE REFUSED: a `make done` is already running in this clone (pid 1, started 01:24:48)";

// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
#[test]
fn a_live_holder_is_waited_out_on_one_again_line() {
    let b = bare("lane-gate-lock-held");
    let asks = std::cell::Cell::new(0);
    let holder = || {
        asks.set(asks.get() + 1);
        (asks.get() < 3).then_some(77)
    };
    assert_eq!(held(&b.lane(), ID, (2, LINE, "at"), (&holder, 0.0)), Ok(()));
    assert_eq!(asks.get(), 3);
    let line = &b.lines()[0];
    assert_eq!(
        *line,
        json!({"utc": line["utc"], "event": "again", "batch": ID, "n": 2, "why": WHY, "pid": 77, "line": LINE, "attempt": "at"})
    );
    assert_eq!(b.lines().len(), 1);
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
#[test]
fn no_live_holder_stops_the_runner_with_the_batch_open() {
    let b = bare("lane-gate-lock-none");
    let err = held(&b.lane(), ID, (1, LINE, "at"), (&|| None, 0.0)).unwrap_err();
    let stopped = "gate lock at attempt 1 and no live gate holds it now";
    assert!(err.contains(stopped), "{err}");
    assert_eq!(b.events(), ["owed"]);
    assert_eq!(b.lines()[0][crate::lines::STOPPED], true);
    assert_eq!(b.lines()[0]["line"], err);
}

// Only exit 0 with a path is an answer. Any other is asked again, and named in the error where git never answers.
#[test]
fn a_git_that_cannot_name_the_tree_s_git_dir_is_asked_again_never_read_as_an_empty_path() {
    let tree = Path::new("/the/tree");
    for failed in [
        (Some(128), String::new(), "fatal: simulated".to_owned()),
        (None, String::new(), String::new()),
        (Some(0), "\n".to_owned(), String::new()),
    ] {
        let asked = std::cell::Cell::new(0);
        let ask = || {
            asked.set(asked.get() + 1);
            if asked.get() == 1 {
                failed.clone()
            } else {
                (Some(0), "/the/tree/.git\n".to_owned(), String::new())
            }
        };
        assert_eq!(
            git_dir(tree, 5.0, &ask),
            Ok(PathBuf::from("/the/tree/.git"))
        );
        assert_eq!(asked.get(), 2);
    }
    let never = || (Some(128), String::new(), "fatal: simulated\n".to_owned());
    let err = git_dir(tree, 0.0, &never).unwrap_err();
    assert_eq!(
        err,
        "git -C /the/tree could not name its git dir (exit Some(128): fatal: simulated)"
    );
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
#[test]
fn a_refused_gate_whose_tree_git_cannot_name_stops_the_runner_saying_so_never_no_live_gate() {
    let b = bare("lane-gate-lock-no-git");
    let nowhere = b.dir.path().join("nowhere");
    let err = wait_within(&b.lane(), ID, 1, &nowhere, LINE, "at", 0.0).unwrap_err();
    assert!(err.contains("could not name its git dir"), "{err}");
    let unknown = "whether a live gate holds it is not known";
    assert!(err.contains(unknown), "{err}");
    assert!(!err.contains("no live gate holds it now"), "{err}");
    assert_eq!(b.events(), ["owed"]);
    assert_eq!(b.lines()[0][crate::lines::STOPPED], true);
}
