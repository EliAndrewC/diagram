// The hand-in's first pass asked by the hand-in itself, end to end: what refuses a hand-in - a plan review, a ledger row, a
// Decisions list owed - and what each kind of builder still owes when it hands in.

use super::*;
use l7r_gate_core::ci::fixtures::plan_files;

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
    super::at_head(tree);
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, ("449 T1: the work", "", ""), &|a| {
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

// The hand-in refused by a task's own tick, nothing committed, the tree still held, the reason said.
pub(super) fn refused_by_the_tick(fx: &Fx, said: &Reply, reason: &str) {
    let head = "hand-in: refused by the tick - nothing committed";
    nothing_done(&fx.root, said, 2, head);
    has(&said.stderr, reason);
    assert!(!holds(&fx.root, &format!("{REFS_DONE}449-T1")));
}

pub(super) const REFS_DONE: &str = "refs/heads/task/";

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
    };
    let why = super::super::first_pass(None, ("", ""), &asked).join("\n");
    has(&why, "no single feature 9001 with a task in ");
    has(&why, "make builder-done T=T01 F=<feature>");
    // through the hand-in, nothing committed
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    super::at_head(&tree);
    let asking = super::super::asking(None, String::new(), "");
    let said = run(&args, &tree, ("9001 T01: the work", "", ""), &asking);
    nothing_done(&root, &said, 2, "no single feature 9001");
    // a pass that raises, the lane's own over its fix-up: no repository where it is rooted
    let (mut fx, tree) = at_hand_in("hand-in-raise");
    fx.land.root = fx.land.root.at(fx.dir.join("none"));
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "fixup",
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "the first pass could not be asked: ",
    );
}

// The first pass lists what changed in the tree once for all it asks. Would catch each question asking git for it again.
#[test]
fn the_first_pass_lists_the_tree_once() {
    let (fx, tree) = at_hand_in("hand-in-pass-scans");
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "",
    };
    let _ = l7r_base::untracked::scans();
    let _ = pass(&fx.land, &asked);
    assert_eq!(l7r_base::untracked::scans(), 1);
}

// The fixture's hand-in with T1's plan section the unfilled stub (`make task-add`'s), the approach checklist beside it and the
// tree's builder briefed as `kind` on the pool's log (none where empty), as `make builder-brief` logs it.
fn briefed_as(tag: &str, kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = at_hand_in(tag);
    let stub = l7r_gate_plan::plan::template::stubs("T1")[1].clone();
    plan_files(
        &tree.join("specs/open/features/449-x"),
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
            &["show", "--name-only", "--format=", "refs/heads/task/449-T1"],
        ),
        "rust/held.rs",
    );
}

// A tree of `kind` holding the feature's last open box.
fn last(kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = briefed_as(&format!("hand-in-{kind}-last"), kind);
    l7r_gate_core::ci::fixtures::tick(&tree, "specs/open/features/449-x", &["T2"]);
    (fx, tree)
}

// A build half's hand-in of the feature's last open box is not asked the feature-close check (`report.md` owed), which its closing
// half answers. The landing still asks it, and any other kind's hand-in writes the report itself (`closing.rs`).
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
            &l7r_gate_land_run::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, CLOSE);
    landed(&handed_in(&fx, &tree));
}

// A measurement's record written in `tree`, and the message that says what it completes.
fn measured(tree: &Path) {
    let at = "docs/process/NO_POLLING/measurements/2026-11-27/x/results.md";
    put(tree, at, "| a | 1 s |\n");
}
const COMPLETED: &str = "449 T1: the work\n\nCompletes: T1\n";

// The feature-close ask's refusal.
const CLOSE: &str = "this tick would close the feature, and:\n  449-x has no report.md";

// What T1's own tick in `tree` refuses of a hand-in with `msg`, "" where it ticks. [`a_fix_still_owes_the_section_at_hand_in`] shows a whole
// hand-in refused by it.
fn tick_refuses(tree: &Path, msg: &str) -> String {
    let args = ["T1".to_owned(), "449".to_owned()];
    let (guard, model) = ("", "");
    let words = super::Words { msg, guard, model };
    let f = super::super::builder_done::found(&args, tree, words).unwrap();
    let pairs = super::super::own_tick::closed(&f, msg);
    assert_eq!(pairs, [("449".to_owned(), "T1".to_owned())]);
    let changed = super::super::wording::against(tree, "HEAD");
    let write = |_: &Path, feature: &str| panic!("{feature}'s report written");
    super::super::own_tick::ticked(tree, &pairs, &changed, None, &write, &|_, _| ())
        .err()
        .unwrap_or_default()
}

// A tree of `kind`, "" one never briefed, refused by its tick for the section it owes.
fn owes_its_section(kind: &str) {
    let (_fx, tree) = briefed_as(&format!("hand-in-owed-{}", kind.len()), kind);
    has(&tick_refuses(&tree, "449 T1: the work"), UNREVIEWED);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_fix_still_owes_the_section_at_hand_in() {
    let (fx, tree) = briefed_as("hand-in-owed-fix", "fix");
    refused_by_the_tick(&fx, &handed_in(&fx, &tree), UNREVIEWED);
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
    let (_fx, tree) = briefed_as("hand-in-owed-measurement", "measurement");
    measured(&tree);
    has(&tick_refuses(&tree, COMPLETED), UNREVIEWED);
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
            &l7r_gate_land_run::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, UNREVIEWED);
    has(&stops, NO_APPROACH);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_measurement_hands_in_its_record_beside_its_section() {
    let (fx, tree) = briefed_as("hand-in-measurement", "measurement");
    let said = hand(&fx, &tree, COMPLETED);
    let none = "a measurement hands in its record beside its plan section, and the work holds none in docs/process/<IDENT>/measurements/ or its feature's measurements/";
    refused_by_the_first_pass(&fx, &said, none);
    measured(&tree);
    // the record written, the stub section is still refused, by the tick
    refused_by_the_tick(&fx, &hand(&fx, &tree, COMPLETED), UNREVIEWED);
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
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "a measurement's record could not be looked for: git diff --cached --name-only no-such-base -- failed",
    );
}

// A message that lists its decisions.
const LISTED: &str = "449 T1: the work\n\nDecisions:\n- the knob's default: the GM's words\n";

// The tree's work handed in under the message `msg`.
fn hand(fx: &Fx, tree: &Path, msg: &str) -> Reply {
    super::at_head(tree);
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, (msg, "", ""), &|a| pass(&fx.land, a))
}

// The review tier `builder` at the hand-in: a fix with no plan section reviewed and a Decisions list in its message is refused for the
// section.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_refused_at_builder() {
    let (_fx, tree) = briefed_as("hand-in-tier-builder", "fix");
    has(&tick_refuses(&tree, LISTED), UNREVIEWED);
}

// Past that tier it is accepted, and a message with no list is refused for the list.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_accepted_at_develop_to_main() {
    let (fx, tree) = briefed_as("hand-in-tier-main", "fix");
    l7r_os::testkit::knobs::write(
        &fx.root,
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
