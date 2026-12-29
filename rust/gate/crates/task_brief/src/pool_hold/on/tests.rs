// `make pool-hold ON=`: a feature's task, a standalone one and a whole feature held on conditions, with no file of the tree changed.

use karo_lane::pool_hold;

use super::super::cli_with;
use crate::told::layout_world;
use crate::world::common_of;

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_on_a_condition_is_set_added_to_listed_and_refused_where_it_would_hold_nothing() {
    let (_dir, root) = layout_world("pool-hold-on");
    let common = common_of(&root);
    let ask = |tasks: &str, on: &str, reason: &str, until: &str| {
        cli_with(&root, &|k: &str| {
            match k {
                "TASKS" => tasks,
                "ON" => on,
                "REASON" => reason,
                "UNTIL" => until,
                _ => "",
            }
            .to_owned()
        })
    };
    let why = "its own work";
    // SC-009: a feature's task and a standalone one alike
    let held = ask("9001 T01 S5", "session", why, "");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(held
        .stdout
        .starts_with("pool-hold: held 9001 T01, standalone S5 on session - "));
    assert_eq!(ask("9001", "F9001 session", why, "").code, 0);
    // held again, a condition joins the one it has
    assert_eq!(ask("9001 T01", "F9001", why, "").code, 0);
    let all = pool_hold::read(&common);
    assert_eq!(
        pool_hold::holding(&all, "9001 T01").unwrap().on,
        ["session", "F9001"]
    );
    assert_eq!(pool_hold::holding(&all, "9001 T09").unwrap().name, "9001");
    let listed = ask("", "", "", "").stdout;
    assert!(listed.contains("9001 T01 held since "), "{listed}");
    let on = " on session, F9001 - its own work";
    assert!(listed.contains(on), "{listed}");
    pool_hold::set(&common, &["9001 T02".to_owned()], "the GM's go", "u").unwrap();
    for (tasks, on, reason, until, said) in [
        ("9001 T03", "GM", why, "", "ON=GM is no condition"),
        ("9001 T03", "F8888", why, "", "would hold nothing"),
        (
            "9001 T02",
            "F9001",
            why,
            "",
            "is held already (the GM's go)",
        ),
        ("9001 T03", "session", "go", "", "a hold states why"),
        ("T03", "session", why, "", "names no feature"),
        ("", "session", why, "", "ON= goes with the tasks"),
        (
            "9001 T03",
            "session",
            why,
            "2099-01-01T00:00Z",
            "with no UNTIL=",
        ),
    ] {
        let no = ask(tasks, on, reason, until);
        assert!(no.code == 2 && no.stderr.contains(said), "{}", no.stderr);
    }
    // `session` names the end of a hold set with none: it lifts nothing by itself
    assert_eq!(ask("9001 T02", "session", "the GM's go", "").code, 0);
    let all = pool_hold::read(&common);
    assert_eq!(
        pool_hold::holding(&all, "9001 T02").unwrap().on,
        ["session"]
    );
}

mod status_out_of_git;
