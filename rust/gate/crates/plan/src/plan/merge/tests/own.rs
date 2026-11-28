//! The carried commit's own entries alone are its side's (461 T147): the two refusals of 2026-11-28 in small, with their real keys -
//! T101's done commit carried by the lane (8ebe07a70c onto 5a9b463df7, batch 461-16) and T126's hand-in (7d2dff5b3f onto 9e9c7051ff),
//! each bringing its tree's review of T94's unfilled stub over a main that had filled, landed and archived T94.

use serde_json::{json, Value};

use super::super::{merge_beside, merge_carried, Carried};
use super::entry;

const STUB_HEAD: &str = "### T94 (<why: the finding or measurement that files it>)";
const FILLED_HEAD: &str = "### T94 (461 T81's Found and left: the reader named an unlisted task)";
const APPROACH: &str = "### T94 Approach (checklist part A)";
const OWN_HEAD: &str = "### T101 (the lane's batches of one)";
const OWN_APPROACH: &str = "### T101 Approach (checklist part A)";
const KNOBS: &str = "#### The knobs";

fn stub(task: &str) -> String {
    format!("### {task} (<why: the finding or measurement that files it>)\n\n- **Approach**: <what changes>.\n\n### {task} Approach (checklist part A)\n\n1. **The goal, in the world.** <the place as it should be>\n\n")
}

fn filled(head: &str, task: &str, goal: &str) -> String {
    format!("{head}\n\n- **Approach**: {goal}.\n\n{KNOBS}\n\nnone.\n\n### {task} Approach (checklist part A)\n\n1. **The goal, in the world.** {goal}\n\n")
}

fn plan(sections: &[String]) -> String {
    format!("# Plan\n\n## Summary\n\nthe lane.\n\n{}", sections.concat())
}

fn own() -> String {
    filled(OWN_HEAD, "T101", "a batch is every waiting hand-in")
}

/// The commit's parent: T94's and T101's stubs. The commit: T94's stub as it was, T101 filled.
fn sides() -> (String, String) {
    (
        plan(&[stub("T94"), stub("T101")]),
        plan(&[stub("T94"), own()]),
    )
}

/// Main at the carry: T94 filled, landed and archived out of plan.md (`archived`), or still standing filled.
fn main_plan(archived: bool) -> String {
    if archived {
        return plan(&[own()]);
    }
    plan(&[filled(FILLED_HEAD, "T94", "the reader names it"), own()])
}

fn summary() -> Value {
    json!({"feature": "461-x", "blocks": {"## Summary": entry("s0", "CLEAR", "2026-11-20")}, "tasks": {}})
}

fn task(sha: &str, verdict: &str) -> Value {
    json!({"section_sha256": sha, "verdict": verdict, "reviewed": "2026-11-28"})
}

/// Ours: main's verdicts on T94 filled. Theirs: the tree's review, an entry for every block it read - T94's stub among its own.
fn records() -> (Value, Value, Value) {
    let (mut ours, mut theirs) = (summary(), summary());
    ours["blocks"][FILLED_HEAD] = entry("t94-filled-head", "CLEAR", "2026-11-28");
    ours["blocks"][APPROACH] = entry("t94-filled-approach", "CLEAR", "2026-11-28");
    ours["tasks"]["T94"] = task("t94-filled", "CLEAR");
    theirs["blocks"][STUB_HEAD] = entry("t94-stub-head", "CLEAR", "2026-11-28");
    theirs["blocks"][APPROACH] = entry("t94-stub-approach", "CLEAR", "2026-11-28");
    theirs["blocks"][OWN_HEAD] = entry("t101-head", "CLEAR", "2026-11-28");
    theirs["blocks"][OWN_APPROACH] = entry("t101-approach", "CLEAR", "2026-11-28");
    theirs["tasks"]["T101"] = task("t101", "CLEAR");
    (summary(), ours, theirs)
}

/// The three records merged, beside the merged plan alone (the rule before 461 T147) or as a carry that knows `beside`.
fn merge(records: &(Value, Value, Value), plan: Option<&str>, beside: Option<&Carried>) -> Value {
    let (b, o, t) = records;
    merge_beside(&b.to_string(), &o.to_string(), &t.to_string(), plan, beside).unwrap()
}

fn carried(records: &(Value, Value, Value), merged: &str, tasks: &[String]) -> Value {
    let (base, theirs) = sides();
    let beside = Carried {
        plan: merged,
        base: &base,
        theirs: &theirs,
        tasks,
    };
    merge(records, None, Some(&beside))
}

/// What both real cases must come to: main's T94 entries whole, no entry for the stub heading main renamed, the commit's own kept.
fn holds_mains_side(got: &Value, ours: &Value, theirs: &Value) {
    assert!(got["blocks"].get(STUB_HEAD).is_none(), "{got}");
    assert_eq!(got["blocks"][APPROACH], ours["blocks"][APPROACH]);
    assert_eq!(got["blocks"][FILLED_HEAD], ours["blocks"][FILLED_HEAD]);
    assert_eq!(got["tasks"]["T94"], ours["tasks"]["T94"]);
    for key in [OWN_HEAD, OWN_APPROACH] {
        assert_eq!(got["blocks"][key], theirs["blocks"][key], "{key}");
    }
    assert_eq!(got["tasks"]["T101"], theirs["tasks"]["T101"]);
    assert_eq!(got["blocks"]["## Summary"], ours["blocks"]["## Summary"]);
}

#[test]
fn a_lanes_carry_keeps_mains_entries_for_a_stub_main_filled_and_archived() {
    // RED FIRST (2026-11-28, batch 461-16 attempt 1): beside the merged plan alone, the stub heading's entry is kept as the incoming
    // side's addition and the Approach's goes to it on the same-day tie - the two `(removed)` blocks the first pass refused
    let all = records();
    let merged = main_plan(true);
    let old = merge(&all, Some(&merged), None);
    assert_eq!(old["blocks"][STUB_HEAD], all.2["blocks"][STUB_HEAD]);
    assert_eq!(old["blocks"][APPROACH], all.2["blocks"][APPROACH]);
    // no ref names the commit's tasks: its own are what its plan changed against its parent's
    holds_mains_side(&carried(&all, &merged, &[]), &all.1, &all.2);
}

#[test]
fn a_hand_in_keeps_mains_entries_for_a_stub_main_filled_and_renamed() {
    // RED FIRST (2026-11-28, 461 T126's hand-in): the same two entries, the merged plan holding T94 filled under its new heading
    let all = records();
    let merged = main_plan(false);
    let old = merge(&all, Some(&merged), None);
    assert_eq!(old["blocks"][STUB_HEAD], all.2["blocks"][STUB_HEAD]);
    let named = ["T101".to_owned()];
    holds_mains_side(&carried(&all, &merged, &named), &all.1, &all.2);
}

#[test]
fn a_stub_the_commit_removed_is_its_own_and_its_entry_goes_with_it() {
    // T102 built inside T101's section (`inside.rs`): the commit's plan drops T102's stub, its record the stub's entries
    let base = plan(&[stub("T101"), stub("T102")]);
    let theirs = plan(&[own()]);
    let gone = "### T102 Approach (checklist part A)";
    let mains = "### T200 (main's)";
    let mut was = summary();
    was["blocks"][gone] = entry("t102-stub", "CLEAR", "2026-11-27");
    was["tasks"]["T102"] = task("t102-stub", "CLEAR");
    let mut ours = was.clone();
    ours["blocks"][mains] = entry("t200", "CLEAR", "2026-11-28");
    let mut their = summary();
    their["blocks"][OWN_HEAD] = entry("t101-head", "CLEAR", "2026-11-28");
    let named = ["T101".to_owned()];
    let beside = Carried {
        plan: &theirs,
        base: &base,
        theirs: &theirs,
        tasks: &named,
    };
    let got = merge(&(was, ours.clone(), their.clone()), None, Some(&beside));
    assert!(got["blocks"].get(gone).is_none(), "{got}");
    assert!(got["tasks"].get("T102").is_none(), "{got}");
    assert_eq!(got["blocks"][OWN_HEAD], their["blocks"][OWN_HEAD]);
    assert_eq!(got["blocks"][mains], ours["blocks"][mains]);
}

#[test]
fn a_named_tasks_unchanged_text_is_still_its_own() {
    // the commit's parent already held T101 filled (a closing half's): the commit changes no word of it, and its review's verdicts
    // on the heading and the block inside the section are its own, as is the task's - where T94's block is not
    let both = plan(&[stub("T94"), own()]);
    let mut was = summary();
    let mut their = summary();
    for key in [OWN_HEAD, KNOBS, APPROACH] {
        was["blocks"][key] = entry("the-text", "BLOCKED", "2026-11-27");
        their["blocks"][key] = entry("the-text", "CLEAR", "2026-11-28");
    }
    was["tasks"]["T101"] = task("t101", "BLOCKED");
    their["tasks"]["T101"] = task("t101", "CLEAR");
    let all = (was.clone(), was, their);
    let merged = |tasks: &[String]| {
        let beside = Carried {
            plan: &both,
            base: &both,
            theirs: &both,
            tasks,
        };
        merge(&all, None, Some(&beside))
    };
    let got = merged(&["T101".to_owned()]);
    for key in [OWN_HEAD, KNOBS] {
        assert_eq!(got["blocks"][key]["verdict"], "CLEAR", "{key}");
    }
    assert_eq!(got["tasks"]["T101"]["verdict"], "CLEAR");
    assert_eq!(got["blocks"][APPROACH]["verdict"], "BLOCKED");
    // named by no ref, nothing of an unchanged plan is the commit's
    let got = merged(&[]);
    assert_eq!(got["blocks"][OWN_HEAD]["verdict"], "BLOCKED");
    assert_eq!(got["tasks"]["T101"]["verdict"], "BLOCKED");
}

#[test]
fn an_entry_main_lacks_is_kept_only_on_the_text_the_merged_plan_holds() {
    // T94's stub still stands on main, unreviewed there: the tree's verdict on that very text is kept, one on another text is not
    let (base, theirs) = sides();
    let (blocks, _) = super::super::digests::of(&theirs);
    let digest = blocks.iter().find(|b| b.0 == STUB_HEAD).unwrap().1.clone();
    let mut their = summary();
    their["blocks"][STUB_HEAD] = entry(&digest, "CLEAR", "2026-11-28");
    their["blocks"][APPROACH] = entry("another-text", "CLEAR", "2026-11-28");
    let beside = Carried {
        plan: &theirs,
        base: &base,
        theirs: &theirs,
        tasks: &[],
    };
    let all = (summary(), summary(), their.clone());
    let got = merge(&all, None, Some(&beside));
    assert_eq!(got["blocks"][STUB_HEAD], their["blocks"][STUB_HEAD]);
    assert!(got["blocks"].get(APPROACH).is_none(), "{got}");
    // the driver's form, its files merged in place
    let dir = crate::checks::scratch("plan-merge-own");
    let (bf, of, tf) = (dir.join("O"), dir.join("A"), dir.join("B"));
    for (file, v) in [(&bf, &all.0), (&of, &all.1), (&tf, &all.2)] {
        std::fs::write(file, v.to_string()).unwrap();
    }
    assert_eq!(merge_carried(&bf, &of, &tf, None, Some(&beside)).code, 0);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&of).unwrap()).unwrap();
    assert_eq!(v, got);
}

#[test]
fn a_block_whose_heading_only_mentions_a_named_task_is_not_its_own() {
    // T55 has no section of its own: the heading that mentions it is the notes', and the tree's verdict on it gives way to main's
    let notes = "## Notes on what T55 left";
    let both = format!("# Plan\n\n{notes}\n\nwords.\n");
    let mut was = summary();
    was["blocks"][notes] = entry("notes", "BLOCKED", "2026-11-27");
    let mut their = was.clone();
    their["blocks"][notes] = entry("notes", "CLEAR", "2026-11-28");
    let named = ["T55".to_owned()];
    let beside = Carried {
        plan: &both,
        base: &both,
        theirs: &both,
        tasks: &named,
    };
    let got = merge(&(was.clone(), was, their), None, Some(&beside));
    assert_eq!(got["blocks"][notes]["verdict"], "BLOCKED");
}
