// 462 T647: a commit whose HEAD cannot be read after it is never kept as "" - undone where git can, said where it cannot - and a git
// that did not start says so where its stderr would be.

use serde_json::Value;

use super::world;

const WHY: &str = "git did not start: Bad address";

// RED FIRST: the old hand-in read the unreadable HEAD as "", deleted the carried refs, asked `update-ref` of "", wrote a `done` line
// with no commit and released the tree.
#[test]
fn a_commit_whose_head_cannot_be_read_is_refused_never_kept_as_nothing() {
    let w = world("done-head-unread", "T01");
    w.change("??", "scripts/n.py", "n = 1\n");
    w.says.borrow_mut().head = Some(WHY.to_owned());
    w.says.borrow_mut().undo = Some("no HEAD~1\n".to_owned());
    let said = w.done("T01", "m");
    let at = w.b1.display();
    let want = format!("builder-done: the commit in {at} was made but its HEAD could not be read ({WHY}) nor the commit undone (no HEAD~1) - the tree still held; run `git -C {at} reset -q --soft HEAD~1`, then this again\n");
    assert_eq!((said.code, said.stderr), (1, want));
    assert_eq!(w.acts()[2..], ["reset -q --soft HEAD~1", "reset -q"]);
    assert_eq!(w.last("done"), Value::Null);
}

#[test]
fn an_unread_head_undoes_the_commit_it_followed() {
    let w = world("done-head-undone", "T01");
    w.change("??", "scripts/n.py", "n = 1\n");
    w.says.borrow_mut().head = Some(format!("{WHY}\n"));
    let said = w.done("T01", "m");
    let want = format!("builder-done: the commit in {} was made but its HEAD could not be read ({WHY}) - undone: nothing committed, nothing left staged, the tree still held; run this again\n", w.b1.display());
    assert_eq!((said.code, said.stderr), (1, want));
    assert_eq!(w.acts()[2..], ["reset -q --soft HEAD~1", "reset -q"]);
    // read and empty is unread too
    let answer = (true, "\n".to_owned(), String::new());
    let git = w.doors().git;
    assert!(super::super::made(&w.b1, answer, &git).is_err());
}

// 476 T49: a tree whose git directory goes between the hand-in's ask and its commit commits nothing - git would name the checkout
// above it - and stays held.
#[test]
fn a_tree_whose_git_directory_went_commits_nothing_and_stays_held() {
    let w = world("done-gone", "T01");
    let f = w.found("T01", "9001 T01: the reader").ok().unwrap();
    w.says.borrow_mut().git_dir = Some("it has no .git of its own".to_owned());
    let said = super::super::commit(&f);
    let want = format!(
        "builder-done: nothing committed in {}, the tree still held: it has no .git of its own\n",
        w.b1.display()
    );
    assert_eq!((said.code, said.stderr), (1, want));
    assert!(w.acts().is_empty());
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
        l7r_gate_task_tree::dones::dones_of(Err(std::io::Error::from_raw_os_error(14)), clone)
            .map(|d| d.len());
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
    let read = l7r_gate_task_tree::dones::dones_of(Ok(ran), clone).unwrap();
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
        l7r_gate_task_tree::dones::whole::off_staging_of(std::path::Path::new("/c"), why()),
        "builder-done: the refs could not be read\n"
    );
}
