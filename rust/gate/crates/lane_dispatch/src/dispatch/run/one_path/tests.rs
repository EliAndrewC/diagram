// A repair's turn is one path's at a time and is given back when dropped, and a lock that cannot be made holds no dispatch up.

use karo_os::tempdir::TempDir;

use super::{path, turn};

// Asserts POOL_TREES_KEPT_BUSY.repair_one_dispatcher.
#[test]
fn a_repair_s_turn_is_one_path_s_until_dropped() {
    let t = TempDir::new("t60-turn");
    let common = t.path().join(".git");
    assert!(path(&common, "r621").ends_with("karo-lane/agents/briefing/repair-r621.lock"));
    let first = turn(&common, "r621", 0.0);
    assert!(first.is_some());
    assert!(turn(&common, "r621", 0.0).is_none());
    assert!(turn(&common, "r622", 0.0).is_some());
    drop(first);
    assert!(turn(&common, "r621", 0.0).is_some());
    // marked as its brief begins, and under way until it is let go; the next turn clears a killed holder's mark
    let under_way = || karo_lane::lane_wake::briefing::under_way(&common);
    let briefs = turn(&common, "r621", 0.0).unwrap();
    assert!(under_way().is_empty());
    briefs.briefs();
    assert_eq!(under_way(), ["r621"]);
    drop(briefs);
    assert!(under_way().is_empty());
    std::fs::write(path(&common, "r621"), "briefing").unwrap();
    let next = turn(&common, "r621", 0.0);
    assert!(under_way().is_empty());
    drop(next);
    // its directory is a file, so no lock can be made, and the dispatch is not held up
    let blocked = t.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    turn(&blocked, "r621", 0.0).unwrap().briefs();
}
