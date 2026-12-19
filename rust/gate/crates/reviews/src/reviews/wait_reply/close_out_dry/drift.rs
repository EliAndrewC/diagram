// 490 T80, T91: the close-out workflow's process-drift step on a dry run - what it files, applies, names and lists.

use serde_json::{json, Value};

use super::{ends, of_type, prompt_of, scene_run, set_aside, BRIEF, CLAIMS};

// RED FIRST (490 T80): a drift claim whose fix is code is filed as an ordinary task, never built inside the close-out - 490 T73's two
// guard faults cost 86 of trial 3's 140 active minutes and 6.2 of its 11.5 M tokens; the fix round is the ident's text alone
const UNSURE: &str = "rust/guard/shared/records/src/tree/unsure.rs::(file)#X";
const STRAY: &str = "rust/guard/src/guards/stray.rs::(file)#X";
const CARD: &str = "rust/guard/src/guards/confine.rs::(file)#X";
const NAMING: &str = "runner drift2 naming";
const NAMED: &str = "runner drift1 naming";
const APPLY: &str = "verdict-apply applydrift1";
const FIX_ROUND: &str = "builder process-drift fix round";

// A process-drift reply of `lines`, each a key, its verdict and its note.
pub(super) fn drifted(lines: &[(&str, &str)]) -> Value {
    let said: Vec<String> = lines
        .iter()
        .map(|(key, ruled)| format!("VERDICT {key} {ruled}"))
        .collect();
    json!({"verdict": "process-drift: DRIFTED", "count": lines.len(), "text": said.join("\n")})
}

// A run whose drift passes reply `drift`, its code faults filed as T901, T902 and T903, `over` the runner's other steps.
pub(super) fn drift_run(drift: &Value, over: &Value) -> (String, Vec<Value>) {
    drift_run_with(&json!({}), drift, over)
}

// [`drift_run`] given `args` beside the close-out's own.
pub(super) fn drift_run_with(args: &Value, drift: &Value, over: &Value) -> (String, Vec<Value>) {
    let bundle = json!({"line": "BUNDLE", "path": CLAIMS});
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let mut runner = json!({
        "drift1 bundle": [bundle], "drift2 bundle": [bundle],
        "drift1 code 1 file": [{"line": "T901"}], "drift1 code 2 file": [{"line": "T902"}],
        "drift2 code 1 file": [{"line": "T903"}],
        "process-drift fix round file": filed,
        "X-drift ask": [{"line": "ask:x", "path": "/b/MANIFEST.md"}],
    });
    runner
        .as_object_mut()
        .unwrap()
        .extend(over.as_object().unwrap().clone());
    let accept = json!([{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}]);
    let scene = json!({"format": [0], "drift": drift, "runner": runner, "arbiter": accept});
    scene_run(args, "", &scene)
}

#[test]
fn a_drift_claim_whose_fix_is_code_is_filed_and_settled_for_the_close() {
    let code = "DRIFTED - `sep` over-reads \"$x\"; fix: code; effect: a safe write is refused";
    let wrong = "DRIFTED - a directory is dropped; fix: code; effect: a wrong write passes: rm -r";
    let text = "DRIFTED - the card omits the shell; fix: claim; effect: a reader is misled";
    let again = "DRIFTED - known (485 T901): `sep` over-reads; fix: code; effect: the same";
    let first = drifted(&[(UNSURE, code), (STRAY, wrong), (CARD, text)]);
    let second = drifted(&[(UNSURE, again), (CARD, "IN-STEP - ok")]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    let settled = "code faults filed, settled for the close: 485 T901 485 T902;";
    assert!(result.contains(settled), "{result}");

    // an ordinary task each, on the run list: no CLOSE_OUT= hold, no brief here, nothing a shell would run in its title
    let plain = prompt_of(&calls, "runner drift1 code 1 file");
    let filing = "make task-add F=485 KIND=local/tooling TITLE=\"X: ";
    let ok = plain.contains(filing)
        && plain.contains(&format!("{UNSURE} - sep over-reads x; fix: code"))
        && !plain.contains("CLOSE_OUT=")
        && !plain.contains("builder-brief");
    assert!(ok, "{plain}");
    // a fault that lets a wrong write through goes first in the queue
    let urgent = prompt_of(&calls, "runner drift1 code 2 file");
    let detection = "KIND=local/tooling DETECTION=1 TITLE=";
    assert!(urgent.contains(detection), "{urgent}");

    // the text is verdict-apply's, the two tasks named by the runner: no builder (490 T91)
    assert_eq!(of_type(&calls, "builder"), 0);
    let kept = prompt_of(&calls, "runner drift1 text verdict");
    let one = kept.contains("process-format: X - 1 finding(s)") && kept.contains(CARD);
    assert!(one && !kept.contains(UNSURE), "{kept}");
    let sent = prompt_of(&calls, APPLY);
    assert!(sent.contains("485-T136-drift1-text.md"), "{sent}");
    let named = prompt_of(&calls, NAMED);
    let ok = named.contains("485 T901") && named.contains("485 T902");
    assert!(ok && named.contains("docs/process/X/history.md"), "{named}");
    // the second pass is told what was filed; the known fault goes to no arbiter
    let judge = prompt_of(&calls, "process-drift drift2");
    let told = format!("{UNSURE} (485 T901)");
    assert!(judge.contains(&told), "{judge}");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

#[test]
fn a_code_fault_alone_owes_a_round_that_names_its_task() {
    let code = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let known = "DRIFTED - known (485 T901): x; fix: code; effect: a safe write is refused";
    let first = drifted(&[(UNSURE, code)]);
    let (result, calls) = drift_run(&json!([first, drifted(&[(UNSURE, known)])]), &json!({}));
    ends(&result, "; fallback none");
    assert!(prompt_of(&calls, NAMED).contains("485 T901"));

    // a fault the second pass finds is filed and named too, with no third pass; what is left of the text is the arbiter's
    let text = "CANNOT-TELL - needs y";
    let second = drifted(&[(UNSURE, known), (STRAY, code), (CARD, text)]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    assert!(result.contains("close: 485 T901 485 T903;"), "{result}");
    let naming = prompt_of(&calls, NAMING);
    let ok = naming.contains("485 T903") && !naming.contains("485 T901");
    assert!(ok, "{naming}");
    let ask = prompt_of(&calls, "runner X-drift ask");
    let ok = ask.contains(CARD) && !ask.contains(STRAY) && !ask.contains(UNSURE);
    assert!(ok, "{ask}");
    assert_eq!(of_type(&calls, "process-drift"), 2);

    // a known mark naming a task this run did not file settles nothing
    let other = "DRIFTED - known (485 T5): x; fix: code; effect: a safe write is refused";
    let (_, calls) = drift_run(&json!([drifted(&[(UNSURE, other)])]), &json!({}));
    assert!(!prompt_of(&calls, "runner drift1 code 1 file").is_empty());
}

#[test]
fn a_code_fault_s_filing_refused_stops_at_that_step() {
    let code = "DRIFTED - x; fix: code; effect: none";
    let found = json!([drifted(&[(UNSURE, code)])]);
    for no in [
        json!({"ok": false, "line": "task-add: refused"}),
        json!({"line": "filed"}),
    ] {
        let (result, calls) = drift_run(&found, &json!({"drift1 code 1 file": [no]}));
        let ok = result.contains("STOPPED at step 4")
            && result.contains("rerun: 'drift1 code 1 file'")
            && result.contains(no["line"].as_str().unwrap());
        assert!(ok, "{result}");
        assert_eq!(of_type(&calls, "builder"), 0);
    }
}

// RED FIRST (490 T91): 490 T81's two drift replies, their findings as recorded, shortened. They cost two builders, 22.3 minutes and
// 2.65M tokens; the text is verdict-apply's and the filed faults are named by the runner, in the close-out's tree
const ROLLBACK: &str = "Makefile::.PHONY#BUILDER_TREES_FROM_POOL@2";
const RULES: &str =
    "docs/process/worktrees/part-3.md::The tree rules in full#BUILDER_TREES_FROM_POOL@2";
const GUARD: &str = "rust/guard/src/guards/builder_pool_hooks.rs::(file)#BUILDER_TREES_FROM_POOL";
const T81_TEXT: &str = "DRIFTED - the rollback is deliberate and refuses a held entry, so the decision's words should name it as the exception; fix: claim; effect: a rollback removes warm pool trees by a route the decision and the drop's help say does not exist";
const HELP: &str =
    "DRIFTED - the help should name that exception; fix: code; effect: none (help text only)";

#[test]
fn t81_s_two_drift_replies_owe_no_builder() {
    let message = "DRIFTED - ADD should name `.worktrees/`; fix: code; effect: a session is told the wrong directory";
    let known = "DRIFTED - known (485 T901): ADD names the old one; fix: code; effect: the same";
    let unread = "CANNOT-TELL - needed: walk's reading of a `git worktree remove` operand";
    let at_2 = format!("{GUARD}@2");
    let first = drifted(&[(ROLLBACK, T81_TEXT), (GUARD, message)]);
    let second = drifted(&[
        (ROLLBACK, HELP),
        (RULES, HELP),
        (GUARD, known),
        (&at_2, unread),
    ]);
    let two = json!({"drift2 code 2 file": [{"line": "T904"}]});
    let (result, calls) = drift_run(&json!([first, second]), &two);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 0);
    assert_eq!(of_type(&calls, "verdict-apply"), 1);
    assert!(result.contains("fix rounds 0 (none)"), "{result}");
    let named = prompt_of(&calls, NAMING);
    let ok = named.contains("485 T903") && named.contains("485 T904");
    assert!(ok, "{named}");
    let ask = prompt_of(&calls, "runner X-drift ask");
    assert!(ask.contains(&at_2) && !ask.contains(ROLLBACK), "{ask}");
}

#[test]
fn a_drift_finding_with_effect_none_is_listed_and_starts_no_second_round() {
    let text = "DRIFTED - the card says one; fix: claim; effect: none";
    let found = json!([drifted(&[(CARD, text), (ROLLBACK, HELP)])]);
    let (result, calls) = drift_run(&found, &json!({}));
    ends(&result, "; fallback none");
    let listed = format!("effect none, listed: {CARD}, {ROLLBACK};");
    assert!(result.contains(&listed), "{result}");
    assert_eq!(of_type(&calls, "process-drift"), 1);
    assert_eq!(of_type(&calls, "verdict-apply"), 0);
    // the code's is filed and named, as any fix that changes code
    assert!(prompt_of(&calls, NAMED).contains("485 T901"));
}

// What verdict-apply and the fix-reader leave of the text, and a MISLABELED citation, are the builder's, which changes no code
#[test]
fn a_drift_text_fix_left_over_goes_to_the_builder() {
    let text = "DRIFTED - the card omits it; fix: claim; effect: a reader is misled";
    let item = "process_drift at docs/process/X/CLAUDE.md (the citation comment must change)";
    let found = drifted(&[(CARD, text), (STRAY, "MISLABELED - should be GUESS")]);
    let left = format!("process-format: X - 0 finding(s)\nLEFT: {item}");
    let run = |drift: &Value, count: i64, steps: &Value| {
        let mut runner = json!({
            "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
            "process-drift fix round file": [{"line": "T999", "prompt": BRIEF}],
        });
        let over = steps.as_object().unwrap().clone();
        runner.as_object_mut().unwrap().extend(over);
        let scene = json!({
            "format": [0], "drift": [drift], "apply": [count], "applied": [set_aside(&[item])],
            "facts": [{"count": 0, "text": left}], "runner": runner,
        });
        scene_run(&json!({}), "", &scene)
    };
    let (result, calls) = run(&found, 1, &json!({}));
    ends(&result, "; fallback none");
    let sent = prompt_of(&calls, FIX_ROUND);
    let ok = [item, STRAY, "CHANGE NO CODE", "no tests"]
        .iter()
        .all(|w| sent.contains(w));
    assert!(ok, "{sent}");
    // an apply refused leaves its whole verdict
    let sent = prompt_of(&run(&found, -1, &json!({})).1, FIX_ROUND);
    assert!(sent.contains("verdict-apply refused"), "{sent}");
    // the runner's two new steps stop by name
    let fault = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let fault = drifted(&[(UNSURE, fault)]);
    let no = json!([{"ok": false, "line": "disk full"}]);
    for (drift, step) in [(&found, "drift1 text verdict"), (&fault, "drift1 naming")] {
        let over = json!({step: no, "drift1 code 1 file": [{"line": "T901"}]});
        let (result, _) = run(drift, 1, &over);
        let ok = result.contains("STOPPED at step 4 - disk full")
            && result.contains(&format!("rerun: '{step}'"));
        assert!(ok, "{result}");
    }
}
