// A handoff of the task written after its builder ended is the session's answer; the builder's own, another task's and a source list are not.

use std::time::{Duration, UNIX_EPOCH};

use super::*;

// Would catch: a builder's own handoff, or S1911's for S191, read as the answer, so that a question nobody answered leaves the line.
// Asserts POOL_TREES_KEPT_BUSY.answered_taken_up.
#[test]
fn a_handoff_of_the_task_written_after_the_end_is_the_answer() {
    let dir = karo_os::tempdir::TempDir::new("answered");
    let common: &Path = &dir;
    let t = Tree {
        tree: common.join("b12"),
        feature: "standalone".to_owned(),
        tasks: vec!["S191".to_owned()],
        since: String::new(),
    };
    assert_eq!(answered(common, &t, 1000.0), None);
    let put = |name: &str, at: u64| {
        let p = common.join("karo-handoffs").join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs(at))
            .unwrap();
    };
    put("standalone-S191-build.md", 1001);
    put("standalone-S1911-notes.md", 2000);
    put("standalone-S191-sources.md", 2000);
    put("standalone-S191-docs.patch", 2000);
    assert_eq!(answered(common, &t, 1000.0), None);
    put("standalone-S191-notes.md", 1300);
    put("standalone-S191.md", 1200);
    assert_eq!(answered(common, &t, 1000.0), Some(1300.0));
}
