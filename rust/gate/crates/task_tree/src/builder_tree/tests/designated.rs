// The builder count under `make designate`.

use super::{common_of, env, pool_of, words};
use crate::builder_tree::run;
use crate::told::layout_world;

// Would catch: trees left by work outside the designated set filling the builder count, so that no member starts, one of them handed to a
// member or emptied, and one with a builder in it or a member's own not counted.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_tree_left_by_work_outside_the_designated_set_counts_nothing_and_keeps_its_work() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let (dir, root) = layout_world("pool-count-designated");
    let mut e = env(&dir);
    (e.cap, e.builders) = (2, 2);
    for t in ["T01", "T02"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    let common = common_of(&root);
    let left = pool_of(&root);
    std::fs::write(left[0].tree.join("kept.txt"), "its work").unwrap();
    let designate = |names: &[&str]| {
        let d = Designated {
            names: names.iter().map(|n| (*n).to_owned()).collect(),
            ..Designated::default()
        };
        change(&common, |was| *was = Some(d)).unwrap();
    };
    let brief = |utc: &str| {
        let mut log = String::new();
        for t in &left {
            log += &format!("{{\"utc\":\"{utc}\",\"event\":\"brief\",\"tree\":\"{}\",\"detail\":\"9001 {}\"}}\n", t.tree.display(), t.tasks[0]);
        }
        std::fs::write(common.join("builder-pool.log"), log).unwrap();
    };
    let mut pool = pool_of(&root);
    for t in pool.iter_mut().filter(|t| !t.tasks.is_empty()) {
        t.since = "2026-11-26T12:00:00Z".to_owned();
    }
    karo_text::builder_pool::write(&common, &pool).unwrap();
    brief("2026-11-26T12:00:01Z");
    // both are the set's own work: they count
    designate(&["9001"]);
    let full = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(full.code, 2, "{}", full.stdout);
    // both outside: a tree more is made beside them
    designate(&["9001 T03", "9001 T04", "9001 T05"]);
    for t in ["T03", "T04"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert!(left
            .iter()
            .all(|l| !r.stdout.contains(&*l.tree.to_string_lossy())));
    }
    assert!(left[0].tree.join("kept.txt").exists());
    let held = pool_of(&root);
    assert!(left
        .iter()
        .all(|l| held.iter().any(|h| h.tree == l.tree && h.tasks == l.tasks)));
    // the members' own trees fill the count
    let full = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(full.code, 2, "{}", full.stdout);
}
