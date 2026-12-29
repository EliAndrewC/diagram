// An index file of a command's own, asked of the real git and of the one in memory.

use std::process::Command;

use super::super::top;
use super::real_git;

// Work written as a tree through an index file of its own (`GIT_INDEX_FILE`), the tree's index left.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn an_index_file_of_its_own_is_kept_apart_as_the_real_git_keeps_it() {
    let asked = |real: bool| {
        let at = top("own-index");
        let git = |own: bool, words: &str| {
            let mut cmd = Command::new("git");
            cmd.args(["-C", &at]).args(words.split(' '));
            if own {
                cmd.env("GIT_INDEX_FILE", format!("{}/.git/own", *at));
            }
            let done = if real {
                karo_os::spawn::output(&mut cmd).unwrap()
            } else {
                crate::output(&cmd, "").unwrap()
            };
            let text = String::from_utf8(done.stdout).unwrap();
            (done.status.code(), text)
        };
        let write =
            |path: &str, text: &str| std::fs::write(format!("{}/{path}", *at), text).unwrap();
        if real {
            assert!(real_git(&at, &["init", "-q", "-b", "main"]).ok());
        } else {
            crate::run(&at, &["init", "-q", "-b", "main"]);
        }
        write("a.md", "a\n");
        git(false, "add -A");
        git(false, "-c user.name=t -c user.email=t@t commit -qm base");
        write("a.md", "changed\n");
        write("new.md", "new\n");
        let mut said = vec![
            git(true, "read-tree HEAD"),
            git(true, "add -A"),
            git(true, "ls-files"),
        ];
        assert_eq!(git(true, "write-tree").0, Some(0));
        said.push(git(false, "ls-files"));
        said.push(git(false, "status --porcelain"));
        // moved into the place of the tree's own, it is the tree's index
        let own = format!("{}/.git/own", *at);
        std::fs::rename(own, format!("{}/.git/index", *at)).unwrap();
        said.push(git(false, "status --porcelain"));
        said.push(git(false, "ls-files"));
        said
    };
    let real = asked(true);
    assert_eq!(asked(false), real);
    assert_eq!(real[2].1, "a.md\nnew.md\n");
    assert_eq!(real[5].1, "M  a.md\nA  new.md\n");
}
