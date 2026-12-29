// Whether a held tree's builder is gone, by what offers its task to a fresh one: the brief of a stopped task passes exactly where the
// runner's sweep offers it (`karo_queue`'s `handout::idle::stopped`), or the offer would be refused for good.

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use karo_queue::handout::idle::stopped;

// Whether nobody is in the held tree `tree` under `common` and nobody is being started there, at `now` with `proc`.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub(super) fn gone(common: &Path, (proc, now): (&Path, &str), tree: &Path) -> bool {
    let at = UNIX_EPOCH + Duration::from_secs_f64(karo_os::iso::parse(now).unwrap_or(0.0).max(0.0));
    stopped::left(common, proc, at, tree)
}

#[cfg(test)]
mod tests {
    use karo_os::tempdir::TempDir;
    use karo_text::builder_pool::{self, Tree};
    use serde_json::json;

    use super::gone;

    // Catches a tree read as left while its builder may still be starting or works in it, or as held once that builder is gone.
    // Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
    #[test]
    fn a_tree_is_left_once_its_builder_neither_starts_nor_works() {
        let t = TempDir::new("run-held-gone");
        let (common, proc) = (t.path().join(".git"), t.path().join("proc"));
        let (tree, other) = (t.path().join("b1"), t.path().join("b2"));
        let since = "2026-12-26T15:09:59Z";
        std::fs::create_dir_all(proc.join("77")).unwrap();
        std::fs::create_dir_all(&common).unwrap();
        std::fs::create_dir_all(&tree).unwrap();
        let held = Tree {
            tree: tree.clone(),
            feature: "9001".to_owned(),
            tasks: vec!["T01".to_owned()],
            since: since.to_owned(),
        };
        builder_pool::write(&common, &[held]).unwrap();
        let brief = json!({"event": "brief", "tree": tree, "utc": since, "hand": true});
        std::fs::write(
            common.join(karo_text::names::POOL_LOG),
            format!("{brief}\n"),
        )
        .unwrap();
        let (starting, later) = ("2026-12-26T15:12:00Z", "2026-12-26T15:35:00Z");
        assert!(!gone(&common, (&proc, starting), &tree));
        assert!(gone(&common, (&proc, later), &tree));
        assert!(!gone(&common, (&proc, later), &other));
        std::fs::write(proc.join("77/cmdline"), "claude\0-p\0").unwrap();
        std::os::unix::fs::symlink(&tree, proc.join("77/cwd")).unwrap();
        assert!(!gone(&common, (&proc, later), &tree));
    }
}
