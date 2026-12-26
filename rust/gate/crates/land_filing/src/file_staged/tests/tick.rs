// `make tick` (`land --tick`) in the coordinator's tree where `hand-in-base` is `staged` commits its tick and files that commit onto
// `staging` by ref; refused in a pool tree, naming the hand-in; the tick alone at any other base and for its other forms.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::super::super::branches::STAGING;
use super::super::tick::{cli, tick_with};
use super::{World, STAGED, TASKS_MD};

// A clone at `knob` whose feature 451 holds T9, T10 and T11 open, committed and filed, so a tick of T9 or T10 closes nothing.
fn world(tag: &str, knob: &str) -> World {
    let w = World::new(tag, knob);
    put(
        &w.root,
        TASKS_MD,
        &(super::with_task("T10") + "- [ ] T11 filed\n"),
    );
    git(&w.root, &["commit", "-qam", "451: T10 filed"]);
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

fn open(tree: &Path) -> String {
    std::fs::read_to_string(tree.join(TASKS_MD)).unwrap()
}

// The clone's tick commit holds its box ticked in tasks.md alone; the archive move is the filing's, on the commit `staging` takes, so a
// tick in the clone never writes tasks-done.md or a part another side writes too.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_in_the_clone_is_committed_and_filed_onto_staging_main_unmoved() {
    let w = world("tick-filed", STAGED);
    let (was, main) = (w.rev(STAGING), w.rev("main"));
    // a tracked change not the tick's is left as it stands and named
    put(&w.root, "rust/lib.rs", "fn b() {}\n");
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    // the clone moved onto staging's tip, the one writer's archive commit on its tick commit
    let (tip, own) = (w.rev(STAGING), w.rev(&format!("{STAGING}^")));
    assert_eq!(w.rev("HEAD"), tip);
    assert_eq!(w.rev(&format!("{own}^")), was);
    let subject = git(&w.root, &["log", "-1", "--format=%s", &own]);
    assert_eq!(subject, "451 T9 ticked (make tick): verified by the test");
    let changed = git(&w.root, &["show", "--name-only", "--format=", &own]);
    assert!(changed.contains(TASKS_MD), "{changed}");
    assert!(
        !changed.contains("specs/open/features/451-x/tasks-done.md"),
        "{changed}"
    );
    assert!(!changed.contains("rust/lib.rs"), "{changed}");
    let ticked = git(&w.root, &["show", &format!("{own}:{TASKS_MD}")]);
    assert!(ticked.contains("- [x] T9"), "{ticked}");
    // the clone, on the archive commit, holds the box archived
    assert!(!open(&w.root).contains("T9"), "{}", open(&w.root));
    let archived = git(&w.root, &["show", "--name-only", "--format=", &tip]);
    assert!(
        archived.contains("specs/open/features/451-x/tasks-done.md"),
        "{archived}"
    );
    assert!(
        said.stdout
            .contains("tick: left uncommitted, not the tick's own: rust/lib.rs"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev("main"), main);
    // a note given on the line, its first line the subject's - T11, apart from the archived T9: the note's second line is written
    // unindented, no list line, which no merge rule settles beside a hunk the archive changed
    let said = tick_with(&words(&["451", "T11", "seen\nand more"]), &w.root, &|_| {
        None
    });
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let subject = git(&w.root, &["log", "-1", "--format=%s", "HEAD^"]);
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
    assert!(open(&w.tool).contains("- [ ] T9"));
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
    assert!(open(&w.root).contains("- [ ] T10") && !open(&w.root).contains("T9 nine"));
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
    // a task with no open box: the tick's own refusal
    let said = tick(&w.root, "T77");
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("no open task"), "{}", said.stderr);
    // a change somebody staged: nothing ticked, as the filing would file nothing
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    git(&w.root, &["add", "rust/lib.rs"]);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.starts_with("tick: refused - nothing ticked, as make file-staged would file nothing: unfinished work in the clone"), "{}", said.stderr);
    assert!(open(&w.root).contains("- [ ] T9"));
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
    git(&w.tool, &["rm", "-q", TASKS_MD]);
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

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn the_archive_step_alone_is_filed_as_a_tick_is() {
    let w = world("tick-archive", STAGED);
    // a finished box ticked by hand and never archived, committed and filed
    let text = open(&w.root).replace("- [ ] T11 filed\n", "- [x] T11 filed\n");
    put(&w.root, TASKS_MD, &text);
    git(&w.root, &["commit", "-qam", "451: T11 ticked by hand"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let was = w.rev(STAGING);
    let said = tick_with(&words(&["--archive", "451"]), &w.root, &|_| None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let tip = w.rev(STAGING);
    assert_eq!(w.rev(&format!("{tip}^")), was);
    let subject = git(&w.root, &["log", "-1", "--format=%s", &tip]);
    assert_eq!(subject, "451 ticked tasks archived (tick --archive)");
    let changed = git(&w.root, &["show", "--name-only", "--format=", &tip]);
    assert!(
        changed.contains("specs/open/features/451-x/tasks-done.md"),
        "{changed}"
    );
}

// A feature with no directory, `--landing` through the plain door (the process's environment read) and an archive step with
// nothing to archive: each the tick's own answer, nothing committed or filed.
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
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert_eq!((w.rev("HEAD"), w.rev(STAGING)), (head, was));
}
