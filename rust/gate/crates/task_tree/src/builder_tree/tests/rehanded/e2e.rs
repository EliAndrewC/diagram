// The take kept on real `git`: a batch's next fix-up beside the last one's stopped merge. The repository that the other takes stand on
// is described in memory (`told`) and starts no `git`, and it cannot hold a merge under way.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::plain_first;
use crate::builder_tree::Env;
use crate::told::staged;
use crate::world::{common_of, layout_world, pool_of, words};

// A batch's next fix-up, its tasks' tree still held for the last one's stopped merge into `staging`, is handed out at the batch,
// never in that merge and never made to wait on it: another tree while that merge's builder is at work there, the first one left to
// them under a hold of its own name. Where that builder is gone, the merge is put back and its tree released.
// Stands on real `git`: a merge stopped part way is git's own state (`MERGE_HEAD`, its index and its files).
#[test]
fn a_next_fix_up_s_take_never_waits_on_the_last_one_s_stopped_merge() {
    use crate::builder_tree::stopped_merge::{mark, of, release, stands, Owed};
    const AT: &str = "refs/karo/batch/lane-1";
    let (dir, root) = layout_world("pool-rehand-merge");
    let (tree, [c1, s1]) = plain_first(&root, &staged(&dir));
    git(&root, &["update-ref", AT, &c1]);
    let take = |e: &Env| {
        let at = format!("at={AT}");
        crate::builder_tree::run(&words(&["take", "T01", "9001", &at]), &root, e)
    };
    // no merge owed: the hold handed back as it stands
    let same = take(&staged(&dir));
    assert!(same.stderr.contains("already holds it"), "{}", same.stderr);
    git(&tree, &["checkout", "-q", "-f", "--detach", &s1]);
    commit(&tree, "other.txt", "the batch's\n");
    let other = git(&tree, &["rev-parse", "HEAD"]);
    git(&tree, &["checkout", "-q", "--detach", &s1]);
    git(&tree, &["merge", "-q", "--no-commit", "--no-ff", &other]);
    put(&tree, "other.txt", "half resolved\n");
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: other,
    };
    mark(&tree, &owed).unwrap();
    assert_eq!(of(&tree), Some(owed));
    // a process stands in the tree: its builder's
    let proc = dir.path().join("proc");
    std::fs::create_dir_all(proc.join("4242")).unwrap();
    std::os::unix::fs::symlink(&tree, proc.join("4242/cwd")).unwrap();
    let busy = take(&Env {
        proc,
        ..staged(&dir)
    });
    assert_eq!(busy.code, 0, "{}", busy.stderr);
    assert!(busy.stderr.contains("stays with"), "{}", busy.stderr);
    let second = PathBuf::from(busy.stdout.trim());
    assert_ne!(second, tree);
    assert_eq!(git(&second, &["rev-parse", "HEAD"]), c1);
    let hold = |at: &Path| {
        let all = pool_of(&root);
        all.iter().find(|t| t.tree == at).unwrap().tasks.join(",")
    };
    assert_eq!(hold(&tree), "r1-merge");
    assert_eq!(hold(&second), "T01");
    assert!(stands(&tree));
    let half = std::fs::read_to_string(tree.join("other.txt")).unwrap();
    assert_eq!(half, "half resolved\n");
    // the line the watchdog finds the hold's repair by, once its builder is gone
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let briefed = log.lines().any(|l| {
        l.contains("\"event\":\"brief\"")
            && l.contains("\"detail\":\"9001 r1-merge\"")
            && l.contains("\"repair\":\"r1\"")
    });
    assert!(briefed, "{log}");
    // the first builder's own command is refused, never the next fix-up's tree handed in
    let moved = |cwd: &Path| {
        let trees = pool_of(&root);
        crate::builder_tree::stopped_merge::moved_on(cwd, &trees, (&words(&["T01"]), "9001"))
    };
    let no = moved(&tree).unwrap().stderr;
    assert!(no.contains("NOTHING IS OWED"), "{no}");
    assert!(moved(&second).is_none());
    // a hand-in of the merge under way when the hold moved frees its own tree alone
    let p = crate::builder_tree::pool(&root).ok().unwrap();
    let _ = release(&p, &tree, (&words(&["T01"]), "9001"), &staged(&dir));
    assert_eq!(of(&tree), None);
    assert!(pool_of(&root).iter().all(|t| t.tasks != ["r1-merge"]));
    assert_eq!(hold(&second), "T01");
    // a merge whose builder is gone: its tree put back and freed
    let owed = Owed {
        repair: "r2".to_owned(),
        batch: "lane-1".to_owned(),
        commit: c1.clone(),
    };
    mark(&second, &owed).unwrap();
    let next = take(&Env {
        proc: dir.path().join("no-proc"),
        ..staged(&dir)
    });
    assert_eq!(next.code, 0, "{}", next.stderr);
    let why = "put back and released";
    assert!(next.stderr.contains(why), "{}", next.stderr);
    let held = PathBuf::from(next.stdout.trim());
    assert_eq!(git(&held, &["rev-parse", "HEAD"]), c1);
    assert_eq!(git(&held, &["status", "--porcelain"]), "");
    assert_eq!(of(&second), None);
}
