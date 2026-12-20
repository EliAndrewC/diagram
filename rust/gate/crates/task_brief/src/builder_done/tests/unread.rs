// 462 T647: a commit whose HEAD cannot be read after it is never kept as "" - undone where git can, said where it cannot - and a git
// that did not start says so where its stderr would be.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use super::super::made;
use super::{common_of, done, held, pool_of, refs};

#[test]
fn a_commit_whose_head_cannot_be_read_is_refused_never_kept_as_nothing() {
    // RED FIRST: the old hand-in read the unreadable HEAD as "", deleted the carried refs, asked `update-ref` of "", wrote a `done`
    // line with no commit and released the tree
    let (_dir, root, e, b1) = held("done-head-unread", "T01");
    // the handout set core.hooksPath to the tree's own scripts/git-hooks (477 T665): the stand-in hook is named there
    git(
        &root,
        &[
            "config",
            "core.hooksPath",
            &common_of(&root).join("hooks").to_string_lossy(),
        ],
    );
    std::fs::create_dir_all(common_of(&root).join("hooks")).unwrap();
    write_executable(
        &common_of(&root).join("hooks/post-commit"),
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
    let (ok, out, err) =
        l7r_gate_task_base::held::answered(Err(std::io::Error::from_raw_os_error(14)));
    assert!(!ok && out.is_empty());
    assert_eq!(err, "git did not start: Bad address (os error 14)");
}

#[test]
fn done_refs_git_could_not_read_are_said_never_read_as_none() {
    // RED FIRST: the old read took a git that did not start as no done commit, so a handout went ahead without a waiting commit's
    // work (462 T650)
    let clone = std::path::Path::new("/c");
    let said =
        super::super::dones_of(Err(std::io::Error::from_raw_os_error(14)), clone).map(|d| d.len());
    assert_eq!(
        said,
        Err("the done commits (refs/l7r/done/, refs/heads/task/) could not be read in /c: git did not start (Bad address (os error 14)) - run it again".to_owned())
    );
    // a read that ran: its lines, each a done commit
    let ran = std::process::Output {
        status: std::os::unix::process::ExitStatusExt::from_raw(0),
        // 463 T161: a task branch a worktree stands on (its third field) is passed over
        stdout: b"refs/l7r/done/9001-T01\tabc\t\t17\tm\nbroken\nrefs/heads/main\tdef\t\t18\tn\nrefs/heads/task/9001-T02+T03\tfed\t\t19\to\nrefs/heads/task/9001-T04\tbee\t/p/b1\t20\tq\n".to_vec(),
        stderr: Vec::new(),
    };
    let read = super::super::dones_of(Ok(ran), clone).unwrap();
    // a done ref's one name, a ref under neither prefix none, a task branch's each of its tasks (463 T151)
    let got: Vec<(&str, &str, &str, &str)> = read
        .iter()
        .map(|d| {
            (
                d.name.as_str(),
                d.refname.as_str(),
                d.sha.as_str(),
                d.subject(),
            )
        })
        .collect();
    let branch = "refs/heads/task/9001-T02+T03";
    assert_eq!(
        got,
        [
            ("9001-T01", "refs/l7r/done/9001-T01", "abc", "m"),
            ("9001-T02", branch, "fed", "o"),
            ("9001-T03", branch, "fed", "o"),
        ]
    );
}

// The fixture's pool with its clone named by a path no git can start in (a NUL byte, refused at the start, as no fixture's git
// can be made to fail): each reader of the done refs.
fn unreadable(
    tag: &str,
) -> (
    l7r_base::tempdir::TempDir,
    crate::builder_tree::Pool,
    crate::builder_tree::Env,
) {
    let (dir, root, e, _b1) = held(tag, "T01");
    let mut p = crate::builder_tree::pool(&root).unwrap();
    p.clone = std::path::PathBuf::from("/r155\0clone");
    (dir, p, e)
}

// What every reader says of the refs it could not read.
const UNREAD: &str =
    "the done commits (refs/l7r/done/, refs/heads/task/) could not be read in /r155";

#[test]
fn every_reader_of_unread_done_refs_says_so_never_none() {
    // the readers 462 T650 made refuse or say a failed read, each reached (fix-up r155): none takes it as no done commit
    let (dir, p, mut e) = unreadable("done-unread-readers");
    let tasks = vec!["T01".to_owned()];
    // the handout with no apply program: refused, no tree handed out
    e.apply = Vec::new();
    let waits = super::super::handout_waits(&p, &tasks, "9001", &e).unwrap();
    assert!(
        waits.starts_with(&format!(
            "builder-tree: refused - no tree handed out: {UNREAD}"
        )) && waits.ends_with(" - run it again\n")
    );
    // the handout with one: refused at the read, before any apply
    let tree = dir.path().join("r155-tree");
    std::fs::create_dir_all(&tree).unwrap();
    let built =
        super::super::build_on(&p, &tree, &tasks, "9001", "9001 T01", false, &e).unwrap_err();
    assert!(built.starts_with(&format!(
        "builder-tree: refused - no tree handed out: {UNREAD}"
    )));
    // make builder-trees' listing says it as its line
    let listed = super::super::listed(&p, &e);
    assert!(listed.starts_with(&format!("builder-trees: {UNREAD}")));
}

#[test]
fn a_hand_in_and_the_staging_check_say_unread_done_refs() {
    let why = || Err("the refs could not be read".to_owned());
    let refused = super::super::found::dones_or_refused(why())
        .map(|d| d.len())
        .unwrap_err();
    assert_eq!(
        (refused.code, refused.stderr.as_str()),
        (2, "builder-done: refused - the refs could not be read\n")
    );
    assert!(super::super::found::dones_or_refused(Ok(Vec::new()))
        .unwrap()
        .is_empty());
    assert_eq!(
        super::super::whole::off_staging_of(std::path::Path::new("/c"), why()),
        "builder-done: the refs could not be read\n"
    );
}
