// The hand-in's first pass asked by the hand-in itself, end to end: what refuses a hand-in - a plan review, a ledger row, a
// Decisions list owed - and what each kind of builder still owes when it hands in.

use super::*;

// A landing's fixture (`fx`: its tools stubbed, its in-process asks faked) with a pool tree off its clone held by 449 T1, the
// landing re-rooted at that tree, as [`super::super::first_pass`] roots it.
pub(super) fn at_hand_in(tag: &str) -> (Fx, PathBuf) {
    let mut fx = world::landing(tag);
    let tree = fx.dir.join("t1");
    git(
        &fx.root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "449".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    register(&fx.root, held);
    fx.land.root = fx.land.root.at(tree.clone());
    put(&tree, "rust/held.rs", "fn held() {}\n");
    (fx, tree)
}

// `make builder-done T=T1 F=449` with the real first pass over the fixture's landing.
pub(super) fn handed_in(fx: &Fx, tree: &Path) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, ("449 T1: the work", "", ""), &CLONE, &|a| {
        pass(&fx.land, a)
    })
}

// The hand-in refused by its first pass, nothing committed, the tree still held, the reason said with its command.
pub(super) fn refused_by_the_first_pass(fx: &Fx, said: &Reply, reason: &str) {
    nothing_done(
        &fx.root,
        said,
        2,
        "hand-in: refused by the first pass - nothing committed",
    );
    has(&said.stderr, reason);
    assert!(!holds(&fx.root, &format!("{REFS_DONE}449-T1")));
}

pub(super) const REFS_DONE: &str = "refs/l7r/done/";

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_hand_in_whose_plan_review_is_owed_is_refused_with_its_command() {
    let (fx, tree) = at_hand_in("hand-in-plan-owed");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    // plan-gate.sh asked over the hand-in's delta: the working tree against the base it stands on
    let line = format!("{} {base}", tool("gates/plan-gate.sh"));
    fx.answer(&line, "rc", "1");
    fx.answer(
        &line,
        "out",
        "T1's plan review is owed - make plan-delta F=449\n",
    );
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(
        &fx,
        &said,
        "plan-gate.sh: T1's plan review is owed - make plan-delta F=449",
    );
    // answered, the next run commits on the base with the work
    std::fs::remove_file(fx.stub.join(format!("{}.rc", key(&line)))).unwrap();
    let resumed = handed_in(&fx, &tree);
    landed(&resumed);
    let names = git(
        &fx.root,
        &[
            "show",
            "--name-only",
            "--format=",
            &format!("{REFS_DONE}449-T1"),
        ],
    );
    has(&names, "rust/held.rs");
    let parent = git(&fx.root, &["rev-parse", &format!("{REFS_DONE}449-T1^")]);
    assert_eq!(parent, base);
}

#[test]
fn a_hand_in_whose_ledger_row_is_owed_is_refused_with_its_command_and_runs_no_coverage() {
    let (fx, tree) = at_hand_in("hand-in-ledger-owed");
    *fx.answers.ledger.borrow_mut() = "| ? | a pass |\n".to_owned();
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(
        &fx,
        &said,
        "review passes with no ledger row - make ledger-owed WRITE=",
    );
    // the first pass at a hand-in asks no coverage run, nor the gate, and asks the push's table over the builder's tree, never the
    // clone's
    let log = fx.log();
    let clone = fx.root.display().to_string();
    has(
        &log,
        &push_call(&fx).replace(&clone, &tree.display().to_string()),
    );
    let runs = |w: &str| ["cover", "crate-checks", "done", "rust"].contains(&w);
    assert!(!log.split_whitespace().any(runs), "{log}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_first_pass_that_cannot_be_asked_refuses_never_clears() {
    // no spec directory for the feature in the tree: the real pass, rooted at the tree as the process roots it
    let (_dir, root, tree) = pool("hand-in-no-spec");
    let tasks = ["T01".to_owned()];
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "9001",
        tasks: &tasks,
        note: "9001 T01: the work",
        message: "9001 T01: the work",
        kind: "",
        staged: false,
    };
    let why = super::super::first_pass(None, ("", ""), &asked).join("\n");
    has(&why, "no single feature 9001 with a tasks.md in ");
    has(&why, "make builder-done T=T01 F=<feature>");
    // through the hand-in, nothing committed
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let asking = super::super::asking(None, String::new(), "");
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "", ""),
        &CLONE,
        &asking,
    );
    nothing_done(&root, &said, 2, "no single feature 9001");
    // a pass that raises: its tasks.md unreadable as text
    let (fx, tree) = at_hand_in("hand-in-raise");
    std::fs::write(
        tree.join("specs/open/features/449-x/tasks.md"),
        b"\xff\xfe\n",
    )
    .unwrap();
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "",
        staged: false,
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "the first pass could not be asked: ",
    );
}

// The fixture's hand-in with T1's plan section the unfilled stub (`make task-add`'s), the approach checklist beside it and the
// tree's builder briefed as `kind` on the pool's log (none where empty), as `make builder-brief` logs it.
fn briefed_as(tag: &str, kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = at_hand_in(tag);
    let stub = l7r_gate_plan::plan::template::stubs("T1")[1].clone();
    put(
        &tree,
        "specs/open/features/449-x/plan.md",
        &format!("# Plan\n\n{stub}"),
    );
    put(
        &tree,
        "docs/process/approach-checklist.md",
        "## A. the approach\n\n1. one\n13. one the stub leaves unanswered\n",
    );
    if !kind.is_empty() {
        brief(&fx, &tree, kind);
    }
    (fx, tree)
}

// The pool log's one line: the tree briefed as `kind` at the review tier in force, its `tier` and `utc` as `make builder-brief`
// writes them, which the hand-in's tier reads.
fn brief(fx: &Fx, tree: &Path, kind: &str) {
    let tier = l7r_lane_facts::knobs::review_tier_at(&fx.root).word();
    let line = serde_json::json!({"utc": "2026-12-09T15:00:00Z", "event": "brief", "tree": tree, "detail": "449 T1", "kind": kind, "tier": tier});
    put(&fx.root, ".git/builder-pool.log", &format!("{line}\n"));
}

// The two asks of a stub section. The fixture's checklist holds an item 13, which no stub answers.
const UNREVIEWED: &str = "449-x's plan decisions have no current CLEAR review (feature 243)";
const NO_APPROACH: &str = "T1's Approach block leaves part A item(s) 13 unanswered";

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_hands_in_with_its_section_still_to_come() {
    let (fx, tree) = briefed_as("hand-in-build-half", "build-half");
    landed(&handed_in(&fx, &tree));
    has(
        &git(
            &fx.root,
            &["show", "--name-only", "--format=", "refs/l7r/done/449-T1"],
        ),
        "rust/held.rs",
    );
}

// A tree of `kind` holding the feature's last open box.
fn last(kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = briefed_as(&format!("hand-in-{kind}-last"), kind);
    put(
        &tree,
        "specs/open/features/449-x/tasks.md",
        "# Tasks\n\n- [ ] T1 one\n      verify: \n- [x] T2 two\n",
    );
    (fx, tree)
}

// A build half's hand-in of the feature's last open box is not asked the feature-close check (`report.md` owed), which its closing
// half answers. The landing still asks it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_of_the_feature_s_last_task_hands_in_with_its_close_still_to_come() {
    let (fx, tree) = last("build-half");
    let stops = fx
        .land
        .cheap_refusals(
            &tree.join("specs/open/features/449-x"),
            &["T1".to_owned()],
            "449 T1: the work",
            &super::super::super::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, CLOSE);
    landed(&handed_in(&fx, &tree));
}

// A fix's hand-in of the last open box is asked the feature-close check.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_fix_of_the_feature_s_last_task_is_asked_its_close_at_hand_in() {
    let (fx, tree) = last("fix");
    has(&handed_in(&fx, &tree).stderr, CLOSE);
}

// A measurement's too, since no closing half follows it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_measurement_of_the_feature_s_last_task_is_asked_its_close_at_hand_in() {
    let (fx, tree) = last("measurement");
    has(&handed_in(&fx, &tree).stderr, CLOSE);
}

// The feature-close ask's refusal.
const CLOSE: &str = "this tick would close the feature, and:\n  449-x has no report.md";

// A tree of `kind`, "" one never briefed, refused at its hand-in for the section it owes.
fn owes_its_section(kind: &str) {
    let (fx, tree) = briefed_as(&format!("hand-in-owed-{}", kind.len()), kind);
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(&fx, &said, UNREVIEWED);
    has(&said.stderr, NO_APPROACH);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_fix_still_owes_the_section_at_hand_in() {
    owes_its_section("fix");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_closing_half_still_owes_the_section_at_hand_in() {
    owes_its_section("closing-half");
}

// A measurement owes its section at the hand-in as a fix does. Its tick asks it all the same, so the hand-in asks it while the
// builder that holds the context is there to answer.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_measurement_still_owes_the_section_at_hand_in() {
    owes_its_section("measurement");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn an_unbriefed_tree_still_owes_the_section_at_hand_in() {
    owes_its_section("");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_s_tree_still_owes_its_section_at_the_landing() {
    let (fx, tree) = briefed_as("hand-in-landing-owed", "build-half");
    let d = tree.join("specs/open/features/449-x");
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &["T1".to_owned()],
            "449 T1: the work",
            &super::super::super::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, UNREVIEWED);
    has(&stops, NO_APPROACH);
}

#[test]
fn a_measurement_hands_in_its_record_beside_its_section() {
    let (fx, tree) = briefed_as("hand-in-measurement", "measurement");
    let said = handed_in(&fx, &tree);
    let none = "a measurement hands in its record beside its plan section, and the work holds none in docs/process/<IDENT>/measurements/ or its feature's measurements/";
    refused_by_the_first_pass(&fx, &said, none);
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-27/x/results.md",
        "| a | 1 s |\n",
    );
    // the record written, the stub section is still refused
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(&fx, &said, UNREVIEWED);
    assert!(!said.stderr.contains(none), "{}", said.stderr);
}

#[test]
fn a_measurement_s_record_that_cannot_be_looked_for_is_a_reason() {
    let (fx, tree) = briefed_as("hand-in-measurement-raise", "measurement");
    let asked = Asked {
        tree: &tree,
        base: "no-such-base",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "measurement",
        staged: false,
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "a measurement's record could not be looked for: git diff --cached --name-only no-such-base -- failed",
    );
}

// The base is the clone's switch record's, not the tree's own checkout's copy, and not the environment's, where a `HAND_IN_BASE=`
// is refused naming `make tiers`.
#[test]
fn the_base_is_read_from_the_clone_s_record_by_every_tree_and_never_from_the_environment() {
    use l7r_text::builder_pool::Base;
    let (dir, root, tree) = pool("hand-in-knob");
    let record = |at: &Path, base: &str| {
        let entry = format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}");
        put(at, "docs/settings/switches.json", &entry);
    };
    // no record: the default base, from the clone and from its tree
    assert_eq!(base_of(&root, None), Ok(Base::Origin));
    assert_eq!(base_of(&tree, None), Ok(Base::Origin));
    // the tree's own copy says nothing
    record(&tree, "clone");
    assert_eq!(base_of(&tree, None), Ok(Base::Origin));
    for (word, base) in [
        ("clone", Base::Clone),
        ("origin", Base::Origin),
        ("staged", Base::Staged),
    ] {
        record(&root, word);
        assert_eq!(base_of(&tree, None), Ok(base));
        assert_eq!(base_of(&root, Some("")), Ok(base));
    }
    record(&root, "soon");
    let err = base_of(&tree, None).unwrap_err();
    assert!(err.starts_with("hand-in-base takes clone, origin, staged, not \"soon\""));
    // the variable, on any record: refused, and the hand-in with it
    record(&root, "origin");
    let err = base_of(&tree, Some("clone")).unwrap_err();
    assert!(err.starts_with("HAND_IN_BASE=clone is no longer read from the environment (461 T130)"));
    assert!(err.contains("make tiers SET=hand-in-base=clone REASON="));
    // outside a repository there is no clone to read
    let err = base_of(&dir.join("nowhere"), None).unwrap_err();
    assert!(err.contains("is in no git repository: the hand-in's base cannot be read"));
    // the process's own reading: no variable in a test's environment, the record's value
    assert_eq!(super::super::base(&tree), Ok(Base::Origin));
}

// A message that lists its decisions.
const LISTED: &str = "449 T1: the work\n\nDecisions:\n- the knob's default: the GM's words\n";

// The tree's work handed in under the message `msg`.
fn hand(fx: &Fx, tree: &Path, msg: &str) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, (msg, "", ""), &CLONE, &|a| pass(&fx.land, a))
}

// The review tier `builder` at the hand-in: a fix with no plan section reviewed and a Decisions list in its message is refused for the
// section.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_refused_at_builder() {
    let (fx, tree) = briefed_as("hand-in-tier-builder", "fix");
    let said = hand(&fx, &tree, LISTED);
    refused_by_the_first_pass(&fx, &said, UNREVIEWED);
}

// Past that tier it is accepted, and a message with no list is refused for the list.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_accepted_at_develop_to_main() {
    let (fx, tree) = briefed_as("hand-in-tier-main", "fix");
    put(
        &fx.root,
        "docs/settings/switches.json",
        "{\"review-tier\": {\"state\": \"develop-to-main\"}}\n",
    );
    // briefed at develop-to-main: the tier its hand-in is judged by
    brief(&fx, &tree, "fix");
    let said = hand(&fx, &tree, "449 T1: the work");
    refused_by_the_first_pass(&fx, &said, "review-tier is develop-to-main (the task's brief line): the commit's message carries no Decisions: list");
    assert!(
        !said.stderr.contains(UNREVIEWED) && !said.stderr.contains(NO_APPROACH),
        "{}",
        said.stderr
    );
    landed(&hand(&fx, &tree, LISTED));
    let body = git(
        &fx.root,
        &["log", "-1", "--format=%B", &format!("{REFS_DONE}449-T1")],
    );
    has(&body, "Decisions:\n- the knob's default: the GM's words");
}
