// 477 T346: NO TREE FREE, NOTHING TO HAND OUT - the pool rule is quiet before it reads the take's refusal, the memory line, the
// count or the ranking. RED FIRST: with every builder tree held the old Stop still read the clone's take refusal (`Unfiled`, its
// wait line printed) and the memory line (`Refused`), and counted the runners' trees over the lane's repairs (88M of a 576M
// no-free-tree Stop, callgrind 2026-12-10) before the walk found no tree and said nothing.

use serde_json::json;

use super::full::memory;
use super::{judge, put, stop, world, Said};

// The world's one free tree (`c-b1`) held too: no builder tree is free.
fn none_free(dir: &std::path::Path, clone: &std::path::Path) {
    let pool = json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "451", "tasks": ["T6"], "since": ""},
    ]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
}

// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn with_no_tree_free_the_stop_is_quiet_before_the_memory_line_and_the_take_refusal() {
    let (dir, clone) = world("none-free", "T3 fix crates=rust/guard files=-\n");
    none_free(&dir, &clone);
    // past the memory line and a measurement's share: the old Stop said the handout's refusal (`Refused`) over no tree it could hand out
    memory(&clone, 6.5);
    assert_eq!(judge(&stop("done"), Some(&clone), 3), Said::Quiet);
    // the take refused for the clone's own commits: the old Stop said it (`Unfiled`), its wait line printed once
    crate::shared::clone_refused::record(&clone.join(".git"), "builder-tree: refused\n").unwrap();
    assert_eq!(judge(&stop("done"), Some(&clone), 3), Said::Quiet);
    // an escape with its reason passes as ever, recorded as escaped
    assert_eq!(
        judge(&stop("POOL_IDLE_OK: every tree is held"), Some(&clone), 3),
        Said::Escaped("every tree is held".to_owned())
    );
    // a tree freed: the memory line is read again
    crate::shared::clone_refused::clear(&clone.join(".git")).unwrap();
    put(
        &clone.join(".git/builder-pool.json"),
        &json!({"trees": [{"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""}]})
            .to_string(),
    );
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 3),
        Said::Refused(_)
    ));
}
