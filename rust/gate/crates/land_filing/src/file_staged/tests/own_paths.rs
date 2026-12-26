// A filing takes the coordinator's own paths - the named files, the plan sections and the reports - and leaves another agent's draft
// alone.

use super::*;

pub(crate) const SPEC_MD: &str = "specs/open/features/451-x/spec.md";
pub(super) const DRAFT: &str = "# a spec-amend's half-written draft\n";

// A clone whose `staging` and HEAD hold a feature's spec.md, which a dispatched agent has begun to rewrite in the clone.
pub(super) fn with_a_foreign_draft(tag: &str) -> World {
    let w = World::new(tag, STAGED);
    put(&w.root, SPEC_MD, &format!("{FAITHFUL_SPEC}- the spec\n"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the spec"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, SPEC_MD, DRAFT);
    w
}

pub(super) fn the_draft_stands(w: &World) {
    assert_eq!(
        std::fs::read_to_string(w.root.join(SPEC_MD)).unwrap(),
        DRAFT
    );
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {SPEC_MD}")
    );
}

// A filing commits only the coordinator's own paths (a feature's tasks.md and request.md, the reviewer notes, the review ledger) and those
// FILES names; any other uncommitted path is left as it stands, named in one notice - through a fast-forward, a replay and a replay that
// stops. A filing that took every tracked change would sweep up a half-written file of another agent at work in the same clone.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_commits_the_coordinator_s_own_paths_and_leaves_another_agent_s_draft_alone() {
    let w = with_a_foreign_draft("file-staged-foreign");
    with_task(&w.root, "T10");
    let said = file(&w.root, "451: T10 filed", &own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        task_file(HOME, "T10")
    );
    assert!(
        said.stdout.contains(&format!(
            "file-staged: left uncommitted, not the coordinator's (name it in FILES= to file it): {SPEC_MD}"
        )),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    // the draft alone: no MSG owed, nothing to file, the notice still said
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(said.stdout.contains(SPEC_MD), "{}", said.stdout);
    the_draft_stands(&w);
    // a tip a hand-in moved: replayed, the clone moved onto it by a checkout that carries the draft untouched
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    with_task(&w.root, "T11");
    let said = file(&w.root, "451: T11 filed", &own("T11"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    assert_eq!(w.rev("staging^"), handed);
    assert!(w.root.join("rust/handed.rs").exists());
    the_draft_stands(&w);
    // a replay no rule finishes stops: staging unmoved, the draft untouched (the replay's reset is the scratch tree's)
    let held = w.hand_in(&[("rust/lib.rs", "fn b() {}\n")]);
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    let said = file(
        &w.root,
        "the clone's code",
        &["rust/lib.rs".to_owned()],
        None,
    );
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("rust/lib.rs"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), held);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "the clone's code"
    );
    the_draft_stands(&w);
    // named in FILES, the draft is filed
    git(
        &w.root,
        &["merge", "-q", "--no-edit", "-X", "theirs", STAGING],
    );
    let said = file(&w.root, "346: the spec", &[SPEC_MD.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("left uncommitted"), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        SPEC_MD
    );
    assert!(git(&w.root, &["status", "--porcelain", "--untracked-files=no"]).is_empty());
}

// A standalone task's file is filed with no FILES, as a feature's task file is: its plan section, filled by the session, would else be left
// behind and named as another's.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_a_changed_standalone_task_s_file() {
    const TASK: &str = "specs/open/standalone-tasks/S5.md";
    let w = with_a_foreign_draft("file-staged-standalone");
    put(&w.root, TASK, "# S5\n");
    git(&w.root, &["add", TASK]);
    git(&w.root, &["commit", "-qm", "S5 filed", "--", TASK]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, TASK, "# S5\n\n- **Approach**: its cause\n");
    let said = file(&w.root, "S5: its approach", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        TASK
    );
    the_draft_stands(&w);
}

// A hand-in on `staging` changed the very file an agent is drafting in the clone: the filing is replayed aside and `staging` moved, but the
// clone's checkout of the tip would overwrite the draft. So the clone stays at its commit (whose replay `staging` holds), the draft
// untouched, and the reply says how to move it once the draft is committed.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_tip_that_changed_the_drafted_file_leaves_the_clone_at_its_commit_and_the_draft_alone() {
    let w = with_a_foreign_draft("file-staged-foreign-tip");
    let as_left = format!("{FAITHFUL_SPEC}- as a hand-in left it\n");
    w.hand_in(&[(SPEC_MD, &as_left)]);
    with_task(&w.root, "T10");
    let said = file(&w.root, "451: T10 filed", &own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    // the clone's checkout of the tip would overwrite the draft: left at its own commit, the checkout to run named
    assert!(
        said.stdout
            .contains("the clone not moved onto it, said below")
            && said
                .stdout
                .contains("file-staged: the clone left at its commit")
            && said.stdout.contains("checkout --detach refs/heads/staging"),
        "{}",
        said.stdout
    );
    // the file that holds it named, with the filing that takes it
    let filing = format!("the files that hold it: {SPEC_MD}; the session's own records, file them now, which moves it: make file-staged MSG=\"<subject>\" FILES=\"{SPEC_MD}\";");
    assert!(said.stdout.contains(&filing), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", STAGING]),
        "451: T10 filed"
    );
    assert_ne!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    // the filing leaves its standing scratch tree alone beside the world's own two
    let trees = git(&w.root, &["worktree", "list"]);
    let (standing, own): (Vec<_>, Vec<_>) = trees.lines().partition(|l| l.contains("l7r-filing-"));
    assert_eq!((standing.len(), own.len()), (1, 2), "{trees}");
}

// A path FILES names is named itself or by a directory above it, written with `./` or a trailing `/`; a sibling is not.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_named_path_is_the_path_or_under_a_named_directory() {
    let files = [
        "./specs/open/features/451-x/".to_owned(),
        "rust/lib.rs".to_owned(),
    ];
    assert!(super::super::named(
        "specs/open/features/451-x/spec.md",
        &files
    ));
    assert!(super::super::named("rust/lib.rs", &files));
    assert!(!super::super::named(
        "specs/open/features/451-xy/spec.md",
        &files
    ));
    assert!(!super::super::named("rust/lib.rs.bak", &files));
}

pub(super) const PLAN_MD: &str = "specs/open/features/451-x/plan.md";
const PLAN: &str = "# Plan\n\n### T9 (nine)\n\nthe nine\n\n## T20 - the close\n\nclosing\n";

// `PLAN` with `section` put where `make task-add` puts it: before the feature's close heading.
fn with_section(plan: &str, section: &str) -> String {
    plan.replacen(
        "## T20 - the close",
        &format!("{}\n\n## T20 - the close", section.trim_end_matches('\n')),
        1,
    )
}

// A plan.md whose only change is the sections headed by the ids the clone's tasks.md adds - the template's or a `SECTION=` file's, with its
// subheadings - is filed with them, so that a filing of a task needs no second one for the section `make task-add` wrote; a plan.md with
// any other change is left, named.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_the_plan_sections_task_add_wrote_and_leaves_any_other_plan_change() {
    let w = with_a_foreign_draft("file-staged-task-add-section");
    put(&w.root, PLAN_MD, PLAN);
    git(&w.root, &["add", PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let both = format!("{PLAN_MD}\n{TASKS_MD}");
    // the template's section, as task-add writes it: filed with the box
    let stub = l7r_gate_plan::plan::template::stubs("T10")[1].clone();
    put(&w.root, TASKS_MD, &list("- [ ] T10 filed\n"));
    put(&w.root, PLAN_MD, &with_section(PLAN, &stub));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        both
    );
    assert!(!said.stdout.contains(PLAN_MD), "{}", said.stdout);
    the_draft_stands(&w);
    // a SECTION= file's own form, a subheading in it, filed too
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    put(
        &w.root,
        TASKS_MD,
        &tasks.replace("- [ ] T10 filed\n", "- [ ] T10 filed\n- [ ] T11 filed\n"),
    );
    put(
        &w.root,
        PLAN_MD,
        &with_section(
            &plan,
            "### T11 (a section file)\n\nbody\n\n#### its table\n\nrows\n",
        ),
    );
    let said = file(&w.root, "451: T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        both
    );
    the_draft_stands(&w);
    // a section and another change of plan.md: the box filed, the plan left and named
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    put(
        &w.root,
        TASKS_MD,
        &tasks.replace("- [ ] T11 filed\n", "- [ ] T11 filed\n- [ ] T12 filed\n"),
    );
    let edited = with_section(&plan, "### T12 (x)\n\ny\n").replace("the nine", "the nine, edited");
    put(&w.root, PLAN_MD, &edited);
    let said = file(&w.root, "451: T12 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        TASKS_MD
    );
    let left = said
        .stdout
        .lines()
        .find(|l| l.starts_with("file-staged: left uncommitted"))
        .unwrap_or_default();
    assert!(
        left.contains(PLAN_MD) && left.contains(SPEC_MD),
        "{}",
        said.stdout
    );
    // a section under an id the clone's tasks.md does not add (T9's, already filed) is no task-add's: left, named
    put(
        &w.root,
        PLAN_MD,
        &with_section(&plan, "### T9 Approach (more)\n\nz\n"),
    );
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(PLAN_MD), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {PLAN_MD}\n M {SPEC_MD}")
    );
}

const REPORT_MD: &str = "specs/open/features/451-x/report.md";

// A feature's report.md and every file under its report/ - new, changed or removed - are the session's own; a sibling (`report.md.bak`,
// `reports/`) and another agent's draft are not. `make feature-report F= WRITE=1` writes the parts as new files, which a list of tracked
// changes never names, so a filing without them would leave report.md's links broken.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_a_feature_s_report_and_its_parts_new_changed_or_removed() {
    let w = with_a_foreign_draft("file-staged-report-parts");
    with_task(&w.root, "T10");
    put(&w.root, REPORT_MD, "# report\n[a](report/a-1.md)\n");
    put(
        &w.root,
        "specs/open/features/451-x/report/a-1.md",
        "# a, part 1\n",
    );
    put(
        &w.root,
        "specs/open/features/451-x/report/a-2.md",
        "# a, part 2\n",
    );
    put(
        &w.root,
        "specs/open/features/451-x/reports/stray.md",
        "a stray\n",
    );
    put(
        &w.root,
        "specs/open/features/451-x/report.md.bak",
        "a stray\n",
    );
    let said = file(&w.root, "451: T10 filed, its report", &own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        format!("{REPORT_MD}\nspecs/open/features/451-x/report/a-1.md\nspecs/open/features/451-x/report/a-2.md\n{}", task_file(HOME, "T10"))
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    assert!(w
        .root
        .join("specs/open/features/451-x/reports/stray.md")
        .is_file());
    // a rewrite: report.md changed, a part changed, one removed - all filed, nothing else owed a MSG
    put(&w.root, REPORT_MD, "# report, again\n");
    put(
        &w.root,
        "specs/open/features/451-x/report/a-1.md",
        "# a, part 1 again\n",
    );
    std::fs::remove_file(w.root.join("specs/open/features/451-x/report/a-2.md")).unwrap();
    let said = file(&w.root, "451: the report again", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        format!("{REPORT_MD}\nspecs/open/features/451-x/report/a-1.md\nspecs/open/features/451-x/report/a-2.md")
    );
    the_draft_stands(&w);
}

// A report path is a feature's report.md or a file under its report/; nothing beside them.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_report_path_is_a_feature_s_report_or_under_its_report_directory() {
    for rel in [
        "specs/open/features/451-x/report.md",
        "specs/open/features/451-x/report/a-1.md",
    ] {
        assert!(super::super::report_path(rel), "{rel}");
    }
    for rel in [
        "specs/open/features/451-x/report.md.bak",
        "specs/open/features/451-x/reports/a.md",
        "specs/open/features/451-x/report",
        "report.md",
        "dev/451-x/report.md",
        "specs/open/features/451-x/archive/report.md",
    ] {
        assert!(!super::super::report_path(rel), "{rel}");
    }
}
