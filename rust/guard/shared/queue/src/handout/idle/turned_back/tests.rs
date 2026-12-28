// Which STATE lines leave a stopped builder's task to the session. The lines are builders' own, cut short.

use l7r_os::tempdir::TempDir;

use super::*;

// S1475's line of 2026-12-26: an edit was refused, and no hand-in was tried.
const EDIT: &str = "STATE: S1475 - a Stop under a lane hold no longer parses the lane's log; NOT met: rust/guard/builders' own tests do not compile (five sites), the edit refused past the context cap; tree /diagram/.worktrees/b2, its work uncommitted; nothing staged or committed";

// 503 T80's report of the same day: its hand-in refused, and then its context cap.
const CAPPED: &str = "STATE: 503 T80, the map guidance moved with the programs that name it; STOP POINT NOT met: the plan review is BLOCKED on four passages with no new home, and the builder is past its context cap; tree /diagram/.worktrees/b6, the work uncommitted in it; refused: the hand-in's first pass, a plan review owed\nFOR THE SESSION: RUNNER: a fresh builder resumes in /diagram/.worktrees/b6 from /c/.git/l7r-handoffs/503-T80-rule.md: four passages, the hand-in";

fn says(text: &str) -> bool {
    left_to_session(Path::new("/nowhere"), text, 0.0)
}

// Would catch: a stopped builder left to the session for a `refused` that is no hand-in's, its tree standing with nobody in it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_of_anything_but_the_hand_in_leaves_no_task_to_the_session() {
    for state in [
        EDIT,
        "STATE: 501 T42 - a hand-in whose code does not build is refused with the errors; NOT met: two tests red",
        "STATE: 463 T133 - the refusal now reads `refused: parked`; NOT met: its suite",
        "STATE: 477 T16; NOT met: the hand-in is open; `git add` refused",
        "FOR THE SESSION: the hand-in was refused",
        "",
    ] {
        assert!(!says(state), "{state}");
    }
}

// Would catch: a refused hand-in, in any of the ways builders have written one, briefed round again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refused_hand_in_leaves_its_task_to_the_session() {
    for state in [
        "STATE: 477 T16; STOP POINT met; refused: an owed claims round",
        "STATE: 505 T03; STOP POINT NOT met: the hand-in is not. Tree b6, still held. Refused: `STOPPED`",
        "  STATE: hand-in refused, claims owed",
        "STATE: 502 T51; STOP POINT met; tree b7, held; refused by the tick, verbatim: \"tick: refused\"",
        "STATE: 485 T33; STOP POINT NOT met: hand-in refused; tree b1 HELD",
        "STATE: 501 T30; NOT met: the hand-in is refused by the tick until 501 T59 lands",
        "STATE: 471 T15 built; STOP POINT met; nothing committed: `make builder-done T=T15` was refused",
        "STATE: 483 T59 fix round 1 - NOT handed in: make builder-done refused",
    ] {
        assert!(says(state), "{state}");
    }
}

// Would catch: a builder stopped at its cap left to the session for a refusal before it, or one briefed again with no handoff of its
// own to go on from.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_stopped_at_its_cap_with_a_handoff_goes_on_whatever_was_refused() {
    let dir = TempDir::new("turned-back-cap");
    let handoffs = dir.path().join("l7r-handoffs");
    std::fs::create_dir_all(&handoffs).unwrap();
    // named, but not on file
    assert!(left_to_session(dir.path(), CAPPED, 0.0));
    let file = handoffs.join("503-T80-rule.md");
    std::fs::write(&file, "# where it stands\n").unwrap();
    let at = super::super::hand::moved(&file).unwrap();
    assert!(!left_to_session(dir.path(), CAPPED, at - 1.0));
    // an earlier builder's
    assert!(left_to_session(dir.path(), CAPPED, at + 1.0));
    // on file, and the report names none
    let state = CAPPED.lines().next().unwrap();
    assert!(left_to_session(dir.path(), state, at - 1.0));
    // no cap: its hand-in alone stands open
    let open = CAPPED.replace("past its context cap", "done");
    assert!(left_to_session(dir.path(), &open, at - 1.0));
}
