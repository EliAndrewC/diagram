// The tests kept on a repository on disk, by the real `git` (491 plan D4): a config git cannot read, whose refusal is the thing tested, and
// which the git in memory never reads. The base crate's `tests/e2e.rs` tests its helpers for the same.

use l7r_gate_core::ci::fixtures::{git, scratch};

use crate::tests::{env_of, repo, root_of};

#[test]
fn a_git_that_fails_is_said_by_the_phase_state_and_the_tick() {
    let dir = scratch("tick-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    // the phase state's path is no answer, and a tick is refused naming it
    let state = crate::phase_sources::state_path(&dir).unwrap_err();
    assert!(state.contains("bad config"), "{state}");
    let tick = crate::tick::refusal::on_main(&dir).unwrap_or_default();
    let refused = tick.starts_with("tick: refused") && tick.contains("bad config");
    assert!(refused, "{tick}");
}

// A tree whose git fails: where the gate's tree is not given, the start is raised naming git's words.
#[test]
fn a_start_where_git_fails_is_raised_naming_it() {
    let dir = repo("start-git-fails");
    let root = root_of(&dir);
    std::fs::write(root.join(".git/config"), "[[[bad\n").unwrap();
    let said =
        crate::task_start::cli_with(&["9001".to_owned(), "T01".to_owned()], &root, &env_of(&[]));
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(said.stderr.contains("bad config"), "{}", said.stderr);
}

// A clone whose git fails: whether the lane ejected the task cannot be ruled out, so it is refused naming git's words.
#[test]
fn an_ejection_unreadable_where_git_fails_refuses() {
    let dir = repo("tick-ejected-git-fails");
    let root = root_of(&dir);
    std::fs::write(root.join(".git/config"), "[[[bad\n").unwrap();
    let said = crate::tick::refusal::ejected_refusal(
        &root,
        &root.join("specs/open/features/9001-x"),
        "T01",
        None,
    );
    let words =
        said.contains("cannot be read against the lane's log") && said.contains("bad config");
    assert!(words, "{said}");
}
