// 490 T62: a close-out's fix round filed with `CLOSE_OUT=T<n>` is held from the run list, never joined to it, and the close-out's
// own brief of it lifts the hold - so the lane's runner never briefs it first.

use super::*;

const ROUND: &str = "[kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/v.md, the findings set aside";

#[test]
fn a_close_out_s_fix_round_is_held_from_the_run_list_until_its_brief() {
    use l7r_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-close-out");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 listed\n");
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (true, 2, 10)).unwrap();
    let env = crate::tests::env_of(&[("TASK_CLOSE_OUT", " T05 ")]);
    let said = super::super::cli_with(&words(&["9001"]), &root, ROUND, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let held = pool_hold::read(&common);
    assert_eq!(held.len(), 1, "{}", said.stdout);
    let (_, id) = held[0].name.split_once(' ').unwrap();
    let line = format!("task-add: 9001 {id} is held from the run list for T05's close-out, whose brief takes it - make builder-brief T={id} F=9001 KIND=fix CLOSE_OUT=T05\n");
    assert!(said.stdout.contains(&line), "{}", said.stdout);
    assert_eq!(pool_hold::run::read(&common).unwrap().tasks, ["9001 T01"]);
    // the brief's take of a tree lifts it
    let lifted = l7r_gate_task_tree::go::go(&common, &[id.to_owned()], "9001-x");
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
