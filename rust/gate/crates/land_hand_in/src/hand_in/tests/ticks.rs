// Each hand-in commits its own tick, so two hand-ins of one feature racing for `staging`'s tip meet in its tasks.md. The loser's
// commit, carried onto the winner's, holds the winner's box open where the winner's holds it ticked. The carry's rules settle it as two
// edits of one file (`carry/settled.rs`: a block that one side removed wins over the other's open copy): both boxes ticked, the third
// left open.

use l7r_gate_core::ci::fixtures::{git, put};

use l7r_records::features::tasks::POINTER;

use super::{clear, commit, handed, handed_out, landed, DONE};

const AT: &str = "specs/open/features/9001-x/tasks.md";

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn two_hand_ins_ticking_one_tasks_md_meet_at_the_carry_s_rules() {
    let (_dir, root, t01, t02) = super::staged::two("hand-in-two-ticks");
    let tasks = &format!("# Tasks\n\n{POINTER}\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n");
    commit(&root, "the tasks", &[(AT, tasks)]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &t01);
    handed_out(&root, &t02);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    // T02's hand-in moves `staging` between T01's commit and its swap: T01's is carried onto it
    let once = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t02_, once_) = (t02.clone(), std::rc::Rc::clone(&once));
    let _seam = super::staged::Seam::set(move || {
        if !once_.replace(true) {
            landed(&super::staged::second(&t02_));
        }
    });
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    assert!(said.stdout.contains("after a lost swap"), "{}", said.stdout);
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    assert_eq!(tip, git(&root, &["rev-parse", DONE]));
    let all = l7r_records::features::tasks::all_text_at(&root, &tip, "9001");
    for task in ["T01", "T02"] {
        assert!(l7r_records::features::tasks::archived(&all, task), "{all}");
    }
    let open = git(&root, &["show", &format!("{tip}:{AT}")]);
    assert!(open.contains("- [ ] T03 three"), "{open}");
    assert!(
        !open.contains("T01 one") && !open.contains("T02 two"),
        "{open}"
    );
}

// The fault of 2026-12-24: the winner of the race also cut a tasks.md that has parts, moving the loser's open box into a new part. The
// loser's commit, its tick already in it, is carried onto that tip, and its box stands once, ticked, the part's other box untouched.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_box_moved_into_a_new_part_under_a_carried_tick_stands_once() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    use l7r_records::features::tasks::{all_text_at, archived, taken};
    let (_dir, root, t01, t02) = super::staged::two("hand-in-tick-moved");
    let line = "      research: rendering\n";
    let boxes = format!("- [ ] T01 one\n{line}- [ ] T03 three\n{line}");
    let (first, part) = ("tasks/01-t05-to-t05.md", "tasks/02-t01-to-t03.md");
    let split = |list: &str, open: &str| {
        format!("# Tasks\n\n{POINTER}\n\n{MARK}\n\n{list}\n{END}\n\n{open}- [ ] T02 two\n{line}- [ ] T04 four\n{line}")
    };
    let tasks = split(&format!("- `{first}`\n"), &boxes);
    let first_at = format!("specs/open/features/9001-x/{first}");
    let five = format!("- [ ] T05 five\n{line}");
    commit(&root, "the tasks", &[(AT, &tasks), (&first_at, &five)]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &t01);
    handed_out(&root, &t02);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    let cut = split(&format!("- `{first}`\n- `{part}`\n"), "");
    put(&t02, AT, &cut);
    let part_at = format!("specs/open/features/9001-x/{part}");
    put(&t02, &part_at, &boxes);
    let once = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t02_, once_) = (t02.clone(), std::rc::Rc::clone(&once));
    let _seam = super::staged::Seam::set(move || {
        if !once_.replace(true) {
            landed(&super::staged::second(&t02_));
        }
    });
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    super::has(&said.stdout, "after a lost swap");
    super::has(
        &said.stdout,
        &format!("T01 stood ticked, and open in {part} too"),
    );
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    let all = all_text_at(&root, &tip, "9001");
    assert!(taken(&all).is_empty() && archived(&all, "T01"), "{all}");
    let left = git(&root, &["show", &format!("{tip}:{part_at}")]);
    assert_eq!(left, format!("- [ ] T03 three\n{line}").trim_end());
}

// A hand-in whose message builds another task inside it (`make builder-done ALSO=`'s `Built here:` line) ticks that task too.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_task_built_inside_the_hand_in_is_ticked_with_it() {
    let (_dir, root, tree) = super::pool("hand-in-tick-inside");
    let tasks = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n";
    commit(&root, "the tasks", &[(AT, tasks)]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_text::builder_pool::hand_in_base(Some("clone"));
    let msg = "9001 T01: the work\n\nBuilt here: T02 - built in full by this hand-in (make builder-done ALSO=)";
    let common = root.join(".git");
    let list = ["9001 T01", "9001 T02", "9001 T03"].map(str::to_owned);
    l7r_lane::pool_hold::run::write_priority(&common, &list, "u").unwrap();
    landed(&super::run(&args, &tree, (msg, "", ""), &base, &clear));
    // and both leave the priority, whose first places are for open tasks
    assert_eq!(l7r_lane::pool_hold::first::names(&common), ["9001 T03"]);
    let all = l7r_records::features::tasks::all_text_at(&root, DONE, "9001");
    for task in ["T01", "T02"] {
        assert!(l7r_records::features::tasks::archived(&all, task), "{all}");
    }
    assert!(
        !l7r_records::features::tasks::archived(&all, "T03"),
        "{all}"
    );
}

// A hand-in of a feature's last open task writes the report its closing tick asks (by the writer of `make feature-report WRITE=1`) into
// its one commit, beside its work and its tick.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn a_hand_in_closing_its_feature_commits_its_work_tick_and_report_together() {
    let (_dir, root, tree) = super::pool("hand-in-tick-closing");
    commit(&root, "the tasks", &[(AT, "# Tasks\n\n- [ ] T01 one\n")]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    landed(&handed(&tree, "staged", &clear));
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    assert_eq!(tip, git(&root, &["rev-parse", DONE]));
    let names = git(&root, &["show", "--name-only", "--format=", &tip]);
    for path in ["rust/a.rs", AT, "specs/closed/features/9001-x/report.md"] {
        assert!(names.lines().any(|l| l == path), "{path}: {names}");
    }
    let all = l7r_records::features::tasks::all_text_at(&root, DONE, "9001");
    assert!(l7r_records::features::tasks::archived(&all, "T01"), "{all}");
}

// In the open folder, that feature goes to the closed ones in the same commit; one that cannot move commits nothing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_closing_its_feature_in_the_open_folder_moves_it_to_the_closed_ones() {
    let open = "specs/open/features/9001-x";
    let world = |tag: &str, more: &[(&str, &str)]| {
        let (dir, root, tree) = super::pool(tag);
        let tasks = format!("{open}/tasks.md");
        let mut files = vec![(tasks.as_str(), "# Tasks\n\n- [ ] T01 one\n")];
        files.extend_from_slice(more);
        commit(&root, "the new layout", &files);
        git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
        handed_out(&root, &tree);
        put(&tree, "rust/a.rs", "fn a() {}\n");
        (dir, root, tree)
    };
    let (_dir, root, tree) = world("hand-in-shelved", &[]);
    let said = handed(&tree, "staged", &clear);
    landed(&said);
    let all = git(&root, &["ls-tree", "-r", "--name-only", DONE, "specs/"]);
    assert!(
        all.contains("specs/closed/features/9001-x/report.md"),
        "{all}"
    );
    assert!(!all.contains(open), "{all}");
    // a file stands where the folder of the closed ones would be made
    let (_dir, root, tree) = world("hand-in-unmoved", &[("specs/closed", "x\n")]);
    let said = handed(&tree, "staged", &clear);
    assert_ne!(said.code, 0);
    assert!(
        said.stderr.contains("specs/closed/features: "),
        "{}",
        said.stderr
    );
    assert!(!super::holds(&root, DONE));
}

// A hand-in whose tick refuses commits nothing: the work stands applied and uncommitted, and the tick's words are said. A task that its
// message builds inside it and its tasks.md does not hold is such a refusal.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_whose_tick_refuses_commits_nothing() {
    let (_dir, root, tree) = super::pool("hand-in-tick-refused");
    commit(
        &root,
        "the tasks",
        &[(AT, "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n")],
    );
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_text::builder_pool::hand_in_base(Some("clone"));
    let msg = "9001 T01: the work\n\nBuilt here: T05 - built in full by this hand-in (make builder-done ALSO=)";
    let said = super::run(&args, &tree, (msg, "", ""), &base, &clear);
    super::nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused by the tick - nothing committed",
    );
    super::has(&said.stderr, "9001 T05's tick refused:");
    // the work staged as the hand-in staged it; T01's tick, run before T05's refused, wrote nothing that stays (its archive part)
    assert_eq!(git(&tree, &["status", "--porcelain"]), "A  rust/a.rs");
    let tasks = std::fs::read_to_string(tree.join(AT)).unwrap();
    assert!(tasks.contains("- [ ] T01 one"), "{tasks}");
}

// Writes T01's plan section, which names two tasks as built here, and its review's verdict: CLEAR where `clear`, else BLOCKED.
fn section(tree: &std::path::Path, clear: bool) {
    let plan = "# Plan\n\n### T01 (the host)\n\nBuilt here: T02 - the same work\nBuilt here: T03 - ticked since\n";
    put(tree, "specs/open/features/9001-x/plan.md", plan);
    let text = l7r_os::plan_text::task_sections(plan)["T01"].clone();
    let sha = l7r_base::sha256::hex(text.as_bytes());
    let verdict = if clear { "CLEAR" } else { "BLOCKED" };
    let review = serde_json::json!({"tasks": {"T01": {"verdict": verdict, "section_sha256": sha}}});
    l7r_records::features::testkit::review(
        &tree.join("specs/open/features/9001-x"),
        review.to_string(),
    );
}

// T01's hand-in with `msg`, its section as [`section`] writes it and its brief of `kind`: whether T02 is ticked by it, and its message.
fn built_here(tag: &str, clear_section: bool, kind: &str, msg: &str) -> (bool, String) {
    let (_dir, root, tree) = super::pool(tag);
    let tasks = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [x] T03 three\n- [ ] T04 four\n";
    commit(&root, "the tasks", &[(AT, tasks)]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    let brief =
        serde_json::json!({"event": "brief", "tree": tree, "detail": "9001 T01", "kind": kind});
    put(&root, ".git/builder-pool.log", &format!("{brief}\n"));
    put(&tree, "rust/a.rs", "fn a() {}\n");
    section(&tree, clear_section);
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_text::builder_pool::hand_in_base(Some("staged"));
    landed(&super::run(&args, &tree, (msg, "", ""), &base, &clear));
    let all = l7r_records::features::tasks::all_text_at(&root, DONE, "9001");
    let ticked = l7r_records::features::tasks::archived(&all, "T02");
    (ticked, git(&root, &["log", "-1", "--format=%B", DONE]))
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_adds_what_its_clear_section_names_and_nothing_where_its_own_tick_waits() {
    let msg = "9001 T01: the work";
    let line = "Built here: T02 - as T01's plan section says";
    let (ticked, body) = built_here("hand-in-section", true, "fix", msg);
    assert!(ticked && body.contains(line), "{body}");
    // T03, ticked already, is named by no line
    assert_eq!(body.matches("Built here:").count(), 1, "{body}");
    // one ALSO= names too is named once, in ALSO's words
    let also = l7r_gate_task_brief::builder_done::also(msg, "T02").unwrap();
    let (ticked, body) = built_here("hand-in-section-also", true, "fix", &also);
    assert!(ticked && !body.contains(line), "{body}");
    assert_eq!(body.matches("Built here:").count(), 1, "{body}");
    // a section not CLEAR, a task its message leaves open, a build half: none added
    let left = format!("{msg}\n\nLeaves open: T01 -> T04");
    for (tag, clear_section, kind, msg) in [
        ("hand-in-section-unclear", false, "fix", msg),
        ("hand-in-section-left", true, "fix", left.as_str()),
        ("hand-in-section-half", true, "build-half", msg),
    ] {
        let (ticked, body) = built_here(tag, clear_section, kind, msg);
        assert!(!ticked && !body.contains("Built here:"), "{tag}: {body}");
    }
}
