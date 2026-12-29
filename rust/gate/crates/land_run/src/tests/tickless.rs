// A tickless landing: a lane batch whose every hand-in completes nothing (each task on a `Leaves open:` line) lands its work with
// `T=` empty under `KARO_LANE_BATCH`, gated and pushed, nothing ticked. Elsewhere an empty `T=` is the usage refusal.

use super::*;

// The landing of no task: gated and pushed, no tick commit made, and it says it ticked nothing.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_landing_of_no_task_pushes_and_ticks_nothing() {
    let fx = fx("land-tickless");
    fx.in_delta("work.txt", "w\n");
    let rc = fx
        .land
        .land(&fx.root.join("specs/open/features/449-x"), &[], NOTE);
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(
        out.ends_with("land: the work landed - no task ticked\n"),
        "{out}"
    );
    assert!(err.is_empty(), "{err}");
    assert!(!fx.subjects().contains("ticked (make land)"));
    let tasks = listed(&fx.root, "specs/open/features/449-x");
    assert_eq!(tasks, TASKS);
    assert!(fx.log().contains("sync-with-main.sh done"));
}

// `main` takes an empty `T=` only under `KARO_LANE_BATCH` and only in the lane's tree, never by `LAND_HERE_OK`: there it reaches
// the landing (whose first pass raises on the unreadable tasks.md), elsewhere a refusal (2).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
// Asserts LANDING_ONLY_IN_LANE.tickless_in_lane_alone.
#[test]
fn main_takes_an_empty_t_only_for_a_lane_batch_in_the_lane_s_tree() {
    let fx = fx("land-tickless-main");
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = ["449".to_owned(), String::new()];
    let batch = karo_text::env::Rooted::with(".", &[("KARO_LANE_BATCH", "449-1")]);
    let none = karo_text::env::Rooted::with(".", &[]);
    let escaped = karo_text::env::Rooted::with(
        ".",
        &[
            ("KARO_LANE_BATCH", "449-1"),
            ("LAND_HERE_OK", "the lane is down"),
        ],
    );
    let main = |base: &karo_text::env::Rooted| {
        super::super::main(&args, &fx.root, NOTE, &scripts, &nothing, base)
    };
    assert_eq!(main(&none), Ok(2));
    // not the lane's tree: the route refuses before anything runs
    assert_eq!(main(&batch), Ok(2));
    // ...nor by the hand landing's escape: a tickless landing is the lane's alone
    assert_eq!(main(&escaped), Ok(2));
    super::super::route::tests::adopt(&fx.root, &fx.root);
    // a list that cannot be read, as an older feature may hold one
    let list = fx.root.join("specs/open/features/449-x/tasks.md");
    std::fs::write(&list, "# Tasks\n").unwrap();
    let unread = std::os::unix::fs::PermissionsExt::from_mode(0o000);
    std::fs::set_permissions(&list, unread).unwrap();
    assert_eq!(main(&none), Ok(2));
    assert!(main(&batch).is_err());
}
