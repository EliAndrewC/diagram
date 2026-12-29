// A git start whose tries are spent (`karo_os::spawn`) is never read as an empty answer where that answer steers a write: a tree's
// held paths, a branch's tip.

use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{ExitStatus, Output};

use super::super::base::tip_of;
use super::super::{differing, held, held_of};
use karo_gate_core::ci::fixtures::{commit, git, held_repo, put};

// A git start that failed, as one does with a bad address.
fn unstarted() -> io::Result<Output> {
    Err(io::Error::from_raw_os_error(14))
}

// A run that exited `code` having printed `out`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the io::Result a git start returns, the type every reader under test takes"
)]
fn ran(code: i32, out: &str) -> io::Result<Output> {
    Ok(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.as_bytes().to_vec(),
        stderr: Vec::new(),
    })
}

#[test]
fn a_status_that_did_not_start_holds_the_tree_and_says_why() {
    // a parked tree whose status could not be read is held, or the handout would check it out over its work
    let held = held_of(unstarted(), &|_| Vec::new());
    assert_eq!(
        held,
        ["(git status did not start: Bad address (os error 14) - its paths unread, so the tree is held)"]
    );
    // a status that ran: its paths, those `differing` keeps
    let ran = held_of(ran(0, " M a.py\0?? b.py\0"), &|p| {
        assert_eq!(p, ["a.py", "b.py"]);
        vec!["b.py".to_owned()]
    });
    assert_eq!(ran, ["b.py"]);
}

#[test]
fn paths_whose_blobs_could_not_be_read_all_differ() {
    let unread = || Err("git: Bad address".to_owned());
    let ids =
        |a: Option<&str>, b: Option<&str>| Ok(vec![a.map(str::to_owned), b.map(str::to_owned)]);
    let of = |here, there| differing(&["a", "b"], here, there);
    assert_eq!(of(unread(), unread()), ["a", "b"]);
    assert_eq!(of(ids(Some("1"), None), unread()), ["a", "b"]);
    assert_eq!(of(ids(Some("1"), Some("2")), ids(Some("1"), None)), ["b"]);
    // gone from both: nothing to lose
    assert!(of(ids(Some("1"), None), ids(Some("1"), None)).is_empty());
}

#[test]
fn a_branch_tip_git_could_not_read_is_said_never_read_as_missing() {
    let clone = Path::new("/c");
    assert_eq!(
        tip_of(unstarted(), "refs/heads/staging", clone, ""),
        Err("builder-tree: refused - no tree handed out: refs/heads/staging could not be read in /c: git did not start (Bad address (os error 14)) - run it again\n".to_owned())
    );
    assert_eq!(
        tip_of(ran(0, "abc\n"), "refs/heads/staging", clone, ""),
        Ok("abc".to_owned())
    );
    assert_eq!(
        tip_of(ran(1, ""), "refs/heads/develop", clone, "a builder's tree starts at develop and "),
        Err("builder-tree: refused - no tree handed out: a builder's tree starts at develop and refs/heads/develop does not exist in /c - make tiers-init makes it\n".to_owned())
    );
}

#[test]
fn unmerged_paths_git_could_not_read_refuse_never_read_as_resolved() {
    use super::super::keep::{kept_of, unmerged_of};
    // a git that did not start is not the same as no path unmerged, or a resolve door that exited 0 over a conflict it left would
    // report the conflict resolved
    let unread = unmerged_of(unstarted());
    assert_eq!(
        unread,
        Err("\n  its unmerged paths could not be read: git did not start (Bad address (os error 14)) - run it again".to_owned())
    );
    assert_eq!(kept_of(0, "", unread.clone()), unread);
    assert_eq!(kept_of(3, "", unread.clone()), unread);
    // a read that ran: its paths, and the door's word held to them
    assert_eq!(
        unmerged_of(ran(0, "a.md\nb.sh\n")),
        Ok(vec!["a.md".to_owned(), "b.sh".to_owned()])
    );
    assert_eq!(kept_of(0, "", Ok(Vec::new())), Ok(Vec::new()));
    assert_eq!(
        kept_of(3, "", Ok(vec!["b.sh".to_owned()])),
        Ok(vec!["b.sh".to_owned()])
    );
    assert_eq!(
        kept_of(0, "it said\n", Ok(vec!["b.sh".to_owned()])),
        Err(
            "\n  its conflict's rules could not be asked (land --keep resolve): it said".to_owned()
        )
    );
}

#[test]
fn a_worktree_list_git_could_not_read_refuses_the_adopt_never_reads_as_no_worktree() {
    use super::super::standing::{builder_tree_of, listed_of};
    // a git that did not start is not the same as no worktree listed, or an adopt of a real builder's tree would be refused as "not
    // a builder's worktree"
    assert_eq!(
        listed_of(unstarted(), Path::new("/c")),
        Err("builder-tree-adopt: refused - the worktrees of /c could not be listed: git did not start (Bad address (os error 14)) - run it again\n".to_owned())
    );
    assert_eq!(
        listed_of(ran(0, "worktree /c/t\n"), Path::new("/c")),
        Ok("worktree /c/t".to_owned())
    );
    // the adopt's own read of it: the listing's refusal stands as the adopt's, never "not a builder's worktree"
    let why = "builder-tree-adopt: refused - the worktrees of /c could not be listed\n".to_owned();
    assert_eq!(
        builder_tree_of(Err(why.clone()), "/c/t", &[], Path::new("/c")),
        Err(why)
    );
}

#[test]
fn a_config_setting_git_could_not_read_is_left_never_rewritten() {
    use super::super::large::owed;
    // a git that did not start is not the same as the setting unset, or it would be written again under the same load; it is left
    // to the next handout, as a failed write is
    assert!(!owed(unstarted(), "true"));
    assert!(!owed(ran(0, "true\n"), "true"));
    assert!(owed(ran(1, ""), "true"));
    assert!(owed(ran(0, "false\n"), "true"));
}

#[test]
fn a_git_directory_git_could_not_start_to_name_is_said_never_guessed() {
    // the crate's git given as a program that cannot start ([`karo_gate_task_base::with_git`])
    let dir = karo_os::tempdir::TempDir::new("gate-task-no-git");
    let named = karo_gate_task_base::with_git(dir.path().join("no-such-git"), || {
        super::super::tree_git_dir(dir.path())
    });
    let why = named.unwrap_err();
    assert!(
        why.starts_with(&format!(
            "git did not start to name {}'s git directory: ",
            dir.path().display()
        )),
        "{why}"
    );
    // outside a repository git starts and says so: its own words, never a guessed directory
    let _told = crate::told::repo("gate-task-elsewhere");
    let outside = super::super::tree_git_dir(dir.path()).unwrap_err();
    assert!(outside.starts_with("git could not name "), "{outside}");
}

// Would catch a git started again for each uncommitted path (S1605: thousands of them, a git each, at one hand-in), and a path told by
// its neighbor's answer.
#[test]
fn a_tree_s_paths_are_asked_together_and_those_the_target_holds_are_no_loss() {
    let asked_of = |tag: &str, paths: usize| {
        let dir = held_repo(tag);
        for n in 0..paths {
            commit(&dir, &format!("f{n:02}.md"), &format!("{n}\n"));
        }
        // the target holds every file; HEAD holds none of them, and one stands otherwise in the tree
        git(&dir, &["branch", "target"]);
        for n in 0..paths {
            std::fs::remove_file(dir.join(format!("f{n:02}.md"))).unwrap();
        }
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", "none"]);
        for n in 0..paths {
            put(&dir, &format!("f{n:02}.md"), &format!("{n}\n"));
        }
        put(&dir, "f01.md", "mine\n");
        let before = karo_os::testkit::git::asked();
        assert_eq!(held(&dir, "target"), ["f01.md"]);
        karo_os::testkit::git::asked() - before
    };
    assert_eq!(asked_of("held-few", 3), asked_of("held-many", 30));
}

// Catches a new directory left unopened, whose files would then not be named as work the tree holds, and `-uall` asked where the plain
// status names every path already: it opens every directory of the tree.
#[test]
fn a_status_is_asked_again_only_where_it_names_a_new_directory() {
    let asked = |plain: &'static str| {
        let times = std::cell::Cell::new(0);
        let ask = |new: &str| {
            times.set(times.get() + 1);
            if new == "-uall" {
                "every path"
            } else {
                plain
            }
        };
        let said = crate::builder_tree::every_path(ask, |s| s.as_bytes());
        (said, times.get())
    };
    for plain in ["", " M a.rs\n?? new.rs\n", " M a.rs\0?? new.rs\0"] {
        assert_eq!(asked(plain), (plain, 1));
    }
    let named = [" M a.rs\n?? new/\n", "?? new/\0", "?? \"n\\303\\251w/\"\n"];
    for plain in named {
        assert_eq!(asked(plain), ("every path", 2));
    }
}
