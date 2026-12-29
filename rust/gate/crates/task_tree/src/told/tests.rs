// The described repository held to what `git` says: every question it answers asked of a real repository taken through the same
// steps, the answers compared; and what it has no answer for refused aloud.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, put};

use super::layout_world;

// One question or step in `dir`, `input` on its stdin: its code and its stdout.
fn ask(dir: &Path, args: &[&str], input: &str) -> (Option<i32>, String) {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    let o = if input.is_empty() {
        karo_os::spawn::output(&mut cmd)
    } else {
        karo_os::spawn::fed(&mut cmd, input.to_owned())
    };
    let o = o.unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

// `text` with each object's name written by its first place among all `seen` (the all-zero one kept), the fixture's root and the
// times by a word: what is left is the answer's form and which objects are the same.
fn plain(text: &str, root: &Path, seen: &mut Vec<String>) -> String {
    let text = text.replace(&*root.to_string_lossy(), "ROOT");
    let hex = karo_text::regex::build(r"\b[0-9a-f]{40}\b").unwrap();
    let named = hex.replace_all(&text, |c: &fancy_regex::Captures<'_>| {
        let id = c[0].to_owned();
        if id.bytes().all(|b| b == b'0') {
            return "NONE".to_owned();
        }
        let n = seen.iter().position(|s| *s == id).unwrap_or_else(|| {
            seen.push(id);
            seen.len() - 1
        });
        format!("<{n}>")
    });
    let time = karo_text::regex::build(r"\b\d{10}\b").unwrap();
    time.replace_all(&named, "TIME").into_owned()
}

// A blame's lines its readers read (its other headers name the author, the summary and a line's group).
fn read_of_blame(text: &str) -> String {
    let first = |l: &str| l.split(' ').next().unwrap_or_default().to_owned();
    text.lines()
        .filter_map(|l| {
            if l.starts_with('\t') || l.starts_with("committer-time ") {
                return Some(l.to_owned());
            }
            (l.len() > 40 && first(l).len() == 40).then(|| first(l))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// What the pool's readers ask of a tree, a question a line: its words, `~` a space inside one and `@` the tree's HEAD.
const QUESTIONS: &str = r"
rev-parse --path-format=absolute --git-common-dir --show-toplevel
rev-parse --path-format=absolute --git-common-dir
rev-parse --show-toplevel
rev-parse --absolute-git-dir
rev-parse --abbrev-ref HEAD
rev-parse --verify --quiet refs/remotes/origin/main
rev-parse --verify --quiet refs/heads/develop
rev-parse --verify -q refs/heads/staging^{commit}
rev-parse -q --verify refs/heads/nowhere
symbolic-ref -q HEAD
for-each-ref --format=%(refname)%09%(objectname)%09%(worktreepath) refs/karo/done/ refs/heads/task/
for-each-ref --format=%(refname)%09%(objectname)%09%(worktreepath)%09%(authordate:unix)%09%(subject) refs/karo/done/ refs/heads/task/
rev-list --ignore-missing --not refs/remotes/origin/main --not @
rev-list --ignore-missing --not @ --not refs/remotes/origin/main
rev-list --no-walk --ignore-missing @ 0123456789abcdef0123456789abcdef01234561
rev-list --ignore-missing --not refs/heads/nowhere --not @
rev-list --count refs/remotes/origin/main..HEAD
merge-base --is-ancestor refs/remotes/origin/main HEAD
merge-base --is-ancestor HEAD refs/remotes/origin/main
log --no-walk=unsorted --ignore-missing --format=%H%x00%B%x1e
log --no-walk=unsorted --ignore-missing --format=%H%x00%B%x1e 0123456789abcdef0123456789abcdef01234561 @
log HEAD --format=>%H --name-only -G^\*\*Status\*\*: -- specs/open/features/9001-x/spec.md specs/open/features/9002-y/spec.md
log -1 --format=%s @
show origin/main:specs/open/features/9001-x/tasks.md
show refs/heads/staging:specs/open/features/9002-y/tasks.md
show origin/main:specs/open/features/9001-x/arbiter.jsonl
ls-tree --name-only refs/heads/staging specs/
ls-tree -z --full-tree origin/main specs/
ls-tree -z --full-tree refs/heads/staging specs/
ls-tree -z --full-tree origin/main specs/ specs/open/features/9001-x/ specs/closed/features/
ls-tree @ specs/
blame --line-porcelain -- specs/open/features/9001-x/notes.txt
blame --line-porcelain -- specs/open/features/9001-x/tasks.md
grep -I -F held~for refs/heads/staging -- docs/process
grep -I -F no~such~words HEAD -- docs/process
grep -I -F ~crates= origin/main -- :(glob)specs/**/notes.txt
config --local --get feature.manyFiles
hash-object -- scripts/n.py";

// What they ask of its work and its index, asked after every step; [`QUESTIONS`] are asked where a step moves the commits or refs they
// read, each being one more start of `git`.
const WORK: &str = r"
rev-parse --verify --quiet HEAD
rev-parse --abbrev-ref HEAD
diff --name-only --diff-filter=U
diff --cached --quiet
status --porcelain --no-renames -uall -z
status --porcelain -uall scripts/a.py";

const BLOBS: &str = "origin/main:specs/open/features/9001-x/tasks.md\nrefs/heads/staging:specs/open/features/9002-y/tasks.md\norigin/main:specs/none.md\n";

// The answers taken so far, in the repository at `top`, and the objects they named.
struct Asked {
    top: PathBuf,
    seen: Vec<String>,
    out: Vec<(String, String)>,
}

impl Asked {
    // One question or step in `dir`, its answer kept: what it printed.
    fn one(&mut self, dir: &Path, args: &[&str], input: &str) -> String {
        let (code, text) = ask(dir, args, input);
        let text = match args[0] {
            "blame" => read_of_blame(&text),
            // what a pick, a revert or a merge says of its files, read by no one: the code after it asks which paths are unmerged
            "cherry-pick" | "merge" | "revert" => String::new(),
            // the messages after the blank line are read by no one
            "merge-tree" => conflicts(&text),
            "diff" | "show" => lines_of(&text),
            _ => text,
        };
        let question = plain(&args.join(" "), &self.top, &mut self.seen);
        let shown = plain(&text, &self.top, &mut self.seen);
        self.out.push((question, format!("{code:?} {shown}")));
        text.trim().to_owned()
    }

    // The steps `list` taken in `dir`, a line each as [`QUESTIONS`] writes them.
    fn steps(&mut self, dir: &Path, list: &str) {
        for line in list.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let head = if line.contains('@') {
                git(dir, &["rev-parse", "HEAD"])
            } else {
                String::new()
            };
            let words = line
                .split(' ')
                .map(|w| w.replace('~', " ").replace('@', &head));
            let words: Vec<String> = words.collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            self.one(dir, &words, "");
        }
    }

    // `list`, then what is asked of the tree's work.
    fn then(&mut self, dir: &Path, list: &str) {
        self.steps(dir, list);
        self.steps(dir, WORK);
    }

    // `list`, then every question.
    fn all(&mut self, dir: &Path, list: &str) {
        self.then(dir, list);
        self.steps(dir, QUESTIONS);
        self.one(dir, &["cat-file", "--batch"], BLOBS);
    }
}

// A feature filed onto `staging` alone with a setting and a ref of its own; then a file of notes staged, committed and changed.
fn filed(a: &mut Asked, root: &Path) {
    a.all(root, "");
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T01 filed\n",
    );
    put(
        root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put(root, "docs/process/notes.md", "one\nheld for T01\n");
    a.steps(root, "config --local feature.manyFiles true\nadd -A");
    a.one(root, &["commit", "-qm", "9002 filed\n\nits body"], "");
    a.all(
        root,
        "update-ref refs/heads/staging HEAD
        update-ref refs/karo/done/9002-T01 HEAD
        reset -q --hard HEAD^{commit}
        checkout -q --detach
        checkout -q main",
    );
    let before = git(root, &["rev-parse", "HEAD~1"]);
    a.then(root, &format!("reset -q --hard {before}"));
    assert!(!root.join("specs/open/features/9002-y").exists());
    put(
        root,
        "specs/open/features/9001-x/notes.txt",
        "T01 fix files=-\n",
    );
    a.then(root, "add specs/open/features/9001-x/notes.txt");
    a.all(root, "commit -q -m notes");
    let two = "T01 fix files=-\nT02 fix files=-\n";
    put(root, "specs/open/features/9001-x/notes.txt", two);
    put(root, "scripts/new.py", "n\n");
    std::fs::remove_file(root.join("scripts/a.py")).unwrap();
    a.all(root, &format!("update-ref refs/heads/develop {before}"));
}

// A tree of the pool taken at a commit, its branch, its work and its moves; the tree.
fn taken(a: &mut Asked, root: &Path) -> PathBuf {
    let b1 = a.top.join(".worktrees/b1");
    let add = format!(
        "worktree add -q --detach {} refs/heads/develop",
        b1.display()
    );
    a.then(root, &add);
    a.all(&b1, "checkout -q -b task/9001-T01");
    put(&b1, "scripts/a.py", "x = 2\n");
    a.then(&b1, "commit -q --allow-empty -m 9001~T01:~nothing~yet");
    a.all(&b1, "checkout -q -f --detach refs/heads/staging");
    a.then(
        &b1,
        "update-ref -d refs/heads/task/9001-T01\ncheckout -q --detach",
    );
    b1
}

// In the tree `b1`: a change undone, applied again uncommitted, kept as a commit no branch names, and put back each way.
fn carried(a: &mut Asked, b1: &Path) {
    let start = git(b1, &["rev-parse", "HEAD"]);
    put(b1, "scripts/n.py", "n = 1\n");
    a.steps(b1, "add -A\ncommit -qm c");
    let change = git(b1, &["rev-parse", "HEAD"]);
    // its words name the commit it makes in git's short form, so they are not compared
    git(b1, &["revert", "--no-edit", &change]);
    a.all(b1, &format!("cherry-pick -n {change}"));
    let tree = a.one(b1, &["write-tree"], "");
    let kept = a.one(b1, &["commit-tree", &tree, "-p", &start, "-m", "kept"], "");
    a.then(b1, &format!("reset -q --hard {kept}"));
    a.then(
        b1,
        &format!("cherry-pick -n -m 1 {change}\nreset -q --hard"),
    );
    a.then(b1, &format!("reset -q {start}"));
    a.then(b1, "add -A\nreset -q");
    a.then(b1, "clean -fdq\ncheckout -q -b task/9001-T02");
    a.then(b1, &format!("checkout -q --detach {change}"));
    a.then(b1, "symbolic-ref HEAD refs/heads/task/9001-T02");
    a.then(b1, "reset -q --hard");
    put(b1, "scripts/a.py", "x = 3\n");
    a.steps(b1, "add -A");
    put(b1, "scripts/a.py", "x = 4\n");
    a.then(b1, "checkout -q -- scripts/a.py");
}

// In the tree `b1`: a change that conflicts in two files, one the change's parent held and one it did not, a third applied beside
// them; picked over, each side's text in its file, one path resolved, then all, and put back each way.
fn clashed(a: &mut Asked, b1: &Path) {
    let side = |words: &str| {
        put(b1, "scripts/a.py", &format!("{words} = 1\n"));
        put(b1, "specs/z.txt", &format!("{words}\n"));
    };
    a.steps(b1, "reset -q --hard");
    let before = git(b1, &["rev-parse", "HEAD"]);
    side("theirs");
    put(b1, "scripts/new.py", "beside\n");
    a.steps(b1, "add -A\ncommit -qm theirs");
    let change = git(b1, &["rev-parse", "HEAD"]);
    a.steps(b1, &format!("reset -q --hard {before}"));
    side("ours");
    a.steps(b1, "add -A\ncommit -qm ours");
    let pick = format!("cherry-pick -n {change}");
    a.then(b1, &pick);
    for path in ["scripts/a.py", "specs/z.txt"] {
        let text = std::fs::read_to_string(b1.join(path)).unwrap();
        a.out
            .push((path.to_owned(), text.replace(&change[..7], "CHANGE")));
    }
    // both sides adding below one line: that line stands outside the marks
    a.steps(b1, "reset -q --hard");
    let added = |a: &mut Asked, line: &str| {
        put(b1, "added.txt", &format!("one\n{line}"));
        a.steps(b1, "add -A\ncommit -qm added");
        git(b1, &["rev-parse", "HEAD"])
    };
    let both = added(a, "");
    let theirs = added(a, "theirs\n");
    a.steps(b1, &format!("reset -q --hard {both}"));
    added(a, "ours\n");
    a.then(b1, &format!("cherry-pick -n {theirs}"));
    let text = std::fs::read_to_string(b1.join("added.txt")).unwrap();
    a.out
        .push(("added".to_owned(), text.replace(&theirs[..7], "CHANGE")));
    a.steps(b1, &format!("reset -q --hard {both}^\n{pick}"));
    // over unmerged paths nothing is picked
    a.then(b1, &pick);
    a.then(b1, "add specs/z.txt");
    a.then(b1, "add -A");
    a.then(b1, &format!("reset -q --hard\n{pick}\nreset -q"));
    a.then(
        b1,
        &format!("reset -q --hard\nclean -fdq\n{pick}\nreset -q --hard"),
    );
}

// A change's lines without the objects' names, a file's mode and what a hunk stands under: no reader asks them.
fn lines_of(text: &str) -> String {
    let left = ["index ", "new file ", "deleted file "];
    let kept = text
        .lines()
        .filter(|l| !left.iter().any(|w| l.starts_with(w)));
    let kept = kept.map(|l| {
        l.match_indices(" @@")
            .next()
            .filter(|_| l.starts_with("@@ "))
            .map_or(l, |(at, _)| &l[..at])
    });
    kept.map(|l| format!("{l}\n")).collect()
}

// A `merge-tree`'s answer without its messages, nor the name of a tree in conflict: nothing reads that tree's marks.
fn conflicts(text: &str) -> String {
    let (info, _) = text.split_once("\n\n").unwrap_or((text, ""));
    let named = info.contains('\t');
    let lines = info.lines().skip(usize::from(named));
    lines.fold(String::new(), |all, l| all + l + "\n")
}

// What is asked of the commits `a` and `b` that differ: what each holds of the other, and what lies between them.
fn between(a: &mut Asked, dir: &Path, [x, y]: [&str; 2]) {
    a.steps(
        dir,
        &format!(
            "merge-base {x} {y}
            merge-base --is-ancestor {x} {y}
            rev-list {x}..{y}
            rev-list --first-parent --reverse {x}..{y}
            rev-list --count {y}..{x}
            log --format=%H~%s {x}..{y}
            log -1 --format=%B {y}
            log --first-parent --format=%s {y}
            log --no-merges --format=%H%x09%an%x09%s {y} --not {x}
            log -1 --format=%H {x}..{y} -- side.txt
            log --format=%H {y} -- specs/
            log --first-parent -F --grep=side --format=%H {x}..{y}
            log --no-walk --ignore-missing --format=%s {y} {y}
            log --no-merges --format=%H -i --all-match --grep=SIDE --grep=the {y} ^{x}
            log --no-merges --format=%H -i --grep=SIDE --grep=one {y} ^{x}
            diff-tree --name-only -r {y}^ {y}
            log --format=%s none
            merge-tree --write-tree {x} {y}
            merge-tree --write-tree --merge-base=none^ {x} none
            diff --no-renames --name-only {x} {y}
            diff --name-only {y} {x} -- specs/ side.txt
            diff --name-only {x} HEAD -- side.txt
            diff --name-only none {y}
            diff -U0 --no-color --no-renames none^ none
            diff -U0 --no-color --diff-filter=AM none^ none
            diff-tree --no-commit-id --name-only -r {y}
            diff-tree --no-commit-id --name-only -r {x}
            rev-parse -q --verify {y}^2
            rev-parse -q --verify {y}^1^{{commit}}
            rev-parse -q --verify {y}^2^{{commit}}
            rev-parse {y}^
            ls-tree -z --full-tree --name-only -r {y} specs/
            ls-tree -z --full-tree --name-only {y}^1 specs/
            cat-file -e {y}:side.txt
            cat-file -e {y}:none.txt"
        ),
    );
}

// In a tree of its own: a side commit merged clean, by a fast-forward and past a conflict of two commits; a commit amended; a change
// undone and picked uncommitted, in conflict with a text, with a removal and taking the change's side; and a ref swapped.
fn merged(a: &mut Asked, root: &Path) {
    let dir = a.top.join(".worktrees/b2");
    a.steps(root, &format!("worktree add -q --detach {}", dir.display()));
    let start = git(&dir, &["rev-parse", "HEAD"]);
    let made = |a: &mut Asked, on: &str, files: &[(&str, &str)], message: &str| {
        a.steps(&dir, &format!("checkout -q --detach {on}"));
        for (path, text) in files {
            put(&dir, path, text);
        }
        a.steps(&dir, "add -A");
        a.one(&dir, &["commit", "-qm", message], "");
        git(&dir, &["rev-parse", "HEAD"])
    };
    let one = made(
        a,
        &start,
        &[("one.txt", "1\n"), ("specs/one.txt", "1\n")],
        "one",
    );
    let side = made(a, &start, &[("side.txt", "s\n")], "the side");
    let other = made(a, &start, &[("side.txt", "other\n")], "another side");
    a.then(
        &dir,
        &format!("checkout -q --detach {one}\nmerge -q --no-edit {side}"),
    );
    let both = git(&dir, &["rev-parse", "HEAD"]);
    between(a, &dir, [&one, &both]);
    between(a, &dir, [&side, &both]);
    between(a, &dir, [&both, &other]);
    a.then(
        &dir,
        &format!("checkout -q --detach {start}\nmerge -q --ff-only {one}"),
    );
    a.then(&dir, &format!("merge -q --no-edit {start}"));
    a.one(
        &dir,
        &["merge", "--no-ff", "--no-edit", "-m", "taken", &side],
        "",
    );
    a.steps(&dir, "log --format=%s HEAD^..HEAD");
    let since = ["log", "--first-parent", "--format=%s", "--since=@1", &both];
    a.one(&dir, &since, "");
    // a tree named, and a commit of it written on two parents
    a.steps(&dir, &format!("rev-parse {both}^{{tree}}"));
    let of = format!("{both}^{{tree}}");
    let kept = ["commit-tree", &of, "-p", &one, "-p", &other, "-m", "joined"];
    let joined = a.one(&dir, &kept, "");
    between(a, &dir, [&other, &joined]);
    // two sides that each took the other's first commit: git merges their two merge bases first
    let crossed = made(a, &both, &[("left.txt", "l\n")], "left");
    a.steps(
        &dir,
        &format!("checkout -q --detach {side}\nmerge -q --no-edit {one}"),
    );
    let back = git(&dir, &["rev-parse", "HEAD"]);
    a.then(&dir, &format!("merge -q --no-edit {crossed}"));
    a.steps(&dir, &format!("merge-tree --write-tree {crossed} {back}"));
    a.steps(
        &dir,
        &format!("rev-list --topo-order --reverse {start}..{one}"),
    );
    a.steps(
        &dir,
        "rev-parse --verify none\nrev-parse --verify HEAD^{commit}",
    );
    a.then(&dir, "reset -q --soft HEAD^\nreset -q --hard");
    // a commit made again with more in it, and one of every tracked change
    let last = made(a, &start, &[("last.txt", "l\n")], "last");
    put(&dir, "more.txt", "m\n");
    a.steps(&dir, "add -A\ncommit -q --amend -m again");
    put(&dir, "last.txt", "changed\n");
    put(&dir, "untracked.txt", "u\n");
    a.then(&dir, "commit -qam tracked\nlog --format=%s HEAD^^..HEAD");
    a.steps(&dir, "status --porcelain --untracked-files=no\nclean -fdq");
    laid(a, &dir, [&last, &other, &side]);
    // a ref moved only from where it is said to stand
    a.steps(
        &dir,
        &format!(
            "update-ref refs/heads/swap {one}
            update-ref refs/heads/swap {side} {one}
            rev-parse -q --verify refs/heads/swap"
        ),
    );
    for name in ["swap", "gone"] {
        let at = format!("refs/heads/{name}");
        let (code, _) = ask(&dir, &["update-ref", &at, &one, &one], "");
        a.out.push((format!("lost {name}"), format!("{code:?}")));
    }
}

// In `dir`: a change undone and one picked, uncommitted, over a tree that stands as the change left it, that changed the same file
// and that lacks it; what the index, its sides and its files then hold.
fn laid(a: &mut Asked, dir: &Path, [last, other, side]: [&str; 3]) {
    let tried = |a: &mut Asked, on: &str, step: &str, path: &str| {
        a.then(dir, &format!("checkout -q --detach {on}\n{step}"));
        a.steps(
            dir,
            &format!(
                "show :1:{path}
                show :2:{path}
                show :3:{path}
                diff --cached --name-status --no-renames
                diff --cached --name-status --find-renames HEAD
                diff --cached --name-only --no-renames HEAD
                diff --name-only --no-renames --cached HEAD^
                diff --cached --quiet HEAD
                ls-files -- {path} specs
                {step}
                revert --quit
                cherry-pick --abort
                reset -q --hard"
            ),
        );
        let there = std::fs::read_to_string(dir.join(path)).ok();
        a.out.push((path.to_owned(), format!("{there:?}")));
    };
    let gone = |a: &mut Asked| {
        a.steps(
            dir,
            &format!("checkout -q --detach {last}\nrm -q last.txt\ncommit -qm removed"),
        );
        git(dir, &["rev-parse", "HEAD"])
    };
    tried(a, last, &format!("revert --no-commit {last}"), "last.txt");
    a.steps(dir, &format!("checkout -q --detach {last}"));
    put(dir, "last.txt", "since\n");
    a.steps(dir, "commit -qam since");
    let since = git(dir, &["rev-parse", "HEAD"]);
    // changed since: undone, it would be a removal of what was changed
    tried(a, &since, &format!("revert --no-commit {last}"), "last.txt");
    a.steps(
        dir,
        &format!("checkout -q --detach {since}\nrevert --no-commit {last}\nrevert --abort"),
    );
    a.steps(dir, WORK);
    a.steps(dir, "reset -q --hard");
    // removed since: the change of it has nothing to go to
    let removed = gone(a);
    tried(
        a,
        &removed,
        &format!("cherry-pick --no-commit {since}"),
        "last.txt",
    );
    tried(
        a,
        &removed,
        &format!("revert --no-commit {since}"),
        "last.txt",
    );
    tried(
        a,
        other,
        &format!("cherry-pick --no-commit {side}"),
        "side.txt",
    );
    let theirs = format!("cherry-pick --no-commit -X theirs {side}");
    a.then(dir, &format!("checkout -q --detach {other}\n{theirs}"));
    let there = std::fs::read_to_string(dir.join("side.txt")).unwrap();
    a.out.push(("side.txt".to_owned(), there));
    a.then(
        dir,
        &format!("checkout {last} -- last.txt\nreset -q --hard"),
    );
    // a file moved whole
    a.steps(dir, &format!("checkout -q --detach {last}\nrm -q last.txt"));
    put(dir, "specs/moved.txt", "l\n");
    a.steps(
        dir,
        "add -A
        diff --cached --name-status --find-renames HEAD
        diff --cached --name-only HEAD
        diff --cached --name-status --no-renames HEAD
        reset -q --hard",
    );
}

// The standing scratch tree of a filing, in the git directory: made by the forced add, brought from a conflict, a staged file, an edit and
// an untracked file to another commit, and made again once its directory is gone (`karo_gate_land_base`'s `scratch_tree`).
fn stood(a: &mut Asked, root: &Path, common: &Path) {
    let at = common.join("karo-filing-0");
    let add = format!(
        "worktree add -q -f -f --detach {} refs/heads/staging",
        at.display()
    );
    a.then(root, &add);
    a.steps(&at, "rev-parse --absolute-git-dir");
    let start = git(&at, &["rev-parse", "HEAD"]);
    put(&at, "scripts/a.py", "theirs\n");
    a.steps(&at, "add -A\ncommit -qm theirs");
    let change = git(&at, &["rev-parse", "HEAD"]);
    a.steps(&at, &format!("reset -q --hard {start}"));
    put(&at, "scripts/a.py", "ours\n");
    a.steps(&at, "add -A\ncommit -qm ours");
    a.then(&at, &format!("cherry-pick -n {change}"));
    put(&at, "staged.txt", "s\n");
    a.steps(&at, "add staged.txt");
    task_files(&at.join("specs/open/features/9001-x"), "edited\n");
    put(&at, "left/by/one.txt", "u\n");
    let letters = "diff --cached --name-status --no-renames";
    a.steps(&at, letters);
    a.then(
        &at,
        "checkout -q --detach --force refs/heads/develop\nclean -ffdxq",
    );
    a.steps(&at, letters);
    assert!(!at.join("left").exists() && !at.join("staged.txt").exists());
    std::fs::remove_dir_all(&at).unwrap();
    a.then(root, &add);
    a.then(&at, "rev-parse --absolute-git-dir");
}

// Lines of a file changed, added, removed and put back, and a commit copied; then a remote made, pushed to by name and by path,
// moved by another writer, fetched, refused and left with no main, and what stands in it.
fn remotes(a: &mut Asked, root: &Path) {
    let dir = a.top.join(".worktrees/b3");
    let origin = a.top.join(".worktrees/origin.git");
    let to = origin.display().to_string();
    a.steps(
        root,
        &format!("worktree add -q -f -f --detach {} HEAD", dir.display()),
    );
    for (n, text) in ["1\n2\n3\n4\n", "1\n2b\n3\nnew\n4\n", "2b\n3\n4\n"]
        .iter()
        .enumerate()
    {
        put(&dir, "lines.txt", text);
        a.steps(&dir, &format!("add -A\ncommit -qm lines~{n}"));
        a.steps(
            &dir,
            "diff HEAD^ HEAD -- lines.txt
            diff -U0 --no-color --no-renames --diff-filter=AM HEAD^ HEAD
            show --format= --first-parent -p HEAD
            show -s --format=%B HEAD",
        );
        let short = git(
            &dir,
            &[
                "log",
                "--first-parent",
                "--no-merges",
                "--format=%h",
                "HEAD^..HEAD",
            ],
        );
        let head = git(&dir, &["rev-parse", "HEAD"]);
        assert_eq!(short, head[..7]);
    }
    a.steps(
        &dir,
        "rm -q lines.txt\ncommit -qm gone\ndiff HEAD^ HEAD -- lines.txt
        diff -U0 --no-color --no-renames --diff-filter=AM HEAD^ HEAD
        show -s --format=%B 0000000000000000000000000000000000000000
        config user.name t
        config user.name
        check-attr merge -- lines.txt",
    );
    let (first, last) = (
        git(&dir, &["rev-parse", "HEAD~3"]),
        git(&dir, &["rev-parse", "HEAD"]),
    );
    a.steps(
        &dir,
        &format!(
            "checkout -q --detach {first}^
            fetch -q nowhere main
            fetch -q nowhere
            push -q nowhere HEAD:refs/heads/main
            init -q --bare -b main {to}
            remote add o2 {to}
            fetch -q o2 main
            push -q o2 {first}:refs/heads/main
            rev-parse refs/remotes/o2/main
            push -q {to} {last}:refs/heads/main
            rev-parse refs/remotes/o2/main
            push -q o2 {first}:refs/heads/main
            fetch -q o2 main
            rev-parse refs/remotes/o2/main
            cherry-pick -n -m 1 {first}
            diff --cached --name-only --diff-filter=A HEAD
            commit -q --no-verify --allow-empty -C {first}
            log -1 --format=%s HEAD"
        ),
    );
    let of = |rev: &str| git(&dir, &["log", "-1", "--format=%at%x09%s", rev]);
    assert_eq!(of("HEAD"), of(&first));
    a.steps(
        &origin,
        "rev-parse refs/heads/main
        rev-parse refs/heads/main^
        ls-tree -r --name-only refs/heads/main
        show refs/heads/main:specs/open/features/9001-x/tasks.md
        rev-parse --verify --quiet refs/heads/develop
        update-ref -d refs/heads/main
        rev-parse --verify --quiet refs/heads/main",
    );
    a.steps(
        &dir,
        "fetch -q o2 main\nrev-parse refs/remotes/o2/main\nrev-parse refs/heads/main",
    );
}

// What a builder's brief asks beside the pool's questions, in a tree of its own: a decision's citations and the files that hold them, the
// commits that moved a line or a word, over a merge that moves both, a change dated by its author, and directories removed.
fn briefed(a: &mut Asked, root: &Path) {
    let dir = a.top.join(".worktrees/b5");
    a.steps(root, &format!("worktree add -q --detach {}", dir.display()));
    let start = git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "rust/x/src/cites.rs", "// PROCESS: X_Y\n");
    put(&dir, "docs/process/X_Y/why.md", "X_Y and X_Y\n\nno more\n");
    put(
        &dir,
        "specs/open/features/9001-x/notes.txt",
        "T01 files=rust/x/src/cites.rs\n",
    );
    task_files(&dir.join("specs/open/features/9003-z"), "- [ ] T50 one\n");
    a.steps(&dir, "add -A\ncommit -qm cited");
    task_files(&dir.join("specs/open/features/9003-z"), "- [x] T50 one\n");
    put(&dir, "docs/process/X_Y/why.md", "X_Y\n\nno more\n");
    a.steps(&dir, "add -A");
    let dated = ["commit", "-qm", "dated", "--date", "2099-01-02T12:00:00Z"];
    a.one(&dir, &dated, "");
    let one = git(&dir, &["rev-parse", "HEAD"]);
    // a merge whose two sides each moved them
    a.steps(&dir, &format!("checkout -q --detach {start}"));
    put(&dir, "specs/open/features/9002-y/notes.txt", "T50 X_Y\n");
    a.steps(&dir, "add -A\ncommit -qm beside");
    a.steps(&dir, &format!("merge -q --no-edit {one}"));
    let asks = r"log --format=%H%x09%s -G ^-~\[.\]~T50~ @ -- specs/open/features/9003-z/tasks.md specs/none
        log --format=%H%x09%s -G ^T[05] SINCE..HEAD -- specs
        log --format=%H -SX_Y HEAD -- docs/process/X_Y/why.md
        log --format=%H -SX_Y HEAD -- :(glob)specs/*/notes.txt :(glob)specs/open/features/*/notes.txt
        log --format=%H -Srust/x/src/cites.rs HEAD -- :(glob)specs/*/notes.txt
        log --format=%H -Snowhere HEAD -- specs
        grep -l -F T50 HEAD -- :(glob)specs/*/tasks.md :(glob)specs/open/features/*/tasks.md
        grep -l -F T50 HEAD -- :(glob)specs/*/tasks.md
        grep -l -F T50 HEAD -- :(glob)specs/**/tasks.md
        grep -I -z --no-color --no-line-number -F -e X_Y HEAD
        grep -I -z --no-color --no-line-number -F -e X_Y_Z HEAD
        ls-tree -r -z --name-only --full-tree HEAD
        diff-tree --no-commit-id --name-only --diff-filter=A -r HEAD^2 -- docs/process specs
        diff-tree --no-commit-id --name-only --diff-filter=A -r HEAD^2^ -- docs/process specs
        diff-tree --no-commit-id --name-only --diff-filter=A -r HEAD -- docs/process specs
        cat-file -t HEAD:docs/process/X_Y
        cat-file -t HEAD:docs/process/X_Y/why.md
        cat-file -t HEAD:docs/process/X
        diff HEAD --no-color --no-ext-diff -U1 -- *.rs";
    a.steps(&dir, &asks.replace("SINCE", &start));
    let line = ["log", "-1", "--format=%aI %at", &one];
    // the time alone: its zone is said as the reader's git writes UTC
    let said = ask(&dir, &line, "").1.replace("+00:00", "Z");
    a.out.push(("dated".to_owned(), said));
    put(&dir, "docs/new.md", "u\n");
    put(&dir, "docs/deep/default_1.profraw", "p\n");
    put(&dir, "default_2.profraw", "p\n");
    a.steps(
        &dir,
        "diff HEAD --no-color --no-ext-diff -U1 -- *.rs
        ls-files -o -z -- :(glob)**/default_*.profraw
        ls-files -o -z -- docs",
    );
    a.then(&dir, "rm -rq docs/process rust/x\ncommit -qm removed");
    assert!(!dir.join("rust/x").exists() && dir.join("docs/new.md").exists());
}

// The steps the pool's tests take in the coordinator's tree `root`, every question asked after each: each with its answer.
fn asked(root: &Path) -> Vec<(String, String)> {
    let common = root.join("../../.git").canonicalize().unwrap();
    let mut a = Asked {
        top: common.parent().unwrap().to_path_buf(),
        seen: Vec::new(),
        out: Vec::new(),
    };
    filed(&mut a, root);
    // asked of the common directory, as the pool's own readings are
    a.one(&common, &["cat-file", "--batch"], BLOBS);
    a.steps(&common, "ls-tree -z --full-tree origin/main specs/");
    let b1 = taken(&mut a, root);
    carried(&mut a, &b1);
    clashed(&mut a, &b1);
    merged(&mut a, root);
    stood(&mut a, root, &common);
    remotes(&mut a, root);
    briefed(&mut a, root);
    // a directory in no repository, and one that is not there
    a.one(Path::new("/"), &["rev-parse", "HEAD"], "");
    let gone = a.top.join("gone");
    a.one(&gone, &["rev-parse", "HEAD"], "");
    a.out
}

// A file added to, rewritten, moved, then dropped with its lines split into another, `staging` at the end of it: the commits, the
// oldest first. What each changed is asked ([`super::changed`]).
fn moved(a: &mut Asked, root: &Path) {
    let log = "docs/log.md";
    let mut at = vec![git(root, &["rev-parse", "HEAD"])];
    let mut next = |a: &mut Asked, step: &str| {
        a.steps(root, &format!("{step}\nadd -A\ncommit -qm step"));
        at.push(git(root, &["rev-parse", "HEAD"]));
    };
    for text in ["1\n2\n", "1\n2\n3 b\n", "0\n2\n3\n1\n"] {
        put(root, log, text);
        next(a, "");
    }
    next(a, "mv docs/log.md docs/moved.md");
    put(root, "docs/2026.md", "3 c\n9\n");
    next(a, "rm -q docs/moved.md");
    a.steps(root, "update-ref refs/heads/staging HEAD");
    for pair in at.windows(2) {
        let (from, to) = (format!("{}^", pair[1]), pair[1].as_str());
        let of_one = "diff-tree --no-commit-id --no-renames --name-only -r -z";
        a.steps(root, &format!("{of_one} {to}\nrev-parse {to}:{log}"));
        a.steps(root, &format!("diff --no-renames -U0 {from} {to} -- {log}"));
    }
    let (first, last) = (&at[0], &at[at.len() - 1]);
    a.steps(
        root,
        &format!(
            "diff --no-renames --name-only -z {first} {last} -- docs/2026.md {log} scripts/a.py
            diff --name-only {first} {last} -- docs rust
            diff --name-only {first} {last} -- doc rust
            log --raw --no-abbrev --format= refs/heads/staging -- {log}
            log --raw --no-abbrev --format= refs/heads/staging -- docs/none.md
            log -M --diff-filter=R --name-status --reverse --format= refs/heads/staging
            cat-file -e refs/heads/staging:docs/2026.md
            cat-file -e refs/heads/staging:{log}
            grep -h -F -e 3 refs/heads/staging
            grep -h -F -e no~such~words refs/heads/staging
            rev-parse -q --verify HEAD:docs/2026.md
            rev-parse -q --verify HEAD:{log}
            rev-list --no-merges HEAD ^{first} ^refs/remotes/origin/main
            rev-list --no-merges HEAD ^refs/heads/nowhere"
        ),
    );
    let short = git(root, &["rev-parse", "--short=10", "HEAD"]);
    assert_eq!(short, last[..10]);
}

// Trees of the pool made, held by a lock, changed, removed and pruned, and one whose index another command holds.
fn removed(a: &mut Asked, root: &Path) {
    let at = |n: usize| a.top.join(format!(".worktrees/b{n}"));
    let trees = [at(1), at(2), at(3)];
    let [b1, b2, b3] = &trees.each_ref().map(|t| t.display().to_string());
    let add = "worktree add -q --detach";
    a.steps(
        root,
        &format!("{add} {b1} HEAD\nworktree lock {b1}\nworktree remove {b1}"),
    );
    a.steps(root, &format!("{add} {b2} HEAD\n{add} {b3} HEAD"));
    put(&trees[1], "scripts/new.py", "n\n");
    a.steps(
        root,
        &format!("worktree remove {b2}\nworktree remove --force {b2}"),
    );
    a.steps(root, &format!("worktree remove {b3}\n{add} {b3} HEAD"));
    std::fs::remove_dir_all(&trees[2]).unwrap();
    a.steps(root, &format!("worktree prune\n{add} {b3} HEAD"));
    a.out.push(("b2".to_owned(), trees[1].exists().to_string()));
    let b3 = trees[2].as_path();
    let lock = PathBuf::from(git(b3, &["rev-parse", "--absolute-git-dir"])).join("index.lock");
    put(b3, "scripts/a.py", "x = 9\n");
    std::fs::write(&lock, "").unwrap();
    a.then(b3, "add -A\nwrite-tree\ncheckout -q -f --detach HEAD");
    std::fs::remove_file(&lock).unwrap();
    a.one(
        b3,
        &["commit-tree", "", "-p", "HEAD", "-m", "of nothing"],
        "",
    );
    a.then(
        b3,
        "checkout -q -- .\ncheckout -q -B task/9001-T03\nsymbolic-ref HEAD",
    );
}

// [`moved`] and [`removed`] in the coordinator's tree `root`: each question and step with its answer.
fn changes(root: &Path) -> Vec<(String, String)> {
    let common = root.join("../../.git").canonicalize().unwrap();
    let mut a = Asked {
        top: common.parent().unwrap().to_path_buf(),
        seen: Vec::new(),
        out: Vec::new(),
    };
    moved(&mut a, root);
    removed(&mut a, root);
    a.out
}

// Stands on real `git`: the tests that say the description answers as `git` does, for every test built on it.
mod e2e {
    // Would catch: a commit's change, a rename, a line's file or a tree's removal described otherwise than git has it.
    // Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
    #[test]
    fn the_described_changes_and_removals_answer_as_git_does() {
        let (dir, root) = crate::world::layout_world("told-changes-real");
        let real = super::changes(&root.canonicalize().unwrap());
        drop(dir);
        let (_told, root) = super::layout_world("told-changes-same");
        let told = super::changes(&root);
        assert_eq!(told.len(), real.len());
        let differ: Vec<_> = told.iter().zip(&real).filter(|(t, r)| t != r).collect();
        assert!(differ.is_empty(), "{differ:#?}");
    }

    // Would catch: an answer of `told.rs` in another form than git's, or naming another commit, file, line or tree.
    // Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
    #[test]
    fn the_described_repository_answers_as_git_does() {
        let real = {
            let (dir, root) = crate::world::layout_world("told-real");
            // the fixture's guard wrapper is the one file the described clone leaves out
            super::git(&root, &["rm", "-q", "scripts/hooks/karo-guard.sh"]);
            super::git(
                &root,
                &[
                    "commit",
                    "-q",
                    "--amend",
                    "--allow-empty",
                    "-m",
                    "the guard wrapper",
                ],
            );
            crate::world::develops(&root);
            let root = root.canonicalize().unwrap();
            let all = super::asked(&root);
            drop(dir);
            all
        };
        let (_told, root) = super::layout_world("told-same");
        let told = super::asked(&root);
        assert_eq!(told.len(), real.len());
        let differ: Vec<_> = told.iter().zip(&real).filter(|(t, r)| t != r).collect();
        assert!(differ.is_empty(), "{differ:#?}");
    }

    // Would catch: a `make` answered otherwise than the real one, or one answered here that a Makefile or an option of its own could answer.
    // The real `make` is asked, since its exit and its words are what the answer is held to: nothing can stand in for it.
    // Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
    #[test]
    fn a_make_where_no_makefile_stands_is_told_as_make_says_it() {
        let dir = karo_os::tempdir::TempDir::new("told-make");
        let make = |at: &std::path::Path, words: &[&str]| {
            let mut cmd = std::process::Command::new("make");
            // a make inside another opens its words with its level
            cmd.args(words).current_dir(at).env_remove("MAKELEVEL");
            cmd.env_remove("MAKEFLAGS").env("LC_ALL", "C");
            cmd
        };
        let words = ["--no-print-directory", "check-tier", "lint", "A=b", "-n"];
        let told = super::super::unmade(&make(dir.path(), &words)).unwrap();
        let real = karo_os::spawn::output(&mut make(dir.path(), &words)).unwrap();
        assert_eq!(told, real);
        // no goal, no such directory, an option that names a file: the real one's to answer
        assert!(super::super::unmade(&make(dir.path(), &["-n"])).is_none());
        assert!(super::super::unmade(&make(&dir.join("gone"), &words)).is_none());
        assert!(super::super::unmade(&make(dir.path(), &["-f", "x.mk", "lint"])).is_none());
        assert!(super::super::unmade(&std::process::Command::new("make")).is_none());
        std::fs::write(dir.join("makefile"), "lint:\n").unwrap();
        assert!(super::super::unmade(&make(dir.path(), &words)).is_none());
    }
}

// Would catch: a program that the described world does not know started unseen, or one it does know refused.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_program_the_described_world_does_not_know_stops_the_test() {
    let _told = super::dir("told-programs");
    let ran = |program: &str, words: &[&str]| {
        let out = karo_os::spawn::output(Command::new(program).args(words)).unwrap();
        (out.status.code(), out.stdout)
    };
    let no = std::panic::catch_unwind(|| ran("cat", &["f"])).unwrap_err();
    let why = no.downcast_ref::<String>().unwrap();
    assert!(why.contains("does not know \"cat\" \"f\""), "{why}");
    assert_eq!(ran("false", &["x"]), (Some(1), Vec::new()));
    // one it names, and a script or a program of the test's own by its path: neither is stopped, and neither is started here
    super::let_through(&Command::new("sh"));
    super::let_through(&Command::new("/a/test/s/own"));
}

// Would catch: an unknown question answered with silence, the thread's git left described after the test, or a thread given nothing.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn an_undescribed_question_is_refused_and_git_is_started_again_after() {
    let (told, root) = layout_world("told-unknown");
    let share = told.sharing();
    let at = root.clone();
    let there = std::thread::spawn(move || {
        share();
        git(&at, &["rev-parse", "HEAD"])
    });
    assert_eq!(there.join().unwrap(), git(&root, &["rev-parse", "HEAD"]));
    let no = std::panic::catch_unwind(|| git(&root, &["rev-parse", "HEAD~1"]).len());
    assert_eq!(no.unwrap(), 40);
    drop(told);
    let (told, root) = layout_world("told-unknown-2");
    let no = std::panic::catch_unwind(|| git(&root, &["bisect", "start"]));
    let why = no.unwrap_err();
    let why = why.downcast_ref::<String>().unwrap();
    let words = "no answer for: git [\"bisect\", \"start\"]";
    assert!(why.contains(words), "{why}");
    // its locks: free here, a held one read as held once real `flock`s are asked again
    let at = karo_os::tempdir::TempDir::new("told-lock");
    let lock = at.path().join("t.lock");
    let ask = || karo_os::tool::flock_within(&lock, 0.0).unwrap();
    let held = ask();
    assert!(held.is_some() && ask().is_some());
    drop(held);
    told.real_locks();
    let held = ask();
    assert!(held.is_some() && ask().is_none());
    drop(told);
    let version = karo_os::spawn::output(Command::new("git").arg("--version")).unwrap();
    assert!(version.stdout.starts_with(b"git version"));
}
