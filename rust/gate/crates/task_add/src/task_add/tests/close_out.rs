// A close-out's fix round filed with `CLOSE_OUT=T<n>` is held from the run list, never joined to it, and the close-out's own brief
// of it lifts the hold, so that the lane's runner never briefs it first.

use super::*;
use karo_gate_core::ci::fixtures::task_files;

const ROUND: &str = "[kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/v.md, the findings set aside";

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_close_out_s_fix_round_is_held_from_the_run_list_until_its_brief() {
    use karo_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-close-out");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 listed\n",
    );
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (true, 2, 10)).unwrap();
    let env = super::env_of(&[("TASK_CLOSE_OUT", " T05 ")]);
    let said = super::super::cli_with(&words(&["9001"]), &root, ROUND, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let held = pool_hold::read(&common);
    assert_eq!(held.len(), 1, "{}", said.stdout);
    let (_, id) = held[0].name.split_once(' ').unwrap();
    let line = format!("task-add: 9001 {id} is held from the run list for T05's close-out, whose brief takes it - make builder-brief T={id} F=9001 KIND=fix CLOSE_OUT=T05\n");
    assert!(said.stdout.contains(&line), "{}", said.stdout);
    assert_eq!(pool_hold::run::read(&common).unwrap().tasks, ["9001 T01"]);
    // it ends by itself a day on, where its close-out never briefs it.
    let day = pool_hold::read(&common)[0].until.unwrap();
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let left = day as f64 - karo_os::iso::now();
    assert!((86_000.0..=86_400.0).contains(&left), "{left}");
    // the brief's take of a tree lifts it
    let lifted = karo_gate_task_tree::go::go(&common, &[id.to_owned()], "9001-x");
    assert!(lifted.contains("lifted"), "{lifted}");
    assert!(pool_hold::read(&common).is_empty());

    // the same title with no CLOSE_OUT= joins the list's end, as any tooling filing of the session
    let plain = cli(&words(&["9001"]), &root, ROUND);
    assert!(
        plain.stdout.contains("joins the end of the run list"),
        "{}",
        plain.stdout
    );
}
