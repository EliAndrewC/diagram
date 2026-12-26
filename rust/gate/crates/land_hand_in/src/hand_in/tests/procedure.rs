// A hand-in whose every task runs a procedure that replaces the plan review puts its section's asks off, as a build half's are: the
// close-out is the session's dispatch after the hand-in. A hand-in with any other task owes them as its kind does.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_task_tick::tick::Section;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::Base;

use super::super::super::tests::has;
use super::super::procedure::{out_of_scope, section_for, unanswered};
use super::super::run;

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_hand_in_of_procedure_tasks_alone_puts_the_section_off() {
    let dir = TempDir::new("hand-in-procedure");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    l7r_gate_core::ci::fixtures::tasks(
        root,
        "specs/open/features/9001-x",
        &[
            "T01 [procedure: conv] a",
            "T02 b",
            "T03 [procedure: conv] c",
        ],
    );
    let d = root.join("specs/open/features/9001-x");
    let of = |tasks: &[&str], kind: &str| {
        let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
        section_for(kind, &d, &tasks)
    };
    assert_eq!(of(&["T01", "T03"], "fix"), Section::Closing);
    assert_eq!(of(&["T01", "T02"], "fix"), Section::HandIn);
    assert_eq!(of(&["T02"], "build-half"), Section::Closing);
    assert_eq!(of(&[], "fix"), Section::HandIn);
}

// Would catch: a procedure task handed in with its questions open, which nobody is left to answer at its close-out.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_procedure_task_s_questions_are_asked_at_its_hand_in() {
    let dir = TempDir::new("hand-in-procedure-questions");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    let home = "specs/open/features/9001-x";
    l7r_gate_core::ci::fixtures::tasks(root, home, &["T01 [procedure: conv] a", "T02 b"]);
    let list = |task: &str, said: &str| {
        format!("### {task} Questions: Lane, new (docs/process/question-lists/lane.md)\n\n1. **Is it asked for?**\n   - **Answer**: {said}\n\n")
    };
    let both = ["T01".to_owned(), "T02".to_owned()];
    put(root, "specs/open/features/9001-x/plan.md", "# plan\n");
    for task in ["T01", "T02"] {
        l7r_gate_core::ci::fixtures::task_text(root, home, task, &list(task, "Yes."));
    }
    let said = unanswered(root, "9001-x", &both);
    assert_eq!(said.len(), 1, "{said:?}");
    has(
        &said[0],
        "T01's questions are not all answered - Lane: 1 names nothing",
    );
    let own = l7r_gate_core::ci::fixtures::task_file(home, "T01");
    let text = std::fs::read_to_string(root.join(&own)).unwrap();
    put(root, &own, &text.replace("Yes.", "RN-213."));
    assert!(unanswered(root, "9001-x", &both).is_empty());
}

// A hand-in that mixes a procedure task with a default one asks nothing of the procedure task's close-out, which runs after the
// hand-in, while a tick of that task, at `Section::Owed`, still holds it there.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_mixed_hand_in_asks_nothing_of_its_procedure_task_s_close_out() {
    let dir = TempDir::new("hand-in-procedure-mixed");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    l7r_gate_core::ci::fixtures::tasks(
        root,
        "specs/open/features/9001-x",
        &["T01 [procedure: conv] a", "T02 b"],
    );
    put(root, "specs/open/features/9001-x/plan.md", "# plan\n");
    let d = root.join("specs/open/features/9001-x");
    let tree = root.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "L7R_GATE_TREE").then(|| tree.clone());
    let tasks = vec!["T01".to_owned(), "T02".to_owned()];
    let asked = |section: Section| {
        let one = ["T01".to_owned()];
        l7r_gate_task_tick::tick::checks_of(root, &d, "n", (&one, &[]), false, &env, section)
            .unwrap()
            .remove(0)
            .refusal
    };
    let got = asked(section_for("fix", &d, &tasks));
    assert!(!got.contains("close-out is unrecorded"), "{got}");
    let tick = asked(Section::Owed);
    assert!(tick.contains("close-out is unrecorded"), "{tick}");
}

// The hand-in of a task whose procedure replaces the plan review is asked, before it does anything, the scope that its close-out will
// ask for. A file outside it is refused by name and the work left as it stood. Once the file is taken out, the work is handed in, its
// box left open. A resume is asked too, of what its builder added since the stop.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.scope_asked_at_hand_in.
#[test]
fn a_file_out_of_a_procedure_task_s_scope_refuses_its_hand_in_by_name() {
    let (fx, tree) = super::at_hand_in("hand-in-procedure-scope");
    put(&fx.root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    let home = "specs/open/features/449-x";
    // in place of the fixture's own
    std::fs::remove_dir_all(fx.root.join(home).join("tasks")).unwrap();
    let line = "T1 [procedure: conv] `X_Y` converted";
    l7r_gate_core::ci::fixtures::tasks(&fx.root, home, &[line]);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the conversion filed"]);
    git(&fx.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    let args = ["T1".to_owned(), "449".to_owned()];
    let msg = "449 T1: X_Y converted\n\nLeaves open: T1\n\nDecisions: none";
    let staged = Ok(Base::Staged);
    let hand_in = || {
        run(&args, &tree, (msg, "", ""), &staged, &|a| {
            super::pass(&fx.land, a)
        })
    };
    let refused = |reason: &str| {
        let said = hand_in();
        super::nothing_done(
            &fx.root,
            &said,
            2,
            "hand-in: refused - nothing done: the work",
        );
        has(&said.stderr, reason);
    };
    l7r_gate_core::ci::fixtures::tasks(&tree, home, &["T2 found and left"]);
    let status = git(&tree, &["status", "--porcelain"]);
    refused("T1: rust/held.rs is outside docs/process/X_Y/");
    assert_eq!(git(&tree, &["status", "--porcelain"]), status);
    // a work git cannot read refuses, never clears: here a repository inside the tree with no commit, which git cannot add
    git(&tree, &["init", "-q", "rust/inner"]);
    let unread = out_of_scope((&tree, None), "449", &args[..1]);
    std::fs::remove_dir_all(tree.join("rust/inner")).unwrap();
    let ok = unread.len() == 1 && unread[0].starts_with("T1: the work's scope could not be read: ");
    assert!(ok, "{unread:?}");
    // taken out, and stopped by a first pass: a file added meanwhile is refused on the resume
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    let stop = run(&args, &tree, (msg, "", ""), &staged, &|_| {
        vec!["a reason".to_owned()]
    });
    has(&stop.stderr, "refused by the first pass");
    put(&tree, "rust/late.rs", "fn late() {}\n");
    refused("T1: rust/late.rs is outside docs/process/X_Y/");
    std::fs::remove_file(tree.join("rust/late.rs")).unwrap();
    super::landed(&hand_in());
}
