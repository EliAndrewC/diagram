// The repository in memory held to the real git: one script of a fixture's commands and a guard's questions, each asked of both.

use std::path::Path;

use karo_os::tool::ask;

use super::top;
use crate::{output, run, Said};

mod arms;
mod carries;
mod clones;
mod dotted;
mod filing;
mod forms;
mod logs;
mod marks;
mod names;
mod own_index;
mod picks;
mod pool;
mod remotes;
mod store;

// One step of the script: a file written or removed under both repositories, a directory moved with a link left at its
// old place, or a git command run in both.
#[derive(Clone, Copy)]
enum Step {
    Write(&'static str, &'static str),
    Remove(&'static str),
    Moved(&'static str, &'static str),
    Git(&'static str),
}
use Step::{Git, Moved, Remove, Write};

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
    Git("diff-tree -r --root --no-commit-id --name-only --no-renames -z HEAD"),
    Git("diff-tree -r --no-commit-id --name-only HEAD"),
    // its row in full, and two of its files by their ids alone
    Git("diff-tree -r --root --no-commit-id HEAD"),
    Git("diff -U0 --no-ext-diff --no-color f384549cbeb481e437091320de6d1f2e15e11b4a 83126302079c10762b29692dc322e430472a5360"),
    Git("diff -U0 f384549cbeb481e437091320de6d1f2e15e11b4a f384549cbeb481e437091320de6d1f2e15e11b4a"),
    Git("branch at HEAD"),
    Git("branch at HEAD"),
    Git("branch -f at HEAD"),
    Git("branch -f main HEAD"),
    Git("commit -q -m nothing-new"),
    Git("show :0:a.md"),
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
    Git("ls-files -z --modified"),
    Git("ls-files --modified -- sub"),
    Git("ls-files --error-unmatch -- a.md"),
    Git("ls-files --error-unmatch -- a.md fresh/n.md"),
    Git("ls-files --error-unmatch -- fresh/n.md"),
    Git("diff -U0 HEAD -- a.md"),
    Git("diff -U0"),
    Git("diff --name-only -Gthree HEAD"),
    Git("diff --name-only -G2 HEAD"),
    Git("diff --stat HEAD"),
    Git("diff --shortstat HEAD"),
    Git("diff --shortstat HEAD -- sub"),
    Git("diff --shortstat HEAD HEAD"),
    Git("--no-optional-locks status --porcelain --untracked-files=no"),
    Git("diff --stat HEAD -- sub"),
    Git("diff --stat HEAD -- .gitignore"),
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
    Git("-C sub ls-files --full-name -- ok.md"),
    Git("ls-files --full-name"),
    Git("rev-list --count --no-merges --since=2000-01-01T00:00:00Z HEAD"),
    Git("rev-list --count --no-merges --since=2090-01-01T00:00:00Z HEAD"),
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
    // the tracked and the untracked files together, those a pattern names, and a file's kind and size
    Git("ls-files -co --exclude-standard --"),
    Git("ls-files -coz --exclude-standard -- sub/*.md *resh*.m* a.md"),
    Git("ls-files -z --cached -- *.md"),
    Git("ls-files -- :(glob)sub/** :(glob)a.*"),
    Git("ls-files --others -- sub"),
    Git("cat-file -t HEAD"),
    Git("cat-file -t HEAD:a.md"),
    Git("cat-file -s HEAD:a.md"),
    Git("cat-file -t HEAD:none.md"),
    // a file named from the directory git is asked in
    Git("-C sub show HEAD:./ok.md"),
    Git("-C sub show HEAD:./a.md"),
    Git("show HEAD:./sub/ok.md"),
    // a search of the disk and of a commit, one for whole words, its lines numbered
    Git("grep -n -w -F -e 2 --untracked -- *.md"),
    Git("grep -n -w -F -e three -e tw HEAD -- *.md"),
    Git("grep -n -w -F -e thre --untracked -- *.md"),
    Git("grep -I --no-color -E ^(t|n)[a-z]+$ -- a.md sub"),
    Git("grep -I --no-color --untracked -E ^(t|n)[a-z]+$ -- a.md sub"),
    Git("grep -I --no-color -E ^(t|n)[a-z]+$ HEAD -- a.md"),
    Git("grep -h -F -- three HEAD"),
    Git("grep -h -o -E ^[a-z]{2} HEAD -- a.md sub/*"),
    Git("grep -h -o -E [eo] HEAD -- a.m* none*"),
    Git("--git-dir .git grep -h -o -E ^[a-z]{2} HEAD -- a.md sub/*"),
    Git("-C .git grep -h -F -e clean HEAD -- sub"),
    Git("grep -h -F -- (three HEAD"),
    Git("grep -h -F -- three nowhere"),
    Git("grep --untracked -lF -e n -- fresh sub"),
    Git("grep -h -F -e n -- ../outside"),
    Git("grep -l -z -F --no-color -e four -e clean HEAD --"),
    Git("grep -h -F -e clean -e none"),
    Git("grep -c -e e HEAD"),
    Git("grep -c -e n -- sub a.md"),
    Git("grep -c -e nowhere HEAD"),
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
    Git("diff --cached -M --name-status -z"),
    Git("diff --cached --no-renames --name-status"),
    Git("diff --cached -U0"),
    Git("diff --cached --name-only --diff-filter=D"),
    Git("restore --staged moved/ok.md"),
    Git("status --porcelain"),
    Git("add -A"),
    Git("commit -q -m four"),
    Git("ls-tree --name-only HEAD moved/"),
    Git("ls-tree --name-only origin/main sub/"),
    // a directory with no last `/` is an entry itself, and so is one inside another
    Git("ls-tree --name-only origin/main -- sub sub/deep a.md none"),
    Git("ls-tree --name-only origin/main sub/deep"),
    // several directories, one inside another and one that is not there, named and in full
    Git("ls-tree --name-only origin/main sub/ sub/deep/ sub/none/x/"),
    Git("ls-tree -z --full-tree origin/main sub/"),
    Git("ls-tree -z --full-tree origin/main sub/deep/ none/"),
    Git("ls-tree -r --name-only origin/main -- sub"),
    Git("ls-tree -r --name-only HEAD -- none"),
    Git("ls-tree -r -t --name-only HEAD"),
    Git("ls-tree -r -t --name-only HEAD -- sub none"),
    Git("ls-tree -r --name-only nowhere -- sub"),
    Git("ls-tree --name-only HEAD:sub"),
    Git("ls-tree --name-only HEAD:none"),
    Git("ls-tree -r HEAD"),
    // a commit by its place behind another
    Git("show HEAD~1:a.md"),
    Git("show HEAD~2:a.md"),
    Git("show HEAD~99:a.md"),
    Git("rev-parse --verify -q HEAD~99^{commit}"),
    Git("rev-parse --verify --quiet --all^{commit}"),
    Git("rev-parse --short nowhere"),
    // the commits whose message has a line that opens so
    Git("log --format=%x01%s --name-only --grep=^t[^h]"),
    Git("log --format=%x01%s --grep=^wo"),
    // what each commit changed, and when
    Git("log -1 --format=%ct"),
    Git("log -n2 --format=%s"),
    Git("log --format=@%ct --name-only --since=7.days"),
    Git("log --format=@%ct --name-only origin/main..HEAD"),
    Git("log --format=@%ct nowhere"),
    // the commits that changed a file, or added it
    Git("log --format=@%ct -- a.md"),
    Git("log --format=@%ct -- none.md"),
    Git("log --format=@%ct -- ../outside"),
    Git("log --diff-filter=A --format=@%ct -- a.md"),
    Git("log --diff-filter=A --format=%H -1 HEAD -- a.md"),
    Git("diff -M --name-status 4b825dc642cb6eb9a060e54bf8d69288fbee4904 -- moved"),
    Git("show -s --format=%ct HEAD"),
    Git("diff --numstat origin/main -- a.md"),
    // a merge both sides stop, on a file each changed, one each added and one each side alone removed
    Write("both.md", "base\n"),
    Write("gone-there.md", "base\n"),
    Write("gone-here.md", "base\n"),
    Write("low/left.md", "left\n"),
    Git("add -A"),
    Git("commit -q -m base"),
    Git("checkout -q -b side"),
    Git("checkout -q nowhere"),
    Write("both.md", "theirs\n"),
    Write("added.md", "theirs too\n"),
    Write("gone-here.md", "theirs\n"),
    Write("new-there.md", "new\n"),
    Git("rm -q -- gone-there.md low/left.md"),
    Git("rm -q none.md"),
    Git("add -A"),
    Git("commit -q -m theirs"),
    Git("checkout -q main"),
    Git("ls-files"),
    Write("both.md", "ours\n"),
    Git("rm -q both.md"),
    Write("added.md", "ours too\n"),
    Write("gone-there.md", "ours\n"),
    Git("rm -q gone-here.md"),
    Git("add -A"),
    Git("commit -q -m ours"),
    Git("diff --name-only main...side"),
    Git("diff --name-only nowhere...side"),
    Git("merge-tree --write-tree main nowhere"),
    Git("merge-tree --write-tree main side"),
    Git("merge-tree --write-tree main main"),
    Git("merge -q --no-edit nowhere"),
    Git("merge -q --abort"),
    Git("merge -q --no-edit side"),
    Git("diff --name-only --diff-filter=U"),
    Git("ls-files -u"),
    Git("ls-files -u -- both.md"),
    Git("ls-files"),
    Git("ls-files -co --exclude-standard"),
    Git("rev-parse -q --verify :1:both.md"),
    Git("show :2:both.md"),
    Git("show :3:both.md"),
    Git("show :3:gone-there.md"),
    Git("show :1:added.md"),
    Git("hash-object -- both.md"),
    Git("hash-object -- gone-there.md"),
    Git("hash-object -- gone-here.md"),
    Git("cat-file -e MERGE_HEAD:both.md"),
    Git("commit -q --no-edit"),
    Git("mv -- both.md moved.md"),
    Git("merge --abort"),
    Git("status --porcelain"),
    Git("merge -q --no-edit side"),
    Git("checkout --theirs -- gone-there.md"),
    Git("checkout --ours -- both.md"),
    Git("hash-object -- both.md"),
    Git("checkout --theirs -- added.md"),
    Git("add -- both.md added.md"),
    Git("checkout --ours -- a.md"),
    Git("rm -q gone-there.md"),
    Git("add -A"),
    Git("diff --name-only --diff-filter=U"),
    Git("status --porcelain"),
    Git("commit -q --no-edit"),
    Git("log -1 --format=@%ct --name-only"),
    Git("log --no-walk=unsorted --format=%H%x00%B%x1e"),
    Git("log --no-walk=unsorted --ignore-missing --format=%H%x00%B%x1e HEAD origin/main"),
    Git("merge-base --is-ancestor side HEAD"),
    Git("merge-base --octopus HEAD side HEAD~1"),
    Git("merge-base --octopus side"),
    Git("merge-base --octopus side nowhere"),
    // a merge with nothing to do, one that only moves the branch, and one that joins two sides by itself
    Git("merge -q --no-edit side"),
    Git("checkout -q side"),
    Git("merge -q --no-edit main"),
    Git("diff --name-only main side"),
    Git("branch other"),
    Git("branch more nowhere"),
    Git("branch -f other HEAD"),
    Git("branch -f other"),
    Write("side.md", "side\n"),
    Git("add side.md"),
    Git("commit -q -m side"),
    Git("checkout -q other"),
    Write("other.md", "other\n"),
    Git("add other.md"),
    Git("commit -q -m other"),
    Git("merge -q --no-edit side"),
    Git("ls-files"),
    Git("log --no-walk=unsorted --format=%H%x00%B%x1e"),
    // moves, and what git will not move or remove
    Git("mv -- other.md sub/other.md"),
    Git("mv sub/other.md sub/again.md"),
    Git("mv sub/again.md sub/other.md"),
    Git("rm -qr none"),
    Git("mv -- none.md x.md"),
    Git("mv -k none.md x.md"),
    Git("mv -k sub/other.md sub/again.md"),
    Git("mv -k sub/again.md sub/other.md"),
    Git("mv -- a.md side.md"),
    Git("status --porcelain"),
    Git("rm -q sub/other.md"),
    Write("side.md", "changed\n"),
    Git("rm -q side.md"),
    Git("reset -q --hard"),
    Git("checkout -q main"),
    Git("config user.name t"),
    Git("config user.name"),
    Git("config none.such"),
    Git("config --unset user.name"),
    Git("config --unset none.such"),
    Git("log --reverse --format=%s -- both.md"),
    Git("log --full-history --reverse --format=%s -- both.md"),
    // one path of two staged committed alone
    Write("a.md", "alone\n"),
    Write("sub/other.md", "staged\n"),
    Git("add -A"),
    Git("commit -q --only -m alone -- a.md"),
    Git("status --porcelain"),
    Git("reset -q --hard HEAD~1"),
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
    Git("reset -q --hard HEAD~1"),
    Git("reset -q --hard nowhere"),
    Git("status --porcelain"),
    Git("diff --name-only side"),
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

// `text` with each commit's id taken out, a shortened one (`1234567...`) too: the two repositories' commits have their own.
fn unnamed(text: &str) -> String {
    let short = |w: &str| w.len() == 7 && w.bytes().all(|b| b.is_ascii_hexdigit());
    let id = |w: &str| is_commit(w) || w.strip_suffix("...").is_some_and(short);
    let word = |w: &str| if id(w) { "<id>" } else { w }.to_owned();
    text.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

// What a git said, comparable between the two: its own directory taken out, and of a patch the lines a guard reads.
fn plain(said: &Said, top: &str) -> (bool, Vec<String>) {
    let mut text = said.out.replace(top, "<top>");
    // the words `merge-tree` ends a stop with, past its rows and a blank line, are prose no reader asks
    if let Some((rows, _)) = text.split_once("\n\n").filter(|(r, _)| r.contains(" 2\t")) {
        text = rows.to_owned();
    }
    // a listing in full: a directory's id is masked, which the repository in memory does not work out as git does
    let entry = |entry: &str| match entry.split_once('\t') {
        Some((what, path)) if what.contains(" tree ") => format!("tree {path}"),
        _ => entry.to_owned(),
    };
    if text
        .split_once('\0')
        .is_some_and(|(first, _)| first.contains('\t'))
    {
        return (said.ok(), text.split('\0').map(entry).collect());
    }
    let patch = text.contains("diff --git");
    let kept = text
        .lines()
        .filter(|l| !patch || l.starts_with(['+', '-', '@']) || l.starts_with("diff --git"));
    // a commit's time, which the two were not given in one second
    let timed = |l: &str| {
        let at = l.trim_start_matches('@');
        at.len() == 10 && at.bytes().all(|b| b.is_ascii_digit())
    };
    let line = |l: &str| match l.match_indices("@@").nth(1) {
        _ if timed(l) => "<time>".to_owned(),
        // a reflog's row naming a commit, whose id the two do not share
        _ if l.starts_with("reset: moving to ") && l.len() > 40 => "<reset>".to_owned(),
        // a commit's id before its message
        None if l.contains('\0') => l.split_once('\0').unwrap().1.to_owned(),
        Some((at, _)) if l.starts_with("@@") => l[..at].to_owned(),
        _ => entry(l),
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

// `git <words>` in `at`, started.
// In UTC, which the one in memory keeps: on this machine's clock a commit's day differs from it for hours each evening.
fn real_git(at: &str, words: &[&str]) -> Said {
    let words = [&["TZ=UTC", "git"], words].concat();
    let said = ask(Path::new(at), "env", &words, "");
    Said {
        code: said.code,
        out: said.out,
        err: said.err,
    }
}

// The tests here start git, since nothing else can say what git answers.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_as_the_real_git_does() {
    compared(SCRIPT);
}

// `from` moved to `to`, both directories from `top`, and a link left in its place.
fn moved(top: &Path, from: &str, to: &str) {
    std::fs::rename(top.join(from), top.join(to)).unwrap();
    std::os::unix::fs::symlink(top.join(to), top.join(from)).unwrap();
}

// A directory moved behind a link: git holds its files by the new name alone, and the link as one entry.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_directory_moved_behind_a_link_is_known_by_its_new_name_alone() {
    compared(&[
        Write("docs/set/a", "9\n"),
        Git("add -A"),
        Git("commit -q -m one"),
        Moved("docs/set", ".set"),
        Git("status --porcelain -uall"),
        Git("add -A"),
        Git("commit -q -m moved"),
        Git("ls-files"),
        Write("docs/set/a", "1\n"),
        Git("status --porcelain"),
        Git("add -- .set/a"),
        Git("commit -q -m set"),
        Git("show HEAD:.set/a"),
        Git("show HEAD:docs/set/a"),
        Git("show HEAD~2:docs/set/a"),
        Write(".set/a", "2\n"),
        Git("reset -q --hard"),
        Git("status --porcelain"),
        Git("show HEAD:.set/a"),
    ]);
}

// Every step of `script` made under the real git and under the one in memory, and each answer held to the other.
fn compared(script: &[Step]) {
    let (real, held) = (top("real"), top("held"));
    let set = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    let git = |words: &[&str]| real_git(&real, &[&set[..], words].concat());
    assert!(git(&["init", "-q", "-b", "main"]).ok());
    let mut real_said = Vec::new();
    for step in script {
        match step {
            Write(path, text) => {
                let at = Path::new(real.as_str()).join(path);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            Remove(path) => std::fs::remove_file(Path::new(real.as_str()).join(path)).unwrap(),
            Moved(from, to) => moved(Path::new(real.as_str()), from, to),
            Git(words) => {
                let words: Vec<&str> = words.split(' ').collect();
                real_said.push(git(&words));
            }
        }
    }
    assert!(run(&held, &["init", "-q", "-b", "main"]).ok());
    let (mut wrong, mut asked) = (Vec::new(), real_said.iter());
    for step in script {
        match step {
            Write(path, text) => {
                let at = Path::new(held.as_str()).join(path);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            Remove(path) => std::fs::remove_file(Path::new(held.as_str()).join(path)).unwrap(),
            Moved(from, to) => moved(Path::new(held.as_str()), from, to),
            Git(words) => {
                let mut ours = run(&held, &words.split(' ').collect::<Vec<_>>());
                let theirs = asked.next().unwrap();
                // why a commit was refused, or where a merge stopped, is prose no guard reads; a tree's id is not git's
                if [
                    "commit -",
                    "merge ",
                    "merge-tree ",
                    "revert ",
                    "cherry-pick ",
                    "write-tree",
                ]
                .iter()
                .any(|w| words.contains(w))
                {
                    ours.out.clone_from(&theirs.out);
                }
                // why an add, a checkout or a commit was refused is read: each line is one of git's own, whose hints are left out
                let read = ["add ", "checkout ", "commit "];
                let read = read.iter().any(|w| words.starts_with(w));
                let told = unnamed(&theirs.err.replace(real.as_str(), &held));
                let told: Vec<&str> = told.lines().collect();
                let same = plain(&ours, &held) == plain(theirs, &real)
                    && (!read || unnamed(&ours.err).lines().all(|l| told.contains(&l)));
                if !same && !(is_commit(&ours.out) && is_commit(&theirs.out)) {
                    wrong.push(format!("{words}\n  held {ours:?}\n  real {theirs:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// What the readers that start git by hand are given, byte for byte: a list with its last newline, a file's text as it stands, and the
// answers of `cat-file --batch`.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_git_started_by_hand_prints_what_the_real_one_prints() {
    use std::process::Command;
    let (real, held) = (top("hand-real"), top("hand-held"));
    let given = |at: &str, words: &[&str], asks: Option<&str>| {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(at).args(words);
        let done = output(&cmd, asks.unwrap_or_default());
        let done = done.unwrap_or_else(|| match asks {
            Some(asks) => karo_os::spawn::fed(&mut cmd, asks.to_owned()).unwrap(),
            None => karo_os::spawn::output(&mut cmd).unwrap(),
        });
        let text = String::from_utf8(done.stdout).unwrap();
        (done.status.code(), text.replace(at, "<top>"))
    };
    let kinds = "--batch-check=%(objectname) %(objecttype)";
    let asks = "HEAD:a.md\nHEAD:none.md\nnowhere:a.md\nHEAD:whole.md\n";
    // files asked by their ids, one of them of no file held
    let ids =
        "c3392815ddc19598f8b105d806e7d57a8f721294\n0123456789012345678901234567890123456789\n";
    let questions = |at: &str| {
        let [ours, base] = ["whole.md", "a.md"].map(|f| format!("{at}/{f}"));
        let joins = ["merge-file", "-p", &ours, &base, &base];
        [
            given(at, &["show", "HEAD:a.md"], None),
            given(at, &["show", "HEAD:whole.md"], None),
            given(at, &["show", "HEAD:none.md"], None),
            given(at, &["ls-files"], None),
            given(at, &["ls-files", "-z"], None),
            given(at, &["ls-files", "--", "none"], None),
            given(at, &["rev-parse", "--show-toplevel"], None),
            given(at, &["cat-file", "--batch"], Some(asks)),
            given(at, &["cat-file", kinds], Some(asks)),
            given(at, &["cat-file", "--batch"], Some(ids)),
            // three files joined, asked where no repository is
            given("/", &joins, None),
        ]
    };
    let mut said = Vec::new();
    for (at, git) in [
        (&real, &real_git as &dyn Fn(&str, &[&str]) -> Said),
        (&held, &run),
    ] {
        assert!(git(at, &["init", "-q", "-b", "main"]).ok());
        std::fs::write(Path::new(at.as_str()).join("a.md"), "no last newline").unwrap();
        std::fs::write(Path::new(at.as_str()).join("whole.md"), "one\n\n").unwrap();
        assert!(git(at, &["add", "-A"]).ok());
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        assert!(git(at, &[&who[..], &["commit", "-qm", "x"]].concat()).ok());
        said.push(questions(at));
    }
    assert_eq!(said[0], said[1]);
}

// The lane's questions: what one branch holds that another lacks, which commits a ref holds, the refs under a prefix, and when a ref
// last moved, each commit and move at the time its command gives. Asked of both gits on one history of two sides.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_history_s_refs_and_reach_are_told_as_the_real_git_tells_them() {
    use std::process::Command;
    let given = |at: &str, date: u64, words: &[&str], asks: &str| {
        let mut cmd = Command::new("git");
        cmd.args(["-C", at, "-c", "user.name=t", "-c", "user.email=t@t"])
            .args(words)
            .env("GIT_COMMITTER_DATE", format!("@{date} +0000"));
        let done = match output(&cmd, asks) {
            Some(done) => done,
            None => karo_os::spawn::fed(&mut cmd, asks.to_owned()).unwrap(),
        };
        let text = String::from_utf8(done.stdout).unwrap();
        (done.status.success(), text)
    };
    let told = |at: &str| {
        let git = |date: u64, words: &[&str]| given(at, date, words, "").1.trim().to_owned();
        let mut ids: Vec<String> = Vec::new();
        for (date, name) in [(1000, "a"), (2000, "b"), (3000, "c")] {
            if name == "c" {
                git(date, &["checkout", "-q", "-b", "side", &ids[0]]);
            }
            git(date, &["commit", "-q", "--allow-empty", "-m", name]);
            ids.push(git(date, &["rev-parse", "HEAD"]));
        }
        git(4000, &["update-ref", "refs/heads/develop", &ids[1]]);
        git(5000, &["update-ref", "refs/heads/develop", &ids[1]]);
        git(6000, &["update-ref", "refs/karo/done/1-T1", &ids[2]]);
        git(7000, &["update-ref", "refs/remotes/origin/main", &ids[0]]);
        // a window's seconds are read as seconds by git only past 100,000,000
        git(9000, &["checkout", "-q", "-b", "late", &ids[1]]);
        for date in [1_600_000_000, 1_600_000_500, 1_600_001_000] {
            git(date, &["commit", "-q", "--allow-empty", "-m", "late"]);
            ids.push(git(date, &["rev-parse", "HEAD"]));
        }
        let made = ["update-ref", "--create-reflog", "refs/remotes/origin/new"];
        git(8000, &[&made[..], &[&ids[1]]].concat());
        let entry = |name| ["log", "-g", "-1", "--format=%ct", name];
        let dated = ["rev-list", "--first-parent", "--timestamp"];
        for (name, to) in [("trunk", "trunk"), ("bare", "HEAD")] {
            let dir = format!("{at}/{name}");
            let kind = if to == "HEAD" { "--bare" } else { "-q" };
            assert!(given(at, 1, &["init", "-q", kind, "-b", "trunk", &dir], "").0);
        }
        let moved = |name| ["log", "-g", "-1", "--date=unix", "--format=%gd", name, "--"];
        let moves = |most, name| {
            let form = ["--date=unix", "--format=%H %gd", name, "--"];
            given(at, 1, &[&["log", "-g", most][..], &form].concat(), "")
        };
        // two changes of one file, dated, with their patches
        for (date, text) in [(1_600_002_000, "a\n"), (1_600_003_000, "a\nb\n")] {
            std::fs::write(format!("{at}/f.md"), text).unwrap();
            git(date, &["add", "f.md"]);
            let when = format!("--date=@{date} +0000");
            git(date, &["commit", "-q", &when, "-m", "f"]);
            ids.push(git(date, &["rev-parse", "HEAD"]));
        }
        let shown = [
            "log",
            "-p",
            "--format=--- %h %ad %cI %s",
            "--date=iso",
            "-20",
        ];
        let shown = [&shown[..], &["--", "f.md"]].concat();
        let since = "--since=@1600002500 +0000";
        let format = "--format=%(refname)%09%(objectname)%09%(worktreepath)";
        let on_stdin = format!("{}\n{}\n", ids[1], ids[2]);
        let unknown = "0123456789abcdef0123456789abcdef01234567";
        let kinds = ["cat-file", "--batch-check=%(objectname) %(objecttype)"];
        let common = format!("{at}/.git");
        let said = [
            given(
                at,
                1,
                &["log", "-1", "--format=%H %ct", "develop", "--"],
                "",
            ),
            given(at, 1, &["log", "--format=%ct", "side..develop", "--"], ""),
            given(
                at,
                1,
                &["log", "--format=@@commit %cs", "develop", "--"],
                "",
            ),
            given(at, 1, &shown, ""),
            given(at, 1, &[&["log", since][..], &shown[1..]].concat(), ""),
            given(at, 1, &moved("refs/heads/develop"), ""),
            given(at, 1, &moved("refs/remotes/origin/main"), ""),
            given(at, 1, &moved("refs/remotes/origin/new"), ""),
            given(at, 1, &entry("refs/remotes/origin/new"), ""),
            given(at, 1, &entry("refs/heads/none"), ""),
            given(at, 1, &[&dated[..], &["develop", "--"]].concat(), ""),
            given(at, 1, &[&dated[..], &["develop..side", "--"]].concat(), ""),
            given(
                at,
                1,
                &[
                    "log",
                    "--format=at %ct",
                    "--since=@1600000100",
                    "--until=@1600000500",
                    "--ignore-missing",
                    "late",
                    "develop",
                    "none",
                ],
                "",
            ),
            given(at, 1, &["-C", "trunk", "symbolic-ref", "HEAD"], ""),
            given(at, 1, &["-C", "bare", "symbolic-ref", "HEAD"], ""),
            given(at, 1, &moved("refs/heads/none"), ""),
            moves("-3", "refs/heads/late"),
            moves("-1000", "refs/heads/late"),
            moves("-1000", "refs/heads/none"),
            given(at, 1, &["rev-list", "--count", "main..side", "--"], ""),
            given(at, 1, &["rev-list", "--count", "side..none", "--"], ""),
            given(at, 1, &["rev-list", "--stdin", "^main"], &on_stdin),
            given(at, 1, &kinds, &format!("{}\ndevelop\nnone\n", ids[2])),
            given(
                at,
                1,
                &["cat-file", "--batch-check=%(objectname)"],
                &format!("{}^{{commit}}\nnone\n", ids[2]),
            ),
            given(
                at,
                1,
                &["log", "-1", "--format=%H%x1f%B%x1e", "develop"],
                "",
            ),
            given(
                at,
                1,
                &["for-each-ref", format, "refs/karo/done/", "refs/heads"],
                "",
            ),
            given(at, 1, &["for-each-ref", format, "refs/heads/dev"], ""),
            given(at, 1, &["for-each-ref"], ""),
            given(
                at,
                1,
                &["merge-base", "--is-ancestor", &ids[2][..10], "develop"],
                "",
            ),
            given(
                at,
                1,
                &["merge-base", "--is-ancestor", &ids[0][..10], "develop"],
                "",
            ),
            given(
                at,
                1,
                &["merge-base", "--is-ancestor", unknown, "develop"],
                "",
            ),
            given(at, 1, &["merge-base", "--is-ancestor", &ids[2], "none"], ""),
            given(
                at,
                1,
                &[
                    "rev-list",
                    "--no-walk",
                    "--ignore-missing",
                    &ids[2][..10],
                    unknown,
                    &ids[0],
                ],
                "",
            ),
            given(
                at,
                1,
                &[
                    "rev-list",
                    "--ignore-missing",
                    "--not",
                    "develop",
                    "--not",
                    &ids[2],
                    unknown,
                ],
                "",
            ),
            given("/", 1, &["--git-dir", &common, "rev-parse", "develop"], ""),
        ];
        // the ids differ between the two gits: each is named by its commit; a patch's two header lines are the real one's alone
        said.map(|(ok, mut text)| {
            for (n, id) in ids.iter().enumerate() {
                let name = format!("<{n}>");
                text = text.replace(id, &name).replace(&id[..7], &name);
            }
            let kept = |l: &&str| !l.starts_with("index ") && !l.starts_with("new file mode ");
            let text: String = text.split_inclusive('\n').filter(kept).collect();
            (ok, text.replace(at, "<top>"))
        })
    };
    let (real, held) = (top("reach-real"), top("reach-held"));
    let made = ask(
        Path::new(real.as_str()),
        "git",
        &["init", "-q", "-b", "main"],
        "",
    );
    assert!(made.ok());
    let theirs = told(&real);
    assert!(run(&held, &["init", "-q", "-b", "main"]).ok());
    assert_eq!(told(&held), theirs);
}

// A commit's patch after its own line, for a reader that looks for the same change under another commit: one commit and several, one
// that changes nothing, and which of them `patch-id` finds alike. An id is git's own, so the two gits are held to which commits share one.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_change_made_again_is_found_by_its_patch_as_the_real_git_finds_it() {
    use std::process::Command;
    let told = |at: &str| {
        let given = |words: &[&str], input: &str| {
            let mut cmd = Command::new("git");
            cmd.args(["-C", at, "-c", "user.name=t", "-c", "user.email=t@t"])
                .args(words);
            let done = output(&cmd, input)
                .unwrap_or_else(|| karo_os::spawn::fed(&mut cmd, input.to_owned()).unwrap());
            assert!(done.status.success(), "{words:?}");
            String::from_utf8(done.stdout).unwrap()
        };
        let mut ids: Vec<String> = Vec::new();
        let mut commit = |text: &str| {
            std::fs::write(Path::new(at).join("a.md"), text).unwrap();
            given(&["add", "-A"], "");
            given(&["commit", "-q", "--allow-empty", "-m", "c"], "");
            ids.push(given(&["rev-parse", "HEAD"], "").trim().to_owned());
        };
        // no line begins with a letter, which git would name after a hunk's place
        let body = "1\n2\n3\n4\n5\n6\n";
        commit(body);
        commit(&format!("{body}7\n"));
        commit(body);
        commit(&format!("8\n9\n{body}"));
        commit(&format!("8\n9\n{body}7\n"));
        commit(&format!("8\n9\n{body}7\n"));
        let one = given(&["show", "--format=commit %H", &ids[1]], "");
        let named: Vec<&str> = ids[1..].iter().map(String::as_str).collect();
        let several = ["show", "--first-parent", "-p", "--format=commit %H"];
        let several = given(&[&several[..], &named].concat(), "");
        let rows = given(&["patch-id", "--stable"], &several);
        let rows: Vec<(&str, &str)> = rows.lines().map(|l| l.split_once(' ').unwrap()).collect();
        let first = |id: &str| rows.iter().position(|(i, _)| *i == id).unwrap();
        let alike: Vec<usize> = rows.iter().map(|(id, _)| first(id)).collect();
        let of: Vec<&str> = rows.iter().map(|(_, c)| *c).collect();
        let mut text = one + &several + &of.join("\n");
        for (n, id) in ids.iter().enumerate() {
            text = text.replace(id, &format!("<{n}>"));
        }
        // the blobs' own names, which the git in memory leaves out of a patch
        let kept = text.lines().filter(|l| !l.starts_with("index "));
        (kept.map(str::to_owned).collect::<Vec<_>>(), alike)
    };
    let (real, held) = (top("patch-real"), top("patch-held"));
    let made = ask(
        Path::new(real.as_str()),
        "git",
        &["init", "-q", "-b", "main"],
        "",
    );
    assert!(made.ok());
    let theirs = told(&real);
    // the line added twice, the second time two lines further down, and no row for the commit that changes nothing
    assert_eq!(theirs.1, [0, 1, 2, 0]);
    assert!(run(&held, &["init", "-q", "-b", "main"]).ok());
    assert_eq!(told(&held), theirs);
}
