// A carry's plan review record is merged beside the merged plan: the verdict on the text that the plan holds is kept, even where the
// clone's git config defines the record's driver, which is given no plan and settles a same-day tie for the incoming side.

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

// A record whose one block entry is a verdict on the text of `block`.
fn record(block: &str, verdict: &str) -> String {
    let sha = l7r_base::sha256::hex(block.as_bytes());
    let v = json!({"blocks": {KEY: {"sha256": sha, "verdict": verdict, "reviewed": "2026-11-27"}}});
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

#[test]
fn a_carry_keeps_the_verdict_on_the_text_the_merged_plan_holds() {
    // The driver here, `cp %B %A`, takes the incoming side, as the real one does in a same-day tie. This test catches a pick that lets
    // the driver run: the record would hold the builder's BLOCKED on the stub over the clone's CLEAR on the filled Approach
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
    // The builder adds T6's section after T5's stub while the clone fills the stub in. plan.md then stops too and is merged by section
    // in the same pass, with each side's verdict on T5's block as that side's plan held it, a blank line before the next heading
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

// A task's unfilled template sections. The function below it gives a section as the task's builder fills it.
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
    // Of the commit's side, the record must take only the verdicts that are the commit's own; every other entry is the clone's. This
    // test catches one that takes in what the tree's review wrote on other tasks' sections: T9's, and T94's unfilled stub, whose
    // heading the clone has renamed since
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
    // the tree's review wrote an entry for every block it read, and cleared the sections of T7 and T9 as they stood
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
    // The commit is kept for T7, handed in on a task branch that another feature's task leads, and for T101, whose hand-in stands. The
    // other feature's T9 names nothing here. The commit does not change T7's section, so only the branch makes that verdict its own.
    for refname in [
        "refs/heads/task/462-T9+451-T7",
        "refs/l7r/hand-in/451-T101",
        "refs/l7r/done/462-T9",
    ] {
        git(&builder, &["update-ref", refname, "HEAD"]);
    }
    // meanwhile the clone filled T94 under a new heading, landed it and archived it out of plan.md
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

// An apply that stopped on a code conflict leaves the record unmerged, with its merge shown in the tree's file. Returns the record that
// the rules make once the conflict is resolved, the tree's file by then holding what `tree` makes of the text shown.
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
    // a later round's CLEAR on the text that the commit has as BLOCKED, of the same day, with that round's own row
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
