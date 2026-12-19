// `l7r-gate task-add` (feature 449 T135, from `task-add.py`): the next id, the box before the GM's, the section before the close, the
// template and its performance checklist, and each refusal and raise.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_plan::plan::template::TEMPLATE;

use super::{lacks_red_exit, next_id, Insert};
pub(super) use crate::builder_tree::tests::common_of;
use crate::builder_tree::tests::layout_world;
use crate::tests::env_of;

// [`super::cli`] with an environment of its own that names nothing (451 T143): `QUICK_OK` exported by a session turned three of
// these tests red, measured 2026-11-27 (130 passed, 3 failed). A test that wants a variable names it to `cli_with`.
fn cli(words: &[String], cwd: &std::path::Path, title: &str) -> crate::Reply {
    super::cli_with(words, cwd, title, &env_of(&[]))
}

// The test's files committed and pushed, so `main` and `origin/main` hold the ids its tree does (451 T255 reads both).
pub(super) fn landed(root: &std::path::Path) {
    crate::git(root, &["add", "-A"]);
    crate::git(root, &["commit", "-qm", "the test's files"]);
    crate::git(root, &["push", "-q", "origin", "main"]);
}

pub(super) fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// `tasks` with the box [`super::add_box`] puts in.
fn add_box(tasks: &str, tid: &str, title: &str, physical: bool) -> String {
    super::add_box(tasks, tid, title, physical).applied(tasks)
}

// `plan` with the section [`super::add_section`] puts in.
fn add_section(plan: &str, tid: &str, section: &str) -> String {
    super::add_section(plan, tid, section).applied(plan)
}

#[test]
fn a_task_takes_the_next_id_and_its_box_and_section_land_in_place() {
    let (_dir, root) = quick_repo("task-add");
    let d = root.join("specs/9001-x");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T01 done\n- [ ] T02 quotes (385 T147)\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    put(
        &root,
        "specs/9001-x/plan.md",
        "## T03 a section\n\n## T04 - the close\n",
    );
    put(
        &root,
        "specs/9001-x/plan-done.md",
        "  - [X] T07b archived\n",
    );
    landed(&root);
    assert_eq!(next_id(&d).unwrap(), "T08");
    // an id archived in tasks-done.md is taken (feature 449 T142)
    put(&root, "specs/9001-x/tasks-done.md", "- [x] T09 archived\n");
    assert_eq!(next_id(&d).unwrap(), "T10");
    std::fs::remove_file(d.join("tasks-done.md")).unwrap();
    let said = cli(
        &words(&["9001", "--physical", "--performance"]),
        &root,
        " [benefit: 3 min/day, GUESS] the next thing ",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    // the ticked T01 left for the writer onto staging to archive (477 T588)
    assert_eq!(said.stdout, "task-add: T08 filed in specs/9001-x/tasks.md, its section in specs/9001-x/plan.md (the template: fill each <...>)\ntask-add: make quick's checks over it: clean (3 run)\n");
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(tasks.contains("- [ ] T08 [benefit: 3 min/day, GUESS] the next thing\n      research: physical\n      - [ ] research pass  - [ ] source-reader confirmed"));
    assert!(tasks.find("T08").unwrap() < tasks.find("GM review").unwrap());
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap();
    assert!(
        plan.starts_with("## T03 a section\n\n### T08 (<why:")
            && plan.ends_with("\n\n## T04 - the close\n")
    );
    assert!(plan.contains("### T08 Performance checklist"));
    // a section of the caller's, its item 6 lacking the red exit: warned, filed (PLAN_LINTED_BEFORE_REVIEW.red_exit_routed)
    put(
        &root,
        "section.md",
        "### {T} mine\n\n6. **The exits.** Green: done.\n",
    );
    let own = cli(&words(&["9001", "--section", "section.md"]), &root, "mine");
    assert_eq!(own.code, 0);
    assert!(
        own.stderr.contains("checklist item 6 has no red exit") && !own.stdout.contains("template")
    );
    assert!(std::fs::read_to_string(d.join("plan.md"))
        .unwrap()
        .contains("### T09 mine\n\n6. **The exits.** Green: done.\n\n## T04"));
    // 477 T140: a title over lines (a carried finding's list) is filed as one line, its box whole
    let listed = cli(
        &words(&["9001"]),
        &root,
        "rows in:\n- 06:5 a.rs;\n\n  - 06:7 b.rs.\n",
    );
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    assert!(std::fs::read_to_string(d.join("tasks.md"))
        .unwrap()
        .contains("- [ ] T10 rows in: - 06:5 a.rs; - 06:7 b.rs.\n      research: rendering\n"));
}

// 474 T23: the id takes the feature's own width - the widest of its zero-padded ids, two digits where it has none - so a feature
// numbered T001 on gets T076, never a T76 a reader, a brief and a tick cannot tell from it (463 held both, 2026-12-01).
#[test]
fn the_id_takes_the_feature_s_own_width() {
    let (_dir, root) = quick_repo("task-add-width");
    let d = root.join("specs/9001-x");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T001 first\n- [ ] T075 a unit\n- [ ] T37 filed by hand\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T076");
    // past the width: as wide as the number is
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T001 first\n- [ ] T099 a unit\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T100");
    // no zero-padded id: two digits, as before
    put(&root, "specs/9001-x/tasks.md", "- [x] T10 a\n- [ ] T11 b\n");
    assert_eq!(next_id(&d).unwrap(), "T12");
}

// 451 T537: a split archive's ids are read from its index - the tree's, and on `main` and `origin/main` once the tree's is gone.
#[test]
fn a_split_archive_s_ids_are_read_from_its_index_here_and_on_the_refs() {
    let (_dir, root) = quick_repo("task-add-split");
    let d = root.join("specs/9001-x");
    put(&root, "specs/9001-x/tasks-done.md", "- [x] T20 archived\n");
    l7r_records::features::archive::fold(&d, true).unwrap();
    assert!(!d.join("tasks-done.md").exists());
    // the tree's index alone: neither ref holds one, so each show of it fails
    assert_eq!(next_id(&d).unwrap(), "T21");
    landed(&root);
    std::fs::remove_dir_all(d.join("archive")).unwrap();
    // the refs' index, the tree holding none
    assert_eq!(next_id(&d).unwrap(), "T21");
}

#[test]
fn the_box_and_the_section_go_at_the_end_with_no_anchor() {
    assert_eq!(
        add_box("- [ ] T01 a", "T02", "b", false),
        "- [ ] T01 a\n- [ ] T02 b\n      research: rendering\n"
    );
    assert_eq!(
        add_box("", "T01", "b", false),
        "\n- [ ] T01 b\n      research: rendering\n"
    );
    assert_eq!(
        add_section("# plan", "T02", "### {T}\n\n\n"),
        "# plan\n\n### T02\n\n"
    );
    assert_eq!(add_section("", "T02", "x"), "x\n\n");
    // one blank line before it whatever the plan ends with (477 T39): the by-section merge's form
    assert_eq!(add_section("a\n", "T02", "x"), "a\n\nx\n\n");
    assert_eq!(add_section("a\n\n", "T02", "x"), "a\n\nx\n\n");
    // PLAN_LINTED_BEFORE_REVIEW.red_exit_routed
    assert!(!lacks_red_exit(TEMPLATE) && lacks_red_exit("no item six"));
}

#[test]
fn each_refusal_and_raise() {
    let (_dir, root) = quick_repo("task-add-refusals");
    let d = root.join("specs/9001-x");
    let usage = |args: &[&str], title: &str| cli(&words(args), &root, title).code;
    assert_eq!(usage(&["9001"], "  "), 2);
    assert_eq!(usage(&[], "t"), 2);
    assert_eq!(usage(&["9001", "extra"], "t"), 2);
    assert_eq!(usage(&["9001", "--section"], "t"), 0);
    let none = cli(&words(&["99999"]), &root, "t");
    assert!(
        none.code == 2
            && none
                .stderr
                .contains("no single specs/99999* directory with a tasks.md under")
    );
    // 468 T153: a `why` `main` repair's builder, briefed F=main, is told the feature to file under
    let main = cli(&words(&["main"]), &root, "t");
    assert_eq!((main.code, main.stderr.as_str()), (2, "task-add: F=main is a lane repair's holder, no feature of its own: file a defect of the lane, its repairs or the builders' tooling under F=477 (the follow-ups of 468, the landing lane's, closed), and one in a feature's own code under that feature (`git log -1 --format=%s -- <path>` names it)\n"));
    let missing = cli(&words(&["9001", "--section", "nope.md"]), &root, "t");
    assert_eq!(
        (missing.code, missing.stderr.as_str()),
        (2, "task-add: SECTION=nope.md is not a file\n")
    );
    // a feature with no plan gets one; files that are not UTF-8 raise, the warning printed first
    std::fs::remove_file(d.join("plan.md")).ok();
    assert_eq!(cli(&words(&["9001"]), &root, "t").code, 0);
    assert!(d.join("plan.md").is_file());
    put(&root, "bad.md", "x");
    std::fs::write(root.join("bad.md"), [0xff]).unwrap();
    assert_eq!(
        cli(&words(&["9001", "--section", "bad.md"]), &root, "t").code,
        1
    );
    put(&root, "ok.md", "### {T}\n");
    std::fs::write(d.join("plan.md"), [0xff]).unwrap();
    let raised = cli(&words(&["9001", "--section", "ok.md"]), &root, "t");
    assert!(
        raised.code == 1
            && raised
                .stderr
                .starts_with("task-add: SECTION=ok.md's checklist item 6")
    );
    std::fs::write(d.join("plan-done.md"), [0xff]).unwrap();
    assert_eq!(cli(&words(&["9001"]), &root, "t").code, 1);
    std::fs::remove_file(d.join("plan-done.md")).unwrap();
    std::fs::write(d.join("plan.md"), "").unwrap();
    // a feature named by an absolute path is outside the root: written, then the Python's `relative_to` raised
    let outside = l7r_gate_core::ci::fixtures::scratch("task-add-outside");
    put(&outside, "tasks.md", "- [ ] T01 a\n");
    let far = cli(&words(&[outside.to_str().unwrap()]), &root, "t");
    assert_eq!(far.code, 1);
    assert!(std::fs::read_to_string(outside.join("tasks.md"))
        .unwrap()
        .contains("T02 t"));
    // a tasks.md that cannot be written
    let ro = |m: &str| {
        std::process::Command::new("chmod")
            .arg(m)
            .arg(d.join("tasks.md"))
            .status()
            .unwrap()
    };
    ro("444");
    let blocked = cli(&words(&["9001"]), &root, "t");
    ro("644");
    assert_eq!(blocked.code, 1);
    std::fs::write(d.join("plan.md"), "").unwrap();
    let plan_ro = |m: &str| {
        std::process::Command::new("chmod")
            .arg(m)
            .arg(d.join("plan.md"))
            .status()
            .unwrap()
    };
    plan_ro("444");
    let blocked = cli(&words(&["9001"]), &root, "t");
    plan_ro("644");
    assert_eq!(blocked.code, 1);
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    assert_eq!(cli(&words(&["9001"]), &root, "t").code, 1);
    assert_eq!(crate::cli("task-add", &words(&[]), &root).code, 2);
}

// Files past a megabyte (feature 449, found 2026-11-18): `fancy_regex` gives up a word-boundary pattern's search past a million steps,
// about one a character on an unanchored search; the id's `.flatten()` over the error it repeats without advancing spun `make task-add`
// without end on 449's 1.1 MB of tasks and plans; and a tasks.md or plan.md past a megabyte would put the box after the GM's and the
// section after the close, their one search failed. The id is read to the end, bounded here so that the test cannot spin.
#[test]
fn the_next_id_and_the_anchors_are_read_past_a_megabyte() {
    let dir = l7r_base::tempdir::TempDir::new("task-add-past-limit");
    let d = dir.path().to_path_buf();
    std::fs::write(d.join("tasks.md"), "- [ ] T01 a\n").unwrap();
    let filler = "plain words of a finished section\n".repeat(40_000);
    std::fs::write(
        d.join("plan-done.md"),
        format!("{filler}## T41 the last archived\n"),
    )
    .unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let _scan = std::thread::spawn(move || tx.send(next_id(&d)));
    let id = rx
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the id's scan spun past its bound");
    assert_eq!(id.unwrap(), "T42");
    let done = "- [x] T01 a\n".repeat(100_000);
    assert!(
        add_box(&format!("{done}- [ ] GM review\n"), "T02", "b", false)
            .ends_with("- [ ] T02 b\n      research: rendering\n- [ ] GM review\n")
    );
    assert!(
        add_section(&format!("{filler}## T03 - the close\n"), "T02", "x")
            .ends_with("x\n\n## T03 - the close\n")
    );
}

// Feature 451 FR-013: both of a task's performance marks, as `make task-add` writes them, read as performance work by the one reader
// the set-down guard and `make task-start` share - `PERF=1`'s checklist heading and a `[perf]` title - and a plain task not.
#[test]
fn perf_1_and_a_perf_title_each_file_a_task_the_reader_calls_performance_work() {
    use l7r_queue::guards::set_down_hooks::performance;
    let (_dir, root) = quick_repo("task-add-perf");
    let d = root.join("specs/9001-x");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    landed(&root);
    let title_of = |id: &str| {
        let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
        let line = tasks
            .lines()
            .find(|l| l.starts_with(&format!("- [ ] {id} ")))
            .unwrap()
            .to_owned();
        line[format!("- [ ] {id} ").len()..].to_owned()
    };
    assert_eq!(
        cli(
            &words(&["9001", "--performance"]),
            &root,
            "[benefit: 1 min/day, GUESS] a faster gate"
        )
        .code,
        0
    );
    assert_eq!(
        cli(
            &words(&["9001"]),
            &root,
            "[perf] [benefit: 1 min/day, GUESS] a faster loop"
        )
        .code,
        0
    );
    assert_eq!(cli(&words(&["9001"]), &root, "a plain task").code, 0);
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap();
    assert_eq!(
        title_of("T03"),
        "[perf] [benefit: 1 min/day, GUESS] a faster loop"
    );
    assert!(performance("T02", &title_of("T02"), &plan));
    assert!(performance("T03", &title_of("T03"), &plan));
    assert!(!performance("T04", &title_of("T04"), &plan));
}

// 461 T81 (FR-011): BUGFIX=1 tags the box `[bugfix]`, which the scheduling policy's one reader calls a process bugfix; a title that
// carries the tag already is not tagged twice, and a plain filing is no bugfix.
#[test]
fn bugfix_1_tags_the_box_the_policy_reads_as_a_process_bugfix() {
    use l7r_queue::builder_queue::policy::bugfix;
    let (_dir, root) = quick_repo("task-add-bugfix");
    let d = root.join("specs/9001-x");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    landed(&root);
    let fix = |title: &str| cli(&words(&["9001", "--bugfix"]), &root, title).code;
    assert_eq!(fix("the lane drops a superseded change"), 0);
    assert_eq!(fix("[bugfix] tagged by its author"), 0);
    assert_eq!(cli(&words(&["9001"]), &root, "a plain task").code, 0);
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    // each box's title after its id, in filing order (the ids are the fixture's next free ones)
    let titles: Vec<&str> = tasks
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter_map(|l| l.split_once(' ').map(|(_, t)| t))
        .collect();
    assert_eq!(
        titles,
        vec![
            "[bugfix] the lane drops a superseded change",
            "[bugfix] tagged by its author",
            "a plain task"
        ]
    );
    assert!(bugfix(titles[0]) && bugfix(titles[1]) && !bugfix(titles[2]));
    // the usage names it
    let usage = cli(&words(&["9001", "--bugfix"]), &root, "").stderr;
    assert!(usage.contains("[BUGFIX=1]"));
}

// 461 T228: BLOCKING=1 tags the box `[blocking]`, the blocking class the scheduling policy ranks above every other; beside BUGFIX=1
// both tags are written, blocking first; a title that carries the tag already is not tagged twice.
#[test]
fn blocking_1_tags_the_box_the_policy_ranks_above_every_class() {
    use l7r_queue::builder_queue::policy::{blocking, bugfix};
    let (_dir, root) = quick_repo("task-add-blocking");
    let d = root.join("specs/9001-x");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    landed(&root);
    let file = |flags: &[&str], title: &str| {
        let mut w = vec!["9001"];
        w.extend_from_slice(flags);
        cli(&words(&w), &root, title).code
    };
    assert_eq!(file(&["--blocking"], "the runner stops the wrong lane"), 0);
    assert_eq!(file(&["--blocking", "--bugfix"], "both classes"), 0);
    assert_eq!(file(&["--blocking"], "[blocking] tagged by its author"), 0);
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let titles: Vec<&str> = tasks
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter_map(|l| l.split_once(' ').map(|(_, t)| t))
        .collect();
    assert_eq!(
        titles,
        vec![
            "[blocking] the runner stops the wrong lane",
            "[blocking] [bugfix] both classes",
            "[blocking] tagged by its author"
        ]
    );
    assert!(titles.iter().all(|t| blocking(t)));
    assert!(!bugfix(titles[0]) && bugfix(titles[1]));
    let usage = cli(&words(&["9001", "--blocking"]), &root, "").stderr;
    assert!(usage.contains("[BLOCKING=1]"));
}

// `make quick` of a fixture (feature 451 T19): an EARLY check, red where `early-red` exists, as a ruff failure reads; a LINT, red on
// each `FR-4nn` of the feature's tasks.md, as spec-lint's check 4 reads a bare id another feature defines, its recipe line continued;
// a line `make quick` names ruff by, which leaves a file when it runs (a check that reads no specs/ file is run all the same); the
// closing `printf` and the stamp, each leaving a file if it runs.
pub(super) const QUICK_MAKEFILE: &str = "quick:\n\t@sh early.sh\n\t@sh lint.sh \\\n\t  specs/9001-x/tasks.md\n\t@touch ruffed # python3 -m ruff check l7r/\n\t@printf 'clean\\n' > printed\n\t@touch stamped # state write green-local quick\n";
const EARLY: &str = "[ -f early-red ] || exit 0\necho 'l7r/a.py:3:1: F401 unused import'\nexit 1\n";
const LINT: &str = "grep -n 'FR-4[0-9][0-9]' \"$1\" | sed 's/^\\([0-9]*\\):.*\\(FR-4[0-9][0-9]\\).*/specs\\/9001-x\\/tasks.md:\\1: cites \\2, which spec.md does not define/' | grep . && exit 1\nexit 0\n";

// A [`repo`] fixture in the develop branch layout ([`layout_world`], 476 T50: the coordinator's tree `<checkout>/.worktrees/coordinator`
// named in the registry) with the quick of [`QUICK_MAKEFILE`]. Answers the coordinator's tree, where a filing is made; a pool tree is
// `.worktrees/<role>` beside it ([`tree`]).
pub(super) fn quick_repo(tag: &str) -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "Makefile", QUICK_MAKEFILE);
    put(&root, "early.sh", EARLY);
    put(&root, "lint.sh", LINT);
    (dir, root)
}

// A tree `<checkout>/.worktrees/<role>` beside [`quick_repo`]'s coordinator `root`, detached at its HEAD.
pub(super) fn tree(root: &std::path::Path, role: &str) -> std::path::PathBuf {
    let at = common_of(root).with_file_name(".worktrees").join(role);
    let (code, _) = crate::git(
        root,
        &["worktree", "add", "-q", "--detach", &at.to_string_lossy()],
    );
    assert_eq!(code, Some(0));
    at
}

fn bytes(root: &std::path::Path) -> (Vec<u8>, Option<Vec<u8>>) {
    let d = root.join("specs/9001-x");
    (
        std::fs::read(d.join("tasks.md")).unwrap(),
        std::fs::read(d.join("plan.md")).ok(),
    )
}

// [`bytes`] once the fixture's ticked T09 - its box, and its plan section at the fixture's review tier `builder` - is archived, as a
// filing's first step archives it (484 T59), kept on a refusal too: a refused filing leaves the files as they stood after it.
fn archived_first(root: &std::path::Path) -> (Vec<u8>, Option<Vec<u8>>) {
    let d = root.join("specs/9001-x");
    assert_eq!(l7r_gate_plan::plan::archive_finished(&d), ["T09"]);
    assert_eq!(l7r_records::features::tasks::archive(&d).unwrap(), ["T09"]);
    bytes(root)
}

// RED FIRST (feature 451 T19, FR-011, FR-012): the motivating case, 449 on 2026-11-19 - a task line citing a bare requirement id
// another feature defines passed `make task-add` and failed `make quick` at the landing. Withdrawn and refused, both files as they
// were (a plan.md that did not exist does not exist after); a clean line stays; the stamp and the closing line never run, and every
// other line does - the ruff line too, though it reads no specs/ file (the lead's ruling, 2026-11-20: no skip list to go stale; the
// one exception, the building programs check, is 477 T237's, `tests/programs.rs`).
#[test]
fn a_line_quick_refuses_is_withdrawn_and_a_clean_line_stays() {
    let (_dir, root) = quick_repo("task-add-quick");
    let before = archived_first(&root);
    let refused = cli(&words(&["9001"]), &root, "cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("T10 withdrawn"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("sh lint.sh specs/9001-x/tasks.md: specs/9001-x/tasks.md:"),
        "{}",
        refused.stderr
    );
    assert!(refused
        .stderr
        .contains("cites FR-404, which spec.md does not define"));
    assert!(refused.stderr.contains("QUICK_OK=\"<reason>\""));
    assert_eq!(bytes(&root), before);
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stdout.contains("make quick's checks over it: clean"));
    assert!(std::fs::read_to_string(root.join("specs/9001-x/tasks.md"))
        .unwrap()
        .contains("- [ ] T10 a clean line\n"));
    for never in ["printed", "stamped"] {
        assert!(!root.join(never).exists(), "{never} ran");
    }
    assert!(root.join("ruffed").exists(), "the ruff line did not run");
    std::fs::remove_file(root.join("specs/9001-x/plan.md")).unwrap();
    let before = bytes(&root);
    assert_eq!(cli(&words(&["9001"]), &root, "FR-405 too").code, 2);
    assert_eq!(bytes(&root), before);
    assert!(before.1.is_none());
}

// A sequential `make quick` stops at its first red, so a check already red EARLIER (the fixture's ruff) would hide the line's own
// failure in a later one: each check runs to its own end, and the refusal names the line's failure alone.
#[test]
fn an_earlier_red_check_does_not_hide_the_line_s_own() {
    let (_dir, root) = quick_repo("task-add-quick-early");
    put(&root, "early-red", "");
    let before = archived_first(&root);
    let refused = cli(&words(&["9001"]), &root, "cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(refused.stderr.contains("cites FR-404"));
    assert!(!refused.stderr.contains("F401"), "{}", refused.stderr);
    assert_eq!(bytes(&root), before);
}

// A red that was there before the line is not its fault: the finding sits below the box task-add writes, its line number shifted by
// the box, and is the same finding once line numbers are masked - the line is kept and the red reported as already there.
#[test]
fn a_red_already_there_keeps_the_line() {
    let (_dir, root) = quick_repo("task-add-quick-already");
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{}- [ ] GM review (FR-401)\n", crate::tests::TASKS),
    );
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stderr.contains("already red"), "{}", kept.stderr);
    assert!(kept.stderr.contains("cites FR-401"));
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert!(tasks
        .contains("- [ ] T10 a clean line\n      research: rendering\n- [ ] GM review (FR-401)\n"));
}

// A tree whose `make quick` cannot be listed files nothing.
#[test]
fn a_quick_that_cannot_be_listed_files_nothing() {
    let (_dir, root) = layout_world("task-add-quick-none");
    let before = bytes(&root);
    let refused = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("make -n quick"),
        "{}",
        refused.stderr
    );
    assert_eq!(bytes(&root), before);
}

// Each filing's own text read back: its box in tasks.md and its section's heading in plan.md, by its id.
fn own_lines(root: &std::path::Path, tid: &str, title: &str) -> (usize, usize) {
    let d = root.join("specs/9001-x");
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap_or_default();
    (
        tasks.matches(&format!("- [ ] {tid} {title}\n")).count(),
        plan.matches(&format!("### {tid} (")).count(),
    )
}

// RED FIRST (feature 451 T84): two `make task-add` of one feature at once, its quick red already and slow. Measured 2026-11-21 with
// the binary (`/tmp/t84/race.sh red 6 3`): 6 of 6 rounds lost both boxes and both sections, each run printing "filed ... already red
// ... so it is kept" - each restored the whole-file copies it took before its quick runs over the other's filing. The second starts a
// tenth of a second into the first's run of quick, which takes three tenths: both are kept, the second the next id.
#[test]
fn two_filings_at_once_keep_both_boxes_and_both_sections() {
    let (_dir, root) = quick_repo("task-add-two-at-once");
    put(&root, "Makefile", "quick:\n\t@sh slow.sh\n");
    put(
        &root,
        "slow.sh",
        "touch running; sleep 0.3; echo 'l7r/a.py:3:1: F401 unused import'; exit 1\n",
    );
    let first = {
        let root = root.clone();
        std::thread::spawn(move || cli(&words(&["9001"]), &root, "the first filing"))
    };
    let started = std::time::Instant::now();
    while !root.join("running").exists() {
        assert!(started.elapsed().as_secs() < 20, "quick never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    let second = cli(&words(&["9001"]), &root, "the second filing");
    let first = first.join().unwrap();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert!(first.stdout.contains("T10 filed"), "{}", first.stdout);
    assert!(second.stdout.contains("T11 filed"), "{}", second.stdout);
    let (first_own, second_own) = (
        own_lines(&root, "T10", "the first filing"),
        own_lines(&root, "T11", "the second filing"),
    );
    assert_eq!(first_own, (1, 1), "the first filing lost");
    assert_eq!(second_own, (1, 1), "the second filing lost");
}

// The other writer of [`a_refused_line_is_withdrawn_and_another_writer_s_lines_stay`] and its red-already twin: each run of quick
// appends its own line to tasks.md and to plan.md, numbered by the run, as a session's edit landing while quick runs would.
const OTHER: &str = "n=$(( $(cat runs 2>/dev/null || echo 0) + 1 )); echo $n > runs\necho \"- another writer's line $n\" >> specs/9001-x/tasks.md\necho \"## another writer's section $n\" >> specs/9001-x/plan.md\n";

// RED FIRST (feature 451 T84): a line quick refuses is withdrawn by taking out its own box and section, never by writing back the
// files as they were before it - which threw away another writer's lines added while quick ran (measured 2026-11-21,
// `/tmp/t84/midedit-refused.sh 3 0.5`: 3 of 3 rounds lost a line appended half a second in).
#[test]
fn a_refused_line_is_withdrawn_and_another_writer_s_lines_stay() {
    let (_dir, root) = quick_repo("task-add-withdrawn-other");
    put(
        &root,
        "Makefile",
        "quick:\n\t@sh other.sh\n\t@sh lint.sh specs/9001-x/tasks.md\n",
    );
    put(&root, "other.sh", OTHER);
    let (tasks, plan) = archived_first(&root);
    let refused = cli(&words(&["9001"]), &root, "cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("T10 withdrawn"),
        "{}",
        refused.stderr
    );
    let d = root.join("specs/9001-x");
    let mut want_tasks = String::from_utf8(tasks).unwrap();
    want_tasks += "- another writer's line 1\n- another writer's line 2\n";
    let mut want_plan = String::from_utf8(plan.unwrap()).unwrap();
    want_plan += "## another writer's section 1\n## another writer's section 2\n";
    assert_eq!(
        std::fs::read_to_string(d.join("tasks.md")).unwrap(),
        want_tasks
    );
    assert_eq!(
        std::fs::read_to_string(d.join("plan.md")).unwrap(),
        want_plan
    );
    // a plan.md the filing made is kept when another writer put lines in it, holding only theirs
    std::fs::remove_file(d.join("plan.md")).unwrap();
    assert_eq!(cli(&words(&["9001"]), &root, "FR-405 too").code, 2);
    assert_eq!(
        std::fs::read_to_string(d.join("plan.md")).unwrap(),
        "## another writer's section 3\n## another writer's section 4\n"
    );
}

// RED FIRST (feature 451 T84): a red already there keeps the line with no copy of the files written back - which threw away another
// writer's edit made during the run without the line (measured 2026-11-21, `/tmp/t84/midedit.sh 3 1.5`: 3 of 3 rounds lost it; one
// made during the run with the line, 0 of 3).
#[test]
fn a_red_already_there_keeps_another_writer_s_lines_made_while_quick_ran() {
    let (_dir, root) = quick_repo("task-add-already-other");
    put(&root, "Makefile", "quick:\n\t@sh other.sh\n");
    put(
        &root,
        "other.sh",
        &format!("{OTHER}echo 'l7r/a.py:3:1: F401 unused import'\nexit 1\n"),
    );
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stderr.contains("already red"), "{}", kept.stderr);
    assert_eq!(own_lines(&root, "T10", "a clean line"), (1, 1));
    let d = root.join("specs/9001-x");
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap();
    for n in [1, 2] {
        let (line, section) = (
            format!("- another writer's line {n}\n"),
            format!("## another writer's section {n}\n"),
        );
        assert!(tasks.contains(&line), "{line} lost");
        assert!(plan.contains(&section), "{section} lost");
    }
}

// A withdrawal takes out the copy nearest where the text went - another writer's edit above it moves it - and none when no copy is
// left; a text that occurs twice loses only that one.
#[test]
fn a_withdrawal_takes_out_the_copy_nearest_where_it_went() {
    let put_in = Insert {
        at: 4,
        text: "box\n".to_owned(),
    };
    assert_eq!(put_in.applied("one\ntwo\n"), "one\nbox\ntwo\n");
    assert_eq!(put_in.withdrawn("one\nbox\ntwo\n").unwrap(), "one\ntwo\n");
    // an edit above moved it five bytes on; a same-text line near the end is another's
    assert_eq!(
        put_in.withdrawn("zero\none\nbox\ntwo\nbox\n").unwrap(),
        "zero\none\ntwo\nbox\n"
    );
    assert_eq!(put_in.withdrawn("one\ntwo\n"), None);
}

// The lock path of the fixture's feature: `task-add-9001-x.lock` in the git common directory.
fn lock_of(root: &std::path::Path) -> std::path::PathBuf {
    l7r_gate_core::codeid::common_git_dir(root)
        .unwrap()
        .join("task-add-9001-x.lock")
}

// Another filing holding the feature's lock past the wait (`L7R_TASK_ADD_LOCK_WAIT`): refused, nothing written, the lock file named;
// a lock file that cannot be opened raises, nothing written either.
#[test]
fn a_filing_that_cannot_take_the_lock_writes_nothing() {
    let (_dir, root) = quick_repo("task-add-lock-held");
    let before = bytes(&root);
    let lock = lock_of(&root);
    let held = l7r_base::tool::flock_within(&lock, 0.0).unwrap().unwrap();
    let env = crate::tests::env_of(&[("L7R_TASK_ADD_LOCK_WAIT", "0.05")]);
    let refused = super::cli_with(&words(&["9001"]), &root, "a line", &env);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains(&format!(
            "another make task-add of 9001-x still holds {} after 0.05 s",
            lock.display()
        )),
        "{}",
        refused.stderr
    );
    assert!(refused.stderr.contains("fuser -v"), "{}", refused.stderr);
    assert_eq!(bytes(&root), before);
    drop(held);
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir_all(&lock).unwrap();
    let raised = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(raised.code, 1, "{}", raised.stderr);
    assert!(
        raised.stderr.contains(&lock.display().to_string()),
        "{}",
        raised.stderr
    );
    assert_eq!(bytes(&root), before);
}

// A box something else took out, or a plan.md it left unreadable, while quick ran: the withdrawal cannot take its own text out of
// it, and raises naming the file, writing nothing over it.
#[test]
fn a_withdrawal_whose_own_text_is_gone_raises() {
    let (_dir, root) = quick_repo("task-add-own-gone");
    put(
        &root,
        "Makefile",
        "quick:\n\t@sed -i '/^- \\[ \\] T10 /d' specs/9001-x/tasks.md; exit 1\n",
    );
    let gone = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(gone.code, 1, "{}", gone.stderr);
    assert!(
        gone.stderr.contains("T10's box is no longer in")
            && gone.stderr.contains("tasks.md as it was written"),
        "{}",
        gone.stderr
    );
    // the section is taken out all the same
    assert_eq!(own_lines(&root, "T10", "a line"), (0, 0));
    // a script, as a recipe line opening with `printf` is quick's closing line and never run
    put(&root, "Makefile", "quick:\n\t@sh unreadable.sh\n");
    put(
        &root,
        "unreadable.sh",
        "printf '\\377' >> specs/9001-x/plan.md; exit 1\n",
    );
    let unreadable = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(unreadable.code, 1, "{}", unreadable.stderr);
    assert!(
        unreadable.stderr.contains("UnicodeDecodeError") && unreadable.stderr.contains("plan.md"),
        "{}",
        unreadable.stderr
    );
    // a plan.md something else removed while quick ran
    std::fs::write(root.join("specs/9001-x/plan.md"), "").unwrap();
    put(
        &root,
        "Makefile",
        "quick:\n\t@rm specs/9001-x/plan.md; exit 1\n",
    );
    let removed = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(removed.code, 1, "{}", removed.stderr);
    assert!(
        removed.stderr.contains("plan.md: No such file"),
        "{}",
        removed.stderr
    );
}

// A tree git does not know: the lock goes in `<root>/.git`, the filing goes ahead.
#[test]
fn a_tree_outside_git_locks_in_its_own_git_directory() {
    let dir = l7r_base::tempdir::TempDir::new("task-add-no-git");
    let root = dir.path().to_path_buf();
    let outside = l7r_gate_core::codeid::common_git_dir(&root).is_none();
    assert!(outside, "the scratch is inside a repository");
    put(&root, "Makefile", "quick:\n\t@true\n");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    let filed = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(filed.code, 0, "{}", filed.stderr);
    assert!(root.join(".git/task-add-9001-x.lock").is_file());
    // no git directory reads the default review tier, past `builder`: no plan stub (484 T56)
    assert_eq!(own_lines(&root, "T02", "a line"), (1, 0));
}

// RED FIRST (feature 451 T255; the parallel trials of 2026-11-25, T247 and T248 each filed twice): two trees of one checkout, each
// filing a task of one feature with nothing committed between, take two ids - the second tree reads the first's reservation in the
// shared git directory, not only its own tasks.md. A withdrawn filing gives its id back; an id only `main` holds is taken too.
#[test]
fn two_worktrees_never_take_one_id() {
    let (_dir, root) = quick_repo("task-add-two-trees");
    put(&root, "Makefile", "quick:\n\t@true\n");
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "quick"]);
    let other = tree(&root, "b1");
    let first = cli(&words(&["9001"]), &root, "the first tree's");
    assert!(first.stdout.contains("T10 filed"), "{}", first.stdout);
    let second = cli(&words(&["9001"]), &other, "the second tree's");
    assert!(second.stdout.contains("T11 filed"), "{}", second.stdout);
    // the reservation of a filing withdrawn is given back, and one main holds counts though no file of this tree has it
    super::release(&root.join("specs/9001-x"), "T11");
    assert_eq!(next_id(&root.join("specs/9001-x")).unwrap(), "T11");
    std::fs::remove_file(common_of(&root).join(super::RESERVED)).unwrap();
    crate::git(&root, &["commit", "-qam", "the first tree's filing"]);
    crate::git(&other, &["checkout", "-q", "--", "specs"]);
    assert_eq!(next_id(&other.join("specs/9001-x")).unwrap(), "T11");
}

// 463 T065, RED FIRST: a worktree whose git ask fails (its `.git` a FILE, git not answering for it - 462 T640's git that did not
// start reads the same) still locks and reserves in the one shared common directory, read by the layout resolver from the files;
// the old fallback `<tree>/.git` was a file, so the lock raised, and no id was reserved where the other trees read it.
#[test]
fn a_worktree_git_cannot_answer_for_locks_and_reserves_in_the_common_directory() {
    let (_dir, root) = quick_repo("task-add-tree-unanswered");
    put(&root, "Makefile", "quick:\n\t@true\n");
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "quick"]);
    let other = tree(&root, "b1");
    let common = common_of(&root);
    std::fs::remove_file(common.join("worktrees/b1/HEAD")).unwrap();
    assert_eq!(l7r_gate_core::codeid::common_git_dir(&other), None);
    let filed = cli(&words(&["9001"]), &other, "the unanswered tree's");
    assert_eq!(filed.code, 0, "{}", filed.stderr);
    assert!(filed.stdout.contains("T10 filed"), "{}", filed.stdout);
    assert!(common.join("task-add-9001-x.lock").is_file());
    let reserved = std::fs::read_to_string(common.join(super::RESERVED)).unwrap();
    assert_eq!(reserved, "9001-x T10\n");
}

// The reservation's two edges (451 T255): a tree git does not know keeps none and gives none back, and a reservation file that
// cannot be written refuses the filing by its path.
#[test]
fn a_tree_outside_git_reserves_nothing_and_an_unwritable_reservation_is_named() {
    let outside = l7r_gate_core::ci::fixtures::scratch("task-add-no-git");
    assert_eq!(super::reserve(&outside, "T1"), Ok(()));
    super::release(&outside, "T1");
    let (_dir, root) = quick_repo("task-add-unwritable");
    std::fs::create_dir_all(common_of(&root).join(super::RESERVED)).unwrap();
    let refused = super::reserve(&root.join("specs/9001-x"), "T1").unwrap_err();
    assert!(refused.contains(super::RESERVED), "{refused}");
}

// THE MEASUREMENT OF 451 T289 (2026-11-26), kept as a test: two trees of one checkout filing AT ONCE - the second starts while the
// first holds the filing lock through its slow quick - take two ids, and each writes its box and its section into its own tree only.
// Green on the code as T255 left it (the lock and the reservations are both in the git common directory), so T289 changed nothing
// here: a builder's `make task-add` from its pool tree already takes an id no other tree of the checkout can.
#[test]
fn two_worktrees_filing_at_once_take_two_ids_each_in_its_own_tree() {
    let (_dir, root) = quick_repo("task-add-two-trees-at-once");
    put(&root, "Makefile", "quick:\n\t@sh slow.sh\n");
    put(&root, "slow.sh", "touch running; sleep 0.3\n");
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "a slow quick"]);
    let other = tree(&root, "b1");
    let first = {
        let root = root.clone();
        std::thread::spawn(move || cli(&words(&["9001"]), &root, "the first tree's"))
    };
    let started = std::time::Instant::now();
    while !root.join("running").exists() {
        assert!(started.elapsed().as_secs() < 20, "quick never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let second = cli(&words(&["9001"]), &other, "the second tree's");
    let first = first.join().unwrap();
    assert!(first.stdout.contains("T10 filed"), "{}", first.stdout);
    assert!(second.stdout.contains("T11 filed"), "{}", second.stdout);
    assert_eq!(own_lines(&root, "T10", "the first tree's"), (1, 1));
    assert_eq!(own_lines(&other, "T11", "the second tree's"), (1, 1));
    assert_eq!(own_lines(&root, "T11", "the second tree's"), (0, 0));
    assert_eq!(own_lines(&other, "T10", "the first tree's"), (0, 0));
}

// The production entry, which reads the process's environment: a call with no feature is refused before anything is written.
#[test]
fn the_entry_refuses_a_call_with_no_feature() {
    let d = std::env::temp_dir();
    assert_ne!(super::cli(&[], &d, "").code, 0);
    assert_eq!(super::process_env("L7R_NO_SUCH_VARIABLE_T444"), None);
}

mod benefit;
mod cap;
mod checklist;
// 490 T62: CLOSE_OUT=, a close-out's fix round held from the run list
mod close_out;
mod closed;
// 477 T626: DETECTION=1, held by no filing hold
mod detection;
mod follow;
mod in_flight;
mod kind;
mod md_size;
mod one_writer;
mod procedure;
mod programs;
mod regresses;
mod released;
mod wrote;

// 468 T140: a task filed while the pool is paused (`make pool-pause`) is held as it is filed, its line said; none without a pause;
// a hold that cannot be written is said, the filing kept.
#[test]
fn a_filing_under_the_pools_pause_is_held_as_it_is_filed() {
    use l7r_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-paused");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    landed(&root);
    let common = common_of(&root);
    let plain = cli(&words(&["9001"]), &root, "a plain task");
    assert!(
        plain.code == 0 && !plain.stdout.contains("held as it is filed"),
        "{}",
        plain.stdout
    );
    assert!(pool_hold::read(&common).is_empty());
    pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    let held = cli(&words(&["9001"]), &root, "a task filed under the pause");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout
            .contains(" held as it is filed - the pool is paused"),
        "{}",
        held.stdout
    );
    let h = pool_hold::read(&common);
    assert_eq!(h.len(), 1);
    assert!(h[0].reason.starts_with(pool_hold::FILED), "{}", h[0].reason);
    // the scratch file the hold's write goes through blocked: the filing kept, the hold's failure said with the command that holds it
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let unheld = cli(
        &words(&["9001"]),
        &root,
        "another task filed under the pause",
    );
    std::fs::remove_dir_all(&scratch).unwrap();
    assert_eq!(unheld.code, 0, "{}", unheld.stderr);
    assert!(
        unheld.stderr.contains("not held as it is filed"),
        "{}",
        unheld.stderr
    );
}

// 468 T146: a task filed while `make pool-hold FILINGS=on` stands, the pool NOT paused, is held as it is filed too.
#[test]
fn a_filing_under_the_hold_on_filing_is_held_as_it_is_filed() {
    use l7r_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-on-file");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    landed(&root);
    let common = common_of(&root);
    pool_hold::filings_on(&common, "the GM decides each filing", "t").unwrap();
    let held = cli(&words(&["9001"]), &root, "a task filed mid-run");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout
            .contains(" held as it is filed - make pool-hold FILINGS=on stands"),
        "{}",
        held.stdout
    );
    assert_eq!(pool_hold::paused(&common), None);
    let h = pool_hold::read(&common);
    assert_eq!(h.len(), 1);
    let why = &h[0].reason;
    assert!(why.starts_with(pool_hold::FILED_ON), "{why}");
}

// 477 T393: since 477 T355 a filing never moves the coordinator's tree to staging's tip, so an id a builder filed on `staging` - or
// one `develop` took before the tree's sync-in - is not in the tree's tasks.md; the next id is past both branches' ids too, never
// one the next `make file-staged` stops on as taken.
#[test]
fn the_next_id_is_past_staging_s_and_develop_s_ids() {
    let (_dir, root) = quick_repo("task-add-staging");
    let d = root.join("specs/9001-x");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 a\n");
    landed(&root);
    // the fixture's plan.md holds T09: the tree and main alone give T10
    assert_eq!(next_id(&d).unwrap(), "T10");
    let on = |branch: &str, tasks: &str| {
        crate::git(&root, &["checkout", "-qb", branch]);
        put(&root, "specs/9001-x/tasks.md", tasks);
        crate::git(&root, &["commit", "-qam", branch]);
        crate::git(&root, &["checkout", "-q", "main"]);
    };
    // a builder's filing handed in onto staging: the tree, at main, holds T01 alone
    on("staging", "- [ ] T01 a\n- [ ] T10 filed by a builder\n");
    // the old code handed out staging's T10 again
    assert_eq!(next_id(&d).unwrap(), "T11");
    // develop past staging: its id is taken too
    on("develop", "- [ ] T01 a\n- [ ] T12 taken into develop\n");
    assert_eq!(next_id(&d).unwrap(), "T13");
}
