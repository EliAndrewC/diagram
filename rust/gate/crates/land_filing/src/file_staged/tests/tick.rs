// `make tick` (`land --tick`) in the coordinator's tree where `hand-in-base` is `staged` commits its tick and files that commit onto
// `staging` by ref; refused in a pool tree, naming the hand-in; the tick alone at any other base and for its other forms.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, task_file, tasks};
use l7r_gate_core::Reply;

use super::super::super::branches::STAGING;
use super::super::tick::{cli, tick_with};
use super::{World, HOME, STAGED, TASKS_MD};

// A clone at `knob` whose feature 451 holds T9, T10 and T11 open, committed and filed, so a tick of T9 or T10 closes nothing.
fn world(tag: &str, knob: &str) -> World {
    let w = World::new(tag, knob);
    tasks(&w.root, HOME, &["T10 ten", "T11 eleven"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451: its tasks filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    w
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

// `make tick F=451 T=<task>` in `tree`, its note from the environment.
pub(super) fn tick(tree: &Path, task: &str) -> Reply {
    let env = |k: &str| (k == "TICK_NOTE").then(|| "verified by the test".to_owned());
    tick_with(&words(&["451", task, "--note-from-env"]), tree, &env)
}

// Whether `task`'s file stands open in `tree`.
fn open(tree: &Path, task: &str) -> bool {
    tree.join(task_file(HOME, task)).is_file()
}

// The clone's tick commit holds its task's file closed alone, and is the commit `staging` takes.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_in_the_clone_is_committed_and_filed_onto_staging_main_unmoved() {
    let w = world("tick-filed", STAGED);
    let (was, main) = (w.rev(STAGING), w.rev("main"));
    // a tracked change not the tick's is left as it stands and named
    put(&w.root, "rust/lib.rs", "fn b() {}\n");
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    // the clone stands on staging's tip, the tick's own commit
    let own = w.rev(STAGING);
    assert_eq!(w.rev("HEAD"), own);
    assert_eq!(w.rev(&format!("{own}^")), was);
    let subject = git(&w.root, &["log", "-1", "--format=%s", &own]);
    assert_eq!(subject, "451 T9 ticked (make tick): verified by the test");
    let changed = git(&w.root, &["show", "--name-only", "--format=", &own]);
    assert_eq!(changed, format!("{HOME}/tasks/closed/F451.T9.md"));
    assert!(
        said.stdout
            .contains("tick: left uncommitted, not the tick's own: rust/lib.rs"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev("main"), main);
    // a note given on the line, its first line the subject's
    let said = tick_with(&words(&["451", "T11", "seen\nand more"]), &w.root, &|_| {
        None
    });
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let subject = git(&w.root, &["log", "-1", "--format=%s", "HEAD"]);
    assert_eq!(subject, "451 T11 ticked (make tick): seen");
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_in_a_pool_tree_is_refused_naming_the_hand_in() {
    let w = world("tick-pool", STAGED);
    let common = w.root.join(".git");
    let mut trees = l7r_text::builder_pool::read_all(&common);
    trees.push(l7r_text::builder_pool::Tree {
        tree: w.tool.clone(),
        feature: "451".to_owned(),
        tasks: vec!["T9".to_owned()],
        since: String::new(),
    });
    l7r_text::builder_pool::write(&common, &trees).unwrap();
    git(&w.tool, &["checkout", "-q", "--detach", STAGING]);
    let said = tick(&w.tool, "T9");
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("is a builder's pool tree, and a builder's tick is its hand-in's (486 T03, plan D2): make builder-done T=T9 F=451 MSG="), "{}", said.stderr);
    assert!(open(&w.tool, "T9"));
}

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn off_staged_the_tick_alone_commits_nothing() {
    let w = world(
        "tick-origin",
        "{\"hand-in-base\": {\"state\": \"origin\"}}\n",
    );
    let head = w.rev("HEAD");
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(open(&w.root, "T10") && !open(&w.root, "T9"));
    assert_eq!(w.rev("HEAD"), head);
}

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn the_tick_s_other_forms_and_its_refusals_pass_through_committing_nothing() {
    let w = world("tick-forms", STAGED);
    let (head, was) = (w.rev("HEAD"), w.rev(STAGING));
    // --resolve, the process's environment read
    let said = cli(&words(&["--resolve", "451"]), &w.root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("451-x"), "{}", said.stdout);
    // a line too short to name a task: the tick's usage
    let said = tick_with(&words(&["451"]), &w.root, &|_| None);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr.starts_with("usage: tick-task.py"),
        "{}",
        said.stderr
    );
    // a task that is not open: the tick's own refusal
    let said = tick(&w.root, "T77");
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("no open task"), "{}", said.stderr);
    // a change somebody staged: nothing ticked, as the filing would file nothing
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    git(&w.root, &["add", "rust/lib.rs"]);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.starts_with("tick: refused - nothing ticked, as make file-staged would file nothing: unfinished work in the clone"), "{}", said.stderr);
    assert!(open(&w.root, "T9"));
    assert_eq!((w.rev("HEAD"), w.rev(STAGING)), (head, was));
    // a tree in no repository: git's own word, said
    let nowhere = w.dir.join("nowhere");
    std::fs::create_dir_all(&nowhere).unwrap();
    let said = tick(&nowhere, "T9");
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.starts_with("tick: "), "{}", said.stderr);
}

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_is_filed_alone_past_another_commit_s_stop() {
    let w = world("tick-stopped", STAGED);
    // the clone's own unfiled commit and a hand-in on staging change one file two ways: no rule merges it
    put(&w.root, "rust/lib.rs", "fn mine() {}\n");
    git(&w.root, &["commit", "-qam", "the clone's own"]);
    w.hand_in(&[("rust/lib.rs", "fn theirs() {}\n")]);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr.contains("file-staged: STOPPED"),
        "{}",
        said.stderr
    );
    let own = said
        .stderr
        .contains("the tick itself is filed onto staging");
    assert!(own, "{}", said.stderr);
    // the roll-over's own commit may stand above it
    let subjects = git(&w.root, &["log", "-3", "--format=%s", STAGING]);
    assert!(subjects.contains("451 T9 ticked"), "{subjects}");
}

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_that_stops_itself_stays_committed_and_says_how_to_file_it() {
    let w = world("tick-stops", STAGED);
    // staging has dropped the file the tick writes: no rule lays the tick there
    git(&w.tool, &["checkout", "-q", "--detach", STAGING]);
    git(&w.tool, &["rm", "-q", &task_file(HOME, "T9")]);
    git(&w.tool, &["commit", "-q", "-m", "the tasks dropped"]);
    git(&w.tool, &["update-ref", STAGING, "HEAD"]);
    let was = w.rev(STAGING);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 1, "{}\n{}", said.stdout, said.stderr);
    let how = "make file-staged COMMITTED=1 files it once the stop above is answered";
    assert!(said.stderr.contains(how), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), was);
    let subject = git(&w.root, &["log", "-1", "--format=%s"]);
    assert!(subject.starts_with("451 T9 ticked"), "{subject}");
}

// A feature with no directory, `--landing` through the plain door (the process's environment read) and the archive form
// that is gone: each the tick's own answer, nothing committed or filed.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_that_writes_nothing_commits_and_files_nothing() {
    let w = world("tick-nothing", STAGED);
    let (head, was) = (w.rev("HEAD"), w.rev(STAGING));
    let none = tick_with(&words(&["999", "T9", "x"]), &w.root, &|_| None);
    assert_eq!(none.code, 2, "{}", none.stderr);
    let said = cli(
        &words(&["451", "T10", "--note-from-env", "--landing"]),
        &w.root,
    );
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr.contains("--landing is `make land`'s"),
        "{}",
        said.stderr
    );
    let said = tick_with(&words(&["--archive", "451"]), &w.root, &|_| None);
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert_eq!((w.rev("HEAD"), w.rev(STAGING)), (head, was));
}

// A standalone task has no feature directory of lists: its tick's commit moves its own file and nothing else, though the session holds
// another standalone task's file edited and a new one, and a second tick files the next.
// Catches `make tick F=standalone` refused for want of a tasks.md, and its commit taking what else the tree holds.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_standalone_task_s_tick_is_filed_with_its_own_file_alone() {
    let w = world("tick-standalone", STAGED);
    let file = |id: &str| format!("---\nid: {id}\ntitle: {id} said\ntype: Lane\n---\n\nWhy.\n");
    let open = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let closed = |id: &str| format!("specs/closed/standalone-tasks/{id}.md");
    for id in ["S7", "S8", "S9"] {
        put(&w.root, &open(id), &file(id));
    }
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "standalone tasks filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, &open("S9"), &(file("S9") + "edited\n"));
    put(&w.root, "rust/new.rs", "fn n() {}\n");
    let env = |k: &str| (k == "TICK_NOTE").then(|| "seen to work".to_owned());
    for id in ["S7", "S8"] {
        let was = w.rev(STAGING);
        let said = tick_with(
            &words(&["standalone", id, "--note-from-env"]),
            &w.root,
            &env,
        );
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        let own = w.rev(STAGING);
        assert_eq!(w.rev("HEAD"), own);
        assert_eq!(w.rev(&format!("{own}^")), was);
        let args = ["show", "--no-renames", "--name-only", "--format=%s", &own];
        let subject = format!("standalone {id} ticked (make tick): seen to work");
        let want = format!("{subject}\n\n{}\n{}", closed(id), open(id));
        assert_eq!(git(&w.root, &args), want);
        let kept = git(&w.root, &["show", &format!("{own}:{}", closed(id))]);
        assert!(kept.contains("verify: DONE. seen to work"), "{kept}");
    }
    assert!(w.root.join("rust/new.rs").is_file());
}
