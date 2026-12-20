// What the task gate's tests share: a repository holding a feature whose every task answers its approach block, an `origin/main`,
// the guard census kept off the live log; and the crate's own helpers.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put, scratch};

use crate::tick::Ask;

pub(crate) const SPEC: &str = "# Feature 9001\n\n**Status**: In progress\n**Affects**: tooling\n";
pub(crate) const TASKS: &str = "# Tasks\n\n- [ ] T01 the first\n      research: rendering\n      verify: old\n- [ ] T02 the second\n- [ ] T03 physical\n      research: physical\n      - [ ] research pass\n- [x] T09 done\n";
pub(crate) const REASON: &str = "a test of the task gate";

// The guard census of these tests, never the live one: one directory for the process (the plan crate's `quiet_census`).
pub(crate) fn quiet_census() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = l7r_base::tempdir::beside_binary("gate-task-census");
        std::env::set_var("GUARD_LOG_DIR", &dir);
        dir
    })
    .clone()
}

// A plan answering part A for each of `tasks`, as the checklist the fixture writes asks.
pub(crate) fn plan(tasks: &[&str]) -> String {
    tasks.iter().fold(String::new(), |mut all, t| {
        let _ = write!(
            all,
            "## {t} the task\n\n### {t} Approach (checklist part A)\n\n1. **one** answered\n\n"
        );
        all
    })
}

// A repository at its first commit, `origin/main` a bare clone's, with `specs/9001-x` (spec, tasks, a plan answering every task),
// the approach checklist and `dev/`.
pub(crate) fn repo(tag: &str) -> TempDir {
    quiet_census();
    let dir = scratch(&format!("task-{tag}"));
    let root = dir.join("repo");
    let origin = dir.join("origin.git");
    // the two repositories `git init -b main` and `git init --bare` make, with the settings and the remote `git config` and `git remote
    // add` write, written as git writes them; the push below sets `origin/main` as the fetch did: eight of the fixture's eleven processes
    // saved, about 25 ms of every test that builds it, and `maintenance.auto` off, the process each commit started (feature 449 T167,
    // each test under FR-008's tenth of a second)
    put(&root, ".git/HEAD", "ref: refs/heads/main\n");
    put(
        &root,
        ".git/config",
        &format!(
            "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n[user]\n\temail = t@t\n\tname = t\n\
             [commit]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n[remote \"origin\"]\n\turl = {}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n",
            origin.display()
        ),
    );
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
    put(&root, "specs/9001-x/spec.md", SPEC);
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(
        &root,
        "specs/9001-x/plan.md",
        &plan(&["T01", "T02", "T03", "T09"]),
    );
    put(
        &root,
        "docs/process/approach-checklist.md",
        "## A. the approach\n\n1. one\n",
    );
    // the builder's review tier, the process these tests were written for (461 T173): `at_tier` moves it
    at_tier(&root, "builder");
    put(&root, "scripts/a.py", "x = 1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["push", "-q", "origin", "main"]);
    dir
}

// The clone record of `root` with the review tier `tier` (461 T173), uncommitted where the fixture is already committed.
pub(crate) fn at_tier(root: &Path, tier: &str) {
    put(
        root,
        l7r_lane::switches::FILE,
        &serde_json::json!({"review-tier": {"state": tier}}).to_string(),
    );
}

// The repository of a [`repo`] fixture.
pub(crate) fn root_of(dir: &Path) -> PathBuf {
    dir.join("repo")
}

// A tick's ask in the fixture: the plan gate escaped with a reason, the tools the fixture's own.
pub(crate) fn ask<'a>(root: &'a Path, dir: &'a Path, task: &'a str, note: &'a str) -> Ask<'a> {
    Ask {
        root,
        dir,
        task,
        note,
        escaped: Some(REASON.to_owned()),
        tree: root.to_path_buf(),
        landing: Vec::new(),
        batch: Vec::new(),
        env: &no_env,
        shared: None,
        section: crate::tick::Section::Owed,
        changed: None,
        repair: None,
    }
}

// No name set: the fixture's own event log, never a session's.
fn no_env(_: &str) -> Option<String> {
    None
}

// An environment of the given names alone.
pub(crate) fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let owned: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |k: &str| owned.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
}

#[test]
fn the_binary_s_three_verbs_are_dispatched() {
    let dir = repo("dispatch");
    // the pool's verb asks its coordinator's tree: the develop branch layout (476 T86)
    let root = crate::builder_tree::tests::into_layout(&root_of(&dir));
    assert!(crate::cli("tick", &[], &root)
        .stderr
        .starts_with("usage: tick-task.py"));
    assert!(crate::cli("task-start", &[], &root)
        .stderr
        .starts_with("usage: task_start.py"));
    assert!(crate::cli("task-unstart", &[], &root)
        .stderr
        .starts_with("usage: make task-unstart"));
    assert!(crate::cli("task-withdraw", &[], &root)
        .stderr
        .starts_with("usage: make task-withdraw"));
    assert!(crate::cli("phase-read", &[], &root)
        .stderr
        .starts_with("usage: phase_sources.py"));
    assert!(crate::cli("builder-done", &[], &root)
        .stderr
        .starts_with("usage: make builder-done"));
    let queue = crate::cli("queue-add", &[], &root);
    assert!(queue.stderr.starts_with("queue-add: refused - "));
}

#[test]
fn the_crate_s_helpers_read_as_python_reads() {
    let dir = scratch("task-helpers");
    put(&dir, "a.txt", "one\r\ntwo\rthree\n");
    assert_eq!(
        crate::read_strict(&dir.join("a.txt")).unwrap(),
        "one\ntwo\nthree\n"
    );
    std::fs::write(dir.join("b.txt"), [0xff]).unwrap();
    assert!(crate::read_strict(&dir.join("b.txt"))
        .unwrap_err()
        .starts_with("UnicodeDecodeError"));
    assert!(crate::read_strict(&dir.join("none")).is_err());
    // outside a repository: no common directory, and the top level is `.`
    assert_eq!(crate::common_text(&dir), Ok(String::new()));
    assert_eq!(crate::toplevel_or_dot(&dir), Ok(PathBuf::from(".")));
    // ...and a directory gone is no repository, as git says it (463 T96)
    assert_eq!(
        crate::common_text(Path::new("/nonexistent-dir")),
        Ok(String::new())
    );
    assert_eq!(
        crate::git(Path::new("/nonexistent-dir"), &["status"]).0,
        Some(128)
    );
    assert_eq!(crate::utc_text(0), "1970-01-01T00:00:00Z");
    assert!(crate::now_secs() > 0);
    assert!(crate::write_file(&dir.join("no/such/dir/x"), b"x").is_err());
    assert!(crate::write_file(&dir.join("x"), b"x").is_ok());
    let r = crate::raised("tick", "out\n".to_owned(), "err\n", "why");
    assert_eq!((r.code, r.stdout.as_str()), (1, "out\n"));
    assert_eq!(
        r.stderr,
        "err\nTraceback (most recent call last):\n  l7r-gate tick\nwhy\n"
    );
}

// 463 T96: a git that FAILED - here a repository whose config git cannot read (exit 128, "bad config line") - is no answer: never
// the "" or "." a relative path is built from. Only git's own "not a git repository" (or a directory gone) is no repository.
#[test]
fn a_git_that_fails_is_an_error_never_an_empty_or_dot_path() {
    let dir = scratch("task-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    let common = format!("{:?}", crate::common_text(&dir));
    let top = format!("{:?}", crate::toplevel_or_dot(&dir));
    let at = dir.display().to_string();
    for said in [&common, &top] {
        let words = said.starts_with("Err(")
            && said.contains(&at)
            && said.contains("exit 128")
            && said.contains("bad config");
        assert!(words, "{said}");
    }
    // ...and its callers say it: the phase state's path is no answer, and a tick is refused naming it
    let state = crate::phase_sources::state_path(&dir).unwrap_err();
    assert!(state.contains("bad config"), "{state}");
    let tick = crate::tick::refusal::on_main(&dir).unwrap_or_default();
    let refused = tick.starts_with("tick: refused") && tick.contains("bad config");
    assert!(refused, "{tick}");
}

// The start no test can fail, and a signal's exit, in their words (lane-74's fix-up r118).
#[test]
fn a_start_that_failed_and_a_signal_s_exit_are_said() {
    let failed: std::io::Result<std::process::Output> = Err(std::io::Error::other("no git"));
    let said = crate::unstarted(failed, "git did not start: ").unwrap_err();
    assert_eq!(said, "git did not start: no git");
    assert_eq!(crate::exit_words(None), "by a signal");
    assert_eq!(crate::exit_words(Some(3)), "3");
}

// A feature is found in either layout through the one lookup, by number or name, in the tree or at a revision; twice or nowhere is
// said as the lookup says it (498 T04).
#[test]
fn a_feature_is_found_in_either_layout() {
    let dir = repo("feature-at");
    let root = dir.join("repo");
    put(&root, "specs/open/features/9002-n/spec.md", SPEC);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "moved"]);
    let moved = root.join("specs/open/features/9002-n");
    assert_eq!(crate::feature_at(&root, "9002"), Ok(moved.clone()));
    assert_eq!(
        crate::feature_at(&root, "9001"),
        Ok(root.join("specs/9001-x"))
    );
    assert_eq!(crate::tick::spec_dir(&root, "9002"), Some(moved.clone()));
    assert_eq!(crate::tick::spec_dir(&root, "9002-n"), Some(moved));
    assert_eq!(
        crate::feature_path_at(&root, "HEAD", "9002").as_deref(),
        Some("specs/open/features/9002-n")
    );
    assert_eq!(crate::feature_path_at(&root, "HEAD", "9003"), None);
    assert!(crate::feature_at(&root, "9003")
        .unwrap_err()
        .contains("no feature 9003"));
    put(&root, "specs/closed/features/9002-m/spec.md", SPEC);
    let twice = crate::feature_at(&root, "9002").unwrap_err();
    assert!(twice.contains("found twice"), "{twice}");
}
