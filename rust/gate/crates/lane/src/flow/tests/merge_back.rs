// MAIN MERGED BACK: after the landing, main taken into `staging` and `develop` (the correctness tier's next step takes main into `staging`
// and promotes it) leaves one line for each task id in feature 900's tasks, open or archived, which is what the tier's taken-ids check
// (`taken_ids::introduced`) asks of the result. T01 is archived on main, and a filing onto `staging` meanwhile amends T02's line, the next
// one, so the merge of main back meets the tick's removal of T01's open line beside the filing's change.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};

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
    let introduced = l7r_gate_land_base::taken_ids::introduced(&lane, &was, &w.tip(DEVELOP));
    assert_eq!(introduced, Ok(Vec::new()));
}

// The filing onto `staging` meanwhile adds tasks enough to roll tasks.md over (`make task-add`'s boxes filed by `make file-staged`), which
// moves T01's still open block into a part, where the merge could leave it standing beside its archived line.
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
            &format!("{rolled}:specs/open/features/900-flow/tasks"),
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
    let introduced = l7r_gate_land_base::taken_ids::introduced(&lane, &was, &w.tip(DEVELOP));
    assert_eq!(introduced, Ok(Vec::new()));
}

// T01 LANDED AS A COPY, as a batch that ejected another change lands the rest: main holds T01's work under a second commit while `staging`
// has edited the same line again. And an ident's `untested_by_design` list CHANGED ON BOTH SIDES: a fix-up landed on main with one entry for
// a new test file while `staging` took its neighbors out. The tier's next step takes main in and files no repair, the later edit standing
// and T01's line there once, the list's new entry kept and the neighbors gone.
#[test]
fn main_merged_back_with_a_copy_built_on_since_and_a_list_both_sides_changed_files_no_repair() {
    let w = World::new("flow-merge-back-copy");
    let lane = w.lane();
    let committed = |msg: &str| {
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", msg]);
    };
    // the ident, on both sides; then another hand-in ahead of the change, so its pick onto main is a second commit
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    listed(&lane, &["a.rs", "b.rs", "c.rs"]);
    committed("900 T02: an ident");
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    std::fs::write(lane.join("ahead.txt"), "ejected from the batch\n").unwrap();
    committed("900 T03: ejected");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.promote());
    git(&lane, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", "origin/main"]);
    assert!(l7r_gate_land_carry::pick_copy(&lane, &change)
        .unwrap()
        .is_some());
    listed(&lane, &["a.rs", "b.rs", "seams.rs", "c.rs"]);
    committed("the fix-up's new test file");
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    std::fs::write(lane.join(super::WORK), "the flow's work, built on\n").unwrap();
    listed(&lane, &["a.rs"]);
    committed("900 T02: built on T01, the neighbors taken out");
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
        let text = git(&w.root, &["show", &format!("{tip}:{IDENT}/ident.json")]);
        assert_eq!(text, list(&["a.rs", "seams.rs"]).trim_end(), "{branch}");
    }
}

const IDENT: &str = "docs/process/FLOW_RULE";

// An ident's `ident.json` whose `untested_by_design` lists `files`.
fn list(files: &[&str]) -> String {
    let list: Vec<String> = files
        .iter()
        .map(|f| format!("    {{\"tests\": \"{f}\", \"why\": \"plumbing\"}}"))
        .collect();
    format!(
        "{{\n  \"untested_by_design\": [\n{}\n  ]\n}}\n",
        list.join(",\n")
    )
}

// [`IDENT`]'s directory written in `lane`, its list `files`.
fn listed(lane: &std::path::Path, files: &[&str]) {
    put(lane, &format!("{IDENT}/CLAUDE.md"), "the summary\n");
    put(lane, &format!("{IDENT}/why.md"), "Why.\n");
    put(lane, &format!("{IDENT}/ident.json"), &list(files));
}
