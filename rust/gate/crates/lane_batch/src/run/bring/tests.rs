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

// THE BUILD AT THE RESET (461 T54; 491 T15, from `run::tests`' real-git reset): the tree's launcher built where it stands, once,
// its failure stopping nothing; a tree with no launcher builds nothing.
#[test]
fn a_reset_builds_the_tree_s_launcher_where_it_stands_and_a_failed_build_stops_nothing() {
    let b = bare("lane-bring-prebuild");
    let asked = std::cell::RefCell::new(Vec::new());
    let ok = |p: &Path| {
        asked.borrow_mut().push(p.to_path_buf());
        Ok(())
    };
    built_at_reset(&b.tree, &ok);
    assert!(asked.borrow().is_empty());
    let launcher = b.tree.join("scripts/gates").join(crate::locks::LAUNCHER);
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    std::fs::write(&launcher, "").unwrap();
    built_at_reset(&b.tree, &ok);
    assert_eq!(*asked.borrow(), [launcher.clone()]);
    let fails = |p: &Path| {
        asked.borrow_mut().push(p.to_path_buf());
        Err("error[E0425]: cannot find value `x`".to_owned())
    };
    built_at_reset(&b.tree, &fails);
    assert_eq!(*asked.borrow(), [launcher.clone(), launcher]);
}

// THE RUNNER COMPARED WITH ITS TREE'S TOOL (461 T153; 491 T15): the compare asked with the runner's own build id, a moved tool kept
// for the runner's loop and read true, an unmoved one false, a failed build the caller's error.
#[test]
fn the_compare_is_asked_with_the_runner_s_id_and_a_moved_tool_is_kept_for_the_loop() {
    let b = bare("lane-bring-moved");
    let cell = std::cell::RefCell::new(None);
    let id = |k: &str| (k == l7r_gate_core::build::ENV).then(|| "own".to_owned());
    let l = Lane {
        common: &b.common,
        now: &|| 1000.0,
        env: &id,
        moved: &cell,
    };
    let to = crate::built::Moved {
        launcher: b.tree.join("l7r-gate.sh"),
        why: "moved".to_owned(),
    };
    let moves = |own: Option<&str>| {
        assert_eq!(own, Some("own"));
        Ok(Some(crate::built::Moved {
            launcher: to.launcher.clone(),
            why: to.why.clone(),
        }))
    };
    assert_eq!(moved(&l, &moves), Ok(true));
    assert_eq!(cell.borrow().as_ref(), Some(&to));
    assert_eq!(moved(&l, &|_| Ok(None)), Ok(false));
    assert!(cell.borrow().is_none());
    let err = moved(&l, &|_| Err("did not build".to_owned()));
    assert_eq!(err, Err("did not build".to_owned()));
    // the compare reads no clock: the lane's own is the one handed in
    assert!(((l.now)() - 1000.0).abs() < f64::EPSILON);
}

// A RESUME WHOSE RUNNER'S TOOL MOVED (461 T153; 491 T15, from `run::tests::outrun`'s real-git resume): it resumes nothing - no
// attempt, no line - and the batch stays open for the tree's build.
#[test]
fn a_resume_whose_runner_s_tool_moved_runs_nothing_and_leaves_the_batch_open() {
    let b = bare("lane-bring-resume");
    let one = super::super::bare::sha("a");
    b.append("batch", &json!({"batch": ID, "changes": [one]}));
    let batch = crate::log::batches(&b.lines()).pop().unwrap();
    let asked = std::cell::Cell::new(0);
    let outran = |_: &Lane, id: &str| {
        assert_eq!(id, ID);
        asked.set(asked.get() + 1);
        Ok(true)
    };
    super::super::resumed(&b.lane(), &batch, &[one], &outran).unwrap();
    assert_eq!(asked.get(), 1);
    assert_eq!(b.events(), ["batch"]);
    assert!(crate::log::batches(&b.lines())[0].open());
}
