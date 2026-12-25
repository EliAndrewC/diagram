// What the close-out runs at once, and what it never does: judges read their bundles beside each other, and each fix, naming and filing
// writes alone.

use serde_json::{json, Value};

use super::drift::drifted;
use super::{ends, of_type, prompt_of, scene_run, set_aside, CLAIMS};

const FAULT: &str = "rust/guard/src/guards/stray.rs::(file)#X";
const CARD: &str = "rust/guard/src/guards/confine.rs::(file)#X";
const CODE: &str = "DRIFTED - x; fix: code; effect: a safe write is refused";
const TEXT: &str = "DRIFTED - the card omits the shell; fix: claim; effect: a reader is misled";

// The labels of the calls started beside the one `label`.
fn beside(calls: &[Value], label: &str) -> Vec<String> {
    let c = calls.iter().find(|c| c["label"] == label);
    let all = c.unwrap()["beside"].as_array().unwrap().clone();
    all.iter().map(|l| l.as_str().unwrap().to_owned()).collect()
}

fn in_order(calls: &[Value], labels: &[&str]) {
    let at = |l: &&str| calls.iter().position(|c| c["label"] == **l);
    let at: Vec<Option<usize>> = labels.iter().map(at).collect();
    let ok = at.iter().all(Option::is_some) && at.is_sorted();
    assert!(ok, "{labels:?}: {at:?}");
}

// Catches a judge that waits for another it does not depend on, a fix applied beside any other call, and a claim whose text a format fix
// moved recorded with no pass after it.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.same_text_read_at_once.
#[test]
fn the_first_format_run_and_claims_pass_read_at_once_and_their_fixes_follow_one_by_one() {
    let aside = "no_history at docs/process/X/why.md (its fact is not in the verdict)";
    let scene = json!({
        "format": [2, 0],
        "apply": [1, 0, 0],
        "applied": [set_aside(&[aside]), "t", "t"],
        "facts": [{"text": "no_history: BROKEN\nAT: docs/process/X/why.md"}],
        "drift": [drifted(&[(FAULT, CODE), (CARD, TEXT)])],
        "runner": {
            "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
            "drift1 open tasks": [{"line": "NONE"}],
            "drift1 code 1 file": [{"line": "T901"}],
        },
    });
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let judge = beside(&calls, "process-drift drift1");
    assert_eq!(judge, ["process-format format1"]);
    // the filings read no text of the ident and write none, so they go beside the fix-reader
    let files = beside(&calls, "runner drift1 open tasks");
    assert_eq!(files, ["fix-reader facts1"]);
    for fix in calls.iter().filter(|c| c["type"] == "verdict-apply") {
        assert_eq!(fix["beside"], json!([]), "{fix}");
    }
    in_order(
        &calls,
        &[
            "verdict-apply apply1",
            "runner drift1 code 1 file",
            "verdict-apply apply1 facts",
            "verdict-apply applydrift1",
            "runner drift1 naming",
            "runner format2 bundle",
            "process-format format2",
            "runner triage2 bundle",
            "runner record",
        ],
    );
    let filed = |c: &&Value| c["label"] == "runner drift1 code 1 file";
    assert_eq!(calls.iter().filter(filed).count(), 1);
}

// A filing refused beside the fix-reader is the claims' stop, and nothing the reader completed is applied over it.
#[test]
fn a_filing_refused_beside_the_fix_reader_stops_at_its_own_step() {
    let aside = "no_history at docs/process/X/why.md (its fact is not in the verdict)";
    // with a fix-reader, and with nothing set aside for one
    for apply in [1, 0] {
        let scene = json!({
            "format": [2, 0],
            "apply": [apply],
            "applied": [set_aside(&[aside])],
            "facts": [{"text": "no_history: BROKEN\nAT: docs/process/X/why.md"}],
            "drift": [drifted(&[(FAULT, CODE)])],
            "runner": {
                "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
                "drift1 open tasks": [{"line": "NONE"}],
                "drift1 code 1 file": [{"ok": false, "line": "task-add: refused"}],
            },
        });
        let (result, calls) = scene_run(&json!({}), "", &scene);
        let ok = result.contains("STOPPED at step 4")
            && result.contains("rerun: 'drift1 code 1 file'")
            && result.contains("task-add: refused");
        assert!(ok, "{result}");
        assert_eq!(of_type(&calls, "verdict-apply"), 1);
    }
}

// A triage owed comes before the ident's claims are bundled, since what it names goes to that bundle; a bundle the runner skipped with no
// triage owed is made all the same.
#[test]
fn a_triage_owed_is_recorded_before_the_drift_bundle_is_made() {
    let scene = json!({
        "format": [0],
        "runner": {
            "triage1 bundle": [{"line": "BUNDLE", "path": "/c/triage"}],
            "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
        },
    });
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let triage = beside(&calls, "claims-triage triage1");
    assert_eq!(triage, ["process-format format1"]);
    in_order(
        &calls,
        &[
            "claims-triage triage1",
            "runner triage1 record",
            "runner drift1 bundle",
            "process-drift drift1",
            "runner drift1 record",
            "runner record",
        ],
    );

    let skipped = json!([{"line": "SKIPPED"}, {"line": "BUNDLE", "path": CLAIMS}]);
    let scene = json!({"format": [0], "runner": {"drift1 bundle": skipped}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "process-drift"), 1);
}

// The text's one fix round, left unspent by the first pass, is still there for what a format fix made drift, and only once.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.same_text_read_at_once.
#[test]
fn a_format_fix_that_makes_a_claim_drift_leaves_the_text_its_fix_round() {
    let left = drifted(&[(CARD, TEXT)]);
    let bundle = json!([{"line": "BUNDLE", "path": CLAIMS}]);
    let scene = json!({
        "format": [1, 0],
        "drift": [left, left],
        "arbiter": [{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}],
        "runner": {
            "drift2 bundle": bundle,
            "drift3 bundle": bundle,
            "X-drift ask": [{"line": "ask:X-drift", "path": "/b/MANIFEST.md"}],
        },
    });
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    in_order(
        &calls,
        &[
            "verdict-apply apply1",
            "verdict-apply applydrift2",
            "process-drift drift3",
            "round-arbiter X-drift",
            "runner record",
        ],
    );
    assert!(prompt_of(&calls, "verdict-apply applydrift3").is_empty());
}

// In a held tree the figures are written beside the record and staged by the step after both; one whose record was run again is
// brought up to date. In a tree of its own, where the record commits and files, they follow it.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.same_text_read_at_once.
#[test]
fn the_figures_are_written_beside_a_held_tree_s_record_alone() {
    let own = json!({"tree": "/diagram/.worktrees/light1", "as": "T140"});
    let (result, calls) = scene_run(&own, "", &json!({"format": [0]}));
    assert!(result.contains(": recorded"), "{result}");
    let ran = beside(&calls, "runner figures");
    assert_eq!(ran, ["runner record + ledger"]);
    let staged = prompt_of(&calls, "runner records");
    let both = staged.contains("citation-trials/X.md'") && staged.contains("/485-T136.md");
    assert!(both, "{staged}");

    let (_, calls) = scene_run(&json!({}), "", &json!({"format": [0]}));
    assert!(beside(&calls, "runner figures").is_empty());

    let no = json!({"ok": false, "line": "refused - x"});
    for step in ["record", "ledger", "figures"] {
        let (result, calls) = scene_run(&own, "", &json!({"runner": {step: [no]}}));
        assert!(result.contains(&format!("rerun: '{step}'")), "{result}");
        assert!(prompt_of(&calls, "runner records").is_empty());
    }
    let mut again = own.clone();
    again["rerun"] = json!("record");
    let (result, calls) = scene_run(&again, "", &json!({"runner": {"record": [no]}}));
    assert!(result.contains(": recorded"), "{result}");
    let steps = ["runner figures", "runner figures again", "runner records"];
    in_order(&calls, &steps);
}
