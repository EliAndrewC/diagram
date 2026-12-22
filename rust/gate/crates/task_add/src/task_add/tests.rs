// `l7r-gate task-add` (feature 449 T135, from `task-add.py`): the next id, the box before the GM's, the section before the close, the
// template and its performance checklist, and each refusal and raise.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_plan::plan::template::TEMPLATE;

use super::{lacks_red_exit, next_id};
use crate::tests::env_of;
pub(super) use crate::world::common_of;
use crate::world::layout_world;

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
    // a section of the caller's, its item 6 lacking the red exit: warned, filed
    // Asserts PLAN_LINTED_BEFORE_REVIEW.red_exit_routed.
    put(
        &root,
        "section.md",
        "### {T} Approach\n\n6. **The exits.** Green: done.\n",
    );
    let own = cli(&words(&["9001", "--section", "section.md"]), &root, "mine");
    assert_eq!(own.code, 0);
    assert!(
        own.stderr.contains("checklist item 6 routes no red exit")
            && !own.stdout.contains("template")
    );
    assert!(std::fs::read_to_string(d.join("plan.md"))
        .unwrap()
        .contains("### T09 Approach\n\n6. **The exits.** Green: done.\n\n## T04"));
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
    // Asserts PLAN_LINTED_BEFORE_REVIEW.red_exit_routed.
    assert!(!lacks_red_exit(TEMPLATE) && lacks_red_exit("### {T} Approach\n\n1. no item six\n"));
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.red_exit_routed: `make task-add` reads item 6 as `make decide` and `make plan-delta` do - the
// whole item, either command routing it (495 T58: it read item 6's first line for `make arbiter-ask` alone).
#[test]
fn the_red_exit_is_read_as_the_plan_lint_reads_it() {
    let block = |six: &str| {
        format!("### {{T}} Approach (checklist part A)\n\n5. **The order.** x\n{six}\n7. **The search smell.** none\n")
    };
    assert!(!lacks_red_exit(&block(
        "6. **The exits.** Green: landed. Red: raised with the GM's words (`make budget-change`)."
    )));
    assert!(!lacks_red_exit(&block(
        "6. **The exits.** Green: landed.\n   Red: ruled through `make arbiter-ask`."
    )));
    assert!(lacks_red_exit(&block(
        "6. **The exits.** Green: landed. Red: set down."
    )));
    // the command named in a later item routes nothing
    assert!(lacks_red_exit(&block(
        "6. **The exits.** Green: landed.\n7. `make arbiter-ask`"
    )));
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
                .contains("no single feature 99999 with a tasks.md under")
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
    put(&root, "ok.md", "### {T} Approach\n");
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
    assert_eq!(crate::task_add::cli(&words(&[]), &root, "").code, 2);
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
    use l7r_queue::builder_queue::perf::performance;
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
mod close_out_filings;
mod closed;
mod concurrent;
// 477 T626: DETECTION=1, held by no filing hold
mod detection;
mod follow;
mod in_flight;
mod kind;
mod md_size;
mod one_writer;
mod own_file;
mod procedure;
mod programs;
mod rank;
mod regresses;
mod released;
mod waits;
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
