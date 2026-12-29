// A code fault an open task holds is settled by that task, never filed again: a close-out would otherwise file a second task beside one the
// conversion's builder, or the session, had filed for the same fault.

use serde_json::{json, Value};

use super::drift::{drift_run_with, drifted};
use super::{ends, of_type, prompt_of, scene_run, set_aside, BRIEF, CLAIMS, FILE};

const ROUTE: &str = "rust/gate/crates/land_run/src/route.rs::rule#LANDING_ONLY_IN_LANE";
const HOOKS: &str = "rust/guard/run_state/src/guards/measure_hooks.rs::judge#X";
const CODE: &str = "DRIFTED - the refusal names another tree; fix: code; effect: a wrong path";
const LIST: &str = "drift1 open tasks";
const ROUND: &str = "builder process-format fix round 1";

// A close-out whose drift finds [`ROUTE`] beside a first format run that sends `applied`, `count` findings of it, to a builder; `over`
// holds more of the runner's steps.
fn round_run(args: &Value, (count, applied): (i64, &str), over: &Value) -> (String, Vec<Value>) {
    let mut runner = json!({
        "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
        "drift1 code 1 file": [{"line": "T901"}],
        LIST: [{"line": "NONE"}],
        FILE: [{"line": "T999", "prompt": BRIEF}],
    });
    let over = over.as_object().unwrap().clone();
    runner.as_object_mut().unwrap().extend(over);
    let scene = json!({
        "format": [1, 0],
        "apply": [count, 0],
        "applied": [applied, "t"],
        "facts": [{"text": format!("LEFT: {ASIDE}")}],
        "builder": ["staged; handed in to the lane"],
        "drift": [drifted(&[(ROUTE, CODE)])],
        "runner": runner,
    });
    scene_run(args, "", &scene)
}

const ASIDE: &str = "rule_named at docs/process/X/why.md (the code must change)";

fn has(text: &str, want: &str) {
    assert!(text.contains(want), "{want}: {text}");
}

// A close-out whose drift finds [`ROUTE`] and [`HOOKS`], given `filed`, its open tasks `open`, the fix-reader answering `replies`.
fn held_run(filed: &Value, open: &str, replies: &[&str]) -> (String, Vec<Value>) {
    let facts: Vec<Value> = replies.iter().map(|r| json!({"text": r})).collect();
    let found = json!([drifted(&[(ROUTE, CODE), (HOOKS, CODE)])]);
    let over = json!({LIST: [{"line": open}], "facts": facts});
    drift_run_with(&json!({"filed": filed}), &found, &over)
}

// Catches a claim filed beside the open task that holds it, one no task holds left out, and a held claim no history entry names.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_fault_an_open_task_holds_is_settled_by_it_and_the_rest_filed() {
    let filed = json!(["485 T65 make land's refusal names the old lane tree"]);
    let answer = "1. HELD 485 T65 - names the old tree\n2. NOT HELD - no line names it";
    let (result, calls) = held_run(&filed, "485 T65,485 T68", &[answer]);
    ends(&result, "; fallback none");
    has(
        &result,
        "settled for the close: 485 T65 485 T901; held by a task open already, not filed again: ",
    );
    has(
        &result,
        &format!("{ROUTE} (485 T65); entries of filed that matched no code claim: none;"),
    );
    let filing = prompt_of(&calls, "runner drift1 code 1 file");
    let ok = filing.contains(HOOKS) && !filing.contains(ROUTE);
    assert!(ok, "{filing}");
    has(
        &prompt_of(&calls, "runner drift1 naming"),
        "filed as 485 T65, 485 T901.",
    );
    // the question: the tasks' file, the session's words and each claim by its number
    let asked = prompt_of(&calls, "fix-reader held1");
    has(
        &asked,
        "\nHELD FAULTS TREE=/t IDENT=X TASKS=/t/karo-close-out/485-T136-held1.md\n",
    );
    has(
        &asked,
        "\n- 485 T65: make land's refusal names the old lane tree\nCLAIMS (2):\n1. ",
    );
    has(
        &asked,
        &format!("\n2. {HOOKS} - the refusal names another tree"),
    );
}

// Catches a fault filed on a reply that left a claim out or named a task that is not open, and a second reply not taken.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn an_unanswered_claim_is_asked_once_more_then_stops_with_nothing_filed() {
    let one = "1. NOT HELD - none";
    let other = "1. NOT HELD - none\n2. HELD 485 T9 - closed since";
    let (result, calls) = held_run(&json!([]), "485 T65", &[one, other]);
    has(
        &result,
        "STOPPED at step 4 - fix-reader held1 left a code claim unanswered",
    );
    assert!(result.ends_with(&format!("rerun: '{LIST}'")), "{result}");
    assert_eq!(of_type(&calls, "fix-reader"), 2);
    let sent = |c: &Value| c["prompt"].as_str().unwrap().contains("make task-add");
    assert!(!calls.iter().any(sent));

    let both = "1. NOT HELD - none\n2. HELD 485 T65 - its words";
    let (result, _) = held_run(&json!([]), "485 T65", &[one, both]);
    has(&result, &format!("not filed again: {HOOKS} (485 T65);"));
}

// Catches an entry of `filed` that settles nothing passed over in silence, with code claims or none, and a judge asked with no open task.
#[test]
fn an_entry_of_filed_that_matches_nothing_is_named_in_the_run_s_line() {
    let filed = json!(["485 T65 the old lane tree", format!("485 T7 {HOOKS}")]);
    let (result, calls) = held_run(&filed, "NONE", &[]);
    ends(&result, "; fallback none");
    has(
        &result,
        "matched no code claim: 485 T65 the old lane tree; drift findings",
    );
    assert_eq!(of_type(&calls, "fix-reader"), 0);

    let clean = json!([drifted(&[(ROUTE, "IN-STEP - ok")])]);
    let args = json!({"filed": "485 T65 the old lane tree"});
    let (result, calls) = drift_run_with(&args, &clean, &json!({}));
    has(&result, "matched no code claim: 485 T65 the old lane tree;");
    let listed = |c: &Value| c["label"] == format!("runner {LIST}");
    assert!(!calls.iter().any(listed));

    // the open tasks' step refused stops the close-out there
    let found = json!([drifted(&[(ROUTE, CODE)])]);
    let no = json!({LIST: [{"ok": false, "line": "no space left"}]});
    let (result, _) = drift_run_with(&json!({}), &found, &no);
    has(&result, "STOPPED at step 4 - no space left");
}

// Catches a standalone task, whose reference is its id alone, taken for no task: a fault it holds filed again, or `filed` refusing it.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_standalone_task_holds_a_fault_by_its_id_alone() {
    let filed = json!([format!("S7 {ROUTE}")]);
    let (result, calls) = held_run(&filed, "485 T65a,S12b", &["1. HELD S12b - its words"]);
    has(
        &result,
        &format!("settled for the close: S7 S12b; held by a task open already, not filed again: {HOOKS} (S12b); entries of filed that matched no code claim: none;"),
    );
    let asked = prompt_of(&calls, "fix-reader held1");
    has(&asked, &format!("\n- S7: {ROUTE}\nCLAIMS (1):\n1. "));
    let named = prompt_of(&calls, "runner drift1 naming");
    has(&named, "filed as S7, S12b.");
    let (result, _) = held_run(&filed, "485 T65a,S12b", &["1. HELD 485 T65a - its words"]);
    has(&result, &format!("{HOOKS} (485 T65a);"));
}

// The drift step's fault is filed beside the fix-reader, before the format round's builder starts. Catches that builder, in the
// close-out's own tree or in one of its own, left to file the same fault again (S1370).
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_fix_round_s_builder_is_told_the_faults_filed_before_it() {
    let own = json!({"tree": "/karo/.worktrees/light1", "as": "T140"});
    let told = format!("none to be filed again: {ROUTE} (485 T901).");
    for args in [json!({}), own] {
        let (_, calls) = round_run(&args, (1, &set_aside(&[ASIDE])), &json!({}));
        has(&prompt_of(&calls, ROUND), &told);
    }
    // nothing filed yet, as where the whole verdict goes to the builder: nothing is said
    let (_, calls) = round_run(&json!({}), (-1, "refused"), &json!({}));
    let sent = prompt_of(&calls, ROUND);
    assert!(!sent.contains("already filed"), "{sent}");
}

// The tests kept on the real program.
mod e2e {
    use super::*;
    use karo_gate_core::ci::fixtures::{git, put, scratch};
    use std::path::Path;
    use std::process::Command;

    // The open tasks' command `calls` sent.
    fn command_of(calls: &[Value]) -> String {
        let step = prompt_of(calls, &format!("runner {LIST}"));
        let line = step.lines().find_map(|l| l.strip_prefix("Run: "));
        line.unwrap().to_owned()
    }

    // The output of `cmd` and whether it held, `make` keeping what it was asked and answering by `answer`.
    fn sh(answer: &str, cmd: &str) -> (String, bool) {
        let whole = format!("make() {{ printf '%s\\n' \"$@\" > asked; {answer}; }}; {cmd}");
        let out = Command::new("bash").args(["-c", &whole]).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), out.status.success())
    }

    // A format round's builder filed 523 T46 and the drift step of the same run 523 T48, one fault: T46's line had no word the list looks
    // for (S1370). Catches a task the run filed that is not on the list - written in this tree, staged or not, or handed in by a round's
    // builder from a tree of its own, its report naming it by an id of the feature that took the round - and a task that stood before the
    // run, or another file, taken for one.
    // Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
    #[test]
    fn the_run_s_own_filings_are_asked_of_the_gate() {
        let d = scratch("close-out-own-filings");
        let at: &Path = &d;
        let standalone = "specs/open/standalone-tasks";
        git(at, &["init", "-q", "-b", "staging"]);
        put(at, &format!("{standalone}/S1.md"), "before\n");
        git(at, &["add", "-A"]);
        git(at, &["commit", "-q", "-m", "base"]);
        put(at, &format!("{standalone}/S1.md"), "changed\n");
        put(at, &format!("{standalone}/S20.md"), "staged\n");
        git(at, &["add", "-A"]);
        let feature = "specs/open/features/485-x";
        put(at, &format!("{feature}/tasks/F485.T46.md"), "written\n");
        put(at, &format!("{feature}/plan.md"), "no task\n");
        put(
            at,
            "karo-reports/522-T999.md",
            "- filed: T7 - a\n- filed: S8\n",
        );
        put(at, "karo-close-out/x", "");
        let full = "task-add: refused, nothing written: 485 is full. File it in a successor: make task-add F=522";
        let over = json!({
            "take": [{"path": at}],
            FILE: [{"ok": false, "line": full}],
            format!("{FILE} in 522"): [{"line": "T999", "prompt": BRIEF}],
        });
        let (_, calls) = round_run(&json!({"tree": at}), (-1, "refused"), &over);
        assert_eq!(sh("true", &command_of(&calls)), ("NONE\n".to_owned(), true));
        let asked = std::fs::read_to_string(at.join("asked")).unwrap();
        let named = "NAMED=rust/gate/crates/land_run/src/route.rs,522 T7,S8,S20,F485.T46\n";
        assert!(asked.ends_with(named), "{asked}");
    }

    // The open tasks' own command, run as the script sends it on real `bash`, `make` a stand-in that keeps what it was asked: which tasks
    // are open is `make found-by`'s, tested with it. Catches a task of the builder's report or of `filed`, or
    // the faulted file, not handed to it, one the
    // report did not file handed over, its answer cut to other ids, and a refusal read as no open task.
    // Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
    #[test]
    fn the_open_tasks_are_asked_of_the_gate_with_the_report_s_and_the_session_s() {
        let d = scratch("close-out-held");
        let at: &Path = &d;
        put(at, "karo-reports/485-T136.md", "CANDIDATES:\n- filed: T65 - the old lane tree\n- filed: 486 T3 another\n- filed as F486.T04, a third\n- filed: `x`\n- filed: S12a a wait\n- NOT filed: seen once, T70\n");
        put(at, "karo-close-out/x", "");
        let command = |filed: &Value| {
            let found = json!([drifted(&[(ROUTE, CODE)])]);
            let over = json!({"take": [{"path": at}]});
            let args = json!({"tree": at, "filed": filed});
            let (_, calls) = drift_run_with(&args, &found, &over);
            command_of(&calls)
        };
        let asked = || std::fs::read_to_string(at.join("asked")).unwrap();
        let both = "printf '485 T65 the old 9 T9\\n486 T04 x\\nS12a y\\n'";
        let said = sh(both, &command(&json!(["487 T12 its words", "S7 a wait"])));
        assert_eq!(said, ("485 T65,486 T04,S12a\n".to_owned(), true));
        assert_eq!(
            asked(),
            "-s\nfound-by\nF=485\nT=T136\nNAMED=487 T12,S7,rust/gate/crates/land_run/src/route.rs,T65,486 T3,F486.T04,S12a\n"
        );
        let file = std::fs::read_to_string(at.join("karo-close-out/485-T136-held1.md"));
        has(&file.unwrap(), "485 T65 the old 9 T9\n");
        // no report and no task open: none
        std::fs::remove_file(at.join("karo-reports/485-T136.md")).unwrap();
        let none = command(&json!([]));
        assert_eq!(sh("true", &none), ("NONE\n".to_owned(), true));
        assert_eq!(
            asked(),
            "-s\nfound-by\nF=485\nT=T136\nNAMED=rust/gate/crates/land_run/src/route.rs\n"
        );
        // refused: the step fails, never `NONE`
        assert_eq!(sh("return 2", &none), (String::new(), false));
    }
}
