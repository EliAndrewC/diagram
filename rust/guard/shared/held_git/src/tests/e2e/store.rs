// The fifth script: files, trees and a commit written into the object store alone, through an index of the caller's own, asked of the real
// git and of the one in memory. The ids of trees and commits differ between the two, so each is read back by what it holds.

use std::path::Path;
use std::process::Command;

use super::super::top;
use super::real_git;
use crate::{output, run, Said};

// `git <words>` in `at` on the index `<at>/.git/own`, `input` on its stdin: whether it succeeded, and what it printed.
fn asked(at: &str, words: &[&str], input: &str) -> (bool, String) {
    let mut cmd = Command::new("git");
    cmd.args(["-C", at])
        .args(words)
        .env("GIT_INDEX_FILE", format!("{at}/.git/own"));
    let done = match output(&cmd, input) {
        Some(done) => done,
        None => karo_os::spawn::fed(&mut cmd, input.to_owned()).unwrap(),
    };
    let text = String::from_utf8(done.stdout).unwrap();
    (done.status.success(), text)
}

// What each step of the script says in the repository at `at`, whose fixture is made by `git`.
fn told(at: &str, git: &dyn Fn(&str, &[&str]) -> Said) -> Vec<String> {
    let mut said = Vec::new();
    let mut ask = |words: &[&str], input: &str| {
        let (ok, text) = asked(at, words, input);
        said.push(format!("{ok} {text}"));
        text.trim().to_owned()
    };
    assert!(git(at, &["init", "-q", "-b", "main"]).ok());
    for (path, text) in [("a.md", "a\n"), ("d/x.md", "x\n"), ("d/e/y.md", "y\n")] {
        let path = Path::new(at).join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    assert!(git(at, &["add", "-A"]).ok());
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    assert!(git(at, &[&who[..], &["commit", "-qm", "one\n\nmore"]].concat()).ok());

    let new = ask(&["hash-object", "-w", "--stdin"], "new, no last newline");
    let unkept = ask(&["hash-object", "--stdin"], "new, no last newline");
    assert_eq!(unkept, new);
    ask(&["cat-file", "blob", &new], "");
    ask(&["hash-object", "--stdin"], "a text no file holds\n");
    ask(&["cat-file", "blob", "HEAD:d/x.md"], "");
    ask(&["cat-file", "blob", "HEAD:none"], "");
    ask(&["cat-file", "commit", "none"], "");
    ask(&["read-tree", "none"], "");
    // a tree of one new file and of a directory the commit has, under another name
    let (_, dir) = asked(at, &["rev-parse", "HEAD:d"], "");
    let (_, listed) = asked(at, &["ls-tree", "HEAD"], "");
    assert!(listed.contains(&format!("040000 tree {}\td\n", dir.trim())));
    let rows = format!(
        "100644 blob {new}\tn.md\0040000 tree {}\tmoved\0",
        dir.trim()
    );
    let (_, tree) = asked(at, &["mktree", "-z"], &rows);
    ask(&["ls-tree", "-r", "--name-only", tree.trim()], "");
    // one path put in it and one taken out, on the index apart
    ask(&["read-tree", tree.trim()], "");
    let rows = format!(
        "100644 {new}\tmoved/e/z.md\x00100644 blob {new}\tmoved/listed.md\x000 {}\tn.md\0",
        "0".repeat(40)
    );
    ask(&["update-index", "-z", "--index-info"], &rows);
    ask(&["ls-files"], "");
    let (_, tree) = asked(at, &["write-tree"], "");
    // a tree no commit holds is read as a commit's is
    let tree = tree.trim();
    ask(&["show", &format!("{tree}:moved/e/z.md")], "");
    ask(&["show", &format!("{tree}:none.md")], "");
    ask(&["grep", "-h", "-F", "-e", "last", tree], "");
    // more than one revision, each read in turn
    ask(&["grep", "-h", "-E", "-e", "^[a-z]", "HEAD", tree], "");
    ask(&["cat-file", "-t", &format!("{tree}:moved/e")], "");
    ask(&["cat-file", "-t", tree], "");
    ask(&["cat-file", "-e", tree], "");

    // a file on disk kept by its name, and a path taken off the index apart, which another it never held is not refused
    ask(&["hash-object", "-w", &format!("{at}/a.md")], "");
    ask(&["hash-object", "-w", &format!("{at}/none.md")], "");
    // a file that is no text has an id all the same
    std::fs::write(format!("{at}/bytes.bin"), b"\xff{}").unwrap();
    ask(&["hash-object", "--stdin-paths"], "bytes.bin\na.md\n");
    std::fs::remove_file(format!("{at}/bytes.bin")).unwrap();
    ask(&["read-tree", "HEAD"], "");
    for path in ["d/x.md", "none.md"] {
        ask(&["update-index", "--force-remove", "--", path], "");
    }
    ask(&["ls-files"], "");

    // the repository's own index stands
    said.push(git(at, &["ls-files"]).out);

    // the commit written out again on that tree, twice
    let (_, raw) = asked(at, &["cat-file", "commit", "HEAD"], "");
    let own = raw.split_once('\n').unwrap().1;
    let words: Vec<&str> = own.lines().map(|l| l.split(' ').next().unwrap()).collect();
    said.push(words.join(" "));
    let head = git(at, &["rev-parse", "HEAD"]).out;
    let author = "author t <t@t> 5 +0000\ncommitter t <t@t> 6 +0000\n\ntwo\n\nlines\n";
    let text = format!("tree {}\nparent {}\n{author}", tree.trim(), head.trim());
    let commit = ["hash-object", "-t", "commit", "-w", "--stdin"];
    let (_, made) = asked(at, &commit, &text);
    said.push(format!("{}", asked(at, &commit, &text).1 == made));
    let made = made.trim();
    for words in [
        &["log", "-1", "--format=%an %at %ct %B", made][..],
        &[
            "diff-tree",
            "-r",
            "--name-status",
            "--no-renames",
            "HEAD",
            made,
        ],
        &["cat-file", "blob", &format!("{made}:moved/e/z.md")],
    ] {
        let (ok, text) = asked(at, words, "");
        said.push(format!("{ok} {text}"));
    }
    let parent = asked(at, &["rev-parse", &format!("{made}^")], "").1;
    said.push(format!("{}", parent.trim() == head.trim()));
    said.push(format!(
        "{}",
        asked(at, &["cat-file", "commit", made], "").1 == text
    ));

    // a file of the store at a path of the index apart, and the commit made of it moved onto HEAD where HEAD is as it was read
    asked(at, &["read-tree", "HEAD"], "");
    let row = format!("100644,{new},d/x.md");
    let add = ["update-index", "--add", "--cacheinfo", &row];
    said.push(format!("{:?}", asked(at, &add, "")));
    let (_, tree) = asked(at, &["write-tree"], "");
    let words = ["commit-tree", tree.trim(), "-p", head.trim(), "-F", "-"];
    let made = asked(at, &[&who[..], &words].concat(), "from its stdin").1;
    let swap = |new: &str, old: &str| {
        let words = ["update-ref", "-m", "why", "HEAD", new.trim(), old.trim()];
        asked(at, &words, "").0
    };
    said.push(format!(
        "{:?}",
        [swap(&made, &made), swap("none", &head), swap(&made, &head)]
    ));
    for words in [&["log", "--format=%s"][..], &["show", "HEAD:d/x.md"]] {
        said.push(asked(at, words, "").1);
    }
    // a file two sides changed, which no commit holds, read out of the tree their merge comes to
    let write = |text: &str| std::fs::write(Path::new(at).join("a.md"), text).unwrap();
    let commit = |text: &str| {
        write(text);
        let args = [&who[..], &["commit", "-qam", "a side"]].concat();
        assert!(git(at, &args).ok());
        git(at, &["rev-parse", "HEAD"]).out.trim().to_owned()
    };
    assert!(git(at, &["reset", "-q", "--hard"]).ok());
    let base = commit("1\n2\n3\n4\n5\n");
    let ours = commit("one\n2\n3\n4\n5\n");
    assert!(git(at, &["reset", "-q", "--hard", &base]).ok());
    let theirs = commit("1\n2\n3\n4\nfive\n");
    let (_, tree) = asked(at, &["merge-tree", "--write-tree", &ours, &theirs], "");
    let row = asked(at, &["ls-tree", tree.trim(), "--", "a.md"], "").1;
    let id = row.split([' ', '\t']).nth(2).unwrap();
    said.push(asked(at, &["cat-file", "blob", id], "").1);
    said
}

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_writes_into_the_object_store_as_the_real_git_does() {
    let (real, held) = (top("store-real"), top("store-held"));
    let theirs = told(&real, &real_git);
    assert_eq!(told(&held, &run), theirs);
}

// A directory that stands in no repository holds no index and no object, and a command with no index of its own finds the repository's.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn the_store_of_no_repository_refuses() {
    let held = top("store-outside");
    run(&held, &["init", "-q", "-b", "main"]);
    let outside = Path::new(held.as_str()).parent().unwrap();
    let outside = outside.to_str().unwrap();
    assert!(!asked(outside, &["read-tree", "HEAD"], "").0);
    assert!(!asked(outside, &["write-tree"], "").0);
    assert!(!asked(outside, &["mktree", "-z"], "").0);
    assert_eq!(asked(&held, &["ls-files"], ""), (true, String::new()));
}
