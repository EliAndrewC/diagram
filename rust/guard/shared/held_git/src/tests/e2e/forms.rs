// The third script: the commands a hand-in asks (491 T41). Pathspecs with their magic words, patches with lines about them, the plain
// `grep` and the numbered one, a commit dated and one made of a file's words, `reset` short of `--hard`, `clean`, an orphan branch, a diff
// over an unmerged path, and a second repository cloned and fetched from.

use std::path::Path;
use std::process::Command;

use super::super::top;
use super::compared;
use super::Step::{self, Git, Remove, Write};
use crate::{output, run};

const LINES: &str = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n";

const SCRIPT: &[Step] = &[
    Write("top.md", LINES),
    Write("docs/a.md", "RULE one\nRULES two\nthree RULE\nfour\n"),
    Write("docs/deep/b.md", "x RULE.y\n"),
    Write("specs/s.md", "RULE of a spec\n"),
    Write("code/x.rs", "fn x() {}\n"),
    Write("words", "\nThe subject  \n\nThe body.\n\n\n"),
    Write(".gitignore", "/built/\nskipped\ndocs/deep/no.md\nsub/one.md\n"),
    Write("sub/one.md", "a path from the top\n"),
    Write("deep/sub/one.md", "not that path\n"),
    Git("status --porcelain --untracked-files=all"),
    Write(".git/info/exclude", "/aside.md\n"),
    Write("built/out", "b\n"),
    Write("docs/built/in.md", "in\n"),
    Write("docs/skipped", "s\n"),
    Write("docs/deep/no.md", "n\n"),
    Write("aside.md", "aside\n"),
    Git("status --porcelain -uall"),
    Git("symbolic-ref -q HEAD"),
    Git("check-ignore -q -- built/out"),
    Git("check-ignore -q -- docs/skipped"),
    Git("check-ignore -q -- docs/built/in.md"),
    Git("check-ignore -q -- docs/none.md"),
    Git("check-ignore -q -- docs/deep/no.md"),
    Git("add -A"),
    Git("commit -q -F words"),
    Git("check-ignore -q -- top.md"),
    Git("log -1 --format=%s HEAD"),
    Git("log -1 --format=%B HEAD"),
    Git("log -1 --format=%b HEAD"),
    Git("show --name-only --format= HEAD"),
    Git("-C docs ls-files --full-name -- a.md"),
    Git("-C docs ls-files -- a.md"),
    Git("show --numstat --format= HEAD"),
    Git("show --name-only --format=%s HEAD"),
    Git("rev-parse --is-inside-work-tree"),
    Git("rev-parse nowhere^{tree}"),
    Git("cat-file -s HEAD:docs/a.md"),
    Git("cat-file -s HEAD:none.md"),
    // the paths asked
    Git("ls-files -co --exclude-standard"),
    Git("ls-files -o"),
    Git("ls-files -o --exclude-standard"),
    Git("ls-files -- docs/*.md"),
    Git("ls-files -- :(glob)docs/*.md"),
    Git("ls-files -- :(glob)**/*.md"),
    Git("ls-files -- . :(exclude)docs"),
    Git("ls-files -- . :(exclude,glob)docs/*.md"),
    // the words asked
    Git("grep -F -h -e RULE -- docs"),
    Git("grep -F -h -A1 -e RULE -- docs"),
    Git("grep -h -F RULE HEAD -- docs"),
    Git("grep -n -w -E -e (RULE|four) -- . :(exclude)specs/"),
    Git("grep -n -z -w -E --untracked -e (RULE|aside) -- . :(exclude)specs/"),
    Git("grep -I -z --no-color --no-line-number -F -e RULE HEAD"),
    Git("grep -n -w -E -e NONE"),
    // whole words that are more than one: no letter beside them, and each character itself
    Git("grep -h -w -F -e RULE.y"),
    Git("grep -h -w -F -e x()"),
    Git("grep -h -w -F -e ULE.y"),
    Git("grep -h -w -F -e RULE."),
    Git("grep -h -w -F -e R.LE.y"),
    Git("grep -h -w -F -e (RULE|four)"),
    Git("grep -q -w -F -e x() HEAD -- code"),
    Git("grep -F -e RULE nowhere"),
    Git("grep -h RULE HEAD -- docs"),
    Git("grep --threads=1 -lzF -e RULE HEAD -- docs"),
    Git("grep --threads=1 -lzF -e NONE HEAD --"),
    // a time given, each side of a year's end and of a leap day
    Git("commit -q --allow-empty -m dated --date=@1600000000"),
    Git("log -1 --format=%at"),
    Git("commit -q --allow-empty -m dated --date=2024-02-29T23:30:00Z"),
    Git("log -1 --format=%aI HEAD"),
    Git("log -1 --format=%b HEAD"),
    Git("commit -q --allow-empty -m dated --date=2025-12-31T23:59:59Z"),
    Git("log -1 --format=%aI%x09%at%x09%an%x01%ae%n HEAD"),
    Git("commit -q --allow-empty -m dated --date=2026-03-01T00:00:00Z --author=o<o@o>"),
    Git("log -1 --format=%aI HEAD"),
    Git("log -1 --format=%aI HEAD^"),
    Git("log --format=%as_%s -SRULE HEAD -- :(literal)docs/a.md"),
    Git("log --format=%as_%s -F --grep=dated HEAD --"),
    Git("log --raw --no-abbrev --no-renames --full-history -m --format= --end-of-options --all..HEAD"),
    // the lines about a change
    Write("top.md", "a\nb\nc\nd\nE\nf\ng\nh\ni\nj\nK\nl\n"),
    Write("docs/a.md", "RULE one\n"),
    Remove("code/x.rs"),
    Write("code/y.rs", "fn y() {}\n"),
    Git("diff"),
    Git("diff -U1"),
    Git("diff -U1 HEAD -- top.md"),
    Git("diff --no-color --no-ext-diff --no-renames -U3 HEAD"),
    Git("diff --src-prefix=a/ --dst-prefix=b/ -U0 HEAD"),
    Git("diff --name-only --diff-filter=D HEAD"),
    Git("diff --name-only --diff-filter=AM HEAD"),
    Git("diff --name-only HEAD^{tree} -- docs"),
    // `reset` short of `--hard`, a tree read into the index, and what is new taken away
    Git("add -A"),
    Git("write-tree"),
    Git("diff --cached --name-status --no-renames"),
    Git("reset -q"),
    Git("diff --cached --name-only"),
    Git("status --porcelain --no-renames"),
    Git("add -A"),
    Git("commit -q -m next"),
    Git("reset -q --soft HEAD^"),
    Git("diff --cached --name-status --no-renames"),
    Git("reset -q nowhere"),
    Git("read-tree HEAD"),
    Git("read-tree --reset HEAD"),
    Git("read-tree nowhere"),
    Git("status --porcelain --no-renames"),
    Git("checkout -q -- ."),
    Git("clean -q -f -d -- docs"),
    Git("clean -fdq"),
    Git("status --porcelain"),
    Git("ls-files -o"),
    Git("checkout -q --detach"),
    Git("symbolic-ref -q HEAD"),
    Git("checkout -q -B work"),
    Git("symbolic-ref -q HEAD"),
    // a commit's trailers: none, two of the key among others, and a last paragraph that is prose beside one
    Git("log -1 --format=%s%(trailers:key=Ledger-rows,separator=%x2C)|"),
    Write("built/words", "s\n\nBody.\n\nCo-Authored-By: t <t@t>\nLedger-rows: one: two\nledger-rows: three\n"),
    Git("commit -q --allow-empty -F built/words"),
    Git("log -1 --format=%s%(trailers:key=Ledger-rows,separator=%x2C)|"),
    Write("built/words", "s\n\nLedger-rows: far\n\nprose\nLedger-rows: near\n"),
    Git("commit -q --allow-empty -F built/words"),
    Git("log -1 --format=%s%(trailers:key=Ledger-rows,separator=%x2C)|"),
    // spaces and blank lines alone moved, then a word beside them, a line broken, and a file taken away
    Write("spaced.md", "a b\nc\n"),
    Git("add spaced.md"),
    Git("commit -qm spaced"),
    Git("diff --quiet -w --ignore-blank-lines HEAD"),
    Write("spaced.md", "  ab\n\n\tc \n\n"),
    Git("diff --quiet -w --ignore-blank-lines HEAD"),
    Git("diff --quiet HEAD"),
    Write("spaced.md", "a b\n\nd\n"),
    Git("diff --quiet -w --ignore-blank-lines HEAD"),
    Write("spaced.md", "a\nb\nc\n"),
    Git("diff --quiet -w --ignore-blank-lines HEAD"),
    Remove("spaced.md"),
    Git("diff --quiet -w --ignore-blank-lines HEAD"),
    Git("checkout HEAD -- spaced.md"),
    // two sides of one line, left unmerged
    Write("top.md", "ours\n"),
    Git("commit -qam ours"),
    Git("checkout -q -b side HEAD^"),
    Write("top.md", "theirs\n"),
    Git("commit -qam theirs"),
    Git("checkout -q work"),
    Git("diff --raw --no-abbrev --no-renames work side"),
    Git("merge-tree --write-tree --no-messages work side"),
    Git("merge-tree --write-tree --no-messages work work"),
    Git("merge-tree --write-tree --name-only --no-messages work side"),
    Git("merge-tree --write-tree --name-only --no-messages work work"),
    Git("merge-tree --write-tree --no-messages --merge-base=side^ work side"),
    Git("hash-object -w --no-filters top.md"),
    Git("hash-object -w --no-filters none.md"),
    Git("merge -q --no-edit side"),
    Git("ls-files --unmerged --exclude-standard -- docs"),
    Git("diff --name-only HEAD"),
    Git("diff --name-status --no-renames HEAD"),
    Git("diff --name-only --diff-filter=U"),
    Git("diff -U0 HEAD"),
    Git("write-tree"),
    Git("merge --quit"),
    Git("status --porcelain"),
    Git("reset -q --hard"),
    Git("status --porcelain"),
    // the commits walked
    Git("log --all --no-walk --format=%s"),
    Git("log --format=%s -E --grep=^(ours|theirs)$ work side"),
    Git("log --format=%s --grep=^o[^x]rs$ work side"),
    Git("log --format=%s --grep=(ours|theirs) work side"),
    Git("log --format=%s -F --grep=^ours work side"),
    Git("rev-list --count side ^work"),
    Git("rev-list --count --all --ancestry-path ^work"),
    Git("rev-list --count --all --ancestry-path ^side^"),
    Git("rev-list --count --ancestry-path side ^side^ -- top.md"),
    Git("rev-list --count --ignore-missing side nowhere"),
    Git("rev-list --no-walk --count side work"),
    Git("rev-list --count --not work --not side"),
    Git("log --format=%s --since=@1000000000"),
    Git("update-ref --no-deref HEAD side"),
    Git("symbolic-ref -q HEAD"),
    Git("reset -q --hard"),
    // a merge's files, against its first parent
    Git("merge -q --no-ff --no-edit -s ours main"),
    Git("show --name-only --format= -m --first-parent HEAD"),
    Git("show --name-only --format= -m --first-parent HEAD^"),
    Git("log --no-walk=unsorted -m --first-parent --diff-filter=d --no-renames --name-only --format=%s HEAD HEAD^ HEAD~2 HEAD~3"),
    // a second repository
    Git("clone -q --bare . .git/other.git"),
    Git("remote add origin .git/other.git"),
    Git("fetch -q origin"),
    // the remote's `HEAD`, which a newer git names too, is left out (`remote.rs`)
    Git("for-each-ref --format=%(refname)%09%(subject) refs/remotes/origin/main refs/remotes/origin/side"),
    Git("rev-parse -q --verify origin/none"),
    // a branch with no history
    Git("checkout -q --orphan alone"),
    Git("commit -q -m alone"),
    Git("rev-list --count HEAD"),
    Git("merge-base HEAD work"),
    Git("rev-parse --short=7 nowhere"),
    // a repository with no commit below the top, which `add` refuses unless a rule leaves it out
    Write("docs/new.md", "new\n"),
    Git("init -q docs/inner"),
    Git("add -A"),
    Git("add -A -- docs"),
    Git("status --porcelain -z --no-renames --untracked-files=normal"),
    Git("status --porcelain -unormal"),
    Git("status --porcelain -uall"),
    Git("status --porcelain -- top.md"),
    Git("add -A -- docs/new.md"),
    Git("init -q fresh/inner"),
    Write("fresh/new.md", "new\n"),
    Git("status --porcelain"),
    Git("diff --cached --name-only"),
    Write(".gitignore", "inner\n"),
    Git("status --porcelain"),
    Git("add -A"),
    Git("diff --cached --name-only"),
];

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_a_hand_in_as_the_real_git_does() {
    compared(SCRIPT);
}

// A work tree made by hand, as the hand-in's foresight makes one: three files, no entry in the repository's list. Its index is filled from a
// tree and given the stages a merge left.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_tree_made_by_hand_answers_as_the_real_one_does() {
    let answers = |held: bool| {
        let (at, by) = (top("by-hand"), top("by-hand-tree"));
        let (at, by) = (Path::new(at.as_str()), Path::new(by.as_str()));
        let git = |dir: &Path, words: &[&str], input: &str| {
            let mut cmd = Command::new("git");
            cmd.arg("-C").arg(dir);
            cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(words);
            let done = match held {
                true => output(&cmd, input).unwrap(),
                false => karo_os::spawn::fed(&mut cmd, input.to_owned()).unwrap(),
            };
            let out = String::from_utf8(done.stdout).unwrap();
            (done.status.code().unwrap(), out.trim_end().to_owned())
        };
        if held {
            assert!(run(&at.to_string_lossy(), &["init", "-q", "-b", "main"]).ok());
        } else {
            assert_eq!(git(at, &["init", "-q", "-b", "main"], "").0, 0);
        }
        let commit = |text: &str| {
            for (path, text) in [("a.md", text), ("d/b.md", "b\n"), ("none", "")] {
                std::fs::create_dir_all(at.join("d")).unwrap();
                std::fs::write(at.join(path), text).unwrap();
            }
            assert_eq!(git(at, &["add", "-A"], "").0, 0);
            assert_eq!(git(at, &["commit", "-qm", "one"], "").0, 0);
            git(at, &["rev-parse", "HEAD"], "").1
        };
        let (one, two) = (commit("1\n"), commit("2\n"));
        let (tree, own) = (by.join("tree"), by.join("git"));
        std::fs::create_dir_all(tree.join("d")).unwrap();
        std::fs::create_dir_all(&own).unwrap();
        let common = at.join(".git").canonicalize().unwrap();
        std::fs::write(own.join("commondir"), format!("{}\n", common.display())).unwrap();
        std::fs::write(own.join("HEAD"), format!("{one}\n")).unwrap();
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        let id = |of: &str| git(at, &["hash-object", "-w", "--stdin"], of).1;
        let (was, ours, theirs) = (id("1\n"), id("2\n"), id("3\n"));
        let gone = "0".repeat(40);
        let rows = format!("0 {gone}\ta.md\n100644 {was} 1\ta.md\n100644 {ours} 2\ta.md\n100644 {theirs} 3\ta.md\n100644 {theirs}\tnew.md\n");
        let asks = [
            (&["ls-files"][..], ""),
            (&["read-tree", &two], ""),
            (&["update-index", "--index-info"], &rows),
            (&["ls-files", "-u"], ""),
            (&["ls-files"], ""),
            (&["show", ":3:a.md"], ""),
            (&["show", ":new.md"], ""),
            (&["checkout", "-q", "--", "d"], ""),
            (&["log", "--format=%s", "HEAD"], ""),
            (&["show", "HEAD:a.md"], ""),
        ];
        let mut told: Vec<_> = asks.iter().map(|(w, input)| git(&tree, w, input)).collect();
        told.push((0, std::fs::read_to_string(tree.join("d/b.md")).unwrap()));
        // the repository's list has no such tree, and it goes with its directory
        std::fs::remove_dir_all(by).unwrap();
        told.push((
            git(at, &["worktree", "list"], "").1.lines().count() as i32,
            String::new(),
        ));
        told
    };
    assert_eq!(answers(false), answers(true));
}

// An index of the command's own (`GIT_INDEX_FILE`): written, read back and committed from, the tree's own left as it stood.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn an_index_file_given_is_the_one_read_and_written() {
    let answers = |real: bool| {
        let at = top("index-file");
        let index = Path::new(at.as_str()).join(".git/own.index");
        let git = |own: bool, words: &[&str]| {
            let mut cmd = Command::new("git");
            cmd.args([
                "-C",
                at.as_str(),
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
            ]);
            cmd.args(words);
            if own {
                cmd.env("GIT_INDEX_FILE", &index);
            }
            let done = match real {
                true => cmd.output().unwrap(),
                false => output(&cmd, "").unwrap(),
            };
            let said = String::from_utf8(done.stdout).unwrap();
            (done.status.success(), said.trim_end().to_owned())
        };
        if real {
            assert!(git(false, &["init", "-q", "-b", "main"]).0);
        } else {
            run(&at, &["init", "-q", "-b", "main"]);
        }
        let write = |name: &str| std::fs::write(Path::new(at.as_str()).join(name), "x\n").unwrap();
        write("a.md");
        assert!(git(false, &["add", "-A"]).0);
        assert!(git(false, &["commit", "-qm", "one"]).0);
        write("b.md");
        let mut out = vec![git(true, &["ls-files"]), git(true, &["read-tree", "HEAD"])];
        out.push(git(true, &["ls-files"]));
        out.push(git(true, &["add", "-A"]));
        out.push(git(true, &["ls-files"]));
        out.push(git(false, &["ls-files"]));
        let tree = git(true, &["write-tree"]).1;
        let made = git(false, &["commit-tree", &tree, "-p", "HEAD", "-m", "own"]).1;
        out.push(git(false, &["ls-tree", "-r", "--name-only", &made]));
        out.push(git(false, &["ls-tree", "-r", "--name-only", &tree]));
        out.push(git(false, &["diff", "--name-only", "HEAD", &tree]));
        out.push(git(false, &["show", &format!("{tree}:b.md")]));
        // a merge over a base named, its own side's files taken back out
        let based = format!("--merge-base={made}");
        let merged = git(
            false,
            &["merge-tree", "--write-tree", &based, "HEAD", &made],
        )
        .1;
        out.push(git(false, &["ls-tree", "-r", "--name-only", &merged]));
        let none = [
            "merge-tree",
            "--write-tree",
            "--merge-base=none",
            "HEAD",
            "HEAD",
        ];
        out.push((git(false, &none).0, String::new()));
        out.push(git(false, &["read-tree", &tree]));
        out.push(git(false, &["ls-files"]));
        out
    };
    assert_eq!(answers(false), answers(true));
}
