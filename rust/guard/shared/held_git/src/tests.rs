// The repository in memory: who it answers, a linked tree of it, and what it refuses to guess. `e2e.rs` holds its answers to the real
// git's.

use std::path::Path;

use l7r_base::tempdir::{Held, TempDir};

use super::{answer, output, run, stage};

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
    assert!(stops("log-atom", "log --format=%ae"));
    assert!(stops("ref-atom", "for-each-ref --format=%(subject)"));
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
    let rows = format!("100644 {empty}\tfull/1\n100644 {empty}\tfull/2\n");
    let index = ["update-index", "--add", "--index-info"];
    assert_eq!(git(&dir, &index, &rows).0, 0);
    assert_eq!(git(&dir, &["ls-files"], "").1, "full/1\nfull/2\n");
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
