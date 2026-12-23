// What a round arbiter's ruling waives of a close-out, and which ruling stands as its format verdict (split from `tests.rs` at the
// 1,000-line bar, 500 T62).

use super::*;

// 485 T31: a waiver names its task as a whole word - `1375 T06` names no `375 T06`, `ruled 375 T06.` names it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_names_its_task_as_a_whole_word() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let ruled = |asked: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": asked, "ruling": "accept", "what": "rust/d.rs"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        super::super::waiver(&root, &dir, "ask:t06-close", "375", "T06")
    };
    let refused = ruled("1375 T06's close-out").err().unwrap_or_default();
    assert!(refused.contains("names no 375 T06"), "{refused}");
    let granted = ruled("ruled 375 T06.").map(|w| w.what).unwrap_or_default();
    assert_eq!(granted, "rust/d.rs");
}

// 485 T120 (485 T66's close-out refused twice on ask:t66-procedure-close, an accept writing the task `T66's` and `F=485
// T=T66`): a waiver reads its task bare (`T06`), as `375 T06` or as `F=375 T=T06`, a whole word each; a task named under another
// feature's number, or a longer id, is none of them.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_reads_its_task_bare_or_under_its_feature() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let ruled = |asked: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": asked, "ruling": "accept", "what": "rust/d.rs"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        super::super::waiver(&root, &dir, "ask:t06-close", "375", "T06").is_ok()
    };
    for asked in [
        "T06's close-out",
        "F=375 T=T06's close-out",
        "make procedure-close F=375 T=T06",
        "375 T06's scope",
        "(T06)",
    ] {
        assert!(ruled(asked), "{asked}");
    }
    for asked in [
        "477 T06's close-out",
        "F=477 T=T06",
        "1375 T06",
        "T060's close-out",
        "XT06",
        "no task",
    ] {
        assert!(!ruled(asked), "{asked}");
    }
}

// 485 T126 (485 T68's ask:485-T68-scope waived nothing, its paths written under `/diagram/.worktrees/coordinator/`): a waiver
// names a path tree-relative or absolute under any tree of the repository - its main checkout, or a tree in its trees directory -
// and never under another directory, a second tree level or a path that only ends with it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_names_a_path_under_any_tree_of_the_repository() {
    let root = repo();
    let coordinator = l7r_base::builder_pool::Tree {
        tree: root.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&root.join(".git"), &[coordinator]).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    let names = |what: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": "375 T06", "ruling": "accept", "what": what});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        let waiver = super::super::waiver(&root, &dir, "ask:t06-close", "375", "T06").unwrap();
        waiver.names("docs/e.md")
    };
    for what in [
        "docs/e.md".to_owned(),
        format!("the waiver covers {top}/docs/e.md."),
        format!("{top}/.worktrees/coordinator/docs/e.md and more"),
        format!("{top}/.worktrees/b2/docs/e.md"),
    ] {
        assert!(names(&what), "{what}");
    }
    for what in [
        "e.md".to_owned(),
        "/elsewhere/docs/e.md".to_owned(),
        format!("{top}/x/docs/e.md"),
        format!("{top}/.worktrees/docs/e.md"),
        format!("{top}/.worktrees/a/b/docs/e.md"),
        format!("{top}/.worktrees/coordinator/rust/docs/e.md"),
    ] {
        assert!(!names(&what), "{what}");
    }
    // a root no repository holds is its own main checkout, its trees under its own `.worktrees`
    let bare = l7r_base::tempdir::TempDir::new("485-t126-bare");
    let dir = feature_at(bare.path(), Some(PLAN_TASKS), None, "375-x");
    let top = bare.path().display().to_string();
    let what = format!("{top}/docs/e.md and {top}/.worktrees/b1/rust/d.rs");
    let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": "375 T06", "ruling": "accept", "what": what});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    let waiver = super::super::waiver(bare.path(), &dir, "ask:t06-close", "375", "T06").unwrap();
    let both = waiver.names("docs/e.md") && waiver.names("rust/d.rs");
    assert!(both, "{what}");
}

// 485 T79 (485 T57's close-out, process-drift DRIFTED): a ruling given as FORMAT stands only as the ruling recorded on the
// ident's format trigger - an ask whose id says `format` and which names the ident, in its id or its `asked` - never a reply
// recorded on another ask or ident, or recorded nowhere.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_ruling_stands_as_the_format_verdict_only_on_the_idents_format_trigger() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(root.join("t"), "TOUCHES a.rs::f#X_Y - its rule\n").unwrap();
    let reply = r#"{"ruling": "accept", "why": "the fixes stand", "what": "no fourth run"}"#;
    std::fs::write(root.join("f"), reply).unwrap();
    let evidence = Evidence {
        format: "f",
        triage: "t",
    };
    let format_on = |trigger: &str, asked: &str| {
        let row = json!({"trigger": trigger, "kind": "ask", "unit": "", "asked": asked, "ruling": "accept", "why": "the fixes stand", "what": "no fourth run"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        refusals(&root, "X_Y", &evidence)
    };
    let refused = |got: &[String]| got.len() == 1 && got[0].starts_with("FORMAT=f is a ruling");
    for (trigger, asked) in [
        ("ask:t06-close", "375 T06's close-out, X_Y's scope"),
        ("ask:Z_W-format", "the third run's findings"),
        ("ask:gpf-format-run3", "Z_W's process-format, run 3"),
        ("round:spec-fidelity|375-x#1@3", "X_Y's format"),
    ] {
        let got = format_on(trigger, asked);
        assert!(refused(&got), "{trigger}: {got:?}");
    }
    for (trigger, asked) in [
        ("ask:X_Y-format", "the third run's findings"),
        (
            "ask:xy-format-run3",
            "X_Y's process-format under its stopping rule",
        ),
    ] {
        let got = format_on(trigger, asked);
        assert!(got.is_empty(), "{trigger}: {got:?}");
    }
    std::fs::remove_file(dir.join("arbiter.jsonl")).unwrap();
    let got = refusals(&root, "X_Y", &evidence);
    assert!(refused(&got), "recorded nowhere: {got:?}");
}
