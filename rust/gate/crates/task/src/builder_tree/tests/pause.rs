//! THE HANDOUT PAUSE (463 T117, plan D7): `pause` refuses every new handout, naming the cutover and the unpause, while a tree a task
//! already holds is still handed back; a second pause keeps the first's start; `unpause` ends it, saying the minutes no handout was
//! taken (the drain's cost, D7), and each is a line on the pool's log; an unpause with no pause is a quiet exit 0.

use super::{common_of, env, layout_world, words};
use crate::builder_tree::run;

#[test]
fn a_pause_refuses_a_new_handout_hands_a_held_tree_back_and_ends_at_the_unpause() {
    let (dir, root) = layout_world("pool-pause");
    let mut e = env(&dir);
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    let paused = run(&words(&["pause"]), &root, &e);
    assert_eq!(paused.code, 0, "{}", paused.stderr);
    assert_eq!(paused.stderr, "builder-tree: handouts paused for the develop branch layout's cutover since 2026-11-26T12:00:00Z (463 D7): make builder-tree refuses a new tree until make layout-unpause\n");
    // the tree T01 holds comes back: its builder finishes its task, the drain's point
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // a task holding none is refused, the cutover and the unpause named
    let none = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    assert_eq!(none.stderr, "builder-tree: refused - no tree handed out: handouts are paused for the develop branch layout's cutover since 2026-11-26T12:00:00Z (make layout-pause, 463 D7: the cutover waits for every pool tree to be free); a tree a task already holds is still handed back. It ends at make layout-unpause, which the cutover's end runs (step 8)\n");
    // a second pause keeps the first's start
    e.now = "2026-11-26T12:10:00Z".to_owned();
    let twice = run(&words(&["pause"]), &root, &e);
    assert_eq!(twice.code, 0);
    assert_eq!(twice.stderr, "builder-tree: handouts already paused since 2026-11-26T12:00:00Z - make layout-unpause ends it\n");
    e.now = "2026-11-26T12:47:30Z".to_owned();
    let ended = run(&words(&["unpause"]), &root, &e);
    assert_eq!(ended.code, 0, "{}", ended.stderr);
    assert_eq!(ended.stderr, "builder-tree: handouts unpaused - paused since 2026-11-26T12:00:00Z, 47 minutes with no new tree handed out (463 D7's drain)\n");
    assert_eq!(run(&words(&["take", "T02", "9001-x"]), &root, &e).code, 0);
    let log =
        std::fs::read_to_string(common_of(&root).join(l7r_shared::builder_queue::LOG)).unwrap();
    assert!(log.contains("\"event\":\"pause\"") && log.contains("\"event\":\"unpause\""));
    assert!(log.contains("\"detail\":\"47 minutes\""), "{log}");
    // nothing paused: said, exit 0
    let idle = run(&words(&["unpause"]), &root, &e);
    assert_eq!(idle.code, 0);
    assert_eq!(
        idle.stderr,
        "builder-tree: handouts are not paused - nothing to end\n"
    );
}

#[test]
fn a_pause_whose_marker_reads_no_time_still_refuses_and_its_unpause_counts_no_minutes() {
    let (dir, root) = layout_world("pool-pause-blank");
    let e = env(&dir);
    std::fs::write(
        common_of(&root).join(crate::builder_tree::pause::MARKER),
        "",
    )
    .unwrap();
    let none = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    assert!(none
        .stderr
        .contains("paused for the develop branch layout's cutover since an unread time"));
    let ended = run(&words(&["unpause"]), &root, &e);
    assert_eq!(ended.stderr, "builder-tree: handouts unpaused - paused since an unread time, its minutes unknown (463 D7's drain)\n");
}

#[test]
fn a_pause_that_cannot_be_written_or_ended_is_refused_and_said() {
    use std::os::unix::fs::PermissionsExt as _;
    let (dir, root) = layout_world("pool-pause-fail");
    let e = env(&dir);
    let marker = common_of(&root).join(crate::builder_tree::pause::MARKER);
    // a directory where the marker goes: no pause read, none written
    std::fs::create_dir(&marker).unwrap();
    let unwritten = run(&words(&["pause"]), &root, &e);
    assert_eq!(unwritten.code, 2);
    assert!(unwritten
        .stderr
        .starts_with("builder-tree: the pause was not written ("));
    std::fs::remove_dir(&marker).unwrap();
    assert_eq!(run(&words(&["pause"]), &root, &e).code, 0);
    // the common directory read-only: the marker cannot be removed, the pause stands
    let git_dir = common_of(&root);
    std::fs::set_permissions(&git_dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let unended = run(&words(&["unpause"]), &root, &e);
    std::fs::set_permissions(&git_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(unended.code, 2);
    assert!(unended
        .stderr
        .starts_with("builder-tree: the pause was not ended ("));
    assert!(marker.is_file());
}
