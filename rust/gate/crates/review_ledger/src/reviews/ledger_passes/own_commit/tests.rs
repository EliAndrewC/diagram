// The working tree's ledger after a commit of one cycle's rows, and the commit's refusals.

use std::path::Path;

use super::{
    attempt, commit, commit_each, commit_under, io, tree_after, tries, with_rows, written, At,
};
use crate::reviews::git;
use crate::reviews::tests::{commit as commit_all, dir, held, put, repo};

fn rows(rs: &[&str]) -> Vec<String> {
    rs.iter().map(|r| (*r).to_owned()).collect()
}

// Asserts WHO_MAY_WRITE_WHERE.ledger_by_tool.
#[test]
fn the_tree_keeps_the_other_rows_after_the_committed_text() {
    let head = "h\n";
    let committed = with_rows(head, &rows(&["mine"]));
    assert_eq!(committed, "h\nmine\n");
    // the other's row written first, mine after it: mine moves up into the committed text, the other's follows
    assert_eq!(
        tree_after("h\nother\nmine\n", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nother\n")
    );
    // a row twice in the tree: one is mine, the other stays
    assert_eq!(
        tree_after("h\nmine\nmine", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nmine")
    );
    // a tree that does not open with HEAD's text is left as it is
    assert_eq!(
        tree_after("x\nmine\n", head, &committed, &rows(&["mine"])),
        None
    );
    // a text with no last newline is given one before the rows
    assert_eq!(with_rows("h", &rows(&["a", "b"])), "h\na\nb\n");
    assert_eq!(with_rows("", &rows(&["a"])), "a\n");
}

#[test]
fn a_ledger_in_no_repository_or_with_no_head_is_refused() {
    let d = dir("own-commit-refused");
    let ledger = d.join(".tooling/logs/review-ledger.md");
    let _in_memory = karo_os::testkit::git::elsewhere();
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    std::fs::write(&ledger, "h\n").unwrap();
    let outside = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(outside.contains("git rev-parse --show-prefix"), "{outside}");
    held(&d);
    let unborn = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(unborn.contains("git rev-parse --verify HEAD"), "{unborn}");
}

#[test]
fn each_failing_step_says_its_own_words() {
    // an I/O step of git that failed names its command; a write that failed names its path
    let failed = io::<()>(&["show", "x"], Err(std::io::Error::other("gone")));
    assert_eq!(failed, Err("git show x: gone".to_owned()));
    // each step's type of value, as `git` asks it
    let output = io::<std::process::Output>(&["b"], Err(std::io::Error::other("cut")));
    assert_eq!(output.err().as_deref(), Some("git b: cut"));
    let d = dir("own-commit-steps");
    let nowhere = d.join("no/such/dir/ledger.md");
    assert!(written(&nowhere, "x")
        .unwrap_err()
        .starts_with(&nowhere.display().to_string()));
    // HEAD moving under every try gives the rows up; a try that commits is the answer
    let mut asked = 0;
    let moved = tries(|| {
        asked += 1;
        Ok(None)
    });
    assert_eq!(asked, super::TRIES);
    assert!(moved.unwrap_err().starts_with("HEAD moved under each of"));
    assert_eq!(tries(|| Ok(Some("c".to_owned()))), Ok("c".to_owned()));
}

#[test]
fn a_try_at_a_head_that_moved_commits_nothing() {
    let d = repo("own-commit-moved");
    let old = git(&d, &["rev-parse", "HEAD"]).unwrap();
    commit_all(&d, "two");
    let at = At {
        ledger: &d.join("ledger.md"),
        opening: String::new(),
        top: d.to_path_buf(),
        rel: "ledger.md".to_owned(),
        index: d.join(".git/karo-test.index"),
    };
    let tried = attempt(&at, &old, &rows(&["r"]), "m");
    assert_eq!(tried, Ok(None));
}

// Each month file's rows are committed alone, a month file HEAD lacks is committed with its opening, and the tree's other rows are
// left after it.
// Asserts WHO_MAY_WRITE_WHERE.ledger_by_tool.
#[test]
fn each_month_files_rows_are_committed_and_a_new_one_opens_with_its_head() {
    month_files_committed(&repo("own-commit-folder"));
}

// The rows of two month files committed in the repository `d`, the one file standing at HEAD and the other new.
fn month_files_committed(d: &Path) {
    let folder = d.join(".tooling/logs/review-ledger");
    std::fs::create_dir_all(&folder).unwrap();
    let (old, new) = (folder.join("2026-11.md"), folder.join("2026-12-2.md"));
    std::fs::write(&old, "h\n").unwrap();
    commit_all(d, "one");
    let opening = karo_records::ledger::folder::head("2026-12", 2);
    std::fs::write(&old, "h\nother\nmine\n").unwrap();
    std::fs::write(&new, format!("{opening}late\n")).unwrap();
    let written = vec![
        (old.clone(), "mine".to_owned()),
        (new.clone(), "late".to_owned()),
    ];
    let made = commit_each(&written, "rows").unwrap();
    assert_eq!(made.split(", ").count(), 2, "{made}");
    let shown = |rel: &str| git(d, &["show", &format!("HEAD:{rel}")]).unwrap() + "\n";
    assert_eq!(shown(".tooling/logs/review-ledger/2026-11.md"), "h\nmine\n");
    assert_eq!(
        shown(".tooling/logs/review-ledger/2026-12-2.md"),
        format!("{opening}late\n")
    );
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "h\nmine\nother\n");
    assert_eq!(
        std::fs::read_to_string(&new).unwrap(),
        format!("{opening}late\n")
    );
    assert!(commit_each(&[(d.join("../nowhere/x.md"), "r".to_owned())], "m").is_err());
}

// A lock that does `F` as it is let go.
struct Lock<F: Fn()>(F);

impl<F: Fn()> Drop for Lock<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

// The commit is made under the tree's commit lock, which a filing holds: a commit made on the merge of a filing at work could end on no
// ref. The filing's commit, made while the lock is waited on, is the one the rows land on; the lock is let go only once they are
// committed; and where the lock is refused nothing is committed.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time.
#[test]
fn a_commit_waits_on_the_tree_s_commit_lock() {
    let d = repo("own-commit-locked");
    let ledger = d.join("ledger.md");
    put(&d, "ledger.md", "h\n");
    commit_all(&d, "one");
    let subject = |rev: &str| git(&d, &["log", "-1", "--format=%s", rev]).unwrap();
    let refused = commit_under(&ledger, &rows(&["r"]), "m", |_| Err::<(), _>("held".into()));
    assert_eq!(refused, Err("held".to_owned()));
    assert_eq!(subject("HEAD"), "one");
    let let_go_at = std::cell::RefCell::new(String::new());
    let made = commit_under(&ledger, &rows(&["r"]), "m", |top| {
        assert_eq!(top, &*d);
        put(top, "filed.md", "x\n");
        commit_all(top, "a filing");
        Ok(Lock(|| *let_go_at.borrow_mut() = subject("HEAD")))
    });
    assert!(made.is_ok(), "{made:?}");
    assert_eq!(*let_go_at.borrow(), "m");
    assert_eq!(subject("HEAD~1"), "a filing");
}

// The test kept on the real program.
mod e2e {
    use super::*;
    use crate::reviews::{clone_lock, tests::real_repo};

    // Kept on real `git` and `flock`: the private index a commit is built in, the swap of HEAD under it and the shared index left as it
    // was are git's own, and the lock taken is the one a filing holds, its holder's line written into it.
    // Asserts WHO_MAY_WRITE_WHERE.ledger_by_tool.
    #[test]
    fn the_rows_are_committed_by_git_itself_under_the_filings_lock() {
        let d = real_repo("own-commit-real");
        month_files_committed(&d);
        let holder = std::fs::read_to_string(clone_lock::path(&d).unwrap()).unwrap();
        let ours = holder.starts_with("make ledger-owed COMMIT= (pid ");
        assert!(ours, "{holder}");
        assert_eq!(git(&d, &["diff", "--cached", "--name-only"]).unwrap(), "");
    }
}
