// 486 T05 (plan D2, spec edge case 1): each hand-in commits its own tick, so two hand-ins of one feature racing for `staging`'s tip
// meet in its tasks.md - the loser's commit, carried onto the winner's, holds the other box open, the winner's holds it ticked - and
// the carry's rules settle it as two edits of one file (`carry/settled.rs`: a block one side removed wins over the other's open
// copy), both boxes ticked, the third left open.

use l7r_gate_core::ci::fixtures::{git, put};

use l7r_records::features::tasks::POINTER;

use super::{clear, commit, handed, handed_out, landed, DONE};

const AT: &str = "specs/9001-x/tasks.md";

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

// A hand-in whose message builds another task inside it (`make builder-done ALSO=`'s `Built here:` line) ticks that task too.
#[test]
fn a_task_built_inside_the_hand_in_is_ticked_with_it() {
    let (_dir, root, tree) = super::pool("hand-in-tick-inside");
    let tasks = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n";
    commit(&root, "the tasks", &[(AT, tasks)]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_base::builder_pool::hand_in_base(Some("clone"));
    let msg = "9001 T01: the work\n\nBuilt here: T02 - built in full by this hand-in (make builder-done ALSO=)";
    landed(&super::run(&args, &tree, (msg, "", ""), &base, &clear));
    let all = l7r_records::features::tasks::all_text_at(&root, DONE, "9001");
    for task in ["T01", "T02"] {
        assert!(l7r_records::features::tasks::archived(&all, task), "{all}");
    }
    assert!(
        !l7r_records::features::tasks::archived(&all, "T03"),
        "{all}"
    );
}

// 486 T15 (plan D2, spec US1 scenario 2): a hand-in of a feature's last open task writes the report its closing tick asks (`make
// feature-report WRITE=1`'s writer) into its one commit, beside its work and its tick.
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
    for path in ["rust/a.rs", AT, "specs/9001-x/report.md"] {
        assert!(names.lines().any(|l| l == path), "{path}: {names}");
    }
    let all = l7r_records::features::tasks::all_text_at(&root, DONE, "9001");
    assert!(l7r_records::features::tasks::archived(&all, "T01"), "{all}");
}

// 486 T05 (FR-002, SC-005): a hand-in whose tick refuses commits nothing - the work stands applied, uncommitted, the tick's words
// said; a task its message builds inside it that its tasks.md does not hold is such a refusal.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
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
    let base = l7r_base::builder_pool::hand_in_base(Some("clone"));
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
