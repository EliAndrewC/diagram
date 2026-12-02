//! 462 T647: a commit whose HEAD cannot be read after it is never kept as "" - undone where git can, said where it cannot - and a git
//! that did not start says so where its stderr would be.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use super::super::{answered, made};
use super::{done, held, pool_of, refs};

#[test]
fn a_commit_whose_head_cannot_be_read_is_refused_never_kept_as_nothing() {
    // RED FIRST: the old hand-in read the unreadable HEAD as "", deleted the carried refs, asked `update-ref` of "", wrote a `done`
    // line with no commit and released the tree
    let (_dir, root, e, b1) = held("done-head-unread", "T01");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(
        &root.join(".git/hooks/post-commit"),
        "#!/bin/sh\nprintf 'bogus\\n' > \"$(git rev-parse --git-dir)/HEAD\"\n",
    );
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = done(&root, &e, "T01", "m", "");
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(
        said.stderr.contains(&format!(
            "builder-done: the commit in {} was made but its HEAD could not be read (",
            b1.display()
        )) && said.stderr.contains(") nor the commit undone (")
            && said
                .stderr
                .ends_with("reset -q --soft HEAD~1`, then this again\n"),
        "{}",
        said.stderr
    );
    assert_eq!(refs(&root), "");
    assert!(!pool_of(&root)[0].free());
}

#[test]
fn an_unread_head_undoes_the_commit_it_followed() {
    let (_dir, _root, _e, b1) = held("done-head-undone", "T01");
    let before = git(&b1, &["rev-parse", "HEAD"]);
    put(&b1, "scripts/n.py", "n = 1\n");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-q", "-m", "x"]);
    let said = made(
        &b1,
        (
            false,
            String::new(),
            "git did not start: Bad address\n".to_owned(),
        ),
    );
    assert_eq!(
        said,
        Err(format!("builder-done: the commit in {} was made but its HEAD could not be read (git did not start: Bad address) - undone: nothing committed, nothing left staged, the tree still held; run this again\n", b1.display()))
    );
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), before);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "?? scripts/n.py");
    // a HEAD read is the commit
    assert_eq!(
        made(&b1, (true, format!("{before}\n"), String::new())),
        Ok(before)
    );
}

#[test]
fn a_git_that_did_not_start_says_so_where_its_stderr_would_be() {
    let (ok, out, err) = answered(Err(std::io::Error::from_raw_os_error(14)));
    assert!(!ok && out.is_empty());
    assert_eq!(err, "git did not start: Bad address (os error 14)");
}
