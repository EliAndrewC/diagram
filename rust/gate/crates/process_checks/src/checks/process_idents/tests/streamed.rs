// A git call's lines read as they come: what `git_text` would have given, cut into lines.

use std::rc::Rc;

use super::super::streamed::git_each;
use crate::checks::tests::{commit, put, repo};

fn lines(root: &std::path::Path, args: &[&str]) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let ended = git_each(root, args, &mut |l| out.push(l.to_owned()));
    (out, ended)
}

#[test]
fn a_git_call_s_lines_are_given_one_by_one_and_its_end_told() {
    let root = repo("pi-streamed");
    std::fs::write(root.join("a.txt"), b"one\r\n\n\xfftwo\nlast").unwrap();
    put(&root, "b.txt", "");
    commit(&root);
    let want = ["one", "", "\u{fffd}two", "last"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(lines(&root, &["show", "HEAD:a.txt"]), (want, true));
    assert_eq!(lines(&root, &["show", "HEAD:b.txt"]), (Vec::new(), true));
    assert_eq!(lines(&root, &["show", "HEAD:none"]), (Vec::new(), false));
    // a call that cannot start at all
    assert_eq!(lines(&root, &["a\0b"]), (Vec::new(), false));
}

#[test]
fn an_answer_given_whole_is_read_the_same() {
    let given = l7r_base::spawn::answering(Some(Rc::new(|_, _| {
        Some(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: b"one\ntwo\n".to_vec(),
            stderr: Vec::new(),
        })
    })));
    let read = lines(std::path::Path::new("."), &["log"]);
    l7r_base::spawn::answering(given);
    let want = ["one", "two"].map(str::to_owned).to_vec();
    assert_eq!(read, (want, true));
}
