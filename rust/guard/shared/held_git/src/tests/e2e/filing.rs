// The third script: what a filing asks. An id for a tree, a merge that touches none, a pick committed, stopped, continued and dropped, the
// listings by a pattern, and words looked for whole.

use std::path::Path;
use std::process::{Command, Output};

use super::super::top;
use super::compared;
use super::Step::{self, Git, Remove, Write};

const BASE: &str = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n";

const SCRIPT: &[Step] = &[
    Write("a.md", BASE),
    Write("a/one.md", "RULE_ONE here\nnot RULE_ONES\n"),
    Write("a/deep/two.md", "say (RULE_TWO)\n"),
    Write(
        "specs/open/features/7-x/tasks/F7.T1.md",
        "---\nid: F7.T1\ntitle: one RULE_ONE\n---\n",
    ),
    Write("specs/open/features/7-x/spec.md", "# Spec\n"),
    Write(".gitignore", "kept\n"),
    Git("add -A"),
    Git("commit -qm base"),
    Git("update-ref refs/tags/base HEAD"),
    // the index held to the disk: a file as it was, another, gone
    Git("update-index --refresh"),
    Write("a.md", "another\n"),
    Remove("a/one.md"),
    Git("update-index --refresh"),
    Write("a.md", BASE),
    Write("a/one.md", "RULE_ONE here\nnot RULE_ONES\n"),
    Git("update-index --refresh"),
    // a directory's own id, whole and in a listing
    Git("rev-parse HEAD^{tree}"),
    Git("rev-parse HEAD:a"),
    Git("rev-parse HEAD:none"),
    Git("ls-tree HEAD"),
    Git("ls-tree -z --full-tree HEAD"),
    Git("ls-tree -z --full-tree HEAD specs/"),
    Git("ls-tree -d HEAD specs/open/features/7-x specs/open/features/8-y"),
    Git("ls-tree -r --name-only HEAD"),
    Git("ls-tree HEAD -- a.md"),
    Git("ls-tree --name-only HEAD:specs"),
    Git("ls-tree nowhere"),
    Git("cat-file -t HEAD"),
    Git("cat-file -t HEAD:a"),
    Git("cat-file -t HEAD:a.md"),
    Git("cat-file -s HEAD:a.md"),
    Git("cat-file -s HEAD:none.md"),
    Git("cat-file -e HEAD:specs/open/features/7-x"),
    Git("symbolic-ref -q --short HEAD"),
    // a side that changes one line both change, one alone, and a file it drops
    Git("checkout -q -b side"),
    Write("a.md", "a\nTHEIRS\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n"),
    Write("a/one.md", "RULE_ONE here\nnot RULE_ONES\nmore\n"),
    Git("add -A"),
    Git("commit -qm theirs"),
    Write(
        "specs/open/features/7-x/tasks/F7.T1.md",
        "---\nid: F7.T1\ntitle: one RULE_ONE\nverify: DONE.\n---\n",
    ),
    Git("commit -qam ticked"),
    Git("show --format= --name-only HEAD"),
    Git("show --format= --name-only nowhere"),
    Git("checkout -q main"),
    Write("a.md", "a\nOURS\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n"),
    Git("commit -qam ours"),
    Git("merge-tree --write-tree main side"),
    Git("merge-tree --write-tree side side"),
    Git("merge-tree --write-tree --merge-base=base side base"),
    Git("merge-tree --write-tree --merge-base=main^{tree} base side"),
    Git("merge-tree --write-tree main nowhere"),
    Git("diff --name-only main^{tree} side^{tree}"),
    // two commits given as a range, the names between NULs, and a directory passed over
    Git("diff --name-only base..side"),
    Git("diff --name-only base..nowhere"),
    Git("diff --name-status -M -z base -- *.md"),
    Git("diff --name-status -M -z base side -- *.md"),
    Git("diff --no-renames --no-color -U0 base side -- :(exclude)specs"),
    Git("diff --name-only base side -- :(exclude)a specs a.md"),
    // a pick that stops, dropped, then settled by hand
    Git("cherry-pick --abort"),
    Git("cherry-pick --continue"),
    Git("cherry-pick nowhere"),
    Git("cherry-pick side~1"),
    Git("rev-parse -q --verify CHERRY_PICK_HEAD^{commit}"),
    Git("status --porcelain"),
    Git("cherry-pick --continue"),
    Git("cherry-pick --abort"),
    Git("status --porcelain"),
    Git("cherry-pick side~1"),
    Write("a.md", "a\nBOTH\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n"),
    Git("add -- a.md"),
    Git("-c core.editor=true cherry-pick --continue"),
    Git("log -3 --format=%s"),
    Git("log -1 --format=%B"),
    // one that lands whole, and the same again, which changes nothing
    Git("cherry-pick side"),
    Git("rev-parse -q --verify CHERRY_PICK_HEAD^{commit}"),
    Git("rev-list --count --cherry-pick --no-merges --right-only main...side"),
    Git("rev-list --count --no-merges --right-only main...side"),
    Git("cherry-pick side"),
    Git("rev-parse -q --verify CHERRY_PICK_HEAD^{commit}"),
    Git("cherry-pick --skip"),
    Git("rev-parse -q --verify CHERRY_PICK_HEAD^{commit}"),
    Write("a.md", "staged\n"),
    Git("add -A"),
    Git("cherry-pick side"),
    // the index alone put back, all of it or one path
    Git("reset -q -- a.md"),
    Git("status --porcelain"),
    Git("add -A"),
    Git("reset -q"),
    Git("status --porcelain=v1"),
    Git("reset -q nowhere"),
    Git("reset -q --hard"),
    Git("reflog --format=%gs HEAD"),
    Git("rev-parse main~2"),
    Git("rev-parse main~9"),
    Git("rev-list --count main ^side"),
    // the other side's lines where the two disagree
    Git("merge -q --no-edit -X theirs side"),
    Git("show HEAD:a.md"),
    Git("show --format= --name-only HEAD"),
    Git("checkout -q --detach --force base"),
    Git("symbolic-ref -q --short HEAD"),
    Git("checkout -q --detach"),
    Git("merge -q --ff-only side"),
    // the files no commit holds
    Write("kept/ignored.md", "x\n"),
    Write("a/new.md", "RULE_TWO new\n"),
    Write("fresh/one.md", "x\n"),
    Git("ls-files -z --others"),
    Git("ls-files -z --others --exclude-standard"),
    Git("ls-files -z --cached -- specs *one.md"),
    Git("grep -n -z -w -E --untracked -e (RULE_ONE|RULE_TWO) -- . :(exclude)specs/"),
    Git("grep -n -z -w -E --untracked -e (RULE_NONE) -- ."),
    Git("grep -q -I -F -e nothing -e RULE_ONES HEAD -- a"),
    Git("grep -q -I -F -e nothing HEAD -- a"),
    Git("clean -ffdxq"),
    Git("ls-files -z --others"),
    Git("status --porcelain"),
    // a file kept by its id and put in the index
    Write("loose.md", "x\n"),
    Git("hash-object -w -- loose.md"),
    // a file outside the repository, and one that is not there
    Git("hash-object -w -- /etc/passwd"),
    Git("hash-object -w -- none.md"),
    Remove("loose.md"),
    Git("cat-file -t 587be6b4c3f93f93c489c0111bba5596147a26cb"),
    Git("update-index --add --cacheinfo 100644,587be6b4c3f93f93c489c0111bba5596147a26cb,b/in.md"),
    Git("write-tree"),
    Git("read-tree --empty"),
    Git("write-tree"),
    Git("read-tree --prefix=under/ HEAD:a"),
    Git("write-tree"),
    Git("read-tree HEAD"),
    Git("read-tree nowhere"),
    Git("write-tree"),
    Git("rm -r -q -f --cached --ignore-unmatch -- a none.md"),
    Git("rm -r -q -f --cached -- none.md"),
    Git("status --porcelain"),
    Git("reset -q --hard"),
    Git("rm -rq a"),
    Git("status --porcelain"),
    Git("update-ref -d refs/tags/base side"),
    Git("update-ref -d refs/tags/base"),
    Git("rev-parse -q --verify refs/tags/base"),
    // an untracked file, or a changed one, where a checkout would write, one of the very same text too; one ignored gives way
    Git("add never.md"),
    Git("checkout -q -b more"),
    Write("fresh.md", "f\n"),
    Write("a.md", "more\n"),
    Git("add -A"),
    Write("kept/in.md", "k\n"),
    Git("add -f kept/in.md"),
    Git("commit -qm more"),
    Git("checkout -q --detach side"),
    Write("fresh.md", "f\n"),
    Git("checkout -q --detach more"),
    Remove("fresh.md"),
    Write("a.md", "more\n"),
    Git("checkout -q --detach more"),
    Git("checkout -q -- a.md"),
    Write("kept/in.md", "other\n"),
    Git("checkout -q --detach more"),
    Git("status --porcelain"),
    // a commit by a name that is no branch, and a name of nothing
    Git("checkout -q more~1"),
    Git("symbolic-ref -q --short HEAD"),
    Git("log -1 --format=%s"),
    Git("checkout -q nowhere"),
    Git("checkout -q more"),
    Git("symbolic-ref -q --short HEAD"),
    // another git's lock on HEAD
    Write("a.md", "locked\n"),
    Write(".git/HEAD.lock", ""),
    Git("commit -qam locked"),
    Git("log -1 --format=%s"),
    Remove(".git/HEAD.lock"),
];

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_a_filing_as_the_real_git_does() {
    compared(SCRIPT);
}

// The two commits, the scratch index and the questions of `asked` under one repository, `run` making each command: what each answered, the
// repository's directory and its commits' ids taken out.
fn scratch_asked(at: &str, run: impl Fn(&mut Command, &str) -> Output) -> Vec<String> {
    let git = |words: &str, index: &str, input: &str| {
        let mut cmd = Command::new("git");
        cmd.args(["-C", at, "-c", "user.name=t", "-c", "user.email=t@t"]);
        cmd.args(words.split(' '));
        if !index.is_empty() {
            cmd.env("GIT_INDEX_FILE", Path::new(at).join(index));
        }
        let done = run(&mut cmd, input);
        assert!(done.status.success(), "{words}: {done:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    let write = |path: &str, text: &str| std::fs::write(Path::new(at).join(path), text).unwrap();
    let mut ids = Vec::new();
    for name in ["one.md", "two.md"] {
        write(name, name);
        git("add -A", "", "");
        git(&format!("commit -qm {name}"), "", "");
        ids.push(git("rev-parse HEAD", "", "").trim().to_owned());
    }
    let blob = git("rev-parse HEAD:one.md", "", "");
    let row = format!("100644,{},in/three.md", blob.trim());
    let (first, last) = (&ids[0], &ids[1]);
    // a tree written, told by its files: its id in memory is not git's
    let tree = |index: &str| {
        let id = git("write-tree", index, "");
        git(&format!("ls-tree -r {}", id.trim()), "", "")
    };
    let mut said = vec![
        git("read-tree HEAD", ".git/scratch", ""),
        git(
            &format!("update-index --add --cacheinfo {row}"),
            ".git/scratch",
            "",
        ),
        tree(".git/scratch"),
        git(
            &format!("checkout-index -a --prefix={at}/out/"),
            ".git/scratch",
            "",
        ),
        std::fs::read_to_string(Path::new(at).join("out/in/three.md")).unwrap(),
        // the tree's own index is as it stood
        tree(""),
        git(
            "diff-tree --stdin --root -r -z --name-only --always --no-renames",
            "",
            &format!("{first}\n{last}\n{first} {last}\n"),
        ),
        // the id and the head after the directory, whose column is as wide as its name
        git("worktree list", "", ""),
    ];
    for one in &mut said {
        *one = one.replace(at, "<top>");
        for (n, id) in ids.iter().enumerate() {
            *one = one.replace(id, &format!("<{n}>"));
            *one = one.replace(&id[..7], &format!("<{n}>"));
        }
    }
    said
}

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_a_scratch_index_and_the_questions_on_stdin_as_the_real_git_does() {
    let (real, held) = (top("real"), top("held"));
    let started = |cmd: &mut Command, input: &str| karo_os::spawn::fed(cmd, input.to_owned());
    assert!(super::real_git(&real, &["init", "-q", "-b", "main"]).ok());
    let theirs = scratch_asked(&real, |cmd, input| started(cmd, input).unwrap());
    assert!(crate::run(&held, &["init", "-q", "-b", "main"]).ok());
    let ours = scratch_asked(&held, |cmd, input| crate::output(cmd, input).unwrap());
    assert_eq!(ours, theirs);
}
