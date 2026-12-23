// The repository in memory held to the real git: one script of a fixture's commands and a guard's questions, each asked of both.

use std::path::Path;

use super::top;
use crate::testkit::git::run;
use crate::tool::{ask, Said};

// One step of the script: a file written or removed under both repositories, or a git command run in both.
enum Step {
    Write(&'static str, &'static str),
    Remove(&'static str),
    Git(&'static str),
}
use Step::{Git, Remove, Write};

const SCRIPT: &[Step] = &[
    Git("status --porcelain"),
    Write("a.md", "one\ntwo\nthree\nfour\n"),
    Write("sub/ok.md", "clean\n"),
    Write("sub/deep/x.md", "x\n"),
    Write(".gitignore", "target/\n"),
    Write("target/out", "built\n"),
    Git("status --porcelain"),
    Git("status --porcelain --untracked-files=all"),
    Git("add --dry-run --ignore-missing -A"),
    Git("add ."),
    Git("status --porcelain"),
    Git("diff --cached --name-status"),
    Git("commit -q -m one"),
    Git("commit -q -m nothing-new"),
    Git("cat-file -e HEAD:a.md"),
    Git("cat-file -e HEAD:none.md"),
    Git("cat-file -e MERGE_HEAD:a.md"),
    Git("update-ref refs/remotes/origin/main HEAD"),
    Git("update-ref refs/heads/x nowhere"),
    // a file changed, one removed, one new, a new directory
    Write("a.md", "one\n2\nthree\nfour\nfive\n"),
    Remove("sub/deep/x.md"),
    Write("sub/new.md", "new\n"),
    Write("fresh/n.md", "n\n"),
    Git("diff --name-only"),
    Git("diff --name-status"),
    Git("diff -U0 HEAD -- a.md"),
    Git("diff -U0"),
    Git("status --porcelain"),
    Git("status --porcelain -- sub fresh"),
    Git("status --porcelain -z --no-renames --untracked-files=normal"),
    Git("status --porcelain -- fresh/n.md"),
    Git("status --porcelain --untracked-files=no -- ."),
    Git("status --porcelain -- ../outside"),
    Git("diff --name-only -- ../outside"),
    Git("add --dry-run --ignore-missing -A"),
    Git("add --dry-run --ignore-missing -u"),
    Git("add --dry-run --ignore-missing sub"),
    Git("add --dry-run --ignore-missing none.md"),
    Git("add --dry-run --ignore-missing a.md"),
    Git("add --dry-run --ignore-missing ../outside"),
    Git("-C sub add --dry-run --ignore-missing ."),
    Git("-C sub add --dry-run --ignore-missing ../a.md"),
    Git("-C sub add --dry-run --ignore-missing :/"),
    Git("-C sub status --porcelain -- ."),
    Git("add none.md"),
    Git("add a.md"),
    Write("a.md", "one\n2\nthree\n"),
    Git("ls-files -s -z"),
    Git("ls-files"),
    Git("ls-files sub"),
    Git("-C sub ls-files -- ok.md"),
    Git("-C sub ls-files"),
    Git("ls-files ../outside"),
    Git("ls-files --others --exclude-standard -- fresh"),
    Git("ls-files --others --exclude-standard -z"),
    Git("diff --name-only -z"),
    Git("status --porcelain"),
    Git("diff --cached --name-only"),
    Git("show :a.md"),
    Git("show HEAD:a.md"),
    Git("show :none.md"),
    Git("rev-parse -q --verify HEAD:a.md"),
    Git("rev-parse -q --verify HEAD:none.md"),
    Git("hash-object -- a.md"),
    Git("hash-object -- none.md"),
    // one path committed beside what is staged, then the rest by -a
    Git("commit -q -m two -- sub/deep/x.md"),
    Git("status --porcelain"),
    Git("commit -qam three"),
    Git("status --porcelain"),
    Git("merge-base HEAD origin/main"),
    Git("merge-base --is-ancestor origin/main HEAD"),
    Git("merge-base --is-ancestor HEAD origin/main"),
    Git("merge-base HEAD nowhere"),
    Git("diff --name-only origin/main HEAD -- sub/"),
    Git("diff --name-only origin/main nowhere"),
    // a rename, staged and not
    Git("rm -q --cached sub/ok.md"),
    Git("diff --cached --name-only --diff-filter=D"),
    Git("status --porcelain"),
    Remove("sub/ok.md"),
    Write("moved/ok.md", "clean\n"),
    Git("add -A"),
    Git("status --porcelain"),
    Git("status --porcelain -z"),
    Git("status --porcelain -z --no-renames"),
    Git("diff --cached -M --name-status"),
    Git("diff --cached -U0"),
    Git("diff --cached --name-only --diff-filter=D"),
    Git("restore --staged moved/ok.md"),
    Git("status --porcelain"),
    Git("add -A"),
    Git("commit -q -m four"),
    Git("ls-tree --name-only HEAD moved/"),
    Git("ls-tree --name-only origin/main sub/"),
    // 498 T05: several directories, one inside another and one that is not there, named and in full
    Git("ls-tree --name-only origin/main sub/ sub/deep/ sub/none/x/"),
    Git("ls-tree -z --full-tree origin/main sub/"),
    Git("ls-tree -z --full-tree origin/main sub/deep/ none/"),
    Git("ls-tree -r --name-only origin/main -- sub"),
    Git("ls-tree -r --name-only HEAD -- none"),
    Git("ls-tree -r --name-only nowhere -- sub"),
    // what is thrown away
    Write("a.md", "lost\n"),
    Git("checkout -- a.md"),
    Git("status --porcelain"),
    Write("a.md", "lost\n"),
    Git("add a.md"),
    Git("reset -q --hard"),
    Git("status --porcelain"),
    Git("update-ref -d refs/remotes/origin/main"),
    Git("merge-base HEAD origin/main"),
    Git("commit -q --allow-empty -m five"),
    Git("checkout -q --detach HEAD"),
    Git("commit -q --allow-empty -m six"),
    Git("symbolic-ref HEAD refs/heads/unborn"),
    Git("rev-parse -q --verify HEAD^{commit}"),
    Git("rev-parse --git-dir"),
    Git("-C sub rev-parse --show-toplevel"),
    Git("rev-parse --path-format=absolute --show-toplevel --git-common-dir"),
    Git("rev-parse --path-format=absolute --git-path index"),
    Git("rev-parse --absolute-git-dir"),
    Git("-C none rev-parse --git-dir"),
];

// What a git said, comparable between the two: its own directory taken out, a commit's id masked (it holds the time), and of a patch
// the lines a guard reads.
fn plain(said: &Said, top: &str) -> (bool, Vec<String>) {
    let text = said.out.replace(top, "<top>");
    if text.contains('\0') && text.contains('\t') {
        // a listing in full: a directory's id is masked, which the repository in memory does not work out
        let of = |entry: &str| match entry.split_once('\t') {
            Some((what, path)) if what.contains(" tree ") => format!("tree {path}"),
            _ => entry.to_owned(),
        };
        return (said.ok(), text.split('\0').map(of).collect());
    }
    let patch = text.contains("diff --git");
    let kept = text
        .lines()
        .filter(|l| !patch || l.starts_with(['+', '-', '@']) || l.starts_with("diff --git"));
    let line = |l: &str| match l.match_indices("@@").nth(1) {
        Some((at, _)) if l.starts_with("@@") => l[..at].to_owned(),
        _ => l.to_owned(),
    };
    let mut out: Vec<String> = kept.map(line).collect();
    if !patch {
        out.sort();
    }
    (said.ok(), out)
}

fn is_commit(id: &str) -> bool {
    id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

// The one test here that starts git: nothing else can say what git answers.
#[test]
fn it_answers_as_the_real_git_does() {
    let (real, held) = (top("real"), top("held"));
    let set = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    let git = |words: &[&str]| {
        ask(
            Path::new(real.as_str()),
            "git",
            &[&set[..], words].concat(),
            "",
        )
    };
    assert!(git(&["init", "-q", "-b", "main"]).ok());
    let mut real_said = Vec::new();
    for step in SCRIPT {
        match step {
            Write(path, text) => {
                let at = Path::new(real.as_str()).join(path);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            Remove(path) => std::fs::remove_file(Path::new(real.as_str()).join(path)).unwrap(),
            Git(words) => {
                let words: Vec<&str> = words.split(' ').collect();
                real_said.push(git(&words));
            }
        }
    }
    assert!(run(&held, &["init", "-q", "-b", "main"]).ok());
    let (mut wrong, mut asked) = (Vec::new(), real_said.iter());
    for step in SCRIPT {
        match step {
            Write(path, text) => {
                let at = Path::new(held.as_str()).join(path);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            Remove(path) => std::fs::remove_file(Path::new(held.as_str()).join(path)).unwrap(),
            Git(words) => {
                let mut ours = run(&held, &words.split(' ').collect::<Vec<_>>());
                let theirs = asked.next().unwrap();
                // why a commit was refused is prose no guard reads
                if words.starts_with("commit") {
                    ours.out.clone_from(&theirs.out);
                }
                let same = plain(&ours, &held) == plain(theirs, &real);
                if !same && !(is_commit(&ours.out) && is_commit(&theirs.out)) {
                    wrong.push(format!("{words}\n  held {ours:?}\n  real {theirs:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
