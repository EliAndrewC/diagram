// The close-out workflow's filings on a dry run: the code faults of one source file are filed as one task, and a filing refused because
// its feature is at the task cap or Closed is made again in the successor the refusal names, so that no fault is left unfiled.

use serde_json::{json, Value};

use super::drift::{drift_run, drift_run_with, drifted};
use super::{ends, labels, prompt_of, scene_run, stopped_on, BRIEF, FILE};

const HOOKS: &str = "rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs";

// Five faults of one source file, their notes as process-drift words them, shortened.
const FIVE: [(&str, &str); 5] = [
    ("(file)", "the refusal text never names the in-file line; fix: code; effect: a builder who follows the message commits the fixture"),
    ("each_git", "pieces are not split on a newline; fix: code; effect: a wrong write passes: `git add -A` on the line after a cd"),
    ("exemption_reason", "`<!-- X: <reason> -->` is no declaration; fix: code; effect: refuses good work: a Markdown file that declares itself"),
    ("index_conflicted", "pathspecs counts any word without a dash; fix: code; effect: a wrong write passes: `git commit -C HEAD`"),
    ("staged_by", "paths are joined to the wrong directory; fix: code; effect: a wrong write passes: `cd rust && git add .`"),
];

const SAFE: &str = "DRIFTED - x; fix: code; effect: a safe write is refused";
const STEP: &str = "drift1 code 1 file";

// `make task-add`'s refusal of a filing in 485: `why` as `task_add/cap.rs` words the cap and `task_add/closed.rs` a Closed feature
fn refused(why: &str, into: &str) -> Value {
    json!({"ok": false, "line": format!("task-add: refused, nothing written - {why}. File it in a successor its spec's **Successors**: line names - {into} - `make task-add F={into}` (the last one whose spec is not Closed, 489 D1)")})
}

fn full(into: &str) -> Value {
    refused("485-x holds 99 tasks (every id it has filed, open, done or withdrawn), so this would be its 100th: TASK_CAP is 100 (489 D2, FR-001)", into)
}

fn five() -> Value {
    let keys = FIVE.map(|(unit, _)| format!("{HOOKS}::{unit}#X"));
    let notes = FIVE.map(|(_, note)| format!("DRIFTED - {note}"));
    let pairs = keys.iter().zip(&notes);
    let lines: Vec<(&str, &str)> = pairs.map(|(k, n)| (k.as_str(), n.as_str())).collect();
    drifted(&lines)
}

fn filings(calls: &[Value]) -> Vec<String> {
    let filing = |l: &String| l.contains(" code ") && l.contains(" file");
    labels(calls).into_iter().filter(filing).collect()
}

fn has(text: &str, words: &str) {
    assert!(text.contains(words), "{words}: {text}");
}

// One file's five faults are one task, each a numbered item, with DETECTION=1 since some let a wrong write through.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn the_code_faults_of_one_file_are_filed_as_one_task() {
    let (result, calls) = drift_run(&json!([five()]), &json!({}));
    ends(&result, "; fallback none");
    assert_eq!(filings(&calls), [format!("runner {STEP}")]);
    let cmd = prompt_of(&calls, "runner drift1 code 1 file");
    has(
        &cmd,
        "make task-add F=485 KIND=local/tooling DETECTION=1 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=\"X: ",
    );
    // each fault is named to the second pass and in history.md with the one task, whose id the result gives once
    let judge = prompt_of(&calls, "process-drift drift2");
    let named = prompt_of(&calls, "runner drift1 naming");
    for (i, (unit, _)) in FIVE.iter().enumerate() {
        has(&cmd, &format!("({}) {HOOKS}::{unit}#X - ", i + 1));
        has(&judge, &format!("{HOOKS}::{unit}#X (485 T901)"));
        let symbol = if *unit == "(file)" {
            String::new()
        } else {
            format!("`{unit}` in ")
        };
        has(
            &named,
            &format!(" {symbol}`conflict_marker_hooks.rs` (485 T901): "),
        );
    }
    has(&named, "filed as 485 T901.\n");
    has(&result, "for the close: 485 T901;");

    // another file's fault is its own task
    let mut two = five();
    let text = format!(
        "{}\n{}",
        two["text"].as_str().unwrap(),
        drifted(&[("a.rs::b#X", SAFE)])["text"].as_str().unwrap()
    );
    two["text"] = json!(text);
    let (_, calls) = drift_run(&json!([two]), &json!({}));
    assert_eq!(filings(&calls).len(), 2);
    let second = prompt_of(&calls, "runner drift1 code 2 file");
    has(
        &second,
        "KIND=local/tooling BLOCKING=0 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=",
    );
}

// A standalone conversion's code fault is filed as a standalone task, named by its id alone to the second pass, whose `known` mark
// settles it. Catches its id unread, which would stop the run as if nothing was filed.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_standalone_conversion_s_fault_is_a_standalone_task() {
    let first = drifted(&[("a.rs::f#X", SAFE)]);
    let known = "DRIFTED - known (S901): x; fix: code; effect: the same";
    let second = drifted(&[("a.rs::f#X", known)]);
    let of = json!({"feature": "standalone", "task": "S136"});
    let over = json!({STEP: [{"line": "S901"}]});
    let (result, calls) = drift_run_with(&of, &json!([first, second]), &over);
    has(
        &prompt_of(&calls, &format!("runner {STEP}")),
        "make task-add F=standalone KIND=",
    );
    has(
        &prompt_of(&calls, "process-drift drift2"),
        "a.rs::f#X (S901)",
    );
    has(&result, "for the close: S901;");
    assert_eq!(filings(&calls).len(), 1);
}

// Refused at the cap, or as Closed, the filing is made again in the successor named, and every later one is made there.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_filing_refused_at_the_cap_goes_to_the_successor() {
    let first = drifted(&[("a.rs::f#X", SAFE), ("b.rs::g#X", SAFE)]);
    let known = "DRIFTED - known (486 T3): x; fix: code; effect: the same";
    let second = drifted(&[("a.rs::f#X", known)]);
    let closed = refused("485-x's spec Status closes it (Closed): a Closed feature takes no task, whatever its count (489 FR-010)", "486");
    for no in [full("486"), closed] {
        let over = json!({
            STEP: [no], "drift1 code 1 file in 486": [{"line": "T3"}],
            "drift1 code 2 file": [{"line": "T4"}],
        });
        let (result, calls) = drift_run(&json!([first, second]), &over);
        ends(&result, "; fallback none");
        let again = prompt_of(&calls, "runner drift1 code 1 file in 486");
        has(&again, "make task-add F=486 KIND=");
        // the successor's line names the feature whose close-out found it
        has(&again, "process-drift in 485 T136's");
        let next = prompt_of(&calls, "runner drift1 code 2 file");
        has(&next, "make task-add F=486 KIND=");
        // the id stands with its feature: to the second pass, whose `known` mark settles it, in history.md and in the result
        has(
            &prompt_of(&calls, "process-drift drift2"),
            "a.rs::f#X (486 T3)",
        );
        let named = prompt_of(&calls, "runner drift1 naming");
        has(&named, "filed as 486 T3, 486 T4.");
        assert_eq!(filings(&calls).len(), 3);
        has(&result, "for the close: 486 T3 486 T4;");
    }
    // the same id in the feature itself is another task, so it settles nothing
    let other = known.replace("486 T3", "485 T3");
    let over = json!({STEP: [full("486")], "drift1 code 1 file in 486": [{"line": "T3"}]});
    let one = drifted(&[("a.rs::f#X", SAFE)]);
    let again = drifted(&[("a.rs::f#X", &other)]);
    let (_, calls) = drift_run(&json!([one, again]), &over);
    assert_eq!(filings(&calls).len(), 3);
}

// a successor full in its turn is passed to its own; a refusal naming none, or one already tried, stops at the filing
#[test]
fn a_filing_no_successor_takes_stops_at_its_step() {
    let found = json!([drifted(&[("a.rs::f#X", SAFE)])]);
    let over = |last: Value| json!({STEP: [full("486")], "drift1 code 1 file in 486": [full("487")], "drift1 code 1 file in 487": [last]});
    let (result, _) = drift_run(&found, &over(json!({"line": "T5"})));
    has(&result, "for the close: 487 T5;");
    let (result, calls) = drift_run(&found, &over(full("486")));
    has(&result, "STOPPED at step 4");
    has(&result, "rerun: 'drift1 code 1 file in 487'");
    assert_eq!(filings(&calls).len(), 3);
    let none = json!({"ok": false, "line": "task-add: refused, nothing written - 485-x holds 99 tasks. Its spec names no **Successors**:, so claim one first"});
    let (result, calls) = drift_run(&found, &json!({STEP: [none]}));
    has(&result, "rerun: 'drift1 code 1 file'");
    assert_eq!(filings(&calls).len(), 1);
}

// A resume told that a fault is filed already files only the others and names it.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_resume_files_only_the_faults_not_filed_before_it() {
    let args = json!({"filed": [format!("485 T99 {HOOKS}::(file)#X")]});
    let over = json!({STEP: [full("486")], "drift1 code 1 file in 486": [{"line": "T7"}]});
    let (result, calls) = drift_run_with(&args, &json!([five()]), &over);
    ends(&result, "; fallback none");
    let cmd = prompt_of(&calls, "runner drift1 code 1 file in 486");
    let ok = cmd.contains("(4) ") && !cmd.contains("(5) ") && !cmd.contains("::(file)#X");
    assert!(ok, "{cmd}");
    let named = prompt_of(&calls, "runner drift1 naming");
    has(&named, " `conflict_marker_hooks.rs` (485 T99): ");
    has(&named, "filed as 485 T99, 486 T7.");
    // the first pass's judge is asked as the run before asked it, so its reply is taken from the cache
    let judge = prompt_of(&calls, "process-drift drift1");
    assert!(!judge.contains("T99"), "{judge}");
    // an entry out of form stops before any step
    let (result, calls) = drift_run_with(&json!({"filed": "T99"}), &json!([five()]), &json!({}));
    let ok = result.starts_with("THREW") && result.contains("<feature> T<n> <claim>");
    assert!(ok && calls.is_empty(), "{result}");
}

// A fix round refused at the cap is filed, briefed, handed in and taken in the successor, its CLOSE_OUT= naming the procedure task with
// its feature.
#[test]
fn a_fix_round_refused_at_the_cap_is_the_successor_s_to_the_end() {
    let owed = "PLAN REVIEW OWED\nMSG: m\nDISPATCH:\nspec-fidelity MODE 4";
    let again = format!("{FILE} in 486");
    let brief = "process-format fix round 1 brief";
    let run = |filed: &Value, asked: &Value| {
        let steps = json!({FILE: [full("486")], again.as_str(): [filed], brief: [asked]});
        let scene = json!({"apply": [1], "builder": [owed], "runner": steps});
        scene_run(&json!({}), "", &scene)
    };
    let filed = json!({"line": "T9", "prompt": BRIEF});
    let (result, calls) = run(&filed, &json!({}));
    ends(&result, "; fallback none");
    let cmd = prompt_of(&calls, &format!("runner {again}"));
    has(&cmd, "make task-add F=486 KIND=docs/tooling CLOSE_OUT=485:T136 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=\"X process-format fix round 1 of 485 T136: ");
    let ask = "F=486 KIND=fix CLOSE_OUT=485:T136";
    has(&cmd, ask);
    let told = prompt_of(&calls, "builder process-format fix round 1");
    has(&told, "make plan-delta F=486");
    let hand = prompt_of(&calls, "runner process-format fix round 1 hand-in");
    has(&hand, "make builder-done T=T9 F=486 ");
    let take = prompt_of(&calls, "runner process-format fix round 1 take");
    has(&take, "make procedure-take F=486 T=T9");
    has(&result, "fix rounds 1 (486 T9)");

    // its brief refused: asked again, and named by the stop, in the successor
    let no = json!({"ok": false, "line": "no tree handed out", "text": "T9"});
    let (result, calls) = run(
        &no,
        &json!({"ok": false, "line": "builder-brief: refused - x"}),
    );
    let takes = format!("make builder-brief T=T9 {ask}");
    has(&prompt_of(&calls, &format!("runner {brief}")), &takes);
    stopped_on(&result, &takes);
}

// The builder given the text fixes that are left is told to file any code fault it finds in the feature where the close-out files its own.
#[test]
fn a_text_round_s_builder_is_told_where_a_fault_is_filed() {
    let found = drifted(&[("a.rs::f#X", SAFE), ("b.rs::g#X", "MISLABELED - y")]);
    let over = json!({STEP: [full("486")], "drift1 code 1 file in 486": [{"line": "T3"}]});
    let (_, calls) = drift_run(&json!([found]), &over);
    let sent = prompt_of(&calls, "builder process-drift fix round");
    has(&sent, "make task-add F=486 KIND=local/tooling");
    has(&sent, "successor");
}
