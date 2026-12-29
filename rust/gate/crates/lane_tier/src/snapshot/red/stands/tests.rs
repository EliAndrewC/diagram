// Which snapshot a repair handed in since stands for.

use karo_gate_core::ci::fixtures::{commit, git};
use karo_gate_core::record::repo::utc_now;
use karo_lane::lane_log::write;
use serde_json::json;

use super::*;
use crate::tier::DEVELOP_RED;

// Would catch a red passed over as mended since where git could not say whether its snapshot holds the mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_joins_a_repair_only_where_git_says_its_snapshot_lacks_it() {
    let dir = karo_os::tempdir::TempDir::new("stands-lacks");
    let root = dir.path().to_path_buf();
    let _dir = karo_gate_task_tree::told::empty(dir, &root);
    commit(&root, "a.txt", "a\n");
    let cut = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "b.txt", "b\n");
    let mend = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &mend]);
    let common = root.join(".git");
    let units = ["crate_b".to_owned()];
    let entry = write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: "check-1".to_owned(),
        why: DEVELOP_RED.to_owned(),
        units: units.to_vec(),
        attempt: String::new(),
    };
    let id = write::file(&common, "2026-12-22T00:00:00Z", &entry).unwrap();
    let done = json!({"event": "done", "tree": "/x/b2", "detail": format!("main {id}"), "commit": mend,
        "repair_of": id, "base": "staged", "utc": utc_now()});
    std::fs::write(common.join(karo_text::names::POOL_LOG), format!("{done}\n")).unwrap();
    let joined = |s: &str| on(&common, &root, s, DEVELOP_RED, &units).map(|s| s.id);
    assert_eq!(joined(&cut), Some(id));
    assert_eq!(joined(&mend), None);
    assert_eq!(joined(&"f".repeat(40)), None);
}
