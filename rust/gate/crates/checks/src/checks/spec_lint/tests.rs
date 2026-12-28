// The checks of a spec, each case written by breaking its rule.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use super::super::scratch;
use super::super::tests::git;
use super::{
    at_base, bare, check_approval, check_archive_parts, check_duplicate_tasks, check_figures,
    check_orphans, check_stale_tasks, checks_one_to_four, cli, defined, introduced, lint, read,
    touched_spec_dirs, wrong_rows, Row, CHECK6_MARK, GOOD, ID, POINTER, TASK,
};

thread_local! {
    // held to the thread's end, so a feature outside any repository is answered as such with no `git` started
    static OUTSIDE: l7r_os::tempdir::TempDir = l7r_os::testkit::git::elsewhere();
}

fn feature(
    spec: &str,
    tasks: Option<&str>,
    research: Option<&str>,
) -> (l7r_os::tempdir::TempDir, PathBuf) {
    OUTSIDE.with(|_| ());
    let root = scratch("spec-lint-test");
    let dir = root.join("specs/open/features/999-a-feature");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("spec.md"), spec).unwrap();
    if let Some(text) = tasks {
        task_files(&dir, text);
    }
    if let Some(text) = research {
        std::fs::write(dir.join("research.md"), text).unwrap();
    }
    (root, dir)
}

fn found(spec: &str, research: Option<&str>) -> Vec<String> {
    let (_dir, dir) = feature(spec, Some(TASK), research);
    checks_one_to_four(&dir)
}

// Each file with its text, as the lint hands them to check 7.
fn texts(files: &[PathBuf]) -> Vec<(PathBuf, String)> {
    files.iter().map(|f| (f.clone(), read(f))).collect()
}

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

fn put(root: &Path, rel: &str, text: &str) {
    std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
    std::fs::write(root.join(rel), text).unwrap();
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.form_at_push.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn check_6_a_new_feature_without_the_approval_line_and_never_before_377() {
    let (_dir, dir) = feature(GOOD, None, None);
    let bad = check_approval(&dir);
    assert!(
        bad[0].contains(CHECK6_MARK)
            && bad[0].contains("has none")
            && bad[0].contains("**Approved**: the GM")
    );
    std::fs::write(
        dir.join("spec.md"),
        format!("{GOOD}\n**Approved**: the GM, 2026-10-10, \"Yes\"\n"),
    )
    .unwrap();
    assert!(check_approval(&dir)[0].contains("fewer than three words"));
    std::fs::write(
        dir.join("spec.md"),
        format!("{GOOD}\n**Approved**: the GM, 2026-10-10, \"please file it then\"\n"),
    )
    .unwrap();
    assert_eq!(check_approval(&dir), Vec::<String>::new());
    let old_dir = scratch("old");
    let old = old_dir.join("376-older");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("spec.md"), GOOD).unwrap();
    assert_eq!(check_approval(&old), Vec::<String>::new());
    let name_dir = scratch("name");
    let unnumbered = name_dir.join("a-feature");
    std::fs::create_dir_all(&unnumbered).unwrap();
    std::fs::write(unnumbered.join("spec.md"), GOOD).unwrap();
    assert_eq!(check_approval(&unnumbered), Vec::<String>::new());
}

#[test]
fn the_correct_form_is_quiet() {
    assert_eq!(found(GOOD, None), Vec::<String>::new());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_pointed.
#[test]
fn check_1_a_figure_with_no_pointer_a_count_and_the_narrating_sections() {
    let line = "It ran for 91 min, measured in `research.md` R1.";
    assert!(found(&GOOD.replace(line, "It ran for 91 min."), None)[0].contains("no pointer"));
    assert_eq!(
        found(
            &GOOD.replace(line, "Twenty rounds of review, and 8 of them mechanical."),
            None
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        found(
            &GOOD.replace(
                "Round 1 said 6.7 m and we withdrew it.",
                "Round 1 said 6.7 m, 22 ft and 91 min, all withdrawn."
            ),
            None
        ),
        Vec::<String>::new()
    );
    assert!(POINTER
        .is_match("near 1-2 s (`research/estimate-exercise.md`)")
        .unwrap());
    assert!(!POINTER.is_match("near 1-2 s, by the estimate").unwrap());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
#[test]
fn check_2_still_standing_narrated_and_too_short() {
    assert!(found(
        &GOOD.replace(
            "**FR-001** A thing.",
            "**FR-001** Keep the 22 ft clearance."
        ),
        Some("WITHDRAWN: the 22 ft clearance\n")
    )[0]
    .contains("withdrawn text still standing"));
    assert_eq!(
        found(GOOD, Some("WITHDRAWN: the 22 ft figure out\n")),
        Vec::<String>::new()
    );
    assert!(found(GOOD, Some("WITHDRAWN: 22 ft\n"))[0].contains("twelve characters"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
#[test]
fn check_2_reaches_the_whole_tree_and_leaves_a_verbatim_record_alone() {
    let (root, dir) = feature(GOOD, Some(TASK), Some("WITHDRAWN: the 22 ft clearance\n"));
    for (rel, body) in [
        (
            "specs/open/features/998-elsewhere/spec.md",
            "## Summary\n\nthe 22 ft clearance\n",
        ),
        ("docs/outside.md", "the 22 ft clearance\n"),
        ("CLAUDE.md", "a rule resting on the 22 ft clearance\n"),
        (
            "scripts/tool.py",
            "\"\"\"Keeps the 22 ft clearance.\"\"\"\n",
        ),
        ("Makefile", "\t: \"the 22 ft clearance\"\n"),
        ("tests/hooks/fixtures/corpus.json", "the 22 ft clearance\n"),
        // every log the tools write, whatever its name
        (
            ".tooling/logs/review-ledger/2026-12.md",
            "| the 22 ft clearance |\n",
        ),
        (".tooling/logs/guard-messages.tsv", "the 22 ft clearance\n"),
        // no log: a file beside the logs' folder, and a folder whose name only begins like it
        (".tooling/affects.json", "\"the 22 ft clearance\"\n"),
        (".tooling/logs-old/a.md", "the 22 ft clearance\n"),
        ("a.png", "the 22 ft clearance\n"),
        (".clones/x/y.md", "the 22 ft clearance\n"),
        (".worktrees/b1/y.md", "the 22 ft clearance\n"),
        ("bin.dat", "\0 the 22 ft clearance\n"),
    ] {
        put(&root, rel, body);
    }
    let got = checks_one_to_four(&dir);
    for place in [
        "998-elsewhere",
        "outside.md",
        "CLAUDE.md",
        "tool.py",
        "Makefile",
        // a directory named `.clones` is walked as any other
        ".clones/x/y.md",
        ".tooling/affects.json",
        ".tooling/logs-old/a.md",
    ] {
        assert!(got.iter().any(|x| x.contains(place)), "{place}: {got:?}");
    }
    assert_eq!(got.len(), 8, "{got:?}");
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
#[test]
fn check_2_reads_the_tracked_tree_when_it_is_a_repository_and_only_a_marker_that_opens_a_line() {
    let (root, dir) = feature(GOOD, Some(TASK), Some("A `research.md` may mark text WITHDRAWN: <text> like this.\n- WITHDRAWN: a figure of ours here\n"));
    put(
        &root,
        "docs/outside.md",
        "<text> like this.\na figure of ours here\n",
    );
    git(&root, &["init", "-q"]);
    let got = checks_one_to_four(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("outside.md:2:")
            && got[0].contains("research.md:2 marks 'a figure of ours here'")
    );
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
#[test]
fn a_narrating_section_runs_to_the_next_heading_of_its_level() {
    let spec = "## Review history\n\n### Round 1\n\nthe withdrawn phrase here\n\n## Summary\n\nthe withdrawn phrase here\n";
    let (root, dir) = feature(spec, None, Some("WITHDRAWN: the withdrawn phrase here\n"));
    let got = lint(&dir, &root);
    let standing: Vec<&String> = got
        .iter()
        .filter(|x| x.contains("still standing"))
        .collect();
    assert_eq!(standing.len(), 1);
    assert!(standing[0].contains("spec.md:9:"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn check_3_orphans_ranges_letters_and_a_criterion_naming_nothing() {
    assert!(
        found(&GOOD.replace("(FR-001, FR-001a)", "(FR-001)"), None)[0]
            .contains("FR-001a is named by no success criterion")
    );
    assert_eq!(
        found(&GOOD.replace("(FR-001, FR-001a)", "(FR-001-FR-002)"), None),
        Vec::<String>::new()
    );
    let ids: Vec<(String, String)> = ID
        .captures_iter("see FR-001a and SC-002")
        .map_while(Result::ok)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect();
    assert_eq!(
        ids,
        [
            ("FR".to_owned(), "001a".to_owned()),
            ("SC".to_owned(), "002".to_owned())
        ]
    );
    assert!(found(
        &GOOD.replace(
            "**SC-002** (spec-wide) The gate is green.",
            "**SC-002** The gate is green."
        ),
        None
    )[0]
    .contains("names no FR"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn a_criterion_under_a_sub_heading_counts() {
    let spec = "## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n### Measurable outcomes\n\n**SC-001** (FR-001) It holds.\n";
    let (_dir, dir) = feature(spec, Some(TASK), None);
    let spec = dir.join("spec.md");
    assert_eq!(check_orphans(&texts(&[spec])), Vec::<String>::new());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.task_ids_defined.
#[test]
fn check_4_a_task_citing_a_lost_id_and_another_feature_s_requirement() {
    let (_dir, dir) = feature("## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n", Some("- [ ] T01 carried by the claims gate (385 FR-013) and feature 385's FR-014, F385 FR-015 (FR-001)\n- [ ] T02 bare (FR-013)\n"), None);
    let spec = dir.join("spec.md");
    let stale = |id: &str| {
        let task = dir.join(format!("tasks/F999.{id}.md"));
        check_stale_tasks(&spec, &defined(&read(&spec)), &task, &read(&task))
    };
    assert_eq!(stale("T01"), Vec::<String>::new());
    let got = stale("T02");
    assert_eq!(got.len(), 1);
    assert!(got[0].contains(":3: cites FR-013") && got[0].contains("spec.md does not define"));
}

// A line and a task's own file of one id are two tasks to every reader, the file open or closed: 528's T92 stood so and no check named it.
// Asserts SPEC_WORKING_FILES_WHOLE.task_id_on_one_line.
#[test]
fn check_7_a_line_and_a_task_s_own_file_of_one_id() {
    let line = "- [ ] T92 a figure\n      research: rendering\n";
    let (_dir, dir) = feature(GOOD, None, None);
    std::fs::write(dir.join("tasks.md"), line).unwrap();
    let named = || -> Vec<String> {
        let found = lint(&dir, &dir).into_iter();
        found.filter(|b| b.contains(" is taken (")).collect()
    };
    let feature = dir.file_name().unwrap().to_string_lossy().into_owned();
    let number = feature.split('-').next().unwrap();
    let text = |id: &str| format!("---\nid: F{number}.{id}\ntitle: a page\n---\n\nWhy.\n");
    std::fs::create_dir_all(dir.join("tasks/closed")).unwrap();
    std::fs::write(dir.join(format!("tasks/F{number}.T93.md")), text("T93")).unwrap();
    assert_eq!(named(), Vec::<String>::new());
    for at in ["tasks", "tasks/closed"] {
        let file = dir.join(at).join(format!("F{number}.T92.md"));
        std::fs::write(&file, text("T92")).unwrap();
        let said = named();
        assert_eq!(said.len(), 1);
        let says =
            format!("{at}/F{number}.T92.md:1: task id T92 is taken (tasks.md:1) -file a task");
        assert!(said[0].contains(&says));
        std::fs::remove_file(&file).unwrap();
    }
}

// Asserts SPEC_WORKING_FILES_WHOLE.task_id_on_one_line.
#[test]
fn check_7_a_task_id_taken_twice() {
    let (_dir, dir) = feature(GOOD, None, None);
    std::fs::write(
        dir.join("tasks.md"),
        "- [ ] T93 a figure\n      research: rendering\n- [x] T94 a page\n- [ ] T93 a carry\n",
    )
    .unwrap();
    let got = check_duplicate_tasks(&texts(&[dir.join("tasks.md")]));
    assert!(
        got[0].contains(":4: task id T93 is taken (line 1)") && got[0].contains("make task-add")
    );
    // an id archived in tasks-done.md and filed again is taken too, each file named
    std::fs::write(dir.join("tasks-done.md"), "# h\n\n- [x] T94 a page\n").unwrap();
    let both = check_duplicate_tasks(&texts(&[dir.join("tasks.md"), dir.join("tasks-done.md")]));
    assert!(both[1].contains("tasks-done.md:3: task id T94 is taken (tasks.md:3)"));
    // the lint reads both: a stale citation in the archive is named there
    std::fs::write(dir.join("tasks-done.md"), "- [x] T95 cites FR-404\n").unwrap();
    assert!(lint(&dir, &dir)
        .iter()
        .any(|b| b.contains("tasks-done.md:1: cites FR-404")));
    // split into parts, each part is linted as tasks-done.md is, and an id filed again is taken there too
    l7r_records::features::archive::fold(&dir, true).unwrap();
    std::fs::write(
        dir.join("tasks.md"),
        "- [ ] T93 a figure\n      research: rendering\n- [ ] T95 again\n",
    )
    .unwrap();
    let split = lint(&dir, &dir);
    let part = "archive/tasks-done/001-T95-T95.md:3: ";
    assert!(split
        .iter()
        .any(|b| b.contains(&format!("{part}cites FR-404"))));
    assert!(split
        .iter()
        .any(|b| b.contains(&format!("{part}task id T95 is taken"))));
    std::fs::remove_dir_all(dir.join("archive")).unwrap();
    std::fs::write(
        dir.join("tasks.md"),
        "- [ ] T93 a figure\n- [ ] T93a its half\n",
    )
    .unwrap();
    assert_eq!(
        check_duplicate_tasks(&texts(&[dir.join("tasks.md")])),
        Vec::<String>::new()
    );
    // T076 and T76 are one id
    std::fs::write(
        dir.join("tasks.md"),
        "- [x] T076 a unit\n- [ ] T76 a follow-up\n",
    )
    .unwrap();
    let widths = check_duplicate_tasks(&texts(&[dir.join("tasks.md")]));
    assert_eq!(widths.len(), 1);
    assert!(widths[0].contains(":2: task id T76 is taken (line 1, as T076)"));
    // the same box twice is a carry's copy, not a second filing: named so, and no `make task-add` advised
    let boxed = "- [ ] T27 claims: two decisions\n      research: rendering\n";
    std::fs::write(
        dir.join("tasks.md"),
        format!("{boxed}- [ ] T25 a page\n{boxed}"),
    )
    .unwrap();
    let laid = check_duplicate_tasks(&texts(&[dir.join("tasks.md")]));
    assert!(laid[0].contains(":4: task id T27 is taken (line 1) - the same box twice: a carry (a pick or merge) laid it again"), "{laid:?}");
    assert!(!laid[0].contains("task-add"), "{laid:?}");
}

// An open task line whose `(waits:` clause no tool can read is named, a clause that ends the line among them. A ticked line is not, nor
// a clause a line only quotes inside its prose.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn check_10_an_open_line_s_waits_clause_no_tool_can_read() {
    let tasks = "- [ ] T01 (waits: T02, T03-T04 land) read\n- [ ] T02 [perf] (waits: T01 soon) unread\n- [x] T03 (waits: T01 soon) ticked\n- [ ] T04 quotes (waits: T01 soon) in its words\n- [ ] T05 ends on one (waits: T01 soon)\n- [ ] T06 ends on a read one (waits: T01 lands)\n";
    let (_dir, dir) = feature(GOOD, Some(tasks), None);
    let bad: Vec<String> = lint(&dir, &dir)
        .into_iter()
        .filter(|b| b.contains("(waits:"))
        .collect();
    assert_eq!(bad.len(), 2, "{bad:?}");
    let trailing = bad[1].contains("tasks/F999.T05.md:1: T05's `(waits: T01 soon)`");
    assert!(trailing, "{bad:?}");
    for said in [
        "tasks/F999.T02.md:1: T02's `(waits: T01 soon)`",
        "(waits: T1, T3-T5 land)",
    ] {
        assert!(bad[0].contains(said), "{said}: {bad:?}");
    }
}

// Catches a task that is a file of its own never asked for a requirement its spec lacks, nor for a wait no tool reads.
// Asserts SPEC_LINTED_BEFORE_REVIEW.task_ids_defined, POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn checks_4_and_10_read_a_task_s_own_file() {
    let (_dir, dir) = feature(GOOD, Some(TASK), None);
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    let text =
        "---\nid: F999.T92\ntitle: (waits: T01 soon) a page\ntype: Lane\n---\n\nIt meets FR-977.\n";
    std::fs::write(dir.join("tasks/F999.T92.md"), text).unwrap();
    let bad = lint(&dir, &dir);
    let says = |said: &str| bad.iter().any(|b| b.contains(said));
    let cited = says("tasks/F999.T92.md:7: cites FR-977, which spec.md does not define");
    let waits = says("tasks/F999.T92.md:1: T92's `(waits: T01 soon)` is read by no tool");
    assert!(cited && waits, "{bad:?}");
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn a_freshly_claimed_spec_and_an_empty_directory_pass() {
    let (root, dir) = feature("# Feature 999\n\n## Summary\n\nIt ran for 91 min.\n\n## Functional requirements\n\n**FR-001** A thing.\n", None, None);
    assert_eq!(checks_one_to_four(&dir), Vec::<String>::new());
    let empty = root.join("specs/open/features/241-just-claimed");
    std::fs::create_dir_all(&empty).unwrap();
    assert_eq!(lint(&empty, &root), Vec::<String>::new());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn a_sound_spec_passes_checks_1_and_3_and_one_requirement_unmatched_does_not() {
    let own = Path::new("specs/open/features/999-a-feature/spec.md");
    assert_eq!(check_figures(own, GOOD, false), Vec::<String>::new());
    let one = |text: &str| check_orphans(&[(own.to_owned(), text.to_owned())]);
    assert_eq!(one(GOOD), Vec::<String>::new());
    let unmatched = GOOD.replace("(FR-001, FR-001a)", "(FR-001)");
    assert_eq!(one(&unmatched).len(), 1);
}

#[test]
fn a_self_test_row_with_the_wrong_verdict_is_named() {
    let rows: [Row; 2] = [
        ("", "", "", TASK, "a finding that is not there"),
        ("", "", "", "", ""),
    ];
    assert_eq!(wrong_rows(&rows), [0]);
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn the_multiset_of_what_a_push_introduced() {
    let list = |x: &[&str]| owned(x);
    assert_eq!(
        introduced(
            list(&["a.md:3: FR-002 is named by no success criterion"]),
            &list(&["a.md:9: FR-002 is named by no success criterion"])
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        introduced(
            list(&["a.md:3: x at r.md:4 marks y", "a.md:5: new"]),
            &list(&["a.md:1: x at r.md:7 marks y"])
        ),
        ["a.md:5: new"]
    );
    assert_eq!(
        introduced(
            list(&["a.md:3: same", "a.md:4: same"]),
            &list(&["a.md:1: same"])
        ),
        ["a.md:4: same"]
    );
    assert_eq!(bare("a.md:3: same"), "same");
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn a_landed_spec_is_judged_on_what_the_push_introduces() {
    let root = scratch("landed");
    let dir = root.join("specs/open/features/200-landed");
    task_files(
        &root.join("specs/open/features/200-landed"),
        "- [x] T01 do the thing (FR-001)\n",
    );
    put(&root, "specs/open/features/200-landed/spec.md", "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n\n**FR-002** Old, named by nothing.\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let base = "origin/main";
    let before = at_base(&root, base, &dir).unwrap();
    assert_eq!(
        introduced(checks_one_to_four(&dir), &before),
        Vec::<String>::new()
    );
    assert_eq!(
        at_base(&root, base, &root.join("specs/open/features/999-new")),
        None
    );
    std::fs::write(
        dir.join("spec.md"),
        std::fs::read_to_string(dir.join("spec.md")).unwrap()
            + "\n**FR-003** New, named by nothing.\n",
    )
    .unwrap();
    assert!(introduced(checks_one_to_four(&dir), &before)[0].contains("FR-003"));
    assert_eq!(
        touched_spec_dirs(&root),
        [std::fs::canonicalize(&dir).unwrap()]
    );
    let done = cli(&owned(&["--delta", &root.display().to_string()]));
    assert_eq!(done.code, 1);
    assert!(
        done.stdout.contains("FR-003")
            && !done.stdout.contains("FR-002")
            && done.stdout.contains("spec-lint: 1 finding(s).")
    );
    put(&root, "specs/not-a-dir", "x");
    git(&root, &["add", "-A"]);
    assert_eq!(touched_spec_dirs(&root).len(), 1);
}

// At a hand-in, the delta and what it introduced are read from the base it names: a staged batch's finding below that base is not the
// work's, and the work's own, uncommitted on the base, is.
// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn at_a_hand_in_a_spec_is_judged_on_what_the_work_introduces() {
    let root = scratch("spec-lint-hand-in");
    let spec = "specs/open/features/200-landed/spec.md";
    task_files(
        &root.join("specs/open/features/200-landed"),
        "- [x] T01 do the thing (FR-001)\n",
    );
    put(
        &root,
        spec,
        "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n",
    );
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let grow = |line: &str| {
        let text = std::fs::read_to_string(root.join(spec)).unwrap();
        put(&root, spec, &(text + line));
    };
    grow("\n**FR-003** Staged, named by nothing.\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "another task's staged batch"]);
    let base = l7r_gate_core::record::repo::git(&root, &["rev-parse", "HEAD"]);
    let args = owned(&["--delta", &root.display().to_string()]);
    let at = || l7r_gate_core::delta_base::with(base.trim(), || cli(&args));
    assert_eq!(cli(&args).code, 1);
    assert_eq!((at().code, at().stdout), (0, String::new()));
    grow("\n**FR-004** The work's, named by nothing.\n");
    let done = at();
    assert_eq!(done.code, 1);
    assert!(done.stdout.contains("FR-004") && !done.stdout.contains("FR-003"));
}

// `--delta ROOT DIR` judges the one feature `make plan-delta` and `make decide` name, on what its every changed file introduced (a
// research.md figure too), and leaves another touched feature's findings to that feature.
// Asserts SPEC_LINTED_BEFORE_REVIEW.run_before_round.
#[test]
fn a_delta_narrowed_to_one_feature_judges_its_every_changed_file() {
    let root = scratch("spec-lint-one");
    for n in ["200-ours", "201-other"] {
        task_files(
            &root.join(format!("specs/open/features/{n}")),
            "- [ ] T01 do the thing (FR-001)\n",
        );
        put(&root, &format!("specs/open/features/{n}/spec.md"), "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n\n**Approved**: the GM, 2026-10-10, \"please file it then\"\n");
    }
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nThe gate ran 40 s.\n",
    );
    put(
        &root,
        "specs/open/features/201-other/research.md",
        "# R\n\nThe build ran 90 s.\n",
    );
    let top = root.display().to_string();
    let ours = root
        .join("specs/open/features/200-ours")
        .display()
        .to_string();
    assert!(cli(&owned(&["--delta", &top])).stdout.contains("201-other"));
    let done = cli(&owned(&["--delta", &top, &ours]));
    assert_eq!(done.code, 1);
    assert!(done.stdout.contains("open/features/200-ours/research.md"));
    assert!(!done.stdout.contains("201-other"));
}

#[test]
fn the_command_line_names_directories_a_self_test_and_the_one_figure() {
    OUTSIDE.with(|_| ());
    assert!(cli(&owned(&["--selftest"])).stdout.contains("selftest ok"));
    assert!(cli(&owned(&["--figure-pattern"]))
        .stdout
        .contains("(?:minutes|"));
    let (_dir, dir) = feature(GOOD, Some(TASK), None);
    let done = cli(&[dir.display().to_string()]);
    assert_eq!(done.code, 1);
    assert_eq!(cli(&[]).code, 0);
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn a_clean_directory_says_nothing_and_a_tree_with_no_base_reads_its_worktree() {
    let spec = "## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n\n**Approved**: the GM, 2026-10-10, \"please file it then\"\n";
    let (root, dir) = feature(spec, Some(TASK), None);
    assert_eq!(cli(&[dir.display().to_string()]).code, 0);
    git(&root, &["init", "-q", "-b", "main"]);
    put(&root, "other.txt", "x");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    put(&root, "specs/open/features/999-a-feature/new.txt", "x");
    put(&root, "elsewhere.txt", "x");
    assert_eq!(
        touched_spec_dirs(&root),
        [std::fs::canonicalize(&dir).unwrap()]
    );
}

// One lint reads each file of a feature once through the shared reader: spec.md and research.md, which several checks ask, and tasks.md
// and every part of a split archive.
#[test]
fn a_lint_reads_each_file_once_flat_and_split() {
    let (_root, dir) = feature(GOOD, Some(TASK), Some("# research\n\n## R1\n\nA note.\n"));
    std::fs::write(
        dir.join("tasks-done.md"),
        "# Tasks done\n\n- [x] T02 a gate (FR-001)\n- [x] T03 a wall\n",
    )
    .unwrap();
    for split in [false, true] {
        if split {
            l7r_records::features::archive::fold(&dir, true).unwrap();
            assert!(dir.join("archive").is_dir());
        }
        super::reads();
        lint(&dir, &dir);
        let counted = super::reads();
        let archived = if split {
            "archive/tasks-done/"
        } else {
            "tasks-done.md"
        };
        let named = counted
            .keys()
            .any(|p| p.to_string_lossy().contains(archived));
        assert!(named, "{counted:?}");
        for file in ["spec.md", "research.md", "measurements.json"] {
            let got = counted.get(&dir.join(file));
            assert_eq!(got, Some(&1), "{file}: {counted:?}");
        }
        assert!(counted.values().all(|n| *n == 1), "{counted:?}");
    }
}

// `--touched ROOT` judges the whole of each spec file the delta touches. A builder's base (develop, staging) may already hold another
// task's unlabeled figure in a research.md the work then edits and keeps it in: `--delta` subtracts it as the base's and says nothing,
// and the push's checks then refuse it. A file the work does not touch is left alone, whether another feature's research.md or this
// feature's while the work edits only its tasks.md.
// Asserts SPEC_LINTED_BEFORE_REVIEW.touched_files_whole.
#[test]
fn touched_judges_the_whole_of_each_spec_file_the_work_touches() {
    let root = scratch("spec-lint-touched");
    for n in ["200-ours", "201-other"] {
        task_files(
            &root.join(format!("specs/open/features/{n}")),
            "- [ ] T01 do the thing (FR-001)\n",
        );
        put(&root, &format!("specs/open/features/{n}/spec.md"), "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n\n**Approved**: the GM, 2026-10-10, \"please file it then\"\n");
        put(
            &root,
            &format!("specs/open/features/{n}/research.md"),
            "# R\n\nThe gate ran 40 s.\n",
        );
    }
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the base, its figures unlabeled"]);
    let base = l7r_gate_core::record::repo::git(&root, &["rev-parse", "HEAD"]);
    let top = root.display().to_string();
    let at = |args: &[&str]| l7r_gate_core::delta_base::with(base.trim(), || cli(&owned(args)));
    // the work edits only ours' tasks.md: its research.md is not the work's
    task_files(
        &root.join("specs/open/features/200-ours"),
        "- [ ] T01 do the thing (FR-001)\n- [ ] T02 another (FR-001)\n",
    );
    assert_eq!(at(&["--touched", &top]).code, 0);
    // the work edits ours' research.md and keeps the base's figure: --delta is silent, --touched names it, and not the other's
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nThe gate ran 40 s.\n\nA new paragraph.\n",
    );
    assert_eq!(at(&["--delta", &top]).code, 0);
    let done = at(&["--touched", &top]);
    assert_eq!(done.code, 1, "{}", done.stdout);
    assert!(
        done.stdout.contains(
            "open/features/200-ours/research.md:3: the figure '40 s' carries no `m:<key>`"
        ),
        "{}",
        done.stdout
    );
    assert!(!done.stdout.contains("201-other"), "{}", done.stdout);
    assert!(
        done.stdout.contains("spec-lint: 1 finding(s)"),
        "{}",
        done.stdout
    );
}

// `--touched` refuses the findings of a touched spec file less what `develop` already
// holds in it. A figure `develop` holds, in a file the work edits, is not the work's, whatever main lacks. A figure on the builder's
// base (`staging`) and not on `develop` still is, and so is the work's own.
// Asserts SPEC_LINTED_BEFORE_REVIEW.touched_files_whole.
#[test]
fn touched_subtracts_what_develop_already_holds() {
    let root = scratch("spec-lint-touched-main");
    task_files(
        &root.join("specs/open/features/200-ours"),
        "- [ ] T01 do the thing (FR-001)\n",
    );
    put(&root, "specs/open/features/200-ours/spec.md", "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n\n**Approved**: the GM, 2026-10-10, \"please file it then\"\n");
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nNothing.\n",
    );
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "main, with no figure"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let figure = "# R\n\nThe gate ran 40 s.\n";
    put(&root, "specs/open/features/200-ours/research.md", figure);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "develop, its figure unlabeled"]);
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    let top = root.display().to_string();
    let touched = || cli(&owned(&["--touched", &top]));
    // the work edits research.md and leaves develop's figure alone: nothing is the work's
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nThe gate ran 40 s.\n\nA new paragraph.\n",
    );
    let done = touched();
    assert_eq!(done.code, 0, "{}", done.stdout);
    // the builder's base (staging) adds a figure develop lacks: --touched still names it, and not develop's
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staging, another figure"]);
    let base = l7r_gate_core::record::repo::git(&root, &["rev-parse", "HEAD"]);
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nThe gate ran 40 s.\n\nA new paragraph.\n\nThe lane took 12 min.\n\nAnother.\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staging, another figure"]);
    let base2 = l7r_gate_core::record::repo::git(&root, &["rev-parse", "HEAD"]);
    assert_ne!(base.trim(), base2.trim());
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "# R\n\nThe gate ran 40 s.\n\nA new paragraph.\n\nThe lane took 12 min.\n\nAnother, edited.\n",
    );
    let done = l7r_gate_core::delta_base::with(base2.trim(), touched);
    assert_eq!(done.code, 1, "{}", done.stdout);
    assert!(done.stdout.contains("'12 min'"), "{}", done.stdout);
    assert!(!done.stdout.contains("'40 s'"), "{}", done.stdout);
    assert!(
        done.stdout.contains("spec-lint: 1 finding(s)"),
        "{}",
        done.stdout
    );
}

// Check 8, an archive index entry with no file: named once, at its first line, whether a record's parts or a task's list names it. No
// index, or one that is not JSON, says nothing here.
// Asserts SPEC_WORKING_FILES_WHOLE.archive_entry_has_file.
#[test]
fn check_8_an_archive_index_entry_with_no_file() {
    let (_root, dir) = feature(GOOD, Some(TASK), None);
    assert_eq!(check_archive_parts(&dir), Vec::<String>::new());
    put(&dir, "archive/plan-done/001-T1-T1.md", "# part\n");
    put(
        &dir,
        "archive/index.json",
        "{\n  \"parts\": {\"plan-done.md\": [\"plan-done/001-T1-T1.md\", \"plan-done/002-T2-T2.md\"]},\n  \
         \"tasks\": {\"plan-done.md\": {\"T1\": [\"plan-done/001-T1-T1.md\"], \"T2\": [\"plan-done/002-T2-T2.md\"]},\n  \
         \"tasks-done.md\": {\"T3\": [\"tasks-done/009-T3-T3.md\"]}}\n}\n",
    );
    let got = check_archive_parts(&dir);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0].ends_with(&format!("archive/index.json:2: the archive index names plan-done/002-T2-T2.md, which is no file {}", super::NO_PART)), "{got:?}");
    let second = "index.json:4: the archive index names tasks-done/009-T3-T3.md, which is no file";
    assert!(got[1].contains(second), "{got:?}");
    assert!(lint(&dir, &dir)
        .iter()
        .any(|b| b.contains("002-T2-T2.md, which is no file")));
    put(&dir, "archive/index.json", "{");
    assert_eq!(check_archive_parts(&dir), Vec::<String>::new());
}

// Check 9, a task's plan section standing twice: in two of a split plan's parts, or twice in one file where one of them is a stub. A
// task's run of headings (its section, then its Approach) is one section; a bundle's heading names each of its tasks; a fenced heading
// is no section; two written sections of one task in one file are the old layout's and pass; an addendum (its Approach, part B or
// performance checklist) written after other sections opens none; a plan with each task once says nothing.
// Asserts SPEC_WORKING_FILES_WHOLE.plan_section_stands_once.
#[test]
fn check_9_a_task_s_plan_section_standing_twice() {
    let (_root, dir) = feature(GOOD, Some(TASK), None);
    assert_eq!(super::check_plan_twice(&dir), Vec::<String>::new());
    let mark = l7r_records::features::archive::plan_parts::MARK;
    let end = l7r_records::features::archive::plan_parts::END;
    put(
        &dir,
        "plan.md",
        &format!("# Plan\n\n{mark}\n- `plan/01-t1-to-t2.md`\n- `plan/02-t2.md`\n{end}\n\n### T5 (late)\n\nbody\n"),
    );
    put(
        &dir,
        "plan/01-t1-to-t2.md",
        "<!-- Part 1 -->\n### T1 (one)\n\nx\n\n### T1 Approach (checklist part A)\n\n### T9 (nine)\n\n### T1 part B (2026-12-13)\n\n```\n### T5 (a quoted heading)\n```\n\n### T3, T4 (bundle)\n\ny\n\n### T2 (<why: the finding or measurement that files it>)\n\nstub\n",
    );
    put(
        &dir,
        "plan/02-t2.md",
        "<!-- Part 2 -->\n### T2 (landed)\n\nz\n\n### T2 Approach (checklist part A)\n\nw\n\n### T9 repair r7 (a batch red; 477 T520)\n\nv\n",
    );
    let got = super::check_plan_twice(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    let twice = super::plan_twice::TWICE;
    let want = format!("plan/02-t2.md:2: task T2's plan section stands twice, first at plan/01-t1-to-t2.md:20 {twice}");
    assert!(got[0].ends_with(&want), "{got:?}");
    assert!(lint(&dir, &dir)
        .iter()
        .any(|b| b.contains("T2's plan section stands twice")));
    put(
        &dir,
        "plan/02-t2.md",
        "<!-- Part 2 -->\n### T4 (alone)\n\nz\n\n### T1 (again)\n\nw\n",
    );
    let got = super::check_plan_twice(&dir);
    assert_eq!(got.len(), 2, "{got:?}");
    let want =
        "plan/02-t2.md:2: task T4's plan section stands twice, first at plan/01-t1-to-t2.md:16";
    assert!(got[0].contains(want), "{got:?}");
    assert!(got[1].contains("plan/02-t2.md:6: task T1's"), "{got:?}");
    let stub = l7r_os::plan_text::STUB_TITLE;
    put(&dir, "plan.md", &format!("# Plan\n\n### T7 (a)\n\n### T8 (b)\n\n### T7 part C (late)\n\n### T7 {stub}\n\n### T6 {stub}\n\n### T8 the part of the map\n\n### T6 (written)\n"));
    let got = super::check_plan_twice(&dir);
    assert_eq!(got.len(), 2, "{got:?}");
    let want = "plan.md:9: task T7's plan section stands twice, first at plan.md:3";
    assert!(got[0].contains(want), "{got:?}");
    let want = "plan.md:15: task T6's plan section stands twice, first at plan.md:11";
    assert!(got[1].contains(want), "{got:?}");
}

// Check 12, a stub's heading with nothing under it: the plan a hand's merge of two stubs left, T29's two headings laid against T31's over
// one body, each read at its line, in a part of a split plan too and at a file's end. A whole stub, a written Approach of prose alone,
// another heading with no body, and a heading quoted in a fence say nothing; markers are no body.
// Asserts SPEC_WORKING_FILES_WHOLE.stub_keeps_its_body.
#[test]
fn check_12_a_plan_stub_s_heading_with_nothing_under_it() {
    let (_root, dir) = feature(GOOD, Some(TASK), None);
    let stub = l7r_os::plan_text::STUB_TITLE;
    let part = "Approach (checklist part A)";
    let whole = format!("### T31 {stub}\n\n- **Approach**: <what>.\n\n### T31 {part}\n\n1. **The goal.** <the place>\n");
    let quiet = format!("# Plan\n\n{whole}\n### T32 (written)\n\n### T32 {part}\n\nProse alone.\n\n```\n### T33 {part}\n### T34 {part}\n```\n\n### Notes {part}\n");
    put(&dir, "plan.md", &quiet);
    assert_eq!(super::check_plan_gutted(&dir), Vec::<String>::new());
    let mark = l7r_records::features::archive::plan_parts::MARK;
    let end = l7r_records::features::archive::plan_parts::END;
    let listed = format!("{mark}\n- `plan/01-t29-to-t31.md`\n{end}\n");
    put(
        &dir,
        "plan.md",
        &format!("# Plan\n\n{listed}\n### T35 {part}\n<!-- a marker -->\n"),
    );
    let laid = whole
        .replace("### T31 (", &format!("### T29 {stub}\n### T31 ("))
        .replace("### T31 A", &format!("### T29 {part}\n### T31 A"));
    put(&dir, "plan/01-t29-to-t31.md", &laid);
    let gutted = super::plan_gutted::GUTTED;
    let want = [
        format!("plan.md:7: the plan heading `T35 {part}` {gutted}"),
        format!("plan/01-t29-to-t31.md:1: the plan heading `T29 {stub}` {gutted}"),
        format!("plan/01-t29-to-t31.md:6: the plan heading `T29 {part}` {gutted}"),
    ];
    let got = super::check_plan_gutted(&dir);
    let under = format!("{}/", dir.display());
    let named: Vec<&str> = got.iter().map(|g| g.trim_start_matches(&under)).collect();
    assert_eq!(named, want);
    assert!(got.iter().all(|g| lint(&dir, &dir).contains(g)));
}

// The repair section of a task, `### T<n> repair r<m> (<why>)`, is its own subject and never the task's section again, in another part
// too; a heading whose "repair" names no `r<m>` still opens a second one.
// Asserts SPEC_WORKING_FILES_WHOLE.plan_section_stands_once.
#[test]
fn check_9_a_repair_section_in_another_part_is_no_second_section() {
    let (_root, dir) = feature(GOOD, Some(TASK), None);
    let mark = l7r_records::features::archive::plan_parts::MARK;
    let end = l7r_records::features::archive::plan_parts::END;
    put(
        &dir,
        "plan.md",
        &format!("# Plan\n\n{mark}\n- `plan/01-t1.md`\n- `plan/02-t1-repair-r5.md`\n{end}\n"),
    );
    put(
        &dir,
        "plan/01-t1.md",
        "<!-- Part 1 -->\n### T1 (one)\n\nx\n\n### T2 (two)\n\ny\n",
    );
    put(
        &dir,
        "plan/02-t1-repair-r5.md",
        "<!-- Part 2 -->\n### T1 repair r5 (batch red)\n\nz\n\n### T1 Approach (checklist part A)\n\nw\n\n### T2 repair the box\n",
    );
    let got = super::check_plan_twice(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    let named = got[0].contains("plan/02-t1-repair-r5.md:10: task T2's");
    assert!(named, "{got:?}");
}

// The touched files' feature directories are found in either layout, each once; a file of no feature gives none.
// Asserts SPEC_LINTED_BEFORE_REVIEW.touched_files_whole: the features of the touched files, in the new layout.
#[test]
fn the_touched_features_are_found_in_either_layout() {
    let root = crate::checks::scratch("spec-lint-dirs-of");
    for home in ["specs/open/features/498-x", "specs/open/features/499-y"] {
        put(&root, &format!("{home}/spec.md"), "x\n");
    }
    put(&root, "specs/open/standalone-tasks/S1.md", "x\n");
    let files = owned(&[
        "specs/open/features/498-x/spec.md",
        "specs/open/features/499-y/spec.md",
        "specs/open/features/499-y/plan.md",
        "specs/open/standalone-tasks/S1.md",
        "specs/task-map.tsv",
    ]);
    assert_eq!(
        super::dirs_of(&root, &files),
        [
            root.join("specs/open/features/498-x"),
            root.join("specs/open/features/499-y")
        ]
    );
}

// Five ways the lint could fall short of its process decision.
mod drift;
mod parts;
mod task_lists;

// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
// A feature of the new layout has the whole tree read for its withdrawn text, not `specs/open` alone.
#[test]
fn check_2_reaches_the_whole_tree_from_the_new_layout() {
    OUTSIDE.with(|_| ());
    let root = scratch("spec-lint-new-layout");
    let home = "specs/open/features/999-a-feature";
    put(&root, &format!("{home}/spec.md"), GOOD);
    task_files(&root.join(home), TASK);
    put(
        &root,
        &format!("{home}/research.md"),
        "WITHDRAWN: the 22 ft clearance\n",
    );
    put(&root, "docs/outside.md", "the 22 ft clearance\n");
    let dir = root.join(home);
    let done = cli(&[dir.display().to_string()]);
    assert!(done.stdout.contains("docs/outside.md"), "{}", done.stdout);
    let found = checks_one_to_four(&dir).join("\n");
    assert!(found.contains("docs/outside.md"), "{found}");
}

// A feature moved to another folder of `specs/` is judged on what the change adds to it, not on what it held at its old path: nothing
// where it only moved, and the one new finding where the change adds one. The withdrawn text of a file that moved too is the base's.
// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta and SPEC_LINTED_BEFORE_REVIEW.touched_files_whole.
#[test]
fn a_moved_feature_is_judged_against_the_folder_it_left() {
    let root = scratch("spec-lint-moved");
    let spec = "# x\n\n## Functional requirements\n\n**FR-001** A thing.\n\n**FR-002** Old, named by nothing.\n";
    put(&root, "specs/open/features/200-ours/spec.md", spec);
    task_files(&root.join("specs/open/features/200-ours"), TASK);
    let withdrawn = "# R\n\nWITHDRAWN: the 22 ft clearance\n";
    put(&root, "specs/open/features/200-ours/research.md", withdrawn);
    put(
        &root,
        "specs/open/features/201-other/notes.md",
        "the 22 ft clearance\n",
    );
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    std::fs::create_dir_all(root.join("specs/closed/features")).unwrap();
    for n in ["200-ours", "201-other"] {
        let to = root.join("specs/closed/features").join(n);
        std::fs::rename(root.join("specs/open/features").join(n), to).unwrap();
    }
    git(&root, &["add", "-A"]);
    let top = root.display().to_string();
    let ours = "specs/closed/features/200-ours";
    let whole = checks_one_to_four(&root.join(ours)).join("\n");
    assert!(whole.contains("FR-002") && whole.contains("still standing"));
    for asked in ["--delta", "--touched"] {
        let done = cli(&owned(&[asked, &top]));
        assert_eq!(done.code, 0, "{asked}: {}", done.stdout);
    }
    let more = format!("{spec}\n**FR-003** New, named by nothing.\n");
    put(&root, &format!("{ours}/spec.md"), &more);
    for asked in ["--delta", "--touched"] {
        let done = cli(&owned(&[asked, &top])).stdout;
        assert!(done.contains("FR-003 is named by no"), "{asked}: {done}");
        assert!(done.contains("spec-lint: 1 finding(s)"), "{asked}: {done}");
    }
}
