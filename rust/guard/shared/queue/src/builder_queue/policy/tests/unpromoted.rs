// A task whose line `develop` lacks is passed over, its wait named (on `staging`, filed or by a hand-in):
// its tree would be handed out at `develop`'s tip without its line. It is offered where its tree starts at `staging`'s tip
// (`[blocking]`, or naming what only `staging` holds), which holds the line.

use super::*;

use crate::testkit::git;

const FEATURE: &str = "specs/open/features/461-landing-lane";

// The clone's specs committed and `develop` there, then each task of `filings` filed in 461 in a commit of its subject, `staging`
// moved onto them.
fn tiers(clone: &Path, filings: &[(&str, &str)]) {
    git(clone, &["add", "-A"]);
    git(clone, &["commit", "-q", "-m", "the record"]);
    git(clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    for (subject, line) in filings {
        karo_os::testkit::tasks::add(&clone.join(FEATURE), line);
        git(clone, &["add", "-A"]);
        git(clone, &["commit", "-q", "-m", subject]);
    }
    git(clone, &["update-ref", "refs/heads/staging", "HEAD"]);
}

fn why_of(r: &Ranking, name: &str) -> Option<String> {
    r.passed
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.why.clone())
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_2026_12_05_case_a_task_whose_line_develop_lacks_is_passed_over_with_its_wait_named() {
    let (_dir, clone) = world("unpromoted", &format!("461 all{WORDS}\n"));
    answered(&clone);
    tiers(
        &clone,
        &[
            (
                "file-staged: the clone's 1234 filed",
                "- [ ] T90 [bugfix] filed onto staging",
            ),
            (
                "463 T033: step 10's tasks written",
                "- [ ] T91 written by a hand-in",
            ),
            (
                "file-staged: a blocking filing",
                "- [ ] T92 [blocking] staging is red",
            ),
        ],
    );
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    // develop holds T81 and T82, so they are offered; T92 starts at staging's tip, which holds its line
    for on in ["461 T81", "461 T82", "461 T92"] {
        assert!(offered.contains(&on.to_owned()), "{on}: {offered:?}");
    }
    for gone in ["461 T90", "461 T91"] {
        assert!(!offered.contains(&gone.to_owned()), "{gone}: {offered:?}");
    }
    let filed = git(&clone, &["rev-parse", "--short=10", "HEAD~2"]);
    let handed = git(&clone, &["rev-parse", "--short=10", "HEAD~1"]);
    assert_eq!(
        why_of(&r, "461 T90").as_deref(),
        Some(format!("its line is on staging, not yet on develop, where its tree would start - filed by {filed} (file-staged: the clone's 1234 filed); it waits for the correctness tier to promote staging (468 T186)").as_str())
    );
    assert_eq!(
        why_of(&r, "461 T91").as_deref(),
        Some(format!("its line is on staging, not yet on develop, where its tree would start - written by 463 T033's hand-in {handed}; it waits for the correctness tier to promote staging (468 T186)").as_str())
    );
    // promoted: offered
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let offered = names(&ranked(&clone, "").work);
    assert!(offered.contains(&"461 T90".to_owned()), "{offered:?}");
}

// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn with_no_develop_nothing_is_passed_over_for_its_line() {
    let (_dir, clone) = world("unpromoted-origin", &format!("461 all{WORDS}\n"));
    answered(&clone);
    tiers(
        &clone,
        &[(
            "file-staged: a filing",
            "- [ ] T90 [bugfix] filed onto staging",
        )],
    );
    // the handout refuses on its own, the ranking holds nothing back for it
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    assert!(names(&ranked(&clone, "").work).contains(&"461 T90".to_owned()));
}

// A lane repair is never held for its line: with a task line `develop` lacks beside it, the world's repair
// r1 is still offered, its entry the lane's own.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_lane_repair_is_never_passed_over_for_its_line() {
    let (_dir, clone) = world("unpromoted-repair", &format!("461 all{WORDS}\n"));
    tiers(
        &clone,
        &[(
            "file-staged: a filing",
            "- [ ] T90 [bugfix] filed onto staging",
        )],
    );
    let r = ranked(&clone, "");
    assert!(r
        .work
        .iter()
        .any(|w| w.work.source == Source::Repair("r1".to_owned())));
    assert!(why_of(&r, "461 T90").is_some());
}

// A task on neither branch waits first for its filing or hand-in to reach `staging`.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_wait_of_a_line_on_neither_branch_names_its_filing_first() {
    let (_dir, clone) = world("unpromoted-neither", "");
    answered(&clone);
    tiers(&clone, &[]);
    assert_eq!(
        crate::builder_queue::policy::unpromoted::wait(&clone, "461", "T99"),
        "its line is not yet on develop, where its tree would start, nor on staging - it waits for its filing or hand-in to reach staging, then for the correctness tier to promote staging (468 T186)"
    );
}

// Catches the wait of a task that is a file of its own saying nothing of the commit that filed it.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_wait_of_a_standalone_task_names_the_commit_that_filed_its_file() {
    let (_dir, clone) = world("unpromoted-standalone", "");
    answered(&clone);
    tiers(&clone, &[]);
    let file = clone.join("specs/open/standalone-tasks/S7.md");
    put(&file, "---\nid: S7\ntitle: seven\n---\n");
    git(&clone, &["add", "specs"]);
    git(&clone, &["commit", "-q", "-m", "S7 filed"]);
    let sha = git(&clone, &["rev-parse", "HEAD"]);
    put(&file, "---\nid: S7\ntitle: seven, edited\n---\n");
    git(&clone, &["commit", "-q", "-am", "a later edit"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let said = crate::builder_queue::policy::unpromoted::wait(&clone, "standalone", "S7");
    let by = format!(" - filed by {} (S7 filed);", &sha[..10]);
    assert!(said.contains(&by), "{said}");
}

// A task whose line names a make target `staging` holds and `develop` lacks is passed over with its wait,
// the hand-in's promotion; once `develop` holds it, it is offered as a fix. It must not be offered as `KIND=build-half`, a new
// mechanism, only because the clone's own Makefile lacks the target.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_task_naming_a_target_only_staging_holds_waits_for_its_promotion_then_is_a_fix() {
    let (_dir, clone) = world("unpromoted-target", &format!("461 all{WORDS}\n"));
    answered(&clone);
    tiers(
        &clone,
        &[(
            "file-staged: T90 filed",
            "- [ ] T90 [bugfix] make lane-eject refuses a batch not open",
        )],
    );
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    // the target stands in a file the Makefile includes (S1813): the commit that added it to that file is the one named
    put(&clone.join("Makefile"), "include $(MAKE_PARTS)x.mk\n");
    put(&clone.join("scripts/make/x.mk"), "other:\n");
    git(&clone, &["add", "Makefile", "scripts/make/x.mk"]);
    git(
        &clone,
        &["commit", "-q", "-m", "477 T145: the file it includes"],
    );
    put(&clone.join("scripts/make/x.mk"), "other:\nlane-eject:\n");
    git(&clone, &["add", "scripts/make/x.mk"]);
    git(&clone, &["commit", "-q", "-m", "477 T146: make lane-eject"]);
    let handed = git(&clone, &["rev-parse", "--short=10", "HEAD"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    // the clone's own Makefile lacks it, as the main checkout's does
    std::fs::remove_file(clone.join("Makefile")).unwrap();
    let r = ranked(&clone, "");
    assert!(
        !names(&r.work).contains(&"461 T90".to_owned()),
        "{:?}",
        names(&r.work)
    );
    assert_eq!(
        why_of(&r, "461 T90").as_deref(),
        Some(format!("its line names `make lane-eject`, on staging, not yet on develop, where its tree would start - handed in by 477 T146's hand-in {handed}; it waits for the correctness tier to promote staging (477 T155)").as_str())
    );
    // a target put on staging by a commit of no task's subject is named by it; a line naming that commit starts at staging's tip
    put(&clone.join("Makefile"), "lane-eject:\nfile-pages:\n");
    git(&clone, &["add", "Makefile"]);
    git(
        &clone,
        &["commit", "-q", "-m", "file-staged: the clone's Makefile"],
    );
    let put_by = git(&clone, &["rev-parse", "--short=10", "HEAD"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    std::fs::remove_file(clone.join("Makefile")).unwrap();
    let staged = crate::builder_queue::policy::unpromoted::Staged::read(&clone);
    let tasks = ["T90".to_owned()];
    let line = "- [ ] T90 make file-pages again".to_owned();
    assert_eq!(
        staged
            .first(&clone, "461", &tasks, &[(&tasks[0], line)])
            .map(|(_, w)| w),
        Some(format!("its line names `make file-pages`, on staging, not yet on develop, where its tree would start - put there by {put_by} (file-staged: the clone's Makefile); it waits for the correctness tier to promote staging (477 T155)"))
    );
    let named = format!("- [ ] T93 make file-pages again ({put_by})");
    karo_os::testkit::tasks::add(&clone.join(FEATURE), &named);
    git(&clone, &["add", FEATURE]);
    git(
        &clone,
        &[
            "commit",
            "-q",
            "-m",
            "file-staged: T93 filed",
            "--",
            FEATURE,
        ],
    );
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(
        staged.wait(&clone, "461", &["T93".to_owned()], &named),
        None
    );
    // promoted: offered, and as a fix
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let r = ranked(&clone, "");
    let offered = r.work.iter().find(|w| w.work.name() == "461 T90");
    assert_eq!(
        offered.map(|w| w.work.command.as_str()),
        Some("make builder-brief T=T90 F=461 KIND=fix")
    );
}

// A task filed onto `staging` alone and put first is offered at once: its tree starts at `staging`'s tip, which holds its line. One off
// the list still waits.
// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_prioritized_task_develop_lacks_is_offered_and_one_not_on_the_list_still_waits() {
    let (_dir, clone) = world("unpromoted-first", &format!("461 all{WORDS}\n"));
    answered(&clone);
    let filings = [
        ("file-staged: one", "- [ ] T90 [bugfix] filed onto staging"),
        ("file-staged: two", "- [ ] T91 [bugfix] filed onto staging"),
    ];
    tiers(&clone, &filings);
    let common = super::super::super::common_of(&clone);
    karo_lane::pool_hold::run::write_priority(&common, &["461 T90".to_owned()], "u").unwrap();
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    assert_eq!(offered.first().map(String::as_str), Some("461 T90"));
    assert!(!offered.contains(&"461 T91".to_owned()), "{offered:?}");
    assert!(why_of(&r, "461 T91").is_some_and(|w| w.contains("waits for the correctness tier")));
}

// A light task whose wait was ticked on `staging` alone is passed over although its line, naming that hand-in, starts its tree at
// `staging`'s tip: a tree that compiles nothing runs develop's build of the tools. Its promotion offers it.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_light_task_waiting_on_a_command_only_staging_holds_is_passed_over() {
    let (dir, clone) = world("unpromoted-light", &format!("461 all{WORDS}\n"));
    karo_text::env::set("KARO_TOOLS_DIR", dir.join("tools"));
    answered(&clone);
    tiers(
        &clone,
        &[(
            "file-staged: T90 filed",
            "- [ ] T90 [kind: docs/tooling] (waits: T09 lands) the moves, by 461 T09's command",
        )],
    );
    crate::builder_queue::light::record(&clone.join(".git"), 2);
    put(&clone.join("scripts/x.sh"), "moved\n");
    git(&clone, &["add", "scripts"]);
    git(&clone, &["commit", "-q", "-m", "461 T09: one task moved"]);
    let handed = git(&clone, &["rev-parse", "--short=10", "HEAD"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let r = ranked(&clone, "");
    assert!(!names(&r.work).contains(&"461 T90".to_owned()));
    let why = why_of(&r, "461 T90").unwrap();
    assert!(
        why.starts_with(&format!("it waits on 461 T09, whose hand-in {handed} ")),
        "{why}"
    );
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    assert!(names(&ranked(&clone, "").work).contains(&"461 T90".to_owned()));
}

// Catches a piece of the Makefile read wrong at a branch (cut short, or run into the next), and a rev or a piece that is not there read as
// anything but no target.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_targets_of_a_branch_are_those_of_its_pieces_and_a_missing_piece_leaves_none() {
    let clone = karo_os::testkit::memory_clone_at("unpromoted-pieces");
    put(
        &clone.join("Makefile"),
        "include $(MAKE_PARTS)a.mk\ninclude $(MAKE_PARTS)b.mk\n",
    );
    put(&clone.join("scripts/make/a.mk"), "one-\u{e9}:\nfirst:\n");
    put(&clone.join("scripts/make/b.mk"), "second:\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "split"]);
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    std::fs::remove_file(clone.join("scripts/make/b.mk")).unwrap();
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "a piece gone"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    std::fs::remove_file(clone.join("Makefile")).unwrap();
    let known = crate::builder_queue::policy::unpromoted::known(&clone);
    assert!(
        known.contains("first") && known.contains("second"),
        "{known:?}"
    );
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let known = crate::builder_queue::policy::unpromoted::known(&clone);
    assert!(known.is_empty(), "{known:?}");
}
