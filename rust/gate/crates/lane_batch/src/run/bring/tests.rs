// The runner's build and the killed runner's gate read on values (491 T08, plan D4): no git, no `make`, no second slept.

use super::super::bare::{bare, ID};
use super::*;

#[test]
fn a_dirty_build_or_one_of_another_commit_is_not_current_and_a_runner_handed_none_is() {
    let tip = || format!("{}\n", "c".repeat(40));
    let id = |commit: &str, dirty: &str| format!(r#"{{"commit": "{commit}", "dirty": {dirty}}}"#);
    let of_tip = id(&"c".repeat(40), "{}");
    assert!(is_tip(Some(&of_tip), &tip));
    assert!(!is_tip(
        Some(&id(&"c".repeat(40), r#"{"a.rs": "x"}"#)),
        &tip
    ));
    assert!(!is_tip(Some(&id(&"a".repeat(40), "{}")), &tip));
    assert!(!is_tip(Some("not json"), &tip));
    // a tools' ref git cannot name is no build's
    assert!(!is_tip(Some(&of_tip), &String::new));
    for none in [None, Some(" ")] {
        assert!(is_tip(none, &|| unreachable!()));
    }
    let b = bare("lane-bring-current");
    assert!(current(&b.lane()));
    assert_eq!(outrun(&b.lane(), ID, true), Ok(false));
}

#[test]
fn a_killed_runner_s_gate_is_said_once_and_waited_out() {
    let b = bare("lane-bring-left");
    let l = b.lane();
    let asks = std::cell::Cell::new(0);
    let holder = || {
        asks.set(asks.get() + 1);
        (asks.get() < 4).then_some(4242)
    };
    left(&l, ID, &b.tree, (&holder, 0.0)).unwrap();
    assert_eq!(asks.get(), 4);
    assert_eq!(b.events(), ["gate-wait"]);
    let line = &b.lines()[0];
    assert_eq!(
        (&line["pid"], &line["tree"]),
        (&json!(4242), &json!(b.tree.to_string_lossy()))
    );
    left(&l, ID, &b.tree, (&|| None, 0.0)).unwrap();
    assert_eq!(b.lines().len(), 1);
}

// The lane's tree named in the pool, but no repository: never brought as if no gate held it.
#[test]
fn a_lane_tree_git_cannot_name_is_not_brought_and_a_pool_with_none_has_no_gate() {
    let b = bare("lane-bring-no-git");
    let l = b.lane();
    assert_eq!(gate_left(&l, ID, 0.0), Ok(()));
    let tree = l7r_base::builder_pool::Tree {
        tree: b.tree.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    l7r_base::builder_pool::write(&b.common, &[tree]).unwrap();
    let err = gate_left(&l, ID, 0.0).unwrap_err();
    assert!(err.starts_with("lane: batch lane-1: git -C "), "{err}");
    assert!(err.contains("could not name its git dir"), "{err}");
    assert!(b.lines().is_empty());
}
