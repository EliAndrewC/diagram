// AT `staged` THE BRIEF READS `staging` (464 T61, T144; the GM 2026-11-30: "it sounds like we need a process change if it's possible
// to go 40 minutes with a task not being able to be worked because the develop branch is red!"): a tree starts at `develop`, but a
// task's line is read where the coordinator files it, `staging`, so a filing is briefable at once - `develop` red or not yet
// promoted. A task the clone holds that `staging` does not is refused as not yet filed, naming `make file-staged`.

use l7r_gate_core::ci::fixtures::{git, put};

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
    put(&root, "specs/9001-x/tasks.md", &filed);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stdout
    );
    assert!(said.stderr.contains("builder-brief: refused - T50 is in the clone's specs/9001-x/tasks.md but not on refs/heads/staging"), "{}", said.stderr);
    assert!(
        said.stderr.contains("make file-staged MSG=\"<subject>\""),
        "{}",
        said.stderr
    );
    // a task in neither is the plain refusal
    let said = run(&words(&["T51", "9001", "fix"]), &root, &e, "");
    assert!(
        said.stderr
            .contains("specs/9001-x/tasks.md has no task T51 (make task-add"),
        "{}",
        said.stderr
    );
    assert!(pool_of(&root).is_empty());
    // filed and promoted: both hold it, and it is briefed with no line saying where to read it
    git(&root, &["commit", "-qam", "T50 filed"]);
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

// 464 T144, red first: on 2026-11-30 briefs waited ~40 min (10:40Z-11:20Z) while `develop` was red on a fixture 464 T124 broke, every
// filing held on `staging` until the correctness tier promoted it. A filing made while `develop` stands red (unmoved) is briefed
// from `staging` at once, the tree still at `develop`, and the block says where the builder reads the line its tree lacks.
#[test]
fn a_filing_made_while_develop_is_red_is_briefed_from_staging_at_once() {
    let (dir, root) = world("brief-develop-red");
    let mut e = env(&dir);
    e.staged = true;
    // develop held at the fixture's commit, as a red snapshot leaves it
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 filed while develop is red\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("git show refs/heads/staging:specs/9001-x/tasks.md"),
        "{}",
        said.stdout
    );
    assert_eq!(pool_of(&root).len(), 1);
}

// 468 T49: a `[blocking]` filing's tree starts at `staging`'s tip, which holds its line, so the block does not send its builder to
// `git show` it.
#[test]
fn a_blocking_filing_is_briefed_at_staging_s_tip_with_no_line_saying_where_to_read_it() {
    let (dir, root) = world("brief-develop-blocking");
    let mut e = env(&dir);
    e.staged = true;
    e.develop = true;
    // the land doors: none asked of a staging start whose clone HEAD staging holds
    let doors = dir.join("land-doors");
    l7r_gate_core::write_executable(&doors, "#!/bin/sh\nexit 2\n");
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 [blocking] staging is red\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "T50 filed"]);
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

// 468 T186, red first: on 2026-12-05 12:40Z 468 T184 and 463 T163, filed onto `staging` and not yet on `develop`, were briefed into
// trees at `develop`'s tip lacking their lines and released by hand. At start-base `develop` such a brief is refused before any
// tree is taken, its wait named as `make builder-next` names it; the tree held for none.
#[test]
fn at_start_base_develop_a_task_whose_line_develop_lacks_is_refused_with_its_wait() {
    let (dir, root) = world("brief-develop-unpromoted");
    let mut e = env(&dir);
    e.staged = true;
    e.develop = true;
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 filed onto staging\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "file-staged: T50 filed"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stderr
    );
    let wait = format!("builder-brief: refused - T50: its line is on staging, not yet on develop, where its tree would start - filed by {} (file-staged: T50 filed); it waits for the correctness tier to promote staging (468 T186). At start-base develop", &tip[..10]);
    assert!(said.stderr.contains(&wait), "{}", said.stderr);
    assert!(pool_of(&root).is_empty());
}

// 468 T186: at start-base `develop` a task whose line `develop` holds is briefed, and with no `develop` at all nothing is refused
// for its line (the handout refuses that on its own).
#[test]
fn at_start_base_develop_a_task_develop_holds_is_briefed_and_no_develop_refuses_nothing_for_its_line(
) {
    let (dir, root) = world("brief-develop-holds");
    let mut e = env(&dir);
    e.staged = true;
    e.develop = true;
    let filed = format!("{TASKS}- [ ] T50 filed and promoted\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "file-staged: T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // no develop: no refusal for the line, whatever the handout then says
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert!(!said.stderr.contains("468 T186"), "{}", said.stderr);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert!(!said.stderr.contains("468 T186"), "{}", said.stderr);
}

// 477 T155, red first: on 2026-12-07 477 T152 (naming `make lane-eject`, 477 T146's hand-in 2dc7efc7d3 on `staging`) and T154
// (naming `make file-pages`, 477 T147's, by then on `develop`) were refused as a new mechanism, TWO builders, for the clone's
// Makefile lacking each. A target `develop` already holds is no new mechanism, and one `staging` holds and `develop` lacks is no
// new mechanism either: at start-base `develop` the brief is refused with its wait - the hand-in's promotion - and no tree taken.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_target_handed_in_onto_staging_waits_for_its_promotion_and_one_on_develop_is_a_fix() {
    let (dir, root) = world("brief-develop-target");
    let mut e = env(&dir);
    e.staged = true;
    e.develop = true;
    let filed =
        format!("{TASKS}- [ ] T50 make lane-eject's refusal reworded\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "file-staged: T50 filed"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    // the hand-in on staging alone: the clone (the tree on main) lacks it, as the coordinator's tree did
    git(&root, &["checkout", "-q", "--detach"]);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap();
    put(&root, "Makefile", &format!("{makefile}lane-eject:\n"));
    git(&root, &["commit", "-qam", "477 T146: make lane-eject"]);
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
    let wait = format!("builder-brief: refused - T50: its line names `make lane-eject`, on staging, not yet on develop, where its tree would start - handed in by 477 T146's hand-in {}; it waits for the correctness tier to promote staging (477 T155). At start-base develop", &tip[..10]);
    assert!(said.stderr.contains(&wait), "{}", said.stderr);
    assert!(pool_of(&root).is_empty());
    // promoted: develop holds it, the clone's Makefile still not - no new mechanism, no wait
    git(&root, &["update-ref", DEVELOP, &tip]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    for not in ["new mechanism", "477 T155"] {
        assert!(!said.stderr.contains(not), "{not}: {}", said.stderr);
    }
}

// 477 T155: T152's own case - a line naming the hand-in's commit, which `staging` holds and `develop` lacks, starts at `staging`'s
// tip (468 T49), which holds the target: briefed as a fix, neither a new mechanism nor a wait.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_target_whose_hand_in_the_line_names_is_briefed_at_staging_as_a_fix() {
    let (dir, root) = world("brief-develop-target-named");
    let mut e = env(&dir);
    e.staged = true;
    e.develop = true;
    let doors = dir.join("land-doors");
    l7r_gate_core::write_executable(&doors, "#!/bin/sh\nexit 2\n");
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["checkout", "-q", "--detach"]);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap();
    put(&root, "Makefile", &format!("{makefile}lane-eject:\n"));
    git(&root, &["commit", "-qam", "477 T146: make lane-eject"]);
    let built = git(&root, &["rev-parse", "HEAD"]);
    let filed = format!(
        "{TASKS}- [ ] T50 make lane-eject's refusal reworded ({})\n      research: rendering\n",
        &built[..10]
    );
    put(&root, "specs/9001-x/tasks.md", &filed);
    git(&root, &["commit", "-qam", "file-staged: T50 filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["checkout", "-q", "main"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stderr.contains("new mechanism"), "{}", said.stderr);
}

// A task `develop` lacks, its feature on no `staging` (none here): the block's line names where today's layout puts it, the
// feature's place read in the clone.
#[test]
fn an_unpromoted_task_s_line_names_the_clone_s_place_where_staging_holds_no_feature() {
    let (_dir, root) = world("brief-unpromoted-no-staging");
    let id = "T50".to_owned();
    let lines = [(&id, String::new())];
    let said = super::super::unpromoted(&root, "9001", "9001-x", &lines);
    assert_eq!(
        said,
        "T50's line is filed on staging, not yet in your tree: `git show refs/heads/staging:specs/9001-x/tasks.md`.\n"
    );
}
