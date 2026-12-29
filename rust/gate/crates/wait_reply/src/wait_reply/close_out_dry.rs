// The saved close-out workflow, `.claude/workflows/close-out.js`, on a dry run: node runs it against a stubbed `agent()`.
//
// The first test is of its fallback. A session started before some of the workflow's agent types existed does not have them. So the types
// `fallback` names (`true`: the script's `NEW_TYPES`), and any type whose call is refused as not found, run as `general-purpose`, the prompt
// opening `Read .claude/agents/<type>.md and act as that agent.`, and the run's line names them.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::PathBuf;
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{LazyLock, Mutex, PoisonError};

use serde_json::{json, Value};

// The stub. It records each call: its type, model and label, its prompt's first two lines and the whole. With no `scene`, a runner step
// returns a clean `NONE`, the first process-format run one finding and the next none, so that the apply step runs. A call of type
// `failType` throws, as the Agent tool does for a type the session lacks.
//
// `scene` scripts the rest, each of its lists taken a reply at a time:
//   - `format`, `apply`: process-format's and verdict-apply's counts; `applied`: verdict-apply's text
//   - `formatted`, `triage`, `drift`: fields laid over process-format's, the triage's and process-drift's clean replies
//   - `facts`: fields laid over the fix-reader's, which by itself accounts for no finding, so that all of them go to a builder
//   - `arbiter`: the round arbiter's whole replies
//   - `builder`, `review`: the builder's and the plan review's, else `handed in` and `CLEAR`
//   - `runner`: fields laid over a step's clean replies, by the step's name, also where one call holds several steps;
//     `leftOut: true` ends such a call's reply before that step, no entry for it; `died: true` gives it no reply at all
//
// A call of several runner steps is recorded as a call a step, `whole` the prompt sent; `beside` names the calls it was started beside.
//
// `task_add`'s `tests/close_out_filings.rs` runs the same stub.
const HARNESS: &str = include_str!("close_out_dry/harness.js");

// Every dry run of this test process is asked of one `node`, a line of JSON in and a line out, one at a time: starting node, not running
// the script, takes nearly all of a run's time. A run shares nothing with the next: the script's body is a function called afresh, its
// `args`, stub and scene made for that call. Node ends with the test process, whose end closes its stdin.
static NODE: LazyLock<Mutex<(ChildStdin, BufReader<ChildStdout>)>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut child = Command::new("node")
        .args(["-e", HARNESS])
        .arg(root.join(".claude/workflows/close-out.js"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (asked, said) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    Mutex::new((asked, BufReader::new(said)))
});

fn dry_run(extra: &Value, fail: &str) -> (String, Vec<Value>) {
    scene_run(extra, fail, &json!({}))
}

// A dry run under `scene` (the harness's).
fn scene_run(extra: &Value, fail: &str, scene: &Value) -> (String, Vec<Value>) {
    let mut args = json!({"tree": "/t", "feature": "485", "task": "T136", "ident": "X", "procedure": "process-decision-conversion", "brief_at": "z"});
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let asked = json!({"args": args, "failType": fail, "scene": scene});
    let mut line = String::new();
    {
        // the lock is taken even from a test that failed holding it: a reply is parsed after the lock is let go, so such a test left
        // none half read
        let mut node = NODE.lock().unwrap_or_else(PoisonError::into_inner);
        writeln!(node.0, "{asked}").unwrap();
        node.1.read_line(&mut line).unwrap();
    }
    let said: Value = serde_json::from_str(&line).unwrap();
    let result = said["result"].as_str().unwrap_or_default().to_owned();
    (result, said["calls"].as_array().unwrap().clone())
}

// Each stage's dispatched type and the agent file it was told to read: (`general-purpose`, that type), or (the type, "").
fn stages(calls: &[Value]) -> Vec<(String, String)> {
    calls
        .iter()
        .map(|c| {
            let first = c["first"].as_str().unwrap();
            let read = first
                .strip_prefix("Read .claude/agents/")
                .and_then(|r| r.strip_suffix(".md and act as that agent."))
                .unwrap_or_default();
            (c["type"].as_str().unwrap().to_owned(), read.to_owned())
        })
        .collect()
}

const RECORDED: &str = "close-out 485 T136: recorded";

fn ends(result: &str, tail: &str) {
    let ok = result.starts_with(RECORDED) && result.ends_with(tail);
    assert!(ok, "{result}");
}

fn stood_in(c: &Value) {
    // the close-out's own opening line comes second, where the ledger and the figures look for the pass
    let second = c["second"].as_str().unwrap_or_default();
    let ok = second.starts_with("CLOSE-OUT 485 T136 X ");
    assert!(ok, "{c}");
    let runner = c["first"]
        .as_str()
        .unwrap_or_default()
        .contains("close-out-runner");
    assert_eq!(c["model"], if runner { "sonnet" } else { "" }, "{c}");
}

#[test]
fn a_close_out_in_a_session_lacking_its_types_runs_them_as_general_purpose() {
    // with no fallback the types are dispatched by name
    let (result, calls) = dry_run(&json!({}), "");
    ends(&result, "; fallback none");
    let types = stages(&calls);
    assert!(types.contains(&("verdict-apply".to_owned(), String::new())));
    assert!(!types.iter().any(|(t, _)| t == "general-purpose"));

    // fallback: true - the runner and the apply step run as general-purpose, each reading its agent file
    let (result, calls) = dry_run(&json!({"fallback": true}), "");
    ends(
        &result,
        "; fallback close-out-runner verdict-apply (general-purpose)",
    );
    let types = stages(&calls);
    let new = |t: &str| t == "close-out-runner" || t == "verdict-apply";
    assert!(!types.iter().any(|(t, _)| new(t)));
    let gp = |of: &str| types.contains(&("general-purpose".to_owned(), of.to_owned()));
    assert!(gp("close-out-runner") && gp("verdict-apply"));
    assert!(types.contains(&("process-format".to_owned(), String::new())));
    calls
        .iter()
        .filter(|c| c["type"] == "general-purpose")
        .for_each(stood_in);

    // a list names the types; and a typed call refused as not found falls back for the rest of the run
    let (result, calls) = dry_run(&json!({"fallback": ["verdict-apply"]}), "");
    ends(&result, "; fallback verdict-apply (general-purpose)");
    let types = stages(&calls);
    assert!(types.contains(&("close-out-runner".to_owned(), String::new())));
    assert!(gp_of(&types, "verdict-apply"));
    let (result, calls) = dry_run(&json!({}), "close-out-runner");
    ends(&result, "; fallback close-out-runner (general-purpose)");
    let types = stages(&calls);
    // the probe: one refused call, then the fallback
    let probes = types
        .iter()
        .filter(|(t, _)| t == "close-out-runner")
        .count();
    assert_eq!(probes, 1);

    // the builder is the session's own type, never stood in for
    let (result, _) = dry_run(&json!({"fallback": ["builder"]}), "");
    let refused = result.starts_with("THREW") && result.contains("builder");
    assert!(refused, "{result}");
}

fn gp_of(types: &[(String, String)], of: &str) -> bool {
    types.contains(&("general-purpose".to_owned(), of.to_owned()))
}

// A fix round's builder, owed for a format finding that verdict-apply set aside (a count of 1). Inside the workflow it has no Agent tool.
const BRIEF: &str = "BUILDER-BRIEF 485 T999 KIND=fix JOBS=1 TREE=/b9\nTHE TASK: 485 T999";
const OWED: &str = "PLAN REVIEW OWED\nMSG: 485 T999: the set-aside findings fixed\nDISPATCH:\nspec-fidelity MODE 4: review the plan at /b9";
const FILE: &str = "process-format fix round 1 file";
const ASK: &str = "runner process-format fix round 1 brief";

fn round(builder: &str, review: &str, files: &Value) -> (String, Vec<Value>) {
    let scene = json!({
        "apply": [1],
        "builder": [builder],
        "review": [review],
        "runner": {FILE: files},
    });
    scene_run(&json!({}), "", &scene)
}

fn labels(calls: &[Value]) -> Vec<String> {
    calls
        .iter()
        .map(|c| c["label"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn stopped_on(result: &str, said: &str) {
    let ok = result.contains("STOPPED at step 1") && result.contains(said);
    assert!(ok, "{result}");
}

#[test]
fn a_fix_round_s_plan_review_is_the_workflow_s_own_stage_before_its_hand_in() {
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let (result, calls) = round(OWED, "CLEAR - 2 decisions, all within", &filed);
    ends(&result, "; fallback none");
    // the builder is told it has no Agent tool and what to return; the review runs on its dispatch; the runner hands it in
    let builder = calls.iter().find(|c| c["type"] == "builder").unwrap();
    let told = builder["prompt"].as_str().unwrap();
    // ESCAPE OWES NO RECORD: STOP_OK - reads a guard's refusal in a dry run
    let ok = told.contains("PLAN REVIEW OWED") && told.contains("STOP_OK");
    assert!(ok, "{told}");
    let review = calls.iter().find(|c| c["type"] == "spec-fidelity").unwrap();
    assert_eq!(
        review["prompt"],
        "spec-fidelity MODE 4: review the plan at /b9"
    );
    let hand = calls
        .iter()
        .find(|c| c["label"] == "runner process-format fix round 1 hand-in")
        .unwrap();
    let cmd = hand["prompt"].as_str().unwrap();
    let want =
        "cd /b9 && make builder-done T=T999 F=485 MSG=\"485 T999: the set-aside findings fixed\"";
    assert!(cmd.contains(want), "{cmd}");
    let l = labels(&calls);
    let at = |s: &str| l.iter().position(|x| x == s).unwrap();
    assert!(
        at("builder process-format fix round 1") < at("plan review process-format fix round 1")
    );
    assert!(
        at("plan review process-format fix round 1")
            < at("runner process-format fix round 1 hand-in")
    );

    // the process rule goes to its own agent, on Opus too where its line says so, and the plan's reviewer is sent its own part alone
    let both = "PLAN REVIEW OWED\nMSG: m\nDISPATCH:\ndecide: dispatch each\nAGENT: rule-check\nthe rule\nAGENT: rule-check MODEL: opus\nthe rule again\nAGENT: plan-review\nthe section\nAGENT: plan-review MODEL: opus\nthe section again\nAGENT: spec-fidelity\nthe plan";
    let (result, calls) = round(both, "CLEAR", &filed);
    ends(&result, "; fallback none");
    let sent = |of: &str| -> Vec<String> {
        let own = calls.iter().filter(|c| c["type"] == of);
        own.map(|c| c["prompt"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(sent("rule-check"), ["the rule", "the rule again"]);
    assert_eq!(sent("plan-review"), ["the section", "the section again"]);
    assert_eq!(sent("spec-fidelity"), ["the plan"]);

    // a builder that handed itself in, no review owed, gets no review stage; a BLOCKED review, or a builder's reply in neither form, stops
    let (result, calls) = round("STATE: handed in to the lane", "", &filed);
    ends(&result, "; fallback none");
    assert!(!calls.iter().any(|c| c["type"] == "spec-fidelity"));
    let (result, _) = round(OWED, "BLOCKED - T999-x narrowing", &filed);
    stopped_on(&result, "BLOCKED - T999-x");
    let (result, _) = round("PLAN REVIEW OWED\nno message", "", &filed);
    stopped_on(&result, "PLAN REVIEW OWED");
}

#[test]
fn a_fix_round_s_brief_refused_for_a_tree_waits_and_asks_again() {
    let full = "builder-tree: refused - no tree handed out: memory in use is 6.4 of 10 GiB";
    let files = json!([{"ok": false, "line": full, "text": "T999"}]);
    let again = json!([{"ok": false, "line": full}, {"line": "T999", "prompt": BRIEF}]);
    let scene =
        json!({"apply": [1], "runner": {FILE: files, "process-format fix round 1 brief": again}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    // filed once, the brief asked again after each wait, never the task filed again
    let l = labels(&calls);
    let n = |s: &str| l.iter().filter(|x| *x == s).count();
    assert_eq!(n(&format!("runner {FILE}")), 1);
    assert_eq!(n(ASK), 2);
    let ask = calls.iter().find(|c| c["label"] == ASK).unwrap();
    let cmd = ask["prompt"].as_str().unwrap();
    let ok = cmd.contains("make builder-brief T=T999 F=485 KIND=fix CLOSE_OUT=T136")
        && cmd.contains("tail --pid=");
    assert!(ok, "{cmd}");

    // any other refusal stops at once, and the waits are bounded
    let other = json!([{"ok": false, "line": "builder-brief: refused - JOBS", "text": "T999"}]);
    let (result, _) = round("", "", &other);
    stopped_on(&result, "JOBS");
    let ever = vec![json!({"ok": false, "line": full}); 40];
    let scene =
        json!({"apply": [1], "runner": {FILE: files, "process-format fix round 1 brief": ever}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    stopped_on(&result, "no tree handed out");
    let asked = labels(&calls).iter().filter(|x| *x == ASK).count();
    assert!(asked > 1 && asked < 40, "{asked}");
}

// Every defined type the script names must be one the Workflow guard lets the saved close-out dispatch (`CLOSE_OUT_TYPES` in
// `rust/guard/session/src/guards/workflow_hooks.rs`), or the guard refuses the whole close-out. A script change naming a type the guard
// does not admit fails here, in its builder's checks; the guard's whole verdict over this file is its own test,
// `workflow_hooks::tests::the_repositorys_close_out_passes_the_guard`.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.order_is_code.
#[test]
fn every_type_the_close_out_names_is_one_the_workflow_guard_admits_there() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let script = std::fs::read_to_string(root.join(".claude/workflows/close-out.js")).unwrap();
    let guard =
        std::fs::read_to_string(root.join("rust/guard/session/src/guards/workflow_hooks.rs"))
            .unwrap();
    let list = guard
        .split("const CLOSE_OUT_TYPES")
        .nth(1)
        .and_then(|rest| rest.split("];").next())
        .unwrap_or_default();
    let admitted: Vec<&str> = list
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
        .collect();
    assert!(admitted.contains(&"close-out-runner"), "{list}");
    let named = karo_text::regex::build(r"agentType: '([\w-]+)'").unwrap();
    let mut types: Vec<String> = named
        .captures_iter(&script)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .filter(|t| t != "general-purpose")
        .collect();
    types.sort();
    types.dedup();
    assert!(types.contains(&"spec-fidelity".to_owned()), "{types:?}");
    let refused: Vec<&String> = types
        .iter()
        .filter(|t| !admitted.contains(&t.as_str()))
        .collect();
    assert!(refused.is_empty(), "{refused:?} not in CLOSE_OUT_TYPES");
}

// Where run 3's findings stand on text an earlier run saw and the round arbiter accepts them, make procedure-close is given run 3's
// verdict with RULED= the accept's trigger. Where it refuses that verdict for a finding on old text, the runner is told to run it again
// with the ruling file as FORMAT=. That file holds the reply's JSON object alone, its `Recorded:` line cut, since procedure-close reads a
// ruling only from a file that is JSON whole.
#[test]
fn an_accept_at_run_3_closes_on_run_3_s_verdict_with_the_trigger_ruled() {
    let ruling = "{\"ruling\": \"accept\", \"why\": \"w\"}";
    let scene = json!({
        "format": [1, 1, 1],
        "apply": [0, 0],
        "runner": {
            "format3 sort": [{"text": "reasons_sourced at h.md: \"(485 T154)\" (first seen in run 1)"}],
            "X-format ask": [{"line": "ask:X-format"}],
        },
        "arbiter": [{"verdict": "accept", "count": 1, "text": format!("{ruling}\n\nRecorded: make arbiter-ruled -> accept")}],
    });
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let prompt = |label: &str| {
        let c = calls.iter().find(|c| c["label"] == label);
        c.map_or(String::new(), |c| c["prompt"].as_str().unwrap().to_owned())
    };
    let record = prompt("runner record");
    let want = "FORMAT=/t/karo-close-out/485-T136-format3.md TRIAGE=/t RULED=ask:X-format\n";
    assert!(record.contains(want), "{record}");
    let back = "run it again with FORMAT=/t/karo-close-out/485-T136-X-format-ruling.md";
    assert!(record.contains(back), "{record}");
    let written = prompt("runner X-format ruling");
    let ok = written.contains(&format!("<<<TEXT\n{ruling}\nTEXT>>>"));
    assert!(ok, "{written}");

    // a reply that is no JSON is written whole
    let mut prose = scene.clone();
    prose["arbiter"] = json!([{"verdict": "accept", "count": 1, "text": "accept, see above"}]);
    let (_, calls) = scene_run(&json!({}), "", &prose);
    let c = calls
        .iter()
        .find(|c| c["label"] == "runner X-format ruling");
    let written = c.map_or("", |c| c["prompt"].as_str().unwrap());
    let whole = written.contains("<<<TEXT\naccept, see above\nTEXT>>>");
    assert!(whole, "{written}");
}

// The prompt of the last call `label`: a step rerun in its call's place comes after the one that failed.
fn prompt_of(calls: &[Value], label: &str) -> String {
    let c = calls.iter().rfind(|c| c["label"] == label);
    c.map_or(String::new(), |c| c["prompt"].as_str().unwrap().to_owned())
}

// A triage owed nothing still hands make procedure-close the path of the NONE reply it recorded, read from the line make claims-triage
// printed, since the runner may return `NONE` for the path itself; a NONE naming no file stops before the record.
#[test]
fn a_triage_owed_nothing_is_recorded_by_the_reply_s_path() {
    let reply = "/tmp/karo-check/process-triage/reply.md";
    let printed = format!("claims-triage KIND=process: no process claim is owed a triage - its NONE reply, the 3 claim(s) read and the 3 owed nothing, are recorded: TRIAGE={reply}");
    let scene =
        json!({"format": [0], "runner": {"triage1 bundle": [{"path": "NONE", "text": printed}]}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains(&format!(" TRIAGE={reply}\n")), "{record}");
    let scene = json!({"runner": {"triage1 bundle": [{"path": "NONE", "text": "no path"}]}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    let ok = result.contains("STOPPED at step 3") && result.contains("TRIAGE=");
    assert!(ok, "{result}");
    assert!(prompt_of(&calls, "runner record").is_empty());
}

// The runner may return a command's whole none-owed line in `line`, not the word `NONE`. Read as a bundle, it would send claims-triage or
// process-drift out with nothing to judge.
#[test]
fn a_none_owed_is_read_from_the_command_s_whole_line() {
    let reply = "/tmp/karo-check/process-triage/reply.md";
    let printed = format!("claims-triage KIND=process: no process claim is owed a triage - its NONE reply, the 3 claim(s) read and the 3 owed nothing, are recorded: TRIAGE={reply}");
    let no_drift = "claims-bundle KIND=process: no claim citing X owes process-drift";
    for over in [
        json!({"line": printed, "text": "", "path": ""}),
        json!({"line": "", "text": printed, "path": reply}),
    ] {
        let scene = json!({"format": [0], "runner": {"triage1 bundle": [over], "drift1 bundle": [{"line": no_drift}]}});
        let (result, calls) = scene_run(&json!({}), "", &scene);
        ends(&result, "; fallback none");
        let judged = |t: &str| calls.iter().any(|c| c["type"] == t);
        assert!(!judged("claims-triage"));
        assert!(!judged("process-drift"));
        let record = prompt_of(&calls, "runner record");
        assert!(record.contains(&format!(" TRIAGE={reply}\n")), "{record}");
    }
    // a bundle owed is still judged, at both steps
    let bundle = json!([{"line": "BUNDLE", "text": "", "path": "/b"}]);
    let scene = json!({"runner": {"triage1 bundle": bundle, "drift1 bundle": bundle}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let judged = |t: &str| calls.iter().any(|c| c["type"] == t);
    assert!(judged("claims-triage") && judged("process-drift"));
}

// A fix round's task is filed held from the run list (`CLOSE_OUT=`): on the list, the lane's runner could brief it before the close-out
// does, and the close-out's own brief would be refused. A brief refused all the same names the command that takes the held task.
#[test]
fn a_fix_round_is_filed_held_from_the_run_list_for_its_own_brief() {
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let (result, calls) = round("STATE: handed in to the lane", "", &filed);
    ends(&result, "; fallback none");
    let cmd = prompt_of(&calls, &format!("runner {FILE}"));
    let want = "make task-add F=485 KIND=docs/tooling CLOSE_OUT=T136 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=";
    assert!(cmd.contains(want), "{cmd}");
    let no = json!([{"ok": false, "line": "builder-brief: refused - x", "text": "T999"}]);
    let (result, _) = round("", "", &no);
    let takes = "T999 is held from the run list: make builder-brief T=T999 F=485 KIND=fix CLOSE_OUT=T136 takes it";
    stopped_on(&result, takes);
    // a filing that failed names no task to take
    let none = json!([{"ok": false, "line": "task-add: refused", "text": ""}]);
    let (result, _) = round("", "", &none);
    stopped_on(&result, "task-add: refused");
    assert!(!result.contains("is held from the run list"), "{result}");
}

// A step that fails returns ok:false, which the Workflow tool keeps as the call's result, so a plain resume would replay the stop from its
// cache. The stop names the step to rerun. `record` shares its call with `ledger`: a resume given it as `rerun` sends that call as it was,
// whose saved failure comes back, then asks for the step and those after it in a call of its own, which runs live.
#[test]
fn a_resume_reruns_the_step_that_stopped() {
    let no = json!({"ok": false, "line": "procedure-close: refused - x"});
    let scene = json!({"runner": {"record": [no]}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    let ok = result.contains("STOPPED at step 5") && result.contains("rerun: 'record'");
    assert!(ok, "{result}");
    // the runner stops at the failed step, so the one after it is not run
    assert!(prompt_of(&calls, "runner ledger").is_empty());
    let whole = |calls: &[Value]| {
        let c = calls.iter().find(|c| c["label"] == "runner record");
        c.unwrap()["whole"].clone()
    };
    let sent = whole(&calls);
    let (result, calls) = scene_run(&json!({"rerun": "record"}), "", &scene);
    ends(&result, "; fallback none");
    assert_eq!(whole(&calls), sent, "the saved call's prompt changed");
    let record = prompt_of(&calls, "runner record");
    assert!(record.ends_with("\nRERUN: record (485 T157)"), "{record}");
    let rerun = calls
        .iter()
        .filter(|c| c["prompt"].as_str().unwrap().contains("RERUN:"))
        .count();
    assert_eq!(rerun, 1);
    // stopped again on the rerun, the next resume names a fresh one
    let twice = json!({"runner": {"record": [no, no]}});
    let (result, _) = scene_run(&json!({"rerun": "record"}), "", &twice);
    assert!(result.contains("rerun: 'record #2'"), "{result}");
    let (result, _) = scene_run(&json!({"rerun": "record #2"}), "", &twice);
    assert!(result.contains("rerun: 'record #3'"), "{result}");
}

// A runner that answers for some of its steps alone leaves the next with no result (524 T77, 2026-12-24: step 1 of 2 returned). The step
// the stop names must rerun all the same, else the resume replays the stop from the cache. The drift bundle runs only where the triage
// before it returned NONE, which its own call has to be told.
// The stop says the runner left the step out, not that the agent died, and the prompt asks an entry of a step told to run nothing.
// The runners that left one out had read a triage's NONE as nothing left to do, so the bundle's condition says that NONE makes it owed.
#[test]
fn a_resume_reruns_a_step_the_runner_left_out() {
    let left = json!({"leftOut": true});
    for step in ["drift1 bundle", "ledger", "record"] {
        let scene = json!({"runner": {step: [left]}});
        let (result, calls) = scene_run(&json!({}), "", &scene);
        let why = " - the runner left this step out of its reply; last reply ";
        let named = result.contains(why) && result.ends_with(&format!("rerun: '{step}'"));
        assert!(named, "{result}");
        let shared = calls.iter().find(|c| c["label"] == "runner triage1 bundle");
        let whole = shared.unwrap()["whole"].as_str().unwrap();
        for asked in [
            "every step up to the first that fails, one that says to run nothing included",
            "Else, its \"NONE\" too, this step is owed.",
        ] {
            assert!(whole.contains(asked), "{whole}");
        }
        let (result, calls) = scene_run(&json!({"rerun": step}), "", &scene);
        ends(&result, "; fallback none");
        let sent = prompt_of(&calls, &format!("runner {step}"));
        let own = format!("\nRERUN: {step} (485 T157)");
        assert!(sent.ends_with(&own), "{sent}");
        let before = "\nThe step before was run already and returned: \"NONE sha\"\n";
        let told = sent.contains(before);
        assert_eq!(told, step == "drift1 bundle", "{sent}");
    }
    // an agent that died gave no reply, which its stop still says
    let scene = json!({"runner": {"ledger": [{"died": true}]}});
    let (result, _) = scene_run(&json!({}), "", &scene);
    let died = result.contains("no reply (the agent died or was skipped)");
    assert!(died, "{result}");
    // stopped again in its own call, the next resume's number reaches it too
    let failed = json!({"ok": false, "line": "refused - x"});
    let scene = json!({"runner": {"drift1 bundle": [left, failed]}});
    let (result, _) = scene_run(&json!({"rerun": "drift1 bundle"}), "", &scene);
    assert!(result.contains("rerun: 'drift1 bundle #2'"), "{result}");
    let scene = json!({"runner": {"drift1 bundle": [left]}});
    let (result, calls) = scene_run(&json!({"rerun": "drift1 bundle #2"}), "", &scene);
    ends(&result, "; fallback none");
    let sent = prompt_of(&calls, "runner drift1 bundle");
    let own = "\nRERUN: drift1 bundle #2 (485 T157)";
    assert!(sent.ends_with(own), "{sent}");
}

// A resume past two stops names both steps: naming the second alone would replay the first stop's cached refusal. Each step's prompt
// carries only its own entry, the one its earlier resume sent, so that step's good reply is still taken from the cache. The stop prints
// the whole list to pass. The two steps of one call are rerun each in its turn.
#[test]
fn a_resume_past_two_stops_reruns_both_steps() {
    let no = json!({"ok": false, "line": "refused - x"});
    for first in ["format1 bundle", "record"] {
        let scene = json!({"runner": {first: [no], "ledger": [no]}});
        let (result, _) = scene_run(&json!({"rerun": first}), "", &scene);
        let both = format!("rerun: ['{first}', 'ledger']");
        assert!(result.contains(&both), "{result}");
        let list = json!({"rerun": [first, "ledger"]});
        let (result, calls) = scene_run(&list, "", &scene);
        ends(&result, "; fallback none");
        for step in [first, "ledger"] {
            let sent = prompt_of(&calls, &format!("runner {step}"));
            let own = format!("\nRERUN: {step} (485 T157)");
            assert!(sent.ends_with(&own), "{sent}");
        }
        // a listed step stopped again takes its next number in its own place
        let scene = json!({"runner": {first: [no], "ledger": [no, no]}});
        let (result, _) = scene_run(&list, "", &scene);
        let next = format!("rerun: ['{first}', 'ledger #2']");
        assert!(result.contains(&next), "{result}");
    }
}

// One step given twice is rerun at its highest number: read at the first, the saved failure would be replayed.
#[test]
fn a_step_listed_twice_reruns_at_its_highest_number() {
    let no = json!({"ok": false, "line": "refused - x"});
    let scene = json!({"runner": {"record": [no, no]}});
    for list in [
        ["record", "record #2", "triage1 bundle"],
        ["record #2", "triage1 bundle", "record"],
    ] {
        let (result, calls) = scene_run(&json!({"rerun": list}), "", &scene);
        let sent = prompt_of(&calls, "runner record");
        assert!(sent.ends_with("\nRERUN: record #2 (485 T157)"), "{sent}");
        let one = result.matches("record #").count() == 1 && result.contains("'record #3'");
        assert!(one && result.contains("'triage1 bundle'"), "{result}");
    }
}

// The stop carries the refusal's reasons, not its first line alone: a refusal often ends that line in a colon, its reasons in the
// reply's `text`.
#[test]
fn a_stop_carries_the_failed_reply_s_text() {
    let line = "procedure-close: refused - T92 closes out with evidence missing:";
    let stop = |text: &str| {
        let no = json!([{"ok": false, "line": line, "text": text}]);
        scene_run(&json!({}), "", &json!({"runner": {"record": no}})).0
    };
    let why = "\n  - FORMAT= counts 2 findings\n  - no TRIAGE= reply";
    let said = format!("{line} - FORMAT= counts 2 findings - no TRIAGE= reply; last reply");
    // the reasons alone, or the whole output with the line at its head, said once
    for text in [why.to_owned(), format!("{line}{why}")] {
        let result = stop(&text);
        assert!(result.contains(&said), "{result}");
    }
    // a text that adds nothing is not repeated; a long one is shortened
    let result = stop(line);
    assert!(result.contains(&format!("{line}; last reply")), "{result}");
    let result = stop(&"reason ".repeat(500));
    let short = result.contains("reason ...; last reply") && result.len() < 1_200;
    assert!(short, "{result}");
    // the runner gives the reasons only where it is told to: both places that say what a failure returns ask for them
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    for (file, asks) in [
        (
            ".claude/workflows/close-out.js",
            "on a failure every line the failed command printed after that first one",
        ),
        (
            ".claude/agents/close-out-runner.md",
            "every line it printed after that one, verbatim, in `text`",
        ),
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(text.contains(asks), "{file}");
    }
}

// A fix round filed whose brief is refused is resumed at its brief: a rerun of the filing step would file the round a second time.
#[test]
fn a_resume_past_a_refused_brief_briefs_the_task_already_filed() {
    const BRIEF_STEP: &str = "process-format fix round 1 brief";
    let no = json!({"ok": false, "line": "builder-brief: refused - T999: its line is on staging, not yet on develop", "text": "T999"});
    let (result, _) = round("", "", &json!([no]));
    stopped_on(&result, &format!("rerun: '{BRIEF_STEP}'"));

    // the resume: the filing step replayed from the cache, its prompt unchanged, then the brief alone asked
    let resumed = |brief: Value| {
        let scene = json!({"apply": [1], "runner": {FILE: [no], BRIEF_STEP: [brief]}});
        scene_run(&json!({"rerun": BRIEF_STEP}), "", &scene)
    };
    let (result, calls) = resumed(json!({"line": "T999", "prompt": BRIEF}));
    ends(&result, "; fallback none");
    let filing = prompt_of(&calls, &format!("runner {FILE}"));
    assert!(!filing.contains("RERUN:"), "{filing}");
    let asked = prompt_of(&calls, ASK);
    let ok = asked.contains("make builder-brief T=T999 F=485 KIND=fix CLOSE_OUT=T136")
        && asked.contains("RERUN:")
        && !asked.contains("task-add");
    assert!(ok, "{asked}");
    // refused again, the next resume asks the brief afresh
    let (result, _) = resumed(no.clone());
    stopped_on(&result, &format!("rerun: '{BRIEF_STEP} #2'"));

    // a filing that failed gave no id, so the filing is what reruns
    let none = json!([{"ok": false, "line": "task-add: refused", "text": "no id printed"}]);
    let (result, _) = round("", "", &none);
    stopped_on(&result, &format!("rerun: '{FILE}'"));
}

// A fix that changes a guard file is handed in with the builder's reason, since the hand-in is refused without GUARD=. Neither the reason
// nor the message may close the command's quotes or run a command of its own.
#[test]
fn a_fix_round_s_hand_in_passes_the_builder_s_guard_reason() {
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let hand_in = |said: &str| {
        let (result, calls) = round(said, "CLEAR - 1 decision", &filed);
        ends(&result, "; fallback none");
        let told = prompt_of(&calls, "builder process-format fix round 1");
        assert!(told.contains("\nGUARD: "), "{told}");
        prompt_of(&calls, "runner process-format fix round 1 hand-in")
    };
    let guarded = OWED.replace(
        "\nDISPATCH:",
        "\nGUARD: the `cd` \"doubt\" of $X\nDISPATCH:",
    );
    let cmd = hand_in(&guarded);
    let want = "MSG=\"485 T999: the set-aside findings fixed\" GUARD=\"the cd doubt of X\"\n";
    assert!(cmd.contains(want), "{cmd}");
    let ticked = OWED.replace("findings fixed", "`findings` fixed");
    let cmd = hand_in(&ticked);
    assert!(cmd.contains("the set-aside findings fixed\"\n"), "{cmd}");
    // no guard file changed, no GUARD=: the line left out, `none`, or words of the dispatch alone
    let none = OWED.replace("\nDISPATCH:", "\nGUARD: none\nDISPATCH:");
    let after = format!("{OWED}\nGUARD: a line of the dispatch");
    for said in [OWED, &none, &after] {
        let cmd = hand_in(said);
        assert!(!cmd.contains("GUARD="), "{cmd}");
    }
}

// Replies taken from real close-outs: a command's line as the runner copied it, its `BUNDLE=<dir>` a placeholder, and a verdict-apply
// reply whose one finding left is that a card is still too long.
const COPIED: &str = "claims-bundle KIND=process: 33 claim(s); dispatch the `process-drift` agent on the MANIFEST, save its reply, then `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`";
const CLAIMS: &str = "/tmp/karo-check/process-claims";
const SIZE_ALONE: &str = "verdict-apply: BUILDER_SCHEDULING_POLICY - 1 applied, 1 set aside; committed 49fb70dc62; set aside: terse_card at docs/process/BUILDER_SCHEDULING_POLICY/CLAUDE.md (every cut its FIX names is made, but the card is 1741 bytes from 1789, not the about 250 fewer asked, since the longer rank_order wording took most of it back; a further cut needs a passage the FIX does not name)";

fn no_bundle() -> Value {
    json!({"verdict": "process-drift: NO BUNDLE NAMED - 0 of 33 claims judged", "count": -1, "text": "process-drift: NO BUNDLE NAMED - 0 of 33 claims judged\n\nThe dispatch names no bundle, so I stopped, as my contract says to."})
}

fn of_type(calls: &[Value], t: &str) -> usize {
    calls.iter().filter(|c| c["type"] == t).count()
}

// Each judge of a bundle is sent the path the runner returned, never the command's copied line, whose `BUNDLE=<dir>` is a placeholder; a
// step with no path stops before its judge.
#[test]
fn a_judge_is_sent_its_bundle_by_the_path_the_step_holds() {
    let scene = json!({"format": [0], "runner": {
        "format1 bundle": [{"prompt": COPIED, "path": "/c/karo-process-format/1"}],
        "triage1 bundle": [{"line": "BUNDLE", "prompt": COPIED, "path": format!("{CLAIMS}/MANIFEST.md")}],
        "drift1 bundle": [{"line": "BUNDLE", "prompt": COPIED, "path": CLAIMS}],
    }});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let manifest = format!("{CLAIMS}/MANIFEST.md");
    for (label, path) in [
        ("process-format format1", "/c/karo-process-format/1/X.md"),
        ("claims-triage triage1", manifest.as_str()),
        ("process-drift drift1", manifest.as_str()),
    ] {
        let sent = prompt_of(&calls, label);
        let ok = sent.contains(path) && !sent.contains("<dir>");
        assert!(ok, "{label}: {sent}");
    }
    // the record takes the directory, whichever of the two the runner returned
    let record = prompt_of(&calls, "runner triage1 record");
    let dir = format!("BUNDLE={CLAIMS} REPLY=");
    assert!(record.contains(&dir), "{record}");

    let scene =
        json!({"runner": {"drift1 bundle": [{"line": "BUNDLE", "prompt": COPIED, "path": ""}]}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    let ok = result.contains("STOPPED at step 4") && result.contains("rerun: 'drift1 bundle'");
    assert!(ok, "{result}");
    assert_eq!(of_type(&calls, "process-drift"), 0);
}

// The round arbiter's dispatch names the MANIFEST `make arbiter-ask` wrote, and one with no path stops.
#[test]
fn the_arbiter_is_sent_its_manifest_by_path() {
    let asked = |path: &str| {
        let scene = json!({
            "format": [1, 1, 1],
            "runner": {
                "format3 sort": [{"text": "terse_card at CLAUDE.md: \"x\" (first seen in run 1)"}],
                "X-format ask": [{"line": "ask:X-format", "prompt": COPIED, "path": path}],
            },
            "arbiter": [{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}],
        });
        scene_run(&json!({}), "", &scene)
    };
    let (result, calls) = asked("/tmp/karo-check/arbiter-ask-x");
    ends(&result, "; fallback none");
    let sent = prompt_of(&calls, "round-arbiter X-format");
    let ok = sent.contains("/tmp/karo-check/arbiter-ask-x/MANIFEST.md") && !sent.contains("<dir>");
    assert!(ok, "{sent}");
    let (result, calls) = asked("");
    stopped_on(&result, "rerun: 'X-format ask'");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

// A judge that says it was given no bundle judged nothing, whatever count it gives: a count of -1 would go to a fix round, and one of 0
// would pass as clean. So it is asked once more with the path, then the close-out stops, nothing recorded or filed.
#[test]
fn a_judge_that_judged_nothing_is_asked_once_more_then_the_close_out_stops() {
    let bundle = json!([{"line": "BUNDLE", "prompt": COPIED, "path": CLAIMS}]);
    let trial_1 = json!({"verdict": "process-drift: no bundle named - 0 claims judged", "count": 0, "text": "process-drift: no bundle named - 0 claims judged"});
    for said in [no_bundle(), trial_1] {
        let scene = json!({"runner": {"drift1 bundle": bundle}, "drift": [said, said]});
        let (result, calls) = scene_run(&json!({}), "", &scene);
        let ok = result.contains("STOPPED at step 4")
            && result.contains("judged nothing")
            && result.contains("rerun: 'drift1 bundle'");
        assert!(ok, "{result}");
        assert_eq!(of_type(&calls, "process-drift"), 2);
        assert_eq!(of_type(&calls, "builder"), 0);
        assert!(prompt_of(&calls, "runner drift1 record").is_empty());
        assert!(prompt_of(&calls, "runner process-drift fix round file").is_empty());
        // answered on the second ask, the close-out goes on
        let scene = json!({"runner": {"drift1 bundle": bundle}, "drift": [said]});
        let (result, calls) = scene_run(&json!({}), "", &scene);
        ends(&result, "; fallback none");
        assert_eq!(of_type(&calls, "process-drift"), 2);
    }
    // the triage's and the format run's the same
    let none = json!({"verdict": "NO BUNDLE", "count": 0, "text": "NO BUNDLE: the dispatch named no bundle directory"});
    let scene = json!({"runner": {"triage1 bundle": bundle}, "triage": [none, none]});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    let ok = result.contains("STOPPED at step 3") && result.contains("rerun: 'triage1 bundle'");
    assert!(ok, "{result}");
    assert!(prompt_of(&calls, "runner triage1 record").is_empty());
    let scene = json!({"format": [0, 0], "formatted": [none, none]});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    stopped_on(&result, "judged nothing");
    assert!(prompt_of(&calls, "runner format1 verdict").is_empty());
}

// Where verdict-apply made every cut a FIX names and the card is still too long, the finding it sets aside owes no builder: the verdict
// names nothing more to do. Any other finding set aside does, and its builder is sent that one alone; where the count and the list do not
// match, the list is sent whole.
#[test]
fn a_leftover_that_is_a_size_alone_owes_no_builder() {
    let run = |count: i64, text: &str| {
        let filed = json!([{"line": "T999", "prompt": BRIEF}]);
        let scene = json!({"apply": [count], "applied": [text], "runner": {FILE: filed}});
        scene_run(&json!({}), "", &scene)
    };
    let (result, calls) = run(1, SIZE_ALONE);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 0);
    assert!(prompt_of(&calls, &format!("runner {FILE}")).is_empty());

    let other = "reasons_sourced at docs/process/X/why.md (its source is not in the verdict)";
    let (_, calls) = run(2, &format!("{SIZE_ALONE}, {other}"));
    assert_eq!(of_type(&calls, "builder"), 1);
    let sent = prompt_of(&calls, "builder process-format fix round 1");
    let ok = sent.contains(other) && !sent.contains("terse_card");
    assert!(ok, "{sent}");

    // a terse_card whose cuts are not made, and a count past the list, are the builder's
    let rationale = "verdict-apply: X - 0 applied, 1 set aside; committed a1; set aside: terse_card at docs/process/X/CLAUDE.md (the reason on the card is in no source the verdict names)";
    assert_eq!(of_type(&run(1, rationale).1, "builder"), 1);
    assert_eq!(of_type(&run(2, SIZE_ALONE).1, "builder"), 1);
}

// What the drift step owes a fix round is read from the reply's VERDICT lines, not from the count the judge gives: a count that left out
// the reply's one MISLABELED claim would pass it as clean.
#[test]
fn a_mislabeled_claim_alone_owes_the_drift_fix_round() {
    let bundle = json!([{"line": "BUNDLE", "path": CLAIMS}]);
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let key = "a.md::The rules behind a brief#X";
    let found = json!({"verdict": "process-drift: 2 claims - IN-STEP 1, MISLABELED 1", "count": 0, "text": format!("process-drift: 2 claims - IN-STEP 1, MISLABELED 1\n\nVERDICT {key} IN-STEP - says so\nVERDICT {key}@2 MISLABELED - should be GUESS")});
    let scene = json!({"drift": [found], "runner": {"drift1 bundle": bundle, "process-drift fix round file": filed}});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 1);
    let sent = prompt_of(&calls, "builder process-drift fix round");
    assert!(sent.contains("MISLABELED"), "{sent}");
}

// The findings verdict-apply sets aside go to the fix-reader, which completes the FIX of each whose fact stands in the code, and those go
// to verdict-apply again on the completed verdict. That costs far less than a builder, who is sent only what is left.
const FACT: &str = "reasons_sourced at docs/process/X/why.md (the reason is in the guard's code, not in the verdict)";
const CODE: &str =
    "rules_testable at docs/process/X/CLAUDE.md (the guard's own message must change)";
const COMPLETED: &str = "BUNDLE: /b/X.md\nprocess-format: X - 1 finding(s)\n\nreasons_sourced: BROKEN\nAT: docs/process/X/why.md\nWORDS: \"w\"\nWHY: y.\nFIX: \"the floor is 2 s\"\nREAD: rust/guard/src/guards/x.rs:12";

fn set_aside(items: &[&str]) -> String {
    let (n, list) = (items.len(), items.join(", "));
    format!("verdict-apply: X - 1 applied, {n} set aside; committed a1; set aside: {list}")
}

// A run whose applies count `counts` and reply `applied`, the fix-reader replying `read`; `over` holds the runner's steps beside the filing.
fn facts_run(
    counts: &[i64],
    applied: &[String],
    read: &Value,
    over: &Value,
) -> (String, Vec<Value>) {
    let mut steps = json!({FILE: [{"line": "T999", "prompt": BRIEF}]});
    let over = over.as_object().unwrap().clone();
    steps.as_object_mut().unwrap().extend(over);
    let scene = json!({"apply": counts, "applied": applied, "facts": read, "runner": steps});
    scene_run(&json!({}), "", &scene)
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied.
#[test]
fn a_finding_set_aside_for_a_fact_in_the_code_is_completed_and_applied_with_no_builder() {
    let none = json!({});
    let read = json!([{"count": 1, "text": COMPLETED}]);
    let (result, calls) = facts_run(&[1, 0], &[set_aside(&[FACT])], &read, &none);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 0);
    let sent = prompt_of(&calls, "fix-reader facts1");
    let told = "TREE=/t IDENT=X VERDICT=/t/karo-close-out/485-T136-format1.md\nSET ASIDE (1): ";
    assert!(sent.contains(&format!("{told}{FACT}")), "{sent}");
    let facts = "/t/karo-close-out/485-T136-facts1.md";
    let kept = prompt_of(&calls, "runner facts1 verdict");
    let whole = kept.contains(facts) && kept.contains(&format!("<<<TEXT\n{COMPLETED}\nTEXT>>>"));
    assert!(whole, "{kept}");
    let again = prompt_of(&calls, "verdict-apply apply1 facts");
    let ok = again.contains(&format!("ROUND=1 IDENT=X VERDICT={facts}"));
    assert!(ok, "{again}");

    // what the reader leaves, and what the second apply sets aside, are the builder's, and those alone
    let left = format!("{COMPLETED}\n\nLEFT: {CODE}");
    let read = json!([{"count": 1, "text": left}]);
    let (_, calls) = facts_run(&[2, 0], &[set_aside(&[FACT, CODE])], &read, &none);
    let kept = prompt_of(&calls, "runner facts1 verdict");
    assert!(!kept.contains("LEFT:"), "{kept}");
    let sent = prompt_of(&calls, "builder process-format fix round 1");
    let ok = sent.contains(CODE) && !sent.contains(FACT);
    assert!(ok, "{sent}");
    let twice = [set_aside(&[FACT, CODE]), set_aside(&[FACT])];
    let (_, calls) = facts_run(&[2, 1], &twice, &read, &none);
    let sent = prompt_of(&calls, "builder process-format fix round 1");
    assert!(sent.contains(CODE) && sent.contains(FACT), "{sent}");
    // nothing completed: no second apply
    let text = format!("process-format: X - 0 finding(s)\nLEFT: {CODE}");
    let read = json!([{"count": 0, "text": text}]);
    let (_, calls) = facts_run(&[1], &[set_aside(&[CODE])], &read, &none);
    assert_eq!(of_type(&calls, "fix-reader"), 1);
    assert_eq!(of_type(&calls, "verdict-apply"), 1);
    assert_eq!(of_type(&calls, "builder"), 1);
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied.
#[test]
fn a_fact_reading_that_does_not_account_for_each_finding_sends_them_all_to_the_builder() {
    let none = json!({});
    // a reply short of a finding
    let read = json!([{"count": 1, "text": COMPLETED}]);
    let (_, calls) = facts_run(&[2], &[set_aside(&[FACT, CODE])], &read, &none);
    assert_eq!(of_type(&calls, "fix-reader"), 1);
    assert_eq!(of_type(&calls, "verdict-apply"), 1);
    let sent = prompt_of(&calls, "builder process-format fix round 1");
    assert!(sent.contains(FACT) && sent.contains(CODE), "{sent}");
    // the second apply refused: what was completed is the builder's, by its completed verdict
    let (_, calls) = facts_run(&[1, -1], &[set_aside(&[FACT])], &read, &none);
    let sent = prompt_of(&calls, "builder process-format fix round 1");
    assert!(sent.contains("485-T136-facts1.md"), "{sent}");
    // the completed verdict not written stops, its step named to rerun
    let no = json!({"facts1 verdict": [{"ok": false, "line": "disk full"}]});
    let (result, _) = facts_run(&[1], &[set_aside(&[FACT])], &read, &no);
    stopped_on(&result, "disk full");
    assert!(result.contains("rerun: 'facts1 verdict'"), "{result}");
}

// The third run's findings are sorted by `make procedure-sort`, which reads them as the record does; a runner comparing them with one
// earlier run by eye took text that came back as new ground, and the record then refused it.
#[test]
fn the_third_run_is_sorted_by_the_command_the_record_shares() {
    let scene = json!({"format": [1, 1, 1]});
    let (_, calls) = scene_run(&json!({}), "", &scene);
    let sort = prompt_of(&calls, "runner format3 sort");
    let ok =
        sort.contains("make procedure-sort IDENT=X VERDICT=") && sort.contains("-format3-new.md");
    assert!(ok, "{sort}");
}

// the process-drift step's own cases
mod drift;

// a feature at the task cap, and one task a source file
mod cap;

// the text written after the last format run
mod closing;

// the figures' audit line, the records' commit and the filing
mod filed;

// the code faults an open task holds already
mod held;

// the base the text checks are told
mod base;

// what runs at once, and what never does
mod at_once;
