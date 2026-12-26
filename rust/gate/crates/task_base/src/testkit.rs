// What the task gate's tests share: a repository holding a feature whose every task answers its approach block, an `origin/main`,
// the guard census kept off the live log; and the crate's own helpers.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use l7r_gate_core::ci::fixtures::{git, kept::Kept, put, scratch};
use l7r_os::tempdir::TempDir;
use l7r_records::features::archive::tasks_parts::{END, MARK};

pub const SPEC: &str = "# Feature 9001\n\n**Status**: In progress\n**Affects**: tooling\n";
// The spec that makes a feature one whose open tasks are offered: open, its review FAITHFUL.
pub const OPEN_SPEC: &str =
    "# Feature 9001\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n";
pub const TASKS: &str = "# Tasks\n\n- [ ] T01 the first\n      research: rendering\n      verify: old\n- [ ] T02 the second\n- [ ] T03 physical\n      research: physical\n      - [ ] research pass\n- [x] T09 done\n";
pub const REASON: &str = "a test of the task gate";

// The guard census of these tests, never the live one: one directory for the process (the plan crate's `quiet_census`).
pub fn quiet_census() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = l7r_os::tempdir::beside_binary("gate-task-census");
        std::env::set_var("GUARD_LOG_DIR", &dir);
        dir
    })
    .clone()
}

// A plan answering part A for each of `tasks`, as the checklist the fixture writes asks.
#[must_use]
pub fn plan(tasks: &[&str]) -> String {
    tasks.iter().fold(String::new(), |mut all, t| {
        let _ = write!(
            all,
            "## {t} the task\n\n### {t} Approach (checklist part A)\n\n1. **one** answered\n\n"
        );
        all
    })
}

// A repository at its first commit, `origin/main` a bare clone's, with `specs/open/features/9001-x` (spec, tasks, a plan answering every task), the
// approach checklist, the switches file and one script.
pub fn repo(tag: &str) -> TempDir {
    quiet_census();
    static REPO: LazyLock<Kept> = LazyLock::new(|| Kept::of("kept-task-repo", make));
    let dir = scratch(&format!("task-{tag}"));
    REPO.write(&dir);
    configured(&dir);
    dir
}

// [`repo`], its commits, refs and index and those of its bare clone held in memory (`l7r_os::testkit::git`) and its files on disk as the
// code under test reads them: no process is started for it, nor for what is asked of it through `l7r_gate_core::spawn`.
pub fn held_repo(tag: &str) -> TempDir {
    quiet_census();
    let dir = scratch(&format!("task-{tag}"));
    let root = root_of(&dir);
    std::fs::create_dir_all(&root).unwrap();
    held_at(&root);
    written(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let origin = dir.join("origin.git");
    let origin = origin.to_string_lossy();
    git(&root, &["init", "-q", "--bare", &origin]);
    git(&root, &["remote", "add", "origin", &origin]);
    git(&root, &["push", "-q", "origin", "main:refs/heads/main"]);
    dir
}

// An empty repository on `main`, held in memory, its refs and `HEAD` written in its git directory as git leaves them.
pub fn held_at(root: &Path) {
    l7r_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    l7r_held_git::mirrored(root);
    git(root, &["config", "user.email", "t@t"]);
    git(root, &["config", "user.name", "t"]);
}

// The config of the repository of `dir`, whose remote names `dir`'s own bare clone: written again after a copy.
fn configured(dir: &Path) {
    put(
        &root_of(dir),
        ".git/config",
        &format!(
            "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n[user]\n\temail = t@t\n\tname = t\n\
             [commit]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n[remote \"origin\"]\n\turl = {}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n",
            dir.join("origin.git").display()
        ),
    );
}

// What a [`repo`] fixture holds, made by git: once in a process.
fn make(dir: &Path) {
    let root = root_of(dir);
    let origin = dir.join("origin.git");
    // the two repositories that `git init -b main` and `git init --bare` make, with their settings and the remote, written as git writes
    // them; the push below sets `origin/main` as a fetch would. `maintenance.auto` is off because each commit would start a process for
    // it.
    put(&root, ".git/HEAD", "ref: refs/heads/main\n");
    configured(dir);
    put(&origin, "HEAD", "ref: refs/heads/main\n");
    put(
        &origin,
        "config",
        "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = true\n",
    );
    for sub in ["objects", "refs/heads", "refs/tags"] {
        std::fs::create_dir_all(root.join(".git").join(sub)).unwrap();
        std::fs::create_dir_all(origin.join(sub)).unwrap();
    }
    written(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["push", "-q", "origin", "main"]);
}

// The files of a [`repo`] fixture's first commit, written in its repository `root`. The fixture that starts no git holds the same files
// (`rust/gate/crates/task_tree/src/told.rs`), so it calls this too.
pub fn written(root: &Path) {
    put(root, "specs/open/features/9001-x/spec.md", SPEC);
    put(root, "specs/open/features/9001-x/tasks.md", TASKS);
    put(
        root,
        "specs/open/features/9001-x/plan.md",
        &plan(&["T01", "T02", "T03", "T09"]),
    );
    put(
        root,
        "docs/process/approach-checklist.md",
        "## A. the approach\n\n1. one\n",
    );
    // the review by each builder, the process these tests are written for; [`at_tier`] sets another
    at_tier(root, "builder");
    put(root, "scripts/a.py", "x = 1\n");
}

// The switches file of `root` with the review tier `tier`, uncommitted where the fixture is already committed.
pub fn at_tier(root: &Path, tier: &str) {
    put(
        root,
        l7r_lane_facts::switches::FILE,
        &serde_json::json!({"review-tier": {"state": tier}}).to_string(),
    );
}

// The repository of a [`repo`] fixture.
#[must_use]
pub fn root_of(dir: &Path) -> PathBuf {
    dir.join("repo")
}

// An environment of the given names alone.
pub fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let owned: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |k: &str| owned.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
}

// A feature's tasks.md split as the roll-over splits it: T01 and T02 in part 1, T03 in part 2, T04 and the GM's box after the list. The
// parts and the list's rows are spelled out, so a reader's test does not rest on the writer; only the list's two marker lines are the
// writer's constants.
pub fn rolled(d: &Path) {
    put(d, "tasks.md", &format!("# Tasks\n\n## Tasks\n\n{MARK}\n- `tasks/01-t01-to-t02.md`\n- `tasks/02-t03.md`\n{END}\n\n- [ ] T04 four\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n"));
    put(d, "tasks/01-t01-to-t02.md", "<!-- Part 1 of specs/open/features/9001-x/tasks.md, its open tasks, whole and in order (477 T330); tasks.md lists every part -->\n\n- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n");
    put(d, "tasks/02-t03.md", "<!-- Part 2 of specs/open/features/9001-x/tasks.md, its open tasks, whole and in order (477 T330); tasks.md lists every part -->\n\n- [ ] T03 three\n      research: rendering\n");
}
