// `make word-origin` on a scratch repository: the commit that brought a word in, followed past a moved file, and the bounds of a search.

use std::path::Path;
use std::time::Duration;

use super::{cli, Search, LOCK};
use crate::checks::{scratch, TempDir};
use crate::ci::fixtures::{commit_all, git, put};

// A repository where `alpha` came in with the first commit, moved to another file and was said again; `beta` came in and went.
fn world(tag: &str) -> TempDir {
    let dir = scratch(tag);
    crate::ci::fixtures::held(&dir, &[]);
    git(&dir, &["config", "user.email", "t@example.com"]);
    git(&dir, &["config", "user.name", "t"]);
    put(&dir, "old.txt", "alpha\n");
    commit_all(&dir, "alpha comes in");
    put(&dir, "gone.txt", "beta\n");
    commit_all(&dir, "beta comes in");
    std::fs::remove_file(dir.join("old.txt")).unwrap();
    std::fs::remove_file(dir.join("gone.txt")).unwrap();
    put(&dir, "a [1].txt", "alpha\ngamma \"q\"\n");
    commit_all(&dir, "alpha moved, beta gone, gamma in");
    put(&dir, "b.txt", "alpha\n");
    commit_all(&dir, "alpha said again");
    dir
}

fn ask(root: &Path, args: &[&str]) -> (i32, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let r = cli(&args, root);
    (r.code, r.stdout + &r.stderr)
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_word_is_followed_to_the_commit_that_brought_it_in() {
    let dir = world("word-origin");
    let (code, said) = ask(&dir, &["alpha"]);
    assert_eq!(code, 0, "{said}");
    let id = git(&dir, &["rev-parse", "--short", "HEAD~3"]);
    let day = git(&dir, &["log", "-1", "--format=%as", "HEAD~3"]);
    assert_eq!(said, format!("{id} {day} alpha comes in\n"));
    // where the tree before holds it nowhere, the first commit found is the origin
    let said = ask(&dir, &["gamma \"q\""]).1;
    assert!(
        said.ends_with(" alpha moved, beta gone, gamma in\n"),
        "{said}"
    );
    // within a path alone
    let said = ask(&dir, &["alpha", "b.txt"]).1;
    assert!(said.ends_with(" alpha said again\n"), "{said}");
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_word_gone_from_head_is_found_by_the_path_it_stood_in() {
    let dir = world("word-origin-gone");
    let (code, said) = ask(&dir, &["beta"]);
    assert_eq!(code, 1);
    assert!(said.contains("found by IN="), "{said}");
    let (code, said) = ask(&dir, &["beta", "gone.txt"]);
    assert_eq!(code, 0, "{said}");
    assert!(said.ends_with(" beta comes in\n"), "{said}");
    assert_eq!(ask(&dir, &["delta", "gone.txt"]).0, 1);
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn the_commits_whose_message_holds_a_word_are_listed() {
    let dir = world("word-origin-message");
    let (code, said) = ask(&dir, &["--message", "alpha"]);
    assert_eq!((code, said.lines().count()), (0, 3), "{said}");
    let within = ask(&dir, &["--message", "alpha", "b.txt"]).1;
    assert_eq!(within.lines().count(), 1, "{within}");
    let none = "word-origin: no commit's message holds `delta`\n".to_owned();
    assert_eq!(ask(&dir, &["--message", "delta"]), (1, none));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_command_it_cannot_answer_says_why() {
    let dir = world("word-origin-refused");
    for args in [&[][..], &[""], &["--message"]] {
        let (code, said) = ask(&dir, args);
        assert!(
            code == 2 && said.starts_with("usage: make word-origin"),
            "{said}"
        );
    }
    let (code, said) = ask(&dir, &["alpha", "../outside"]);
    assert!(code == 3 && said.contains("outside"), "{said}");
    let (code, said) = ask(Path::new("/"), &["alpha"]);
    assert!(code == 3 && said.contains("in no git repository"), "{said}");
    // a lock that cannot be opened: the tests above it left the file
    let lock = dir.join(".git").join(LOCK);
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    let (code, said) = ask(&dir, &["alpha"]);
    assert!(code == 3 && said.contains("could not be taken"), "{said}");
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_search_runs_alone_and_ends_at_its_limit() {
    let dir = world("word-origin-bounds");
    let hour = Duration::from_secs(3600);
    let one = Search::within(&dir, hour, 1.0).unwrap();
    let two = Search::within(&dir, hour, 0.0).err().unwrap();
    assert!(two.contains("still running"), "{two}");
    drop(one);
    let spent = Search::within(&dir, Duration::ZERO, 5.0).unwrap();
    let why = spent.log(&["-1"]).unwrap_err();
    assert!(why.contains("60 second limit"), "{why}");
}
