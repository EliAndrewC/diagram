// `make pool-hold CATEGORY=` and `make open-tasks`: a category held, listed, counted and lifted, single holds left as they are, and each
// refusal.

use karo_lane::pool_hold;

use super::super::cli_with;
use crate::told::layout_world;
use crate::world::common_of;

// Catches a category's hold that is not listed or not lifted, and a lift that takes a task's own hold, with its own reason, along.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn a_category_is_held_listed_counted_and_lifted_a_single_hold_kept() {
    let (_dir, root) = layout_world("pool-hold-category");
    let common = common_of(&root);
    let ask = |vars: &[(&str, &str)]| {
        cli_with(&root, &|k: &str| {
            let own = vars.iter().find(|(n, _)| *n == k);
            own.map_or("", |(_, v)| v).to_owned()
        })
    };
    let own = ["9001 T01".to_owned()];
    pool_hold::set(&common, &own, "never on an API key", "2026-12-25T00:00:00Z").unwrap();
    let held = ask(&[
        ("CATEGORY", "F9001"),
        ("REASON", "maps first"),
        ("RUNNING", "goes-on"),
    ]);
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout.starts_with("on hold: F9001 since "),
        "{}",
        held.stdout
    );
    assert!(pool_hold::category::recorded(&common)[0].goes_on);
    let listed = ask(&[]).stdout;
    let both = listed.contains("pool-hold: 9001 T01 held since") && listed.contains(&held.stdout);
    assert!(both, "{listed}");
    let open = super::open(&root).stdout;
    let waits = pool_hold::category::waiting(&common)[0].1;
    let count = format!(", {waits} of them in a category on hold\non hold: F9001");
    assert!(waits > 0 && open.contains(&count), "{open}");
    let lift = [("CATEGORY", "F9001"), ("CLEAR", "1")];
    assert!(ask(&lift).stdout.contains("lifted F9001"));
    assert!(ask(&lift).stdout.contains("no such category"));
    let left = pool_hold::read(&common);
    assert_eq!((left.len(), left[0].name.as_str()), (1, "9001 T01"));
    assert!(super::open(&root)
        .stdout
        .ends_with(", 0 of them in a category on hold\n"));
}

// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn a_category_s_hold_is_refused_where_it_is_not_said_whole() {
    let (dir, root) = layout_world("pool-hold-category-no");
    let none = dir.path().join("none");
    for (vars, why) in [
        (
            &[("CATEGORY", "/map"), ("TASKS", "9001 T01")][..],
            "with no TASKS=",
        ),
        (
            &[("CATEGORY", "maps"), ("REASON", "maps first")],
            "maps is no category",
        ),
        (&[("CATEGORY", "/map")], "a hold states why"),
        (
            &[
                ("CATEGORY", "/map"),
                ("REASON", "maps first"),
                ("RUNNING", "on"),
            ],
            "RUNNING=on is neither",
        ),
        (&[("RUNNING", "ends")], "no category named"),
    ] {
        let said = cli_with(&root, &|k: &str| {
            let own = vars.iter().find(|(n, _)| *n == k);
            own.map_or("", |(_, v)| v).to_owned()
        });
        assert!(
            said.code == 2 && said.stderr.contains(why),
            "{}",
            said.stderr
        );
    }
    std::fs::create_dir_all(&none).unwrap();
    assert_eq!(super::open(&none).code, 2);
}
