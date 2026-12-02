//! 463 T77: in the develop branch layout the coordinator's tree (`/diagram/.worktrees/coordinator`) is a worktree whose `.git` is a
//! FILE, so a ranking that read its pool at `<tree>/.git` read nothing: every held tree free, a task in flight offered again. The one
//! reader takes the registry, the lane's log and the queues' facts from the layout resolver's common directory (`/diagram/.git`).
//! 463 T006's case asks only for the ranking's first pick, which an empty pool also gives; this case holds the pick in flight.

use super::*;

fn git(root: &Path, args: &[&str]) {
    let ran = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

#[test]
fn in_the_new_layout_the_ranking_reads_the_held_trees_of_the_checkout_s_pool() {
    let dir = TempDir::new("policy-layout");
    let checkout = std::fs::canonicalize(dir.path()).unwrap().join("diagram");
    std::fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q"]);
    git(&checkout, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let coord = checkout.join(".worktrees/coordinator");
    let at = coord.to_string_lossy().into_owned();
    git(&checkout, &["worktree", "add", "-q", "--detach", &at]);
    assert!(coord.join(".git").is_file());
    put(
        &coord.join("specs/451-x/tasks.md"),
        "- [x] T1 landed\n- [ ] T3 open\n- [ ] T4 open\n",
    );
    put(
        &coord.join("specs/451-x/queue.txt"),
        "T3 fix jobs=1 files=a\nT4 fix jobs=1 files=b\n",
    );
    let b0 = checkout
        .join(".worktrees/b0")
        .to_string_lossy()
        .into_owned();
    let b1 = checkout
        .join(".worktrees/b1")
        .to_string_lossy()
        .into_owned();
    crate::builder_pool::write(
        &checkout.join(".git"),
        &[
            tree(&at, "", &[crate::builder_pool::COORDINATOR]),
            tree(&b0, "451", &["T3"]),
            tree(&b1, "", &[]),
        ],
    )
    .unwrap();
    let r = ranked(&coord, "");
    // the held tree is read: T3 is in flight, so T4 is the pick
    assert_eq!(r.held, vec![tree(&b0, "451", &["T3"])]);
    assert_eq!(names(&r.work), vec!["451 T4".to_owned()]);
}

/// Today's clone, its `.git` a directory: the same pool read at `<clone>/.git`, the same ranking.
#[test]
fn in_today_s_clone_the_ranking_reads_the_held_trees_of_its_own_pool() {
    let dir = TempDir::new("policy-layout-today");
    let clone = std::fs::canonicalize(dir.path()).unwrap().join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [x] T1 landed\n- [ ] T3 open\n- [ ] T4 open\n",
    );
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix jobs=1 files=a\nT4 fix jobs=1 files=b\n",
    );
    let b0 = format!("{}-b0", clone.display());
    crate::builder_pool::write(&clone.join(".git"), &[tree(&b0, "451", &["T3"])]).unwrap();
    let r = ranked(&clone, "");
    assert_eq!(r.held, vec![tree(&b0, "451", &["T3"])]);
    assert_eq!(names(&r.work), vec!["451 T4".to_owned()]);
}
