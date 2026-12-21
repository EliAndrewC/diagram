// A carry's plan review record merged beside the merged plan (451 T495): the verdict on the text the plan holds is kept, though the
// clone's git config defines the record's driver - which, given no plan, gives a same-day tie to the incoming side.

use serde_json::{json, Value};

use super::super::apply::{apply, Applied};
use super::super::{resolve_all, Form};
use super::{carried, commit, git, trees, REVIEW};

const PLAN: &str = "specs/451-x/plan.md";
const KEY: &str = "### T5 Approach (checklist part A)";
const STUB: &str = "### T5 Approach (checklist part A)\n\n1. **The goal, in the world.** <the place as it should be>\n";
const FILLED: &str = "### T5 Approach (checklist part A)\n\n1. **The goal, in the world.** The ticks refuse only what is owed.\n";

fn plan(block: &str) -> String {
    format!("# Plan\n\n{block}")
}

// A record whose one block entry is a verdict on `block`'s text.
fn record(block: &str, verdict: &str) -> String {
    let sha = l7r_base::sha256::hex(block.as_bytes());
    let v = json!({"blocks": {KEY: {"sha256": sha, "verdict": verdict, "reviewed": "2026-11-27"}}});
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

#[test]
fn a_carry_keeps_the_verdict_on_the_text_the_merged_plan_holds() {
    // RED FIRST (451 T495, 2026-11-27): before the pick's driver was failed, this carry is clean and the record holds the builder's
    // BLOCKED on the stub - the driver here, `cp %B %A`, takes the incoming side, as the real one does a same-day tie - T310's
    // carry, cec429b447, over the clone's CLEAR on T475's filled Approach
    let (_dir, root, builder) = trees("carry-record-held");
    git(&root, &["config", "merge.plan-review.driver", "cp %B %A"]);
    commit(
        &root,
        "the stub",
        &[
            (
                ".gitattributes",
                "specs/*/plan-review.json merge=plan-review\n",
            ),
            (PLAN, &plan(STUB)),
        ],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T6: code, its tree's review of T5's stub",
        &[
            ("rust/six.rs", "fn six() {}\n"),
            (REVIEW, &record(STUB, "BLOCKED")),
        ],
    );
    commit(
        &root,
        "T5 filled and reviewed",
        &[(PLAN, &plan(FILLED)), (REVIEW, &record(FILLED, "CLEAR"))],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let got: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(REVIEW)).unwrap()).unwrap();
    assert_eq!(got["blocks"][KEY]["verdict"], "CLEAR", "{out}");
    assert_eq!(
        std::fs::read_to_string(root.join(PLAN)).unwrap(),
        plan(FILLED)
    );
}

#[test]
fn a_plan_both_sides_changed_is_merged_first_and_its_text_decides_the_record() {
    // the builder adds T6's section after T5's stub as the clone fills it: plan.md stops too, merged by section in the same pass,
    // each side's verdict on T5's block as that side's plan held it (a blank line before the next heading)
    let (_dir, root, builder) = trees("carry-record-both");
    commit(&root, "the stub", &[(PLAN, &plan(STUB))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let six = "### T6 (six)\n\n- **Approach**: six.\n";
    commit(
        &builder,
        "T6",
        &[
            ("rust/six.rs", "fn six() {}\n"),
            (PLAN, &format!("{}\n{six}", plan(STUB))),
            (REVIEW, &record(&format!("{STUB}\n"), "BLOCKED")),
        ],
    );
    commit(
        &root,
        "T5 filled and reviewed",
        &[
            (PLAN, &format!("{}\n", plan(FILLED))),
            (REVIEW, &record(&format!("{FILLED}\n"), "CLEAR")),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.contains("plan.md (by section)"), "{out}");
    let got: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(REVIEW)).unwrap()).unwrap();
    assert_eq!(got["blocks"][KEY]["verdict"], "CLEAR", "{out}");
}

// A task's unfilled template sections, and a section as its task's builder fills it.
fn stub(task: &str) -> String {
    format!("### {task} (<why: the finding or measurement that files it>)\n\n- **Approach**: <what changes>.\n\n### {task} Approach (checklist part A)\n\n1. **The goal, in the world.** <the place as it should be>\n\n")
}

fn section(task: &str) -> String {
    format!("### {task} (why)\n\n- **Approach**: done.\n\n")
}

fn verdict(sha: &str, verdict: &str, day: &str) -> Value {
    json!({"sha256": sha, "section_sha256": sha, "verdict": verdict, "reviewed": day})
}

#[test]
fn a_carry_takes_the_clones_side_of_every_entry_that_is_not_the_commits_own() {
    // RED FIRST (461 T147; batch 461-16 attempt 1 and T126's hand-in, 2026-11-28): before the commit's own entries were told from
    // the rest, the record kept the tree's verdicts on T94's unfilled stub - the heading the clone had since renamed as the incoming
    // side's addition, the Approach on the same-day tie - and T9's, and the first pass refused `(removed) ### T94 ...` twice
    let (_dir, root, builder) = trees("carry-record-own");
    let (stub_head, approach) = (
        "### T94 (<why: the finding or measurement that files it>)",
        "### T94 Approach (checklist part A)",
    );
    let rest = format!("{}{}{}", section("T7"), section("T9"), stub("T101"));
    let was = json!({"blocks": {}, "tasks": {
        "T7": verdict("t7", "BLOCKED", "2026-11-27"), "T9": verdict("t9", "BLOCKED", "2026-11-27")}});
    commit(
        &root,
        "the stubs",
        &[
            (PLAN, &format!("# Plan\n\n{}{rest}", stub("T94"))),
            (REVIEW, &(was.to_string() + "\n")),
        ],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    // the tree's review wrote an entry for every block it read, and cleared T7's and T9's sections as they stood
    let mut theirs = was.clone();
    theirs["blocks"][stub_head] = verdict("t94-stub-head", "CLEAR", "2026-11-28");
    theirs["blocks"][approach] = verdict("t94-stub-approach", "CLEAR", "2026-11-28");
    theirs["blocks"]["### T101 (why)"] = verdict("t101", "CLEAR", "2026-11-28");
    for t in ["T7", "T9", "T101"] {
        theirs["tasks"][t] = verdict(&t.to_lowercase(), "CLEAR", "2026-11-28");
    }
    let filled = rest.replace(&stub("T101"), &section("T101"));
    commit(
        &builder,
        "T101, T7: code",
        &[
            ("rust/lane.rs", "fn lane() {}\n"),
            (PLAN, &format!("# Plan\n\n{}{filled}", stub("T94"))),
            (REVIEW, &(theirs.to_string() + "\n")),
        ],
    );
    // the commit is kept for T7 (handed in, on a task branch led by another feature's task, 463 T153) and T101 (a hand-in
    // standing); another feature's T9 names nothing here. T7's section the commit does not change, so its verdict is the commit's
    // own only through the branch (review f230: a branch under `refs/l7r/` no reader lists left this case unexercised)
    for refname in [
        "refs/heads/task/462-T9+451-T7",
        "refs/l7r/hand-in/451-T101",
        "refs/l7r/done/462-T9",
    ] {
        git(&builder, &["update-ref", refname, "HEAD"]);
    }
    // the clone meanwhile filled T94 under a new heading, landed it and archived it out of plan.md
    let mut ours = was.clone();
    ours["blocks"]["### T94 (the reader named it)"] = verdict("t94-head", "CLEAR", "2026-11-28");
    ours["blocks"][approach] = verdict("t94-approach", "CLEAR", "2026-11-28");
    ours["tasks"]["T94"] = verdict("t94", "CLEAR", "2026-11-28");
    commit(
        &root,
        "T94 landed and archived",
        &[
            (PLAN, &format!("# Plan\n\n{rest}")),
            (REVIEW, &(ours.to_string() + "\n")),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let got: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(REVIEW)).unwrap()).unwrap();
    assert!(got["blocks"].get(stub_head).is_none(), "{got}");
    assert_eq!(got["blocks"][approach], ours["blocks"][approach]);
    assert_eq!(got["tasks"]["T94"], ours["tasks"]["T94"]);
    assert_eq!(got["blocks"]["### T101 (why)"]["verdict"], "CLEAR");
    assert_eq!(got["tasks"]["T101"]["verdict"], "CLEAR");
    assert_eq!(got["tasks"]["T7"]["verdict"], "CLEAR");
    assert_eq!(got["tasks"]["T9"]["verdict"], "BLOCKED");
    assert_eq!(
        std::fs::read_to_string(root.join(PLAN)).unwrap(),
        format!("# Plan\n\n{filled}")
    );
}

// 499 T07: an apply stopped on a code conflict leaves the record unmerged, the tree's file showing its merge. The record the rules make
// once the conflict is resolved, the tree's file then holding what `tree` makes of the text shown.
fn resumed(tag: &str, tree: &dyn Fn(&str) -> String) -> Value {
    let (_dir, root, builder) = trees(tag);
    commit(
        &root,
        "the stub",
        &[(PLAN, &plan(STUB)), ("rust/six.rs", "fn six() {}\n")],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T5",
        &[
            ("rust/six.rs", "fn mine() {}\n"),
            (PLAN, &plan(FILLED)),
            (REVIEW, &record(FILLED, "BLOCKED")),
        ],
    );
    let other = json!({"blocks": {"### T9 (nine)": verdict("t9", "CLEAR", "2026-11-27")}});
    commit(
        &root,
        "another's",
        &[
            ("rust/six.rs", "fn theirs() {}\n"),
            (REVIEW, &other.to_string()),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    git(&root, &["fetch", "-q", &builder.to_string_lossy(), "HEAD"]);
    let stopped = apply(&root, &sha, false).unwrap();
    assert!(matches!(stopped, Applied::Conflict(_)), "{stopped:?}");
    let shown = std::fs::read_to_string(root.join(REVIEW)).unwrap();
    std::fs::write(root.join(REVIEW), tree(&shown)).unwrap();
    git(&root, &["add", "--", "rust/six.rs"]);
    let done = resolve_all(&root, &[REVIEW.to_owned()], &sha, Form::NoCommit).unwrap();
    assert_eq!(done, Ok(vec![format!("{REVIEW} (the record's merge)")]));
    serde_json::from_str(&std::fs::read_to_string(root.join(REVIEW)).unwrap()).unwrap()
}

#[test]
fn a_verdict_recorded_while_the_record_stood_unmerged_is_kept() {
    // round 2's CLEAR on the same text and day as the commit's BLOCKED, with the round's own row
    let got = resumed("carry-record-tree", &|shown| {
        let mut v: Value = serde_json::from_str(shown).unwrap();
        let cleared: Value = serde_json::from_str(&record(FILLED, "CLEAR")).unwrap();
        v["blocks"][KEY] = cleared["blocks"][KEY].clone();
        v["block_reviews"] = json!([{"verdict": "CLEAR"}]);
        v.to_string()
    });
    assert_eq!(got["blocks"][KEY]["verdict"], "CLEAR", "{got}");
    assert_eq!(got["blocks"]["### T9 (nine)"]["verdict"], "CLEAR", "{got}");
    assert_eq!(got["block_reviews"], json!([{"verdict": "CLEAR"}]));
}

#[test]
fn a_tree_s_record_that_says_nothing_leaves_the_three_sides_merge() {
    for (tag, text) in [
        ("as-shown", None),
        ("blank", Some("\n")),
        ("marked", Some("<<<<<<< ours\n")),
    ] {
        let got = resumed(&format!("carry-record-{tag}"), &|shown| {
            text.unwrap_or(shown).to_owned()
        });
        assert_eq!(got["blocks"][KEY]["verdict"], "BLOCKED", "{tag}: {got}");
        assert_eq!(got["blocks"]["### T9 (nine)"]["verdict"], "CLEAR", "{tag}");
    }
}
