// THE BRIEF READS `staging`: a task's line is read where the coordinator files it. A task the clone holds that `staging` does
// not is refused as not yet filed, naming `make file-staged`; one `staging` holds and `develop`, where its tree would start, does not
// waits for its promotion.

use karo_gate_core::ci::fixtures::task_files;
use karo_gate_core::ci::fixtures::{git, put};

use super::{env, pool_of, run, words, world, TASKS};

const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

#[test]
fn at_staged_a_task_the_clone_holds_and_staging_lacks_is_refused_as_unfiled() {
    let (dir, root) = world("brief-develop");
    let mut e = env(&dir);
    e.staged = true;
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 filed in the clone\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stdout
    );
    assert!(said.stderr.contains("builder-brief: refused - T50 is in the clone's specs/open/features/9001-x/tasks/F9001.T50.md but not on refs/heads/staging"), "{}", said.stderr);
    assert!(
        said.stderr.contains("make file-staged MSG=\"<subject>\""),
        "{}",
        said.stderr
    );
    // a task in neither is the plain refusal
    let said = run(&words(&["T51", "9001", "fix"]), &root, &e, "");
    assert!(
        said.stderr
            .contains("specs/open/features/9001-x/tasks.md has no task T51 (make task-add"),
        "{}",
        said.stderr
    );
    assert!(pool_of(&root).is_empty());
    // filed and promoted: both hold it, and it is briefed with no line saying where to read it
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        !said.stdout.contains("show refs/heads/staging:"),
        "{}",
        said.stdout
    );
}

// A `[blocking]` filing's tree starts at `staging`'s tip, which holds its line, so the block does not send its builder to `git
// show` it.
#[test]
fn a_blocking_filing_is_briefed_at_staging_s_tip_with_no_line_saying_where_to_read_it() {
    let (dir, root) = world("brief-develop-blocking");
    let mut e = env(&dir);
    e.staged = true;
    // the land doors: none asked of a staging start whose clone HEAD staging holds
    let doors = dir.join("land-doors");
    karo_gate_core::write_executable(&doors, "#!/bin/sh\nexit 2\n");
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 [blocking] staging is red\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T50 filed"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let at = format!(
        "the tree stands at staging's tip {} (T50's line is [blocking], 468 T49)",
        &tip[..10]
    );
    assert!(
        format!("{}{}", said.stdout, said.stderr).contains(&at),
        "{}{}",
        said.stdout,
        said.stderr
    );
    assert!(
        !said.stdout.contains("show refs/heads/staging:"),
        "{}",
        said.stdout
    );
}

// A task filed onto `staging` and not yet on `develop` would get a tree lacking its line. Such a brief is
// refused before any tree is taken, its wait named as `make builder-next` names it, and no tree is held.
#[test]
fn a_task_whose_line_develop_lacks_is_refused_with_its_wait() {
    let (dir, root) = world("brief-develop-unpromoted");
    let mut e = env(&dir);
    e.staged = true;
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 filed onto staging\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stderr
    );
    let wait = format!("builder-brief: refused - T50: its line is on staging, not yet on develop, where its tree would start - filed by {} (file-staged: T50 filed); it waits for the correctness tier to promote staging (468 T186). A tree starts at", &tip[..10]);
    assert!(said.stderr.contains(&wait), "{}", said.stderr);
    assert!(pool_of(&root).is_empty());
}

// Catches a stopped builder's task refused in the tree it holds, its uncommitted work left standing there, because the task has left the
// first of the priority since and `develop` lacks its line still. The tree started at `staging`'s tip and holds the line; one that
// lacks it is refused as a new tree is.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_task_is_briefed_again_in_the_held_tree_that_holds_its_line() {
    let (dir, root) = world("brief-develop-held");
    let mut e = env(&dir);
    e.staged = true;
    let doors = dir.join("land-doors");
    karo_gate_core::write_executable(&doors, "#!/bin/sh\nexit 2\n");
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let old = git(&root, &["rev-parse", "HEAD"]);
    let filed = |mark: &str| {
        let text =
            format!("{TASKS}- [ ] T50 {mark}make lane-eject's words\n      research: rendering\n");
        task_files(&root.join("specs/open/features/9001-x"), &text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
    };
    // the reason it started at staging, gone once its builder has stopped
    filed("[blocking] ");
    let ask = || {
        run(
            &words(&["T50", "9001", "fix"]),
            &root,
            &e,
            "the target is there",
        )
    };
    let first = ask();
    assert_eq!(first.code, 0, "{}", first.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    put(&tree, "work.txt", "half done\n");
    filed("");
    let again = ask();
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(again.stdout.contains("GO ON FROM IT"), "{}", again.stdout);
    assert!(!again.stdout.contains("not yet in your tree"));
    assert!(tree.join("work.txt").is_file());
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 1);
    // nor is it refused for a target that only staging holds, handed in while it was worked
    git(&root, &["checkout", "-q", "--detach"]);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap();
    put(&root, "Makefile", &format!("{makefile}lane-eject:\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "477 T146: make lane-eject"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["checkout", "-q", "main"]);
    let again = ask();
    assert_eq!(again.code, 0, "{}", again.stderr);
    // the held tree lacks the line: refused, as a new one is
    git(&tree, &["checkout", "-q", "--detach", &old]);
    let said = ask();
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("468 T186"), "{}", said.stderr);
}

// A task whose line `develop` holds is briefed, and with no `develop` at all nothing is refused for its
// line (the handout refuses that on its own).
#[test]
fn a_task_develop_holds_is_briefed_and_no_develop_refuses_nothing_for_its_line() {
    let (dir, root) = world("brief-develop-holds");
    let mut e = env(&dir);
    e.staged = true;
    let filed = format!("{TASKS}- [ ] T50 filed and promoted\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", "-d", DEVELOP]);
    // no develop: no refusal for the line, whatever the handout then says
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert!(!said.stderr.contains("468 T186"), "{}", said.stderr);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert!(!said.stderr.contains("468 T186"), "{}", said.stderr);
}

// Catches a line refused as a new mechanism (two builders) only because the clone's Makefile lacks the target it names. A target
// `develop` already holds is no new mechanism, and one `staging` holds and `develop` lacks is none either:
// the brief is refused with its wait - the hand-in's promotion - and no tree taken.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_target_handed_in_onto_staging_waits_for_its_promotion_and_one_on_develop_is_a_fix() {
    let (dir, root) = world("brief-develop-target");
    let mut e = env(&dir);
    e.staged = true;
    let filed =
        format!("{TASKS}- [ ] T50 make lane-eject's refusal reworded\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    // the hand-in on staging alone: the clone (the tree on main) lacks it
    git(&root, &["checkout", "-q", "--detach"]);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap();
    put(&root, "Makefile", &format!("{makefile}lane-eject:\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "477 T146: make lane-eject"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &tip]);
    git(&root, &["checkout", "-q", "main"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stderr
    );
    let wait = format!("builder-brief: refused - T50: its line names `make lane-eject`, on staging, not yet on develop, where its tree would start - handed in by 477 T146's hand-in {}; it waits for the correctness tier to promote staging (477 T155). A tree starts at", &tip[..10]);
    assert!(said.stderr.contains(&wait), "{}", said.stderr);
    assert!(pool_of(&root).is_empty());
    // promoted: develop holds it, the clone's Makefile still not - no new mechanism, no wait
    git(&root, &["update-ref", DEVELOP, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    for not in ["new mechanism", "477 T155"] {
        assert!(!said.stderr.contains(not), "{not}: {}", said.stderr);
    }
}

// A line naming the hand-in's commit, which `staging` holds and `develop` lacks, starts at `staging`'s tip, which holds the target:
// briefed as a fix, neither a new mechanism nor a wait.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_target_whose_hand_in_the_line_names_is_briefed_at_staging_as_a_fix() {
    let (dir, root) = world("brief-develop-target-named");
    let mut e = env(&dir);
    e.staged = true;
    let doors = dir.join("land-doors");
    karo_gate_core::write_executable(&doors, "#!/bin/sh\nexit 2\n");
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["checkout", "-q", "--detach"]);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap();
    put(&root, "Makefile", &format!("{makefile}lane-eject:\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "477 T146: make lane-eject"]);
    let built = git(&root, &["rev-parse", "HEAD"]);
    let filed = format!(
        "{TASKS}- [ ] T50 make lane-eject's refusal reworded ({})\n      research: rendering\n",
        &built[..10]
    );
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["checkout", "-q", "main"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stderr.contains("new mechanism"), "{}", said.stderr);
}

// A task `develop` lacks, its feature on no `staging` (none here): the block's line names the place the feature has in the clone.
#[test]
fn an_unpromoted_task_s_line_names_the_clone_s_place_where_staging_holds_no_feature() {
    let (_dir, root) = world("brief-unpromoted-no-staging");
    let id = "T50".to_owned();
    let lines = [(&id, String::new())];
    let said = super::super::unpromoted(&root, "9001", "9001-x", &lines);
    assert_eq!(
        said,
        "T50's line is filed on staging, not yet in your tree: `git show refs/heads/staging:specs/open/features/9001-x/tasks.md`.\n"
    );
}

// Catches a standalone task's reader sent to a tasks.md its home has not, in each of the brief's three words for where a task stands.
#[test]
fn a_standalone_task_is_named_by_its_own_file() {
    let (dir, root) = world("brief-standalone-named");
    let mut e = env(&dir);
    e.staged = true;
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let file = "specs/open/standalone-tasks/S50.md";
    let text = "---\nid: S50\ntitle: fifty\nresearch: rendering\n---\n";
    put(&root, file, text);
    let refused = |task: &str| run(&words(&[task, "standalone", "fix"]), &root, &e, "").stderr;
    let said = refused("S50");
    let at = format!("S50 is in the clone's {file} but not on {STAGING}");
    assert!(said.contains(&at), "{said}");
    let said = refused("S51");
    let none = "refused - specs/open/standalone-tasks has no task S51 (make task-add";
    assert!(said.contains(none), "{said}");
    // on staging alone: the block's line shows the file itself
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let id = "S50".to_owned();
    let lines = [(&id, String::new())];
    let said = super::super::unpromoted(&root, "standalone", "standalone-tasks", &lines);
    assert_eq!(
        said,
        format!(
            "S50's line is filed on staging, not yet in your tree: `git show {STAGING}:{file}`.\n"
        )
    );
}

// Catches a light task briefed by hand for a command no light tree can run yet: its wait ticked on `staging`, the tools' build without it.
#[test]
fn a_light_task_whose_wait_the_tools_build_lacks_is_refused_and_no_tree_taken() {
    let (dir, root) = world("brief-develop-light");
    // the machine's own build of the tools is of no commit here, so develop is asked
    let mut e = env(&dir);
    e.staged = true;
    let filed =
        format!("{TASKS}- [ ] T50 [kind: docs/tooling] the moves\n      research: rendering\n");
    task_files(&root.join("specs/open/features/9001-x"), &filed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "file-staged: T50 filed"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["checkout", "-q", "--detach"]);
    put(&root, "scripts/x.sh", "moved\n");
    git(&root, &["add", "scripts"]);
    git(&root, &["commit", "-qm", "S1522: one task moved"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &tip]);
    git(&root, &["checkout", "-q", "main"]);
    e.waits = "S1522".to_owned();
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    let wait = format!("builder-brief: refused - T50: it waits on S1522, whose hand-in {} changed the tools and is not in their shared build yet", &tip[..10]);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    assert!(said.stderr.starts_with(&wait), "{}", said.stderr);
    assert!(pool_of(&root).is_empty());
    // promoted, with no build's commit to read: not refused for it
    git(&root, &["update-ref", DEVELOP, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert!(!said.stderr.contains("S1630"), "{}", said.stderr);
}
