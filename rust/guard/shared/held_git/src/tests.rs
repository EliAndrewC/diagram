// The repository in memory: who it answers, a linked tree of it, and what it refuses to guess. `e2e.rs` holds its answers to the real
// git's.

use std::path::Path;

use karo_os::tempdir::{Held, TempDir};

use super::{answer, dated, given, mirrored, output, run, sharing, stage};

mod e2e;

fn top(tag: &str) -> Held<String> {
    let d = TempDir::new(&format!("git-in-memory-{tag}"));
    let at = d.path().canonicalize().unwrap();
    d.hold(at.to_string_lossy().into_owned())
}

// A linked tree is a repository of its own there, at the commit it was made from.
#[test]
fn a_linked_tree_stands_at_its_commit() {
    let held = top("linked");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(format!("{at}/f.md"), "f\n").unwrap();
    std::fs::write(format!("{at}/.gitignore"), "trees\n").unwrap();
    run(at, &["add", "."]);
    run(at, &["commit", "-q", "-m", "one"]);
    run(at, &["worktree", "add", "-q", "--detach", "trees/w"]);
    let tree = format!("{at}/trees/w");
    assert_eq!(run(&tree, &["rev-parse", "--show-toplevel"]).out, tree);
    let own = run(&tree, &["rev-parse", "--absolute-git-dir"]).out;
    assert_eq!(own, format!("{at}/.git/worktrees/w"));
    let common = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
    assert_eq!(run(&tree, &common).out, format!("{at}/.git"));
    let head = |of: &str| run(of, &["rev-parse", "HEAD"]).out;
    assert_eq!(head(&tree), head(at));
    std::fs::write(format!("{tree}/f.md"), "changed\n").unwrap();
    assert_eq!(run(&tree, &["status", "--porcelain"]).out, " M f.md");
    assert_eq!(run(at, &["status", "--porcelain"]).out, "");
}

// A tree whose `.git` is a file a fixture wrote is held too, and no index is written for it.
#[test]
fn a_tree_whose_git_is_a_file_is_held_with_no_index_file() {
    let held = top("git-file");
    let (common, tree) = (
        Path::new(&*held).join("c/.git"),
        Path::new(&*held).join("w"),
    );
    super::worktree(&common, &tree, "w");
    let at = tree.to_string_lossy();
    assert_eq!(run(&at, &["init", "-q"]).code, 0);
    assert_eq!(run(&at, &["rev-parse", "--show-toplevel"]).out, at);
    assert!(tree.join(".git").is_file());
}

// A file's text is found by its id, as `rev-parse` gives it.
#[test]
fn a_file_s_text_is_found_by_its_id() {
    let held = top("by-id");
    run(&held, &["init", "-q"]);
    std::fs::write(format!("{}/f.md", *held), "one\ntwo\n").unwrap();
    run(&held, &["add", "f.md"]);
    run(&held, &["commit", "-q", "-m", "x"]);
    let id = run(&held, &["rev-parse", "HEAD:f.md"]).out;
    assert_eq!(run(&held, &["cat-file", "-p", &id]).out, "one\ntwo");
}

// Would catch a placeholder that answers with another's words, each being worked out by its own name alone.
#[test]
fn each_placeholder_of_a_log_says_its_own() {
    let held = top("placeholders");
    run(&held, &["init", "-q"]);
    let commit = |day: u64, words: &str| {
        let made = || run(&held, &["commit", "-q", "--allow-empty", "-m", words]);
        dated(Some(day * 86_400), made);
        run(&held, &["rev-parse", "HEAD"]).out
    };
    let first = commit(1, "one");
    let second = commit(2, "two\n\nWhy.\n\nLedger-rows: a b");
    let says = |format: &str| {
        let format = format!("--format={format}");
        run(&held, &["log", "-1", &format]).out
    };
    assert_eq!(says("%H %h"), format!("{second} {}", &second[..7]));
    assert_eq!(says("%P %p"), format!("{first} {}", &first[..7]));
    let day = "1970-01-03T00:00:00Z";
    assert_eq!(says("%aI %cI"), format!("{day} {day}"));
    assert_eq!(
        says("%as %cs %at %ct"),
        "1970-01-03 1970-01-03 172800 172800"
    );
    assert_eq!(says("%ad"), "1970-01-03 00:00:00 +0000");
    assert_eq!(says("%an %ae"), "t t@t");
    assert_eq!(says("a%x00b%x01c%x09d%x1ee%x1ff"), "a\0b\x01c\td\x1ee\x1ff");
    assert_eq!(says("%s%n%b"), "two\nWhy.\n\nLedger-rows: a b");
    assert_eq!(says("%B"), "two\n\nWhy.\n\nLedger-rows: a b");
    let rows = "%(trailers:key=Ledger-rows,separator=%x2C)";
    assert_eq!(says(rows), "Ledger-rows: a b");
}

// Would catch a moved file no longer told from its neighbors: each of a directory moved with a line added is found at its own old
// path, the first of two alike is taken, and one that shares a line but is not alike is new.
#[test]
fn a_moved_directory_s_files_are_each_found_by_the_lines_they_kept() {
    use super::state::{changes, Tree};
    let file = |n: u8| format!("fn a{n}() {{}}\nfn b{n}() {{}}\nshared\n");
    let tree = |files: &[(&str, String)]| -> Tree {
        let files = files.iter();
        files.map(|(p, t)| ((*p).to_owned(), t.clone())).collect()
    };
    let was = tree(&[
        ("old/1", file(1)),
        ("old/2", file(2)),
        ("old/2b", file(2)),
        ("old/3", file(3)),
    ]);
    let now = tree(&[
        ("new/2", file(2) + "// moved\n"),
        ("new/3", file(3)),
        (
            "new/9",
            "shared\nand much else that is new to it\n".to_owned(),
        ),
    ]);
    let told = |renames: bool| -> Vec<(char, String, String)> {
        let all = changes(&was, &now, renames).into_iter();
        all.map(|c| (c.how, c.old, c.path)).collect()
    };
    let row = |how: char, old: &str, path: &str| (how, old.to_owned(), path.to_owned());
    let moved = [
        row('R', "old/2", "new/2"),
        row('R', "old/3", "new/3"),
        row('A', "new/9", "new/9"),
        row('D', "old/1", "old/1"),
        row('D', "old/2b", "old/2b"),
    ];
    assert_eq!(told(true), moved);
    assert!(told(false).iter().all(|(how, ..)| *how != 'R'));
}

// Would catch: a tree's own top taken to stand once it is gone, or a question asked by a link's path answered from outside.
#[test]
fn a_question_is_placed_where_the_disk_has_its_directory() {
    let held = top("placed");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    run(at, &["commit", "-q", "--allow-empty", "-m", "one"]);
    run(at, &["worktree", "add", "-q", "--detach", "w"]);
    let (tree, link) = (format!("{at}/w"), format!("{at}/link"));
    std::os::unix::fs::symlink(&tree, &link).unwrap();
    let asked = |dir: &str| run(dir, &["rev-parse", "--show-toplevel"]);
    assert_eq!(
        (asked(&tree).out, asked(&link).out),
        (tree.clone(), tree.clone())
    );
    std::fs::remove_dir_all(&tree).unwrap();
    assert!(asked(&tree).err.contains("cannot change to"));
    assert_eq!(asked(at).out, at);
}

// A top asked again is answered with no look at the other repositories, so only while its own files and git directory stand there. Would catch
// one answered for a git directory that is gone or lies elsewhere, for a tree whose files are gone, for a link put in a top's place, or for a
// lost HEAD.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_top_whose_git_directory_or_files_left_is_not_answered_from_memory_alone() {
    let held = top("settled");
    let made = |name: &str| {
        let at = format!("{}/{name}", held.as_str());
        std::fs::create_dir_all(&at).unwrap();
        run(&at, &["init", "-q"]);
        std::fs::write(format!("{at}/{name}.md"), "f\n").unwrap();
        run(&at, &["add", "."]);
        run(&at, &["commit", "-q", "-m", name]);
        at
    };
    let (a, b) = (made("a"), made("b"));
    let subject = |at: &str| answer(Path::new(at), &["log", "--format=%s"]).unwrap();
    assert_eq!((subject(&a).out, subject(&b).out), ("a".into(), "b".into()));
    // a linked tree's files gone, its directory in the repository left
    let tree = format!("{a}-tree");
    run(&a, &["worktree", "add", "-q", "--detach", &tree]);
    assert_eq!(subject(&tree).out, "a");
    std::fs::remove_dir_all(&tree).unwrap();
    assert_eq!(subject(&tree).code, 128);
    // a link in the place of a top leads to another repository
    let away = format!("{b}-away");
    std::fs::rename(&b, &away).unwrap();
    std::os::unix::fs::symlink(&a, &b).unwrap();
    assert_eq!(subject(&b).out, "a");
    // a mirrored one without its HEAD, and one without its git directory while another stands
    mirrored(Path::new(&a));
    assert_eq!(subject(&a).out, "a");
    std::fs::rename(format!("{a}/.git/HEAD"), format!("{a}/HEAD")).unwrap();
    assert_eq!(subject(&a).code, 128);
    let c = made("c");
    std::fs::remove_dir_all(format!("{a}/.git")).unwrap();
    assert_eq!(subject(&a).code, 128);
    assert_eq!(subject(&c).out, "c");
}

// Would catch a `reset --hard` that leaves a file changed on disk as it is, or writes again one that stands as HEAD has it.
#[test]
fn a_hard_reset_writes_the_files_that_changed_alone() {
    let held = top("reset-writes");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    for f in ["same.md", "changed.md", "gone.md"] {
        std::fs::write(format!("{at}/{f}"), "f\n").unwrap();
    }
    run(at, &["add", "."]);
    run(at, &["commit", "-q", "-m", "one"]);
    std::fs::write(format!("{at}/changed.md"), "other\n").unwrap();
    std::fs::remove_file(format!("{at}/gone.md")).unwrap();
    let written = |f: &str| {
        let m = std::fs::metadata(format!("{at}/{f}")).unwrap();
        m.modified().unwrap()
    };
    let long_ago = std::time::SystemTime::UNIX_EPOCH;
    let same = std::fs::File::options()
        .write(true)
        .open(format!("{at}/same.md"))
        .unwrap();
    same.set_modified(long_ago).unwrap();
    assert!(run(at, &["reset", "-q", "--hard"]).ok());
    assert_eq!(written("same.md"), long_ago);
    for f in ["same.md", "changed.md", "gone.md"] {
        assert_eq!(std::fs::read_to_string(format!("{at}/{f}")).unwrap(), "f\n");
    }
}

// Would catch: a file written with no directory made for it, or a refusal of the disk's passed over.
#[test]
fn a_file_is_written_with_its_directory_and_read_whole() {
    let held = top("put");
    let at = Path::new(&*held).join("a/b/f");
    for text in ["one", "two"] {
        super::put(&at, text).unwrap();
        assert_eq!(super::state::bytes(&at).unwrap(), text.as_bytes());
    }
    assert!(super::put(&at.join("g"), "x").is_err());
    assert!(super::put(at.parent().unwrap(), "x").is_err());
    super::put(&at, &"x".repeat(9000)).unwrap();
    assert_eq!(super::state::bytes(&at).unwrap().len(), 9000);
    assert!(super::state::bytes(Path::new("/no/such")).is_none());
}

// A commit made under a date bears it, one made after it is made now, and a date inside another ends at its own.
#[test]
fn a_dated_commit_bears_its_date() {
    let held = top("dated");
    let commit = || {
        run(&held, &["commit", "-q", "--allow-empty", "-m", "x"]);
        let said = run(&held, &["show", "-s", "--format=%ct", "HEAD"]).out;
        said.parse::<u64>().unwrap()
    };
    run(&held, &["init", "-q"]);
    let (inner, outer) = dated(Some(1_000), || (dated(Some(2_000), commit), commit()));
    assert_eq!((inner, outer), (2_000, 1_000));
    assert!(commit() > 1_700_000_000);
}

#[test]
#[should_panic(expected = "does not know")]
fn a_command_it_does_not_know_stops_the_test() {
    let held = top("unknown");
    run(&held, &["init", "-q"]);
    run(&held, &["bisect", "start"]);
}

#[test]
#[should_panic(expected = "does not know `--short`")]
fn an_option_it_does_not_know_stops_the_test() {
    let held = top("unknown-option");
    run(&held, &["init", "-q"]);
    run(&held, &["status", "--short"]);
}

#[test]
#[should_panic(expected = "past a marked path")]
fn a_command_that_writes_the_index_past_a_marked_path_stops_the_test() {
    let held = top("marked");
    run(&held, &["init", "-q"]);
    std::fs::write(format!("{}/a.md", *held), "a\n").unwrap();
    run(&held, &["add", "-A"]);
    run(&held, &["update-index", "--assume-unchanged", "a.md"]);
    run(&held, &["add", "-A"]);
}

// A linked tree is listed beside its checkout, on a branch or at a commit alone, and is gone once removed.
#[test]
fn the_linked_trees_are_listed_until_they_are_removed() {
    let held = top("listed");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    run(at, &["commit", "-q", "--allow-empty", "-m", "one"]);
    run(at, &["worktree", "add", "-q", "w1"]);
    run(at, &["worktree", "add", "-q", "--detach", "w2"]);
    let head = run(at, &["rev-parse", "HEAD"]).out;
    let entry = |top: &str, on: &str| format!("worktree {top}\nHEAD {head}\n{on}\n\n");
    let (w1, w2) = (format!("{at}/w1"), format!("{at}/w2"));
    let first = entry(at, "branch refs/heads/main") + &entry(&w1, "branch refs/heads/w1");
    let list = || run(at, &["worktree", "list", "--porcelain"]).out;
    let all = first.clone() + &entry(&w2, "detached");
    assert_eq!(list(), all.trim_end());
    assert!(run(at, &["worktree", "remove", "--force", &w2]).ok());
    assert_eq!(list(), first.trim_end());
    assert!(!Path::new(&w2).exists());
    assert!(!run(at, &["worktree", "remove", "--force", &w2]).ok());
}

// `worktree add -b` stands the new tree on the new branch, whatever its directory is called; a name already taken is refused.
#[test]
fn a_linked_tree_is_added_on_a_new_branch() {
    let held = top("branched");
    let at = held.as_str();
    run(at, &["init", "-q", "-b", "main"]);
    run(at, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let add = |branch: &str, dir: &str| run(at, &["worktree", "add", "-q", "-b", branch, dir]);
    assert!(add("fresh", "w1").ok());
    let on = run(&format!("{at}/w1"), &["symbolic-ref", "HEAD"]).out;
    assert_eq!(on, "refs/heads/fresh");
    let taken = add("main", "w2");
    let why = "fatal: a branch named 'main' already exists";
    assert_eq!((taken.code, taken.err.as_str()), (255, why));
    assert!(!Path::new(&format!("{at}/w2")).exists());
}

// A commit's time is shown as git words it in UTC, over the turn of a year, a leap day and a day's last second.
#[test]
fn a_commit_s_time_is_shown_as_it_was_given() {
    for at in [
        "1970-01-01T00:00:00Z",
        "2000-02-29T12:30:01Z",
        "2100-12-31T23:59:59Z",
    ] {
        assert_eq!(super::dates::shown(super::dates::seconds(at)), at);
    }
    assert_eq!(super::dates::seconds("2026-12-24T09:21:28Z"), 1_798_104_088);
}

// A held index lock refuses what would write the index, in git's words, and nothing that only reads it.
#[test]
fn a_held_index_lock_refuses_the_writes() {
    let held = top("locked");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(Path::new(at).join("f.md"), "f\n").unwrap();
    std::fs::write(Path::new(at).join(".git/index.lock"), "").unwrap();
    let said = run(at, &["add", "."]);
    assert_eq!(said.code, 128);
    let why = format!("fatal: Unable to create '{at}/.git/index.lock': File exists.");
    assert_eq!(said.err, why);
    assert_eq!(run(at, &["status", "--porcelain"]).out, "?? f.md");
}

// An index file written here, or by a real git as a fixture's kept files hold it, is read past; any other is one git cannot read.
#[test]
fn an_index_file_is_corrupt_only_where_no_git_wrote_it() {
    let held = top("indexed");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    let index = Path::new(at).join(".git/index");
    let id = "a".repeat(40);
    for (holds, code) in [("DIRC\0\0\0\u{2}", 0), (&id, 0), ("garbled", 128)] {
        std::fs::write(&index, holds).unwrap();
        assert_eq!(run(at, &["add", "-A"]).code, code, "{holds}");
    }
    std::fs::remove_file(&index).unwrap();
    assert!(run(at, &["add", "-A"]).ok());
}

// A stage set by hand is the one read, and leaves the path unmerged with no other side to take.
#[test]
fn a_stage_set_by_hand_leaves_its_path_unmerged() {
    let held = top("staged");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(Path::new(at).join("f.md"), "f\n").unwrap();
    run(at, &["add", "."]);
    stage(Path::new(at), "f.md", [Some("base\n"), None, None]);
    assert_eq!(
        run(at, &["diff", "--name-only", "--diff-filter=U"]).out,
        "f.md"
    );
    assert_eq!(run(at, &["show", ":1:f.md"]).out, "base");
    assert!(!run(at, &["checkout", "--ours", "--", "f.md"]).ok());
}

// A linked tree and its checkout hold the same commits and refs, whichever of the two moved them.
#[test]
fn a_linked_tree_shares_its_commits_and_refs() {
    let held = top("shared");
    let at = held.as_str();
    let ask = |of: &str, words: &str| run(of, &words.split(' ').collect::<Vec<_>>());
    ask(at, "init -q -b main");
    ask(at, "commit -q --allow-empty -m one");
    ask(at, "worktree add -q --detach w HEAD");
    let tree = format!("{at}/w");
    ask(&tree, "commit -q --allow-empty -m two");
    ask(&tree, "update-ref refs/heads/moved HEAD");
    assert_eq!(ask(at, "log -1 --format=%s moved").out, "two");
    assert_eq!(ask(at, "log -1 --format=%s").out, "one");
    let trees = "for-each-ref --format=%(refname)%09%(worktreepath)";
    let rows = format!("refs/heads/main\t{at}\nrefs/heads/moved\t");
    assert_eq!(ask(&tree, trees).out, rows);
    // a commit made of another's tree, on two parents
    let made = ask(at, "commit-tree moved^{tree} -p moved -p main -m joined").out;
    let listed = ask(at, &format!("rev-list --parents -n1 {made}")).out;
    assert_eq!(listed.split(' ').count(), 3, "{listed}");
    let tree_of = |rev: &str| ask(at, &format!("rev-parse {rev}^{{tree}}")).out;
    assert_eq!(tree_of(&made), tree_of("main"));
    assert!(!ask(at, "commit-tree nowhere^{tree} -m x").ok());
    assert!(!ask(at, "rev-parse nowhere^{tree}").ok());
    assert_eq!(ask(at, "rev-list --reverse moved").out.lines().count(), 2);
}

// What it does not work out stops the test: an atom of a format, and one file two sides moved apart.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn what_it_does_not_work_out_stops_the_test() {
    let stops = |tag: &str, last: &str| {
        let held = top(tag);
        let at = held.as_str();
        let ask = |words: &str| run(at, &words.split(' ').collect::<Vec<_>>());
        ask("init -q -b main");
        std::fs::write(Path::new(at).join("f.md"), "1\n2\n").unwrap();
        ask("add .");
        ask("commit -qm base");
        ask("checkout -q -b side");
        ask("mv -- f.md side.md");
        ask("commit -qm theirs");
        ask("checkout -q main");
        ask("mv -- f.md main.md");
        ask("commit -qm ours");
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ask(last))).is_err()
    };
    assert!(stops("apart", "merge -q --no-edit side"));
    assert!(stops("log-atom", "log --format=%GK"));
    assert!(stops("ref-atom", "for-each-ref --format=%(authorname)"));
    assert!(stops("date", "commit -q --allow-empty -m x --date today"));
    assert!(stops("pattern", "grep f.* HEAD"));
    assert!(stops("size", "cat-file -s HEAD"));
    assert!(stops("patch", "show -p HEAD"));
    for words in [
        "grep -h -l -F -e 1 HEAD",
        "grep -o -E 1 HEAD",
        "grep -h -o -F -e 1 HEAD",
        "grep -h -o -A1 -E 1 HEAD",
        "grep -c -h -F -e 1 HEAD",
        "grep -c -l -F -e 1 HEAD",
        "diff --raw HEAD",
        "diff-tree -r -M --no-abbrev HEAD~1 HEAD",
        "ls-tree -t --name-only HEAD",
        "ls-tree -r -t HEAD",
        "tag x -m message",
        "push -q far",
    ] {
        assert!(stops("form", words), "{words}");
    }
    assert!(!stops("known", "log --format=%s"));
}

// The files a merge would write are read from the tree it names, and no branch moves.
#[test]
fn a_merge_s_tree_is_read_by_its_id() {
    let held = top("merge-tree");
    let at = held.as_str();
    let put = |name: &str| std::fs::write(Path::new(at).join(name), name).unwrap();
    run(at, &["init", "-q", "-b", "main"]);
    run(at, &["commit", "-q", "--allow-empty", "-m", "base"]);
    run(at, &["checkout", "-q", "-b", "side"]);
    put("theirs.md");
    run(at, &["add", "."]);
    run(at, &["commit", "-qm", "theirs"]);
    run(at, &["checkout", "-q", "main"]);
    put("ours.md");
    run(at, &["add", "."]);
    run(at, &["commit", "-qm", "ours"]);
    let head = run(at, &["rev-parse", "HEAD"]).out;
    let tree = run(at, &["merge-tree", "--write-tree", "HEAD", "side"]).out;
    let files = run(at, &["ls-tree", "-r", "--name-only", &tree]).out;
    assert_eq!(files, "ours.md\ntheirs.md");
    assert_eq!(run(at, &["rev-parse", "HEAD"]).out, head);
    let short = run(at, &["rev-parse", "--short", "HEAD"]).out;
    assert_eq!(short, head[..7]);
}

// A reader's own `init` is made in memory where its thread holds a repository, and what it feeds on stdin is answered there.
#[test]
fn a_git_fed_by_hand_is_answered_from_memory() {
    use std::process::Command;
    let elsewhere = top("fed-elsewhere");
    run(&elsewhere, &["init", "-q"]);
    let dir = TempDir::new("git-in-memory-fed");
    let git = |at: &Path, words: &[&str], input: &str| {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(at).args(words);
        let done = output(&cmd, input).unwrap();
        let text = String::from_utf8(done.stdout).unwrap();
        (done.status.code().unwrap(), text)
    };
    assert_eq!(git(&dir, &["init", "-q"], "").0, 0);
    let empty = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    let rows = format!("100644 {empty}\tfull/1\n100644 blob {empty}\tfull/2\n");
    let index = ["update-index", "--add", "--index-info"];
    assert_eq!(git(&dir, &index, &rows).0, 0);
    assert_eq!(git(&dir, &["ls-files"], "").1, "full/1\nfull/2\n");
    // as git 2.53 says it of a file put in the index by its blob alone
    let unseen =
        "  ctime: 0:0\n  mtime: 0:0\n  dev: 0\tino: 0\n  uid: 0\tgid: 0\n  size: 0\tflags: 0\n";
    let records = git(&dir, &["ls-files", "--debug", "-z"], "").1;
    assert_eq!(records, format!("full/1\0{unseen}full/2\0{unseen}"));
    std::fs::write(dir.join("a.md"), "").unwrap();
    let ids = ["hash-object", "--stdin-paths"];
    let two = format!("{empty}\n{empty}\n");
    assert_eq!(git(&dir, &ids, "a.md\na.md\n"), (0, two));
    assert_eq!(git(&dir, &ids, "a.md\nnone.md\n").0, 128);
    assert_eq!(git(&dir.join("none"), &ids, "a.md\n").0, 128);
    // it has no remote to fetch from
    assert_eq!(
        git(&dir, &["fetch", "-q", "origin"], ""),
        (128, String::new())
    );
    let outside = Path::new(elsewhere.as_str()).parent().unwrap();
    assert_eq!(git(outside, &ids, "a.md\n").0, 128);
}

// A directory of no repository is refused while the thread holds one, a program that is not git is not answered, and with the
// repository gone nothing is.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn it_answers_git_alone_and_while_its_repository_stands() {
    let held = top("alone");
    let git = |program: &str| std::process::Command::new(program);
    assert!(output(git("git").arg("status"), "").is_none());
    run(&held, &["init", "-q"]);
    let outside = output(git("git").args(["-C", "/", "status"]), "").unwrap();
    assert_eq!(outside.status.code(), Some(128));
    let batch = output(git("git").args(["-C", "/", "cat-file", "--batch"]), "x");
    assert_eq!(batch.unwrap().status.code(), Some(128));
    assert!(output(git("sh").arg("status"), "").is_none());
    // a subcommand it does not know is for the real git to answer
    assert!(output(git("git").args(["-C", held.as_str(), "fetch"]), "").is_none());
    drop(held);
    assert!(answer(Path::new("/"), &["status"]).is_none());
}

// A linked tree stands on the branch named or on a new one of its directory's name, and the add is refused where the place or the branch
// is not free.
#[test]
fn a_linked_tree_is_added_where_git_would_add_it() {
    let held = top("added");
    let at = held.as_str();
    let ask = |words: &str| run(at, &words.split(' ').collect::<Vec<_>>());
    ask("init -q -b main");
    ask("commit -q --allow-empty -m one");
    ask("branch side");
    assert!(ask("worktree add -q trees/w side").ok());
    let on = |tree: &str| {
        run(
            &format!("{at}/{tree}"),
            &["rev-parse", "--abbrev-ref", "HEAD"],
        )
        .out
    };
    assert_eq!(on("trees/w"), "side");
    assert!(ask("worktree add -q trees/at HEAD^{commit}").ok());
    assert_eq!(on("trees/at"), "HEAD");
    // a second directory of one name has an entry of its own
    assert!(ask("worktree add -q --detach other/w").ok());
    let own = run(
        &format!("{at}/other/w"),
        &["rev-parse", "--absolute-git-dir"],
    )
    .out;
    assert_eq!(own, format!("{at}/.git/worktrees/w1"));
    assert!(!ask("worktree add -q --detach none nowhere").ok());
    std::fs::write(format!("{at}/other/w/f.md"), "f\n").unwrap();
    assert!(!ask("worktree add -q --detach other/w").ok());
    // one gone from disk keeps its place until it is pruned or the add is forced
    std::fs::remove_dir_all(format!("{at}/other/w")).unwrap();
    assert!(!ask("worktree add -q --detach other/w").ok());
    assert!(ask("worktree add -q -f -f --detach other/w").ok());
    std::fs::remove_dir_all(format!("{at}/other/w")).unwrap();
    assert!(ask("worktree prune").ok());
    assert!(ask("worktree add -q --detach other/w").ok());
}

// A tree locked or changed is not removed, and one outside every repository has none.
#[test]
fn a_linked_tree_locked_or_changed_is_kept() {
    let held = top("kept");
    let at = held.as_str();
    let ask = |words: &str| run(at, &words.split(' ').collect::<Vec<_>>());
    ask("init -q -b main");
    ask("commit -q --allow-empty -m one");
    ask("worktree add -q --detach w");
    ask("worktree add -q --detach v");
    std::fs::write(format!("{at}/v/f.md"), "f\n").unwrap();
    assert!(!ask("worktree remove v").ok());
    assert!(ask("worktree remove --force v").ok());
    assert!(ask("worktree lock w").ok());
    assert!(ask("worktree list --porcelain")
        .out
        .ends_with("detached\nlocked"));
    assert!(!ask("worktree remove --force w").ok());
    assert!(!ask("worktree lock nowhere").ok());
    assert!(!run("/", &["worktree", "list"]).ok());
    for words in ["worktree add --track w", "worktree move w v"] {
        let ask = std::panic::AssertUnwindSafe(|| ask(words));
        assert!(std::panic::catch_unwind(ask).is_err(), "{words}");
    }
}

// The refs and each tree's HEAD stand as files where they are asked for, and follow every move.
#[test]
fn a_mirrored_repository_keeps_its_refs_on_disk() {
    let held = top("mirrored");
    let at = held.as_str();
    let ask = |of: &str, words: &str| run(of, &words.split(' ').collect::<Vec<_>>());
    let read = |path: &str| std::fs::read_to_string(format!("{at}/.git/{path}")).ok();
    ask(at, "init -q -b main");
    mirrored(Path::new(at));
    assert_eq!(read("HEAD").unwrap(), "ref: refs/heads/main\n");
    ask(at, "commit -q --allow-empty -m one");
    let id = ask(at, "rev-parse HEAD").out + "\n";
    assert_eq!(read("refs/heads/main").unwrap(), id);
    ask(at, "worktree add -q --detach w");
    assert_eq!(read("worktrees/w/HEAD").unwrap(), id);
    ask(&format!("{at}/w"), "checkout -q -b side");
    assert_eq!(read("worktrees/w/HEAD").unwrap(), "ref: refs/heads/side\n");
    ask(at, "update-ref -d refs/heads/side");
    assert_eq!(read("refs/heads/side"), None);
    // a remote's branches go with it
    ask(at, "clone -q --bare . far.git");
    ask(at, "remote add far far.git");
    ask(at, "fetch -q far");
    assert_eq!(read("refs/remotes/far/main").unwrap(), id);
    ask(at, "remote remove far");
    assert_eq!(read("refs/remotes/far/main"), None);
}

// A thread given the repositories asks and changes the same ones.
#[test]
fn a_second_thread_shares_the_repository() {
    let held = top("threads");
    let at = held.as_str().to_owned();
    run(&at, &["init", "-q", "-b", "main"]);
    let (share, there) = (sharing(), at.clone());
    let made = std::thread::spawn(move || {
        share();
        run(&there, &["commit", "-q", "--allow-empty", "-m", "there"]).ok()
    });
    assert!(made.join().unwrap());
    assert_eq!(run(&at, &["log", "-1", "--format=%s"]).out, "there");
}

// Each line by the oldest commit that has held it since, one not committed by no commit; a file's text by its id, byte for byte.
#[test]
fn a_line_is_blamed_on_the_commit_it_came_with() {
    let held = top("blamed");
    let at = held.as_str();
    let ask = |words: &str| run(at, &words.split(' ').collect::<Vec<_>>());
    let write = |text: &str| std::fs::write(format!("{at}/f.md"), text).unwrap();
    ask("init -q -b main");
    write("a\n");
    assert!(!ask("blame --line-porcelain -- f.md").ok());
    ask("add -A");
    ask("commit -qm one");
    let one = ask("rev-parse --short=12 HEAD").out;
    write("a\nb\n");
    ask("commit -qam two");
    let two = ask("rev-parse --short=12 HEAD").out;
    write("a\nb\nc\n");
    let said = ask("blame --line-porcelain -- f.md").out;
    let first = said.lines().step_by(3).map(|l| l[..12].to_owned());
    assert_eq!(first.collect::<Vec<_>>(), [one, two, "0".repeat(12)]);
    let blob = ask("rev-parse HEAD:f.md").out;
    let text = given(Path::new(at), &["cat-file", "blob", &blob], "").unwrap();
    assert_eq!(text.stdout, b"a\nb\n");
}

// A merge listed by its place stops the test.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_history_it_does_not_work_out_stops_the_test() {
    let held = top("crossed");
    let at = held.as_str();
    let ask = |words: &str| run(at, &words.split(' ').collect::<Vec<_>>());
    let write = |text: &str| std::fs::write(format!("{at}/f.md"), text).unwrap();
    let stops = |words: &str| {
        let ask = std::panic::AssertUnwindSafe(|| ask(words));
        assert!(std::panic::catch_unwind(ask).is_err(), "{words}");
    };
    ask("init -q -b main");
    write("base\n");
    ask("add -A");
    ask("commit -qm base");
    for side in ["left", "right"] {
        ask(&format!("checkout -q -B {side} main"));
        write(&format!("{side}\n"));
        ask(&format!("commit -qam {side}"));
    }
    ask("merge -q -s ours --no-edit left");
    stops("rev-list --topo-order HEAD");
}

// Catches an option of `merge-file` read as none where it is asked outside a repository (`--ours` was, until 2026-12-28), and two
// blobs compared in a form that no answer here is made for.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn an_option_it_would_pass_over_stops_the_test() {
    let held = top("passed-over");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    let blob = |name: &str| {
        std::fs::write(Path::new(at).join(name), name).unwrap();
        run(at, &["hash-object", "-w", name]).out
    };
    let (a, b) = (blob("a"), blob("b"));
    let away = Path::new(at).parent().unwrap();
    let stops = |dir: &Path, words: &[&str]| {
        let ask = std::panic::AssertUnwindSafe(|| given(dir, words, ""));
        std::panic::catch_unwind(ask).is_err()
    };
    assert!(stops(
        away,
        &["merge-file", "-p", "--zdiff3", "a", "b", "a"]
    ));
    assert!(!stops(away, &["merge-file", "-p", "--ours", "a", "b", "a"]));
    assert!(stops(Path::new(at), &["diff", "--name-only", &a, &b]));
    assert!(!stops(Path::new(at), &["diff", "-U0", &a, &b]));
}

// An id is worked out once a text, however often a command names it. Would catch one worked out again for each question, or a file of
// another repository given for its id.
#[test]
fn a_text_s_id_is_worked_out_once_and_finds_the_text_in_its_own_repository_alone() {
    let (one, other) = (top("ids-one"), top("ids-other"));
    for (at, text) in [(&one, "alike\n"), (&other, "b like\n")] {
        run(at, &["init", "-q"]);
        std::fs::write(format!("{}/f.md", at.as_str()), text).unwrap();
        run(at, &["add", "."]);
        run(at, &["commit", "-q", "-m", "one"]);
    }
    let id = run(&one, &["rev-parse", "HEAD:f.md"]).out;
    let made = super::ids::made();
    assert_eq!(run(&one, &["rev-parse", "HEAD:f.md"]).out, id);
    let shown = |at: &str| {
        let said = given(Path::new(at), &["cat-file", "blob", &id], "").unwrap();
        (said.status.success(), said.stdout)
    };
    assert_eq!(shown(&one), (true, b"alike\n".to_vec()));
    assert!(!shown(&other).0);
    assert_eq!(super::ids::made(), made);
}

// A question that compares no text opens no file, and one that compares some opens those alone. Would catch every file of a tree read again at
// each question, and an answer changed by a text left unread.
#[test]
fn a_question_reads_the_files_it_compares_and_no_other() {
    let held = top("opened");
    let at = held.as_str();
    let write = |name: &str, text: &str| std::fs::write(format!("{at}/{name}"), text).unwrap();
    run(at, &["init", "-q"]);
    write("one.md", "one\n");
    write("two.md", "two\n");
    run(at, &["add", "."]);
    run(at, &["commit", "-q", "-m", "both"]);
    write("two.md", "two, edited\n");
    write("new.md", "new\n");
    let opened = |ask: &dyn Fn() -> String| {
        let before = super::state::OPENED.get();
        (ask(), super::state::OPENED.get() - before)
    };
    let asked = |words: &[&str]| opened(&|| run(at, words).out);
    let others = ["ls-files", "--others", "--exclude-standard"];
    assert_eq!(asked(&others), ("new.md".to_owned(), 0));
    assert_eq!(asked(&["ls-files", "--others"]).1, 0);
    // the two tracked files, the new one named unread
    let status = asked(&["status", "--porcelain"]);
    assert_eq!(status, (" M two.md\n?? new.md".to_owned(), 2));
    assert_eq!(asked(&["diff", "--name-only"]), ("two.md".to_owned(), 2));
    let words = ["update-index", "-z", "--add", "--remove", "--stdin"];
    let named = || given(Path::new(at), &words, "new.md\0").unwrap().status;
    assert_eq!(
        opened(&|| named().success().to_string()),
        ("true".to_owned(), 1)
    );
    assert_eq!(run(at, &["show", ":new.md"]).out, "new");
    assert_eq!(asked(&["add", "two.md"]).1, 1);
    assert_eq!(run(at, &["show", ":two.md"]).out, "two, edited");
    // what `clean` takes off the disk it names alone
    write("gone.md", "gone\n");
    assert_eq!(asked(&["clean", "-fdq"]).1, 0);
    assert!(!Path::new(at).join("gone.md").exists());
}
