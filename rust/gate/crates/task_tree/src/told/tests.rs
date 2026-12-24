// The described repository held to what `git` says: every question it answers asked of a real repository taken through the same
// steps, the answers compared; and what it has no answer for refused aloud.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::ci::fixtures::{git, put};

use super::layout_world;

// One question or step in `dir`, `input` on its stdin: its code and its stdout.
fn ask(dir: &Path, args: &[&str], input: &str) -> (Option<i32>, String) {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    let o = if input.is_empty() {
        l7r_base::spawn::output(&mut cmd)
    } else {
        l7r_base::spawn::fed(&mut cmd, input.to_owned())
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
    let hex = l7r_base::regex::build(r"\b[0-9a-f]{40}\b").unwrap();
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
    let time = l7r_base::regex::build(r"\b\d{10}\b").unwrap();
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
for-each-ref --format=%(refname)%09%(objectname)%09%(worktreepath) refs/l7r/done/ refs/heads/task/
for-each-ref --format=%(refname)%09%(objectname)%09%(worktreepath)%09%(authordate:unix)%09%(subject) refs/l7r/done/ refs/heads/task/
rev-list --ignore-missing --not refs/remotes/origin/main --not @
rev-list --ignore-missing --not @ --not refs/remotes/origin/main
rev-list --no-walk --ignore-missing @ 0123456789abcdef0123456789abcdef01234561
rev-list --ignore-missing --not refs/heads/nowhere --not @
rev-list --count refs/remotes/origin/main..HEAD
merge-base --is-ancestor refs/remotes/origin/main HEAD
merge-base --is-ancestor HEAD refs/remotes/origin/main
log --no-walk=unsorted --ignore-missing --format=%H%x00%B%x1e
log --no-walk=unsorted --ignore-missing --format=%H%x00%B%x1e 0123456789abcdef0123456789abcdef01234561 @
log HEAD --format=>%H --name-only -G^\*\*Status\*\*: -- specs/9001-x/spec.md specs/9002-y/spec.md
log -1 --format=%s @
show origin/main:specs/9001-x/tasks.md
show refs/heads/staging:specs/9002-y/tasks.md
show origin/main:specs/9001-x/arbiter.jsonl
ls-tree --name-only refs/heads/staging specs/
ls-tree -z --full-tree origin/main specs/
ls-tree -z --full-tree refs/heads/staging specs/
ls-tree -z --full-tree origin/main specs/ specs/9001-x/ specs/closed/features/
ls-tree @ specs/
blame --line-porcelain -- specs/9001-x/queue.txt
blame --line-porcelain -- specs/9001-x/tasks.md
grep -I -F held~for refs/heads/staging -- docs/process
grep -I -F no~such~words HEAD -- docs/process
grep -I -F ~crates= origin/main -- :(glob)specs/**/queue.txt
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

const BLOBS: &str = "origin/main:specs/9001-x/tasks.md\nrefs/heads/staging:specs/9002-y/tasks.md\norigin/main:specs/none.md\n";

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
            // what a stopped pick says of its merge, read by no one: the code after it asks which paths are unmerged
            "cherry-pick" => String::new(),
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

// A feature filed onto `staging` alone with a setting and a ref of its own; then a queue staged, committed and changed.
fn filed(a: &mut Asked, root: &Path) {
    a.all(root, "");
    put(root, "specs/9002-y/tasks.md", "- [ ] T01 filed\n");
    put(root, "specs/9002-y/spec.md", "# Y\n\n**Status**: Open\n");
    put(root, "docs/process/notes.md", "one\nheld for T01\n");
    a.steps(root, "config --local feature.manyFiles true\nadd -A");
    a.one(root, &["commit", "-qm", "9002 filed\n\nits body"], "");
    a.all(
        root,
        "update-ref refs/heads/staging HEAD
        update-ref refs/l7r/done/9002-T01 HEAD
        reset -q --hard HEAD^{commit}
        checkout -q --detach
        checkout -q main",
    );
    let before = git(root, &["rev-parse", "HEAD~1"]);
    a.then(root, &format!("reset -q --hard {before}"));
    assert!(!root.join("specs/9002-y").exists());
    put(root, "specs/9001-x/queue.txt", "T01 fix files=-\n");
    a.then(root, "add specs/9001-x/queue.txt");
    a.all(root, "commit -q -m queue");
    let two = "T01 fix files=-\nT02 fix files=-\n";
    put(root, "specs/9001-x/queue.txt", two);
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
    // a directory in no repository, and one that is not there
    a.one(Path::new("/"), &["rev-parse", "HEAD"], "");
    let gone = a.top.join("gone");
    a.one(&gone, &["rev-parse", "HEAD"], "");
    a.out
}

// Stands on real `git`: the one test that says the description answers as `git` does, for every test built on it.
mod e2e {
    // Would catch: an answer of `told.rs` in another form than git's, or naming another commit, file, line or tree.
    #[test]
    fn the_described_repository_answers_as_git_does() {
        let real = {
            let (dir, root) = crate::world::layout_world("told-real");
            // the fixture's guard wrapper is the one file the described clone leaves out
            super::git(&root, &["rm", "-q", "scripts/hooks/l7r-guard.sh"]);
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
}

// Would catch: an unknown question answered with silence, the thread's git left described after the test, or a thread given nothing.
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
    let at = l7r_base::tempdir::TempDir::new("told-lock");
    let lock = at.path().join("t.lock");
    let ask = || l7r_base::tool::flock_within(&lock, 0.0).unwrap();
    let held = ask();
    assert!(held.is_some() && ask().is_some());
    drop(held);
    told.real_locks();
    let held = ask();
    assert!(held.is_some() && ask().is_none());
    drop(told);
    let version = l7r_base::spawn::output(Command::new("git").arg("--version")).unwrap();
    assert!(version.stdout.starts_with(b"git version"));
}
