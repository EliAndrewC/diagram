// CASE 4, MAIN MERGED BACK (486 T02; spec US3 scenario 4, SC-003): after the landing, main taken into `staging` and `develop` (the
// correctness tier's next step takes main into `staging` and promotes it) leaves one line for each task id in feature 900's tasks,
// open or archived, and the correctness tier's taken-ids check (`taken_ids::introduced`, check-2565's) passes on the result. The
// T472 shape of 2026-12-13 (8d1f7e9c28): T01 archived on main, and a filing onto `staging` meanwhile amending T02's line, the next
// one, so the merge of main back meets the tick's removal of T01's open line beside the filing's change.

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

// The filing onto `staging` meanwhile adds tasks enough to roll tasks.md over (`make task-add`'s boxes filed by `make
// file-staged`), moving T01's still open block into a part - the T472 shape, whose open line stood in `tasks/05` beside its archive.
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

// CASE 4b (489 T84): T01 LANDED AS A COPY, as a batch that ejected another change lands the rest (lane-587, 2026-12-18): main holds
// T01's work under a second commit while `staging` has edited the same line again. The tier's next step takes main in with no repair
// filed, the later edit standing and T01's line there once.
#[test]
fn main_merged_back_with_a_copy_of_a_change_built_on_since_files_no_repair() {
    let w = World::new("flow-merge-back-copy");
    let lane = w.lane();
    // another hand-in ahead of the change, so its pick onto main is a second commit
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    std::fs::write(lane.join("ahead.txt"), "ejected from the batch\n").unwrap();
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900 T03: ejected"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.promote());
    git(&lane, &["checkout", "-q", "--detach", "origin/main"]);
    assert!(l7r_gate_land::land::pick_copy(&lane, &change)
        .unwrap()
        .is_some());
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    std::fs::write(lane.join(super::WORK), "the flow's work, built on\n").unwrap();
    git(&lane, &["commit", "-qam", "900 T02: built on T01"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote());
    assert_eq!(
        l7r_lane::lane_log::write::repairs(&w.common),
        Vec::<serde_json::Value>::new()
    );
    let main = w.tip("origin/main");
    for branch in [STAGING, DEVELOP] {
        let tip = w.tip(branch);
        git(&w.root, &["merge-base", "--is-ancestor", &main, &tip]);
        let work = git(&w.root, &["show", &format!("{tip}:{}", super::WORK)]);
        assert_eq!(work, "the flow's work, built on", "{branch}");
        assert_eq!(w.taken_at(&tip), Vec::<String>::new(), "{branch}");
        assert!(w.ticked_at(&tip, "T01"), "{branch}:\n{}", w.tasks_at(&tip));
    }
}

// CASE 4c (495 T29): an ident's `untested_by_design` list changed on both sides, the lane-610 shape of 2026-12-19: a fix-up landed on
// main with one entry for a new test file while `staging` took its neighbors out. The tier's next step takes main in, the entry kept
// and the neighbors gone, and files no repair.
#[test]
fn main_merged_back_over_an_ident_s_untested_list_both_sides_changed_files_no_repair() {
    let w = World::new("flow-merge-back-untested");
    let lane = w.lane();
    let at = "docs/process/FLOW_RULE";
    let json = |files: &[&str]| {
        let list: Vec<String> = files
            .iter()
            .map(|f| format!("    {{\"tests\": \"{f}\", \"why\": \"plumbing\"}}"))
            .collect();
        format!(
            "{{\n  \"untested_by_design\": [\n{}\n  ]\n}}\n",
            list.join(",\n")
        )
    };
    let put = |files: &[&str], msg: &str| {
        std::fs::create_dir_all(lane.join(at)).unwrap();
        for (file, text) in [("CLAUDE.md", "the summary\n"), ("why.md", "Why.\n")] {
            std::fs::write(lane.join(at).join(file), text).unwrap();
        }
        std::fs::write(lane.join(at).join("ident.json"), json(files)).unwrap();
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", msg]);
    };
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&["a.rs", "b.rs", "c.rs"], "900 T02: an ident");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote());
    git(&lane, &["checkout", "-q", "--detach", DEVELOP]);
    put(
        &["a.rs", "b.rs", "seams.rs", "c.rs"],
        "the fix-up's new test file",
    );
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&["a.rs"], "900 T02: the neighbors taken out");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote());
    assert_eq!(
        l7r_lane::lane_log::write::repairs(&w.common),
        Vec::<serde_json::Value>::new()
    );
    let main = w.tip("origin/main");
    for branch in [STAGING, DEVELOP] {
        let tip = w.tip(branch);
        git(&w.root, &["merge-base", "--is-ancestor", &main, &tip]);
        let text = git(&w.root, &["show", &format!("{tip}:{at}/ident.json")]);
        assert_eq!(text, json(&["a.rs", "seams.rs"]).trim_end(), "{branch}");
    }
}
