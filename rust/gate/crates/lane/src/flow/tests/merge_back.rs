//! CASE 4, MAIN MERGED BACK (486 T02; spec US3 scenario 4, SC-003): after the landing, main taken into `staging` and `develop` (the
//! correctness tier's next step takes main into `staging` and promotes it) leaves one line for each task id in feature 900's tasks,
//! open or archived, and the correctness tier's taken-ids check (`taken_ids::introduced`, check-2565's) passes on the result. The
//! T472 shape of 2026-12-13 (8d1f7e9c28): T01 archived on main, and a filing onto `staging` meanwhile amending T02's line, the next
//! one, so the merge of main back meets the tick's removal of T01's open line beside the filing's change.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::git;

use super::{handed, World, DEVELOP, STAGING};

#[test]
fn main_merged_back_leaves_one_line_a_task_and_the_taken_ids_check_passes() {
    let w = World::new("flow-merge-back");
    handed(&w.hand_in());
    assert!(w.promote());
    w.file_tasks(&|text| text.replace("the flow's second task", "the flow's second task, amended"));
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("origin/main");
    let was = w.tip(DEVELOP);
    // the tier's next step: main taken into `staging`, `staging` promoted onto `develop`
    assert!(w.promote());
    for branch in [STAGING, DEVELOP] {
        let tip = w.tip(branch);
        git(&w.root, &["merge-base", "--is-ancestor", &main, &tip]);
        assert_eq!(
            w.taken_at(&tip),
            Vec::<String>::new(),
            "{branch}:\n{}",
            w.tasks_at(&tip)
        );
        assert!(w.ticked_at(&tip, "T01"), "{branch}:\n{}", w.tasks_at(&tip));
        assert!(
            w.tasks_at(&tip).contains("amended"),
            "{branch}:\n{}",
            w.tasks_at(&tip)
        );
    }
    let lane = w.lane();
    let introduced = l7r_gate_land::land::taken_ids::introduced(&lane, &was, &w.tip(DEVELOP));
    assert_eq!(introduced, Ok(Vec::new()));
}

/// The filing onto `staging` meanwhile adds tasks enough to roll tasks.md over (`make task-add`'s boxes filed by `make
/// file-staged`), moving T01's still open block into a part - the T472 shape, whose open line stood in `tasks/05` beside its archive.
#[test]
fn main_merged_back_over_a_rolled_over_tasks_md_leaves_one_line_a_task() {
    let w = World::new("flow-merge-back-rolled");
    handed(&w.hand_in());
    assert!(w.promote());
    w.file_tasks(&|text| {
        let filler = "a filed task's line, long as a real one is ".repeat(16);
        let more = (3..=40).fold(String::new(), |mut more, n| {
            let _ = writeln!(
                more,
                "- [ ] T{n:02} [kind: local/tooling] {filler}\n      research: rendering"
            );
            more
        });
        format!("{text}{more}")
    });
    let rolled = w.tip(STAGING);
    let parts = git(
        &w.root,
        &[
            "ls-tree",
            "--name-only",
            &format!("{rolled}:specs/900-flow/tasks"),
        ],
    );
    assert!(!parts.is_empty(), "the filing rolled nothing over");
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("origin/main");
    let was = w.tip(DEVELOP);
    assert!(w.promote());
    for branch in [STAGING, DEVELOP] {
        let tip = w.tip(branch);
        git(&w.root, &["merge-base", "--is-ancestor", &main, &tip]);
        assert_eq!(
            w.taken_at(&tip),
            Vec::<String>::new(),
            "{branch}:\n{}",
            w.tasks_at(&tip)
        );
        assert!(w.ticked_at(&tip, "T01"), "{branch}:\n{}", w.tasks_at(&tip));
    }
    let lane = w.lane();
    let introduced = l7r_gate_land::land::taken_ids::introduced(&lane, &was, &w.tip(DEVELOP));
    assert_eq!(introduced, Ok(Vec::new()));
}
