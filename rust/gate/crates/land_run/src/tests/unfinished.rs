// An unfinished carry-over lands nothing (451 T292): the landing asks it before its first pass.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_base::testkit::{t270_state, TASKS};

use super::{fx, has, NOTE};

#[test]
fn t270s_unfinished_cherry_pick_is_refused_before_the_landing_runs() {
    // RED FIRST (2026-11-26): without the check in `Land::land` the landing answered Ok(0) here, `land-alone.sh 449-x T1` in its log (the
    // dirty-clone route 461 T30 retired)
    let fx = fx("unfinished-t270");
    put(&fx.root, "specs/451-x/tasks.md", TASKS);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the feature"]);
    t270_state(&fx.root);
    assert!(fx.root.join(".git/CHERRY_PICK_HEAD").exists());
    assert_eq!(
        git(&fx.root, &["status", "--porcelain"]),
        "A  rust/held.rs\nUU specs/451-x/tasks.md"
    );
    let landed = fx
        .land
        .land(&fx.root.join("specs/449-x"), &["T1".to_owned()], NOTE);
    assert_eq!(landed, Ok(2));
    let err = fx.said().1;
    has(&err, "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  a cherry-pick is in progress in ");
    has(&err, "(CHERRY_PICK_HEAD, 1 staged path(s) uncommitted) - finish it: resolve 1 unmerged path(s) (specs/451-x/tasks.md), `git -C ");
    has(
        &err,
        "-c core.editor=true cherry-pick --continue` (or take it back: `git -C ",
    );
    // nothing ran: no first pass, no commit of the landing's
    assert_eq!(fx.log(), "");
    assert!(fx.root.join(".git/CHERRY_PICK_HEAD").exists());
    assert!(!fx.subjects().contains("make land"));
}
