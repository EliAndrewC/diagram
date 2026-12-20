// 485 T04 (plan D5): a hand-in whose every task runs a procedure replacing the plan review puts its section's asks off, as a build
// half's are - its close-out is the session's dispatch after the hand-in; a hand-in with any other task owes them as its kind does.

use l7r_base::builder_pool::Base;
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_task_tick::tick::Section;

use super::super::super::tests::has;
use super::super::procedure::{out_of_scope, section_for};
use super::super::run;

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_hand_in_of_procedure_tasks_alone_puts_the_section_off() {
    let dir = TempDir::new("hand-in-procedure");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 [procedure: conv] a\n- [ ] T02 b\n- [ ] T03 [procedure: conv] c\n",
    );
    let d = root.join("specs/9001-x");
    let of = |tasks: &[&str], kind: &str| {
        let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
        section_for(kind, &d, &tasks)
    };
    assert_eq!(of(&["T01", "T03"], "fix"), Section::Closing);
    assert_eq!(of(&["T01", "T02"], "fix"), Section::HandIn);
    assert_eq!(of(&["T02"], "build-half"), Section::Closing);
    assert_eq!(of(&[], "fix"), Section::HandIn);
}

// RED FIRST (485 T77): a hand-in mixing a procedure task with a default one asks nothing of the procedure task's close-out - its
// close-out runs after the hand-in (PLAN_REVIEWED_BEFORE_TICK's why.md: "The builder's stop and the hand-in ask nothing of it") -
// while a tick of it, at `Section::Owed`, still holds it there
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_mixed_hand_in_asks_nothing_of_its_procedure_task_s_close_out() {
    let dir = TempDir::new("hand-in-procedure-mixed");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 [procedure: conv] a\n- [ ] T02 b\n",
    );
    put(root, "specs/9001-x/plan.md", "# plan\n");
    let d = root.join("specs/9001-x");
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

// RED FIRST (495 T60): the hand-in of a task whose procedure replaces the plan review is asked the scope its close-out asks before it
// does anything: a file out of it refused by name, the work left as it stood; the file taken out, the work is handed in, its box left
// open. A resume is asked it too, of what its builder added since the stop.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_file_out_of_a_procedure_task_s_scope_refuses_its_hand_in_by_name() {
    let (fx, tree) = super::at_hand_in("hand-in-procedure-scope");
    put(&fx.root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    let line = "- [ ] T1 [procedure: conv] `X_Y` converted\n";
    put(&fx.root, "specs/449-x/tasks.md", line);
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
    let filed = format!("{line}- [ ] T2 found and left\n");
    put(&tree, "specs/449-x/tasks.md", &filed);
    let status = git(&tree, &["status", "--porcelain"]);
    refused("T1: rust/held.rs is outside docs/process/X_Y/");
    assert_eq!(git(&tree, &["status", "--porcelain"]), status);
    // a work git cannot read refuses, never clears: here the index held by another process
    let lock = tree.join(git(&tree, &["rev-parse", "--git-path", "index.lock"]));
    std::fs::write(&lock, "").unwrap();
    let unread = out_of_scope(&tree, "449", &args[..1]);
    std::fs::remove_file(&lock).unwrap();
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
