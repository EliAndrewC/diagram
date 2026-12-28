// A task whose plan section declares `**Wording only.**` is asked the tick's wording check at its hand-in, with the tree's
// changed paths in place of the commits since its start, so no start is asked. A change in what runs refuses it with nothing committed;
// otherwise only the lane's tick would refuse it, once the work is on `staging`.

mod e2e;

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, plan_files, put};
use l7r_gate_core::Reply;

use super::super::super::tests::has;
use super::super::run;

const STAGING: &str = "refs/heads/staging";

// T1's section, declared wording only.
const PLAN: &str =
    "# Plan\n\n## T1 the words\n\n#### T1 Decisions\n\n**Wording only.** the words\n";

// `make builder-done T=T1 F=449`, the real first pass over the fixture's landing.
fn at(fx: &super::Fx, tree: &Path) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    let msg = "449 T1: the words\n\nDecisions: none";
    run(&args, tree, (msg, "", ""), &|a| super::pass(&fx.land, a))
}

// What the first pass says of the fixture's tree as it stands, with nothing committed: each reason it is refused for.
fn asked(fx: &super::Fx, tree: &Path) -> Vec<String> {
    let base = git(&fx.root, &["rev-parse", STAGING]);
    let tasks = ["T1".to_owned()];
    let asked = super::Asked {
        tree,
        base: &base,
        feature: "449",
        tasks: &tasks,
        note: "449 T1: the words",
        message: "449 T1: the words\n\nDecisions: none",
        kind: "",
    };
    super::pass(&fx.land, &asked)
}

// The fixture's tree held for 449 T1, `staging` at its HEAD, its section wording only.
fn wording_only(tag: &str) -> (super::Fx, std::path::PathBuf) {
    let (fx, tree) = super::at_hand_in(tag);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    plan_files(&tree.join("specs/open/features/449-x"), PLAN);
    (fx, tree)
}

// T1's `make task-start` row in the clone's start log.
fn started(fx: &super::Fx) {
    let row = r#"{"feature": "449-x", "task": "T1", "utc": "2026-12-12T00:00:00Z"}"#;
    std::fs::write(fx.root.join(".git/task-starts.jsonl"), format!("{row}\n")).unwrap();
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn at_staged_a_wording_only_section_whose_tree_changes_what_runs_is_refused() {
    let (fx, tree) = wording_only("staged-wording-runs");
    started(&fx);
    // the fixture's tree changes rust/held.rs, which runs
    let said = at(&fx, &tree);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "T1's section says wording only, but rust/held.rs changed in what runs",
    );
    has(&said.stderr, "then run make builder-done again");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn at_staged_a_wording_only_section_with_no_task_start_lands() {
    let (fx, tree) = wording_only("staged-wording-unstarted");
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    put(&tree, "specs/open/features/449-x/notes.md", "the words\n");
    assert_eq!(asked(&fx, &tree), Vec::<String>::new());
}

// A task whose filing checklist stands in place of its plan review, its tree changing code.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn at_staged_a_filing_checklist_beside_code_is_refused_and_one_beside_a_document_lands() {
    let (fx, tree) = wording_only("staged-checklist-code");
    started(&fx);
    let plan = "# Plan\n\n## T1 a count\n\n### T1 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";
    plan_files(&tree.join("specs/open/features/449-x"), plan);
    let said = asked(&fx, &tree).join("\n");
    let why = "T1's filing checklist is for work that lands no code, but rust/held.rs changed";
    has(&said, why);
    let (fx, tree) = wording_only("staged-checklist-doc");
    started(&fx);
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    plan_files(&tree.join("specs/open/features/449-x"), plan);
    put(&tree, "docs/process/notes.md", "the words\n");
    assert_eq!(asked(&fx, &tree), Vec::<String>::new());
}

#[test]
fn a_base_git_cannot_diff_against_leaves_the_untracked_paths_alone() {
    let (_fx, tree) = super::at_hand_in("wording-bad-base");
    let tasks = ["T1".to_owned()];
    let asked = super::Asked {
        tree: &tree,
        base: "no-such-ref",
        feature: "449",
        tasks: &tasks,
        note: "",
        message: "",
        kind: "",
    };
    // `git diff` against no ref fails and names nothing; the untracked file is still read
    assert_eq!(
        super::super::wording::changed(&asked),
        vec!["rust/held.rs".to_owned()]
    );
}

// The first pass of a standalone task reads it and the tasks its file names, not the others there, and still finds open any task the
// message leaves its rest to. Past the hold every task is read again.
#[test]
fn a_standalone_first_pass_reads_its_own_tasks_and_finds_any_the_message_names() {
    let (_fx, tree) = super::at_hand_in("wording-own-held");
    let home = tree.join("specs/open/standalone-tasks");
    for (id, says) in [("S1", "beside S2"), ("S2", "none"), ("S9", "none")] {
        let text = format!("---\nid: {id}\ntitle: one\ntype: Lane\n---\n\n{says}\n");
        put(&home, &format!("{id}.md"), &text);
    }
    let tasks = ["S1".to_owned()];
    let asked = super::Asked {
        tree: &tree,
        base: "HEAD",
        feature: "standalone",
        tasks: &tasks,
        note: "",
        message: "S1: a record\n\nLeaves open: S1 -> S9\n",
        kind: "measurement",
    };
    let ids = || -> Vec<String> {
        let files = l7r_records::features::task_view::of_dir(&home);
        files.iter().map(|f| f.id().to_owned()).collect()
    };
    let held = l7r_os::held::held(|| {
        super::super::own_held(&asked, &home);
        ids()
    });
    assert_eq!(held, ["S1", "S2"]);
    assert_eq!(ids(), ["S1", "S2", "S9"]);
    let land = super::super::Land::new(&tree, &tree.join("scripts"));
    let why = super::super::pass(&land, &asked).join("\n");
    assert!(!why.contains("names no open task"), "{why}");
}
