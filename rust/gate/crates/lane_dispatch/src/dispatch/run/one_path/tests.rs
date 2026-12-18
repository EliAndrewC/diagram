// 489 T60: a repair's turn is one path's at a time, given back when dropped, and a lock that cannot be made holds no dispatch up.

use l7r_shared::tempdir::TempDir;

use super::{path, turn};

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_s_turn_is_one_path_s_until_dropped() {
    let t = TempDir::new("t60-turn");
    let common = t.path().join(".git");
    assert!(path(&common, "r621").ends_with("l7r-lane/agents/briefing/repair-r621.lock"));
    let first = turn(&common, "r621", 0.0);
    assert!(first.is_some());
    assert!(turn(&common, "r621", 0.0).is_none());
    assert!(turn(&common, "r622", 0.0).is_some());
    drop(first);
    assert!(turn(&common, "r621", 0.0).is_some());
    // its directory a file: no lock made, the dispatch not held up
    let blocked = t.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    assert!(turn(&blocked, "r621", 0.0).is_some());
}
