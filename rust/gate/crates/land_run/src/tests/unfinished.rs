// An unfinished carry-over lands nothing: the landing asks it before its first pass.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::{t270_state, TASKS};

use super::{fx, has, NOTE};

#[test]
fn t270s_unfinished_cherry_pick_is_refused_before_the_landing_runs() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.asked_first.
    // the carry-over is refused by name, with the command that finishes it, before the first pass meets it as mere uncommitted
    // changes
    let fx = fx("unfinished-t270");
    put(&fx.root, "specs/open/features/451-x/tasks.md", TASKS);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the feature"]);
    t270_state(&fx.root);
    assert!(fx.root.join(".git/CHERRY_PICK_HEAD").exists());
    assert_eq!(
        git(&fx.root, &["status", "--porcelain"]),
        "A  rust/held.rs\nUU specs/open/features/451-x/tasks.md"
    );
    let landed = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &["T1".to_owned()],
        NOTE,
    );
    assert_eq!(landed, Ok(2));
    let err = fx.said().1;
    has(&err, "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  a cherry-pick is in progress in ");
    has(&err, "(CHERRY_PICK_HEAD, 1 staged path(s) uncommitted) - finish it: resolve 1 unmerged path(s) (specs/open/features/451-x/tasks.md), `git -C ");
    has(
        &err,
        "-c core.editor=true cherry-pick --continue` (or take it back: `git -C ",
    );
    // nothing ran: no first pass, no commit of the landing's
    assert_eq!(fx.log(), "");
    assert!(fx.root.join(".git/CHERRY_PICK_HEAD").exists());
    assert!(!fx.subjects().contains("make land"));
}
