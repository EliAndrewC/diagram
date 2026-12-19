// 485 T145: the saved close-out workflow on a dry run - node runs `.claude/workflows/close-out.js` against a stubbed `agent()` -
// in a session started before its agent types existed. With `fallback: true`, or once a typed call is refused as not found,
// each stage of a type the session lacks runs as `general-purpose`, its prompt opening `Read .claude/agents/<type>.md and act as
// that agent.`; the run's line names the fallback.

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};

// The stub: each call recorded (its type, model, label, prompt's first two lines and whole); a runner step returns a clean `NONE`,
// the first process-format run one finding and the next none, so the apply step runs; a call of type `failType` throws as the
// Agent tool does for a type the session lacks. `scene` (485 T156) scripts the rest, each list's replies taken in turn: `apply`
// verdict-apply's counts, `format` process-format's (485 T163), `arbiter` the round arbiter's replies, `builder` and `review`
// the builder's and the plan review's replies (else `handed in` and `CLEAR`), `runner` a step's replies by its step name, each
// over the clean one; `formatted`, `triage` and `drift` (490 T65) process-format's, the triage's and process-drift's replies, each
// over a judged one, and `applied` verdict-apply's reply lines, `facts` the fix-reader's
// replies (490 T68; else one that accounts for nothing).
const HARNESS: &str = r"
const fs = require('fs')
const [file, argsJson, failType, sceneJson] = process.argv.slice(1)
const body = fs.readFileSync(file, 'utf8').replace('export const meta', 'const meta')
const AsyncFunction = (async () => {}).constructor
const scene = JSON.parse(sceneJson || '{}')
const next = (list, or) => (list && list.length ? list.shift() : or)
const calls = []
let formats = 0
const agent = async (prompt, opts) => {
  const lines = prompt.split('\n')
  calls.push({ type: opts.agentType, model: opts.model || '', label: opts.label || '', first: lines[0], second: lines[1] || '', prompt })
  if (opts.agentType === failType) throw new Error(`Agent type '${failType}' not found`)
  const as = opts.agentType === 'general-purpose' ? (lines[0].match(/^Read \.claude\/agents\/([\w-]+)\.md /) || [])[1] : opts.agentType
  if (as === 'close-out-runner') {
    const step = (opts.label || '').replace(/^runner /, '').replace(/ \(general-purpose\)$/, '')
    const over = next((scene.runner || {})[step], {})
    return { label: opts.label, ok: true, line: 'NONE', prompt: 'p', path: '/t', text: 'sha', count: 0, ...over }
  }
  if (as === 'process-format') return { label: opts.label, verdict: 'v', count: scene.format ? next(scene.format, 0) : formats++ === 0 ? 1 : 0, text: 'process-format: X - 0 finding(s)', ...next(scene.formatted, {}) }
  if (as === 'claims-triage') return { label: opts.label, verdict: 'NONE', count: 0, text: 'NONE', ...next(scene.triage, {}) }
  if (as === 'process-drift') return { label: opts.label, verdict: 'v', count: 0, text: 'VERDICT k IN-STEP - ok', ...next(scene.drift, {}) }
  if (as === 'round-arbiter' && scene.arbiter) return { label: opts.label, ...next(scene.arbiter, {}) }
  if (as === 'verdict-apply') return { label: opts.label, verdict: 'v', count: next(scene.apply, 0), text: next(scene.applied, 't') }
  if (as === 'fix-reader') return { label: opts.label, verdict: 'v', count: 0, text: 't', ...next(scene.facts, {}) }
  if (as === 'builder') return next(scene.builder, 'STATE: handed in to the lane')
  if (as === 'spec-fidelity') return next(scene.review, 'CLEAR - 1 decision')
  return { label: opts.label, verdict: 'v', count: 0, text: 't' }
}
new AsyncFunction('args', 'agent', 'phase', 'log', body)(JSON.parse(argsJson), agent, () => {}, () => {})
  .then(r => console.log(JSON.stringify({ result: r, calls })), e => console.log(JSON.stringify({ result: 'THREW ' + e, calls })))
";

fn dry_run(extra: &Value, fail: &str) -> (String, Vec<Value>) {
    scene_run(extra, fail, &json!({}))
}

// A dry run under `scene` (the harness's).
fn scene_run(extra: &Value, fail: &str, scene: &Value) -> (String, Vec<Value>) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut args = json!({"tree": "/t", "feature": "485", "task": "T136", "ident": "X", "procedure": "process-decision-conversion", "brief_at": "z"});
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let out = Command::new("node")
        .args(["-e", HARNESS])
        .arg(root.join(".claude/workflows/close-out.js"))
        .arg(args.to_string())
        .arg(fail)
        .arg(scene.to_string())
        .output()
        .unwrap();
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    let result = said["result"].as_str().unwrap_or_default().to_owned();
    (result, said["calls"].as_array().unwrap().clone())
}

// Each stage's dispatched type, by the type it stands for: (`general-purpose`, the type read) or (the type, "").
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
    // the close-out's own first line follows, so the ledger and the figures still find the pass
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
    // with no fallback the types are dispatched by name, as before
    let (result, calls) = dry_run(&json!({}), "");
    ends(&result, "; fallback none");
    let types = stages(&calls);
    assert!(types.contains(&("verdict-apply".to_owned(), String::new())));
    assert!(!types.iter().any(|(t, _)| t == "general-purpose"));

    // fallback: true - the runner and the apply step, the types 485 T132/T133 added, run as general-purpose reading their files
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

// 485 T156: a fix round's builder (a set-aside format finding, verdict-apply's count 1) inside the workflow, which has no Agent tool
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

    // a builder that handed itself in (no review owed) owes no stage; a BLOCKED review, or a reply in neither form, stops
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

    // any other refusal stops as before, and the waits are bounded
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

// 485 T166: every defined type the script names is one the Workflow guard lets the saved close-out dispatch (`CLOSE_OUT_TYPES` in
// rust/guard/src/guards/workflow_hooks.rs) - T156 added the plan review's spec-fidelity to both in one commit, and the session's
// develop guard, a promotion behind, refused every close-out. A script change naming a type the guard does not admit fails here,
// in its builder's checks; the guard's whole verdict over this file is its own test,
// `workflow_hooks::tests::the_repositorys_close_out_passes_the_guard`.
#[test]
fn every_type_the_close_out_names_is_one_the_workflow_guard_admits_there() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let script = std::fs::read_to_string(root.join(".claude/workflows/close-out.js")).unwrap();
    let guard =
        std::fs::read_to_string(root.join("rust/guard/src/guards/workflow_hooks.rs")).unwrap();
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
    let named = l7r_base::regex::build(r"agentType: '([\w-]+)'").unwrap();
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

// RED FIRST (485 T163): run 3's findings old ground, the round arbiter's accept - make procedure-close is given run 3's verdict
// with RULED= the accept's trigger (485 T137 was refused `does not pass` on the ruling file and closed by hand so), told to fall
// back to the ruling where it holds a finding old; the ruling file holds the reply's JSON object alone, its `Recorded:` line cut.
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
    let want = "FORMAT=/t/l7r-close-out/485-T136-format3.md TRIAGE=/t RULED=ask:X-format\n";
    assert!(record.contains(want), "{record}");
    let back = "run it again with FORMAT=/t/l7r-close-out/485-T136-X-format-ruling.md";
    assert!(record.contains(back), "{record}");
    let written = prompt("runner X-format ruling");
    let ok = written.contains(&format!("<<<TEXT\n{ruling}\nTEXT>>>"));
    assert!(ok, "{written}");

    // a reply that is no JSON is written whole, as before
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

fn prompt_of(calls: &[Value], label: &str) -> String {
    let c = calls.iter().find(|c| c["label"] == label);
    c.map_or(String::new(), |c| c["prompt"].as_str().unwrap().to_owned())
}

// RED FIRST (485 T157): a triage owed nothing hands make procedure-close the NONE reply it recorded, read from the line
// make claims-triage printed - T136's runner returned `NONE` for its path and the record ran with TRIAGE=NONE; a NONE naming
// no file stops before the record
#[test]
fn a_triage_owed_nothing_is_recorded_by_the_reply_s_path() {
    let reply = "/tmp/l7r-check/process-triage/reply.md";
    let printed = format!("claims-triage KIND=process: no process claim is owed a triage - its NONE reply, the 3 claim(s) read and the 3 owed nothing, are recorded: TRIAGE={reply}");
    let scene = json!({"runner": {"triage1 bundle": [{"path": "NONE", "text": printed}]}});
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

// RED FIRST (490 T54): the runner may return a command's whole none-owed line in `line`, not the word `NONE` - 490 T01's did at
// the triage, and claims-triage was dispatched with no bundle; the drift step's none line (claims-bundle's) is read the same
#[test]
fn a_none_owed_is_read_from_the_command_s_whole_line() {
    let reply = "/tmp/l7r-check/process-triage/reply.md";
    let printed = format!("claims-triage KIND=process: no process claim is owed a triage - its NONE reply, the 3 claim(s) read and the 3 owed nothing, are recorded: TRIAGE={reply}");
    let no_drift = "claims-bundle KIND=process: no claim citing X owes process-drift";
    for over in [
        json!({"line": printed, "text": "", "path": ""}),
        json!({"line": "", "text": printed, "path": reply}),
    ] {
        let scene =
            json!({"runner": {"triage1 bundle": [over], "drift1 bundle": [{"line": no_drift}]}});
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

// RED FIRST (490 T62): a fix round's task is filed held from the run list (`CLOSE_OUT=`), so the lane's runner never briefs it
// before the close-out does - 490 T02's round was refused `being briefed by the lane's runner` and the close-out stopped; a brief
// refused all the same names the command that takes the held task
#[test]
fn a_fix_round_is_filed_held_from_the_run_list_for_its_own_brief() {
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let (result, calls) = round("STATE: handed in to the lane", "", &filed);
    ends(&result, "; fallback none");
    let cmd = prompt_of(&calls, &format!("runner {FILE}"));
    let want = "make task-add F=485 KIND=docs/tooling CLOSE_OUT=T136 TITLE=";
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

// RED FIRST (485 T157): a step that fails returns ok:false, which the Workflow tool keeps as the call's result, so a resume
// replayed T136's stop from its cache; the stop names the step to rerun, and a resume given it as `rerun` changes that step's
// prompt alone, so it and everything after run live
#[test]
fn a_resume_reruns_the_step_that_stopped() {
    let refused = json!([{"ok": false, "line": "procedure-close: refused - x"}]);
    let scene = json!({"runner": {"record": refused}});
    let (result, _) = scene_run(&json!({}), "", &scene);
    let ok = result.contains("STOPPED at step 5") && result.contains("rerun: 'record'");
    assert!(ok, "{result}");
    let (result, calls) = scene_run(&json!({"rerun": "record"}), "", &json!({}));
    ends(&result, "; fallback none");
    let record = prompt_of(&calls, "runner record");
    assert!(record.ends_with("\nRERUN: record (485 T157)"), "{record}");
    let rerun = calls
        .iter()
        .filter(|c| c["prompt"].as_str().unwrap().contains("RERUN:"))
        .count();
    assert_eq!(rerun, 1);
    // stopped again on the rerun, the next resume names a fresh one
    let (result, _) = scene_run(&json!({"rerun": "record"}), "", &scene);
    assert!(result.contains("rerun: 'record #2'"), "{result}");
    let (result, _) = scene_run(&json!({"rerun": "record #2"}), "", &scene);
    assert!(result.contains("rerun: 'record #3'"), "{result}");
}

// RED FIRST (490 T77): a resume past two stops names both steps - `rerun` held one, so 490 T03's second resume (2026-12-18) would have
// replayed the first stop's cached refusal. Each step's prompt carries its own entry alone, the one its earlier resume sent, so
// that step's good reply is still taken from the cache; the stop prints the whole list to pass
#[test]
fn a_resume_past_two_stops_reruns_both_steps() {
    let refused = json!([{"ok": false, "line": "refused - x"}]);
    let scene = json!({"runner": {"record": refused}});
    let (result, _) = scene_run(&json!({"rerun": "triage1 bundle"}), "", &scene);
    let both = "rerun: ['triage1 bundle', 'record']";
    assert!(result.contains(both), "{result}");
    let list = json!({"rerun": ["triage1 bundle", "record"]});
    let (result, calls) = scene_run(&list, "", &json!({}));
    ends(&result, "; fallback none");
    for step in ["triage1 bundle", "record"] {
        let sent = prompt_of(&calls, &format!("runner {step}"));
        let own = format!("\nRERUN: {step} (485 T157)");
        assert!(sent.ends_with(&own), "{sent}");
    }
    // a listed step stopped again takes its next number in its own place
    let (result, _) = scene_run(&list, "", &scene);
    let next = "rerun: ['triage1 bundle', 'record #2']";
    assert!(result.contains(next), "{result}");
}

// RED FIRST (490 T77): a fix round filed whose brief is refused is resumed at its brief - the stop named the filing step, whose
// rerun filed 490 T03's round a second time (T71, then T73)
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

// RED FIRST (490 T77): a fix that changes a guard file is handed in with the builder's reason - 490 T73's was refused for want of
// GUARD=, its reason in its report alone; neither line may close the command's quotes or run a command of its own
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

// 490 T65: what trial 2's close-out (490 T02, 2026-12-18) and trial 1's (T01) were given and said, as their runs' journals hold it
const COPIED: &str = "claims-bundle KIND=process: 33 claim(s); dispatch the `process-drift` agent on the MANIFEST, save its reply, then `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`";
const CLAIMS: &str = "/tmp/l7r-check/process-claims";
const SIZE_ALONE: &str = "verdict-apply: BUILDER_SCHEDULING_POLICY - 1 applied, 1 set aside; committed 49fb70dc62; set aside: terse_card at docs/process/BUILDER_SCHEDULING_POLICY/CLAUDE.md (every cut its FIX names is made, but the card is 1741 bytes from 1789, not the about 250 fewer asked, since the longer rank_order wording took most of it back; a further cut needs a passage the FIX does not name)";

fn no_bundle() -> Value {
    json!({"verdict": "process-drift: NO BUNDLE NAMED - 0 of 33 claims judged", "count": -1, "text": "process-drift: NO BUNDLE NAMED - 0 of 33 claims judged\n\nThe dispatch names no bundle, so I stopped, as my contract says to."})
}

fn of_type(calls: &[Value], t: &str) -> usize {
    calls.iter().filter(|c| c["type"] == t).count()
}

// RED FIRST (490 T65, item 2): each judge of a bundle is sent the path the runner returned, never the command's copied line, whose
// `BUNDLE=<dir>` is a placeholder; a step with no path stops before its judge
#[test]
fn a_judge_is_sent_its_bundle_by_the_path_the_step_holds() {
    let scene = json!({"format": [0], "runner": {
        "format1 bundle": [{"prompt": COPIED, "path": "/c/l7r-process-format/1"}],
        "triage1 bundle": [{"line": "BUNDLE", "prompt": COPIED, "path": format!("{CLAIMS}/MANIFEST.md")}],
        "drift1 bundle": [{"line": "BUNDLE", "prompt": COPIED, "path": CLAIMS}],
    }});
    let (result, calls) = scene_run(&json!({}), "", &scene);
    ends(&result, "; fallback none");
    let manifest = format!("{CLAIMS}/MANIFEST.md");
    for (label, path) in [
        ("process-format format1", "/c/l7r-process-format/1/X.md"),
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

// RED FIRST (490 T65, item 2): the round arbiter's dispatch names the MANIFEST `make arbiter-ask` wrote, and one with no path stops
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
    let (result, calls) = asked("/tmp/l7r-check/arbiter-ask-x");
    ends(&result, "; fallback none");
    let sent = prompt_of(&calls, "round-arbiter X-format");
    let ok = sent.contains("/tmp/l7r-check/arbiter-ask-x/MANIFEST.md") && !sent.contains("<dir>");
    assert!(ok, "{sent}");
    let (result, calls) = asked("");
    stopped_on(&result, "rerun: 'X-format ask'");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

// RED FIRST (490 T65, item 3): a judge that says it was given no bundle judged nothing - trial 2's count was -1 and went to a fix
// round, trial 1's was 0 and passed as clean - so it is asked once more with the path, then the close-out stops, nothing recorded or
// filed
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

// RED FIRST (490 T65, item 4): trial 2's one set-aside finding was a card's size alone, every cut its FIX names made - no builder is
// owed; a finding beside it is, and its builder is sent that one alone; a list the count does not match is sent whole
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

// RED FIRST (490 T65): what the drift step owes a fix round is read from the reply's VERDICT lines - a MISLABELED claim (trial 2 had
// one) was in no count the judge was asked for, so a reply whose one finding it was passed as clean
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

// RED FIRST (490 T68): a finding verdict-apply sets aside because its fact stands in the code goes to the fix-reader, which completes
// its FIX from the code, and to verdict-apply again on the completed verdict - trial 3's six settled so in 62 s, where trial 2's
// went to a whole builder (2.2M tokens); a builder is sent only what the reader leaves
const FACT: &str = "reasons_sourced at docs/process/X/why.md (the reason is in the guard's code, not in the verdict)";
const CODE: &str =
    "rules_testable at docs/process/X/CLAUDE.md (the guard's own message must change)";
const COMPLETED: &str = "BUNDLE: /b/X.md\nprocess-format: X - 1 finding(s)\n\nreasons_sourced: BROKEN\nAT: docs/process/X/why.md\nWORDS: \"w\"\nWHY: y.\nFIX: \"the floor is 2 s\"\nREAD: rust/guard/src/guards/x.rs:12";

fn set_aside(items: &[&str]) -> String {
    let (n, list) = (items.len(), items.join(", "));
    format!("verdict-apply: X - 1 applied, {n} set aside; committed a1; set aside: {list}")
}

// A run whose applies count `counts` and reply `applied`, the fix-reader replying `read`, `over` the runner's steps beside the filing.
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

#[test]
fn a_finding_set_aside_for_a_fact_in_the_code_is_completed_and_applied_with_no_builder() {
    let none = json!({});
    let read = json!([{"count": 1, "text": COMPLETED}]);
    let (result, calls) = facts_run(&[1, 0], &[set_aside(&[FACT])], &read, &none);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 0);
    let sent = prompt_of(&calls, "fix-reader facts1");
    let told = "TREE=/t IDENT=X VERDICT=/t/l7r-close-out/485-T136-format1.md\nSET ASIDE (1): ";
    assert!(sent.contains(&format!("{told}{FACT}")), "{sent}");
    let facts = "/t/l7r-close-out/485-T136-facts1.md";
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

// RED FIRST (490 T68): the third run's findings are sorted by its own bundle's diff, the text since run 2 - a diff from the tree the
// close-out began on took round 1's text, which run 2 judged, as new ground, and a held tree commits nothing to diff from
#[test]
fn the_third_run_is_sorted_by_the_diff_since_the_second() {
    let scene = json!({
        "format": [1, 1, 1],
        "runner": {"format3 bundle": [{"path": "/c/l7r-process-format/3"}]},
    });
    let (_, calls) = scene_run(&json!({}), "", &scene);
    let sort = prompt_of(&calls, "runner format3 sort");
    let ok = sort.contains("/c/l7r-process-format/3/X.md") && !sort.contains("BASE");
    assert!(ok, "{sort}");
}

// RED FIRST (490 T80): a drift claim whose fix is code is filed as an ordinary task, never built inside the close-out - 490 T73's two
// guard faults cost 86 of trial 3's 140 active minutes and 6.2 of its 11.5 M tokens; the fix round is the ident's text alone
const UNSURE: &str = "rust/guard/shared/records/src/tree/unsure.rs::(file)#X";
const STRAY: &str = "rust/guard/src/guards/stray.rs::(file)#X";
const CARD: &str = "rust/guard/src/guards/confine.rs::(file)#X";
const NAMING: &str = "builder process-drift naming round";
const FIX_ROUND: &str = "builder process-drift fix round";

// A process-drift reply of `lines`, each a key, its verdict and its note.
fn drifted(lines: &[(&str, &str)]) -> Value {
    let said: Vec<String> = lines
        .iter()
        .map(|(key, ruled)| format!("VERDICT {key} {ruled}"))
        .collect();
    json!({"verdict": "process-drift: DRIFTED", "count": lines.len(), "text": said.join("\n")})
}

// A run whose drift passes reply `drift`, its code faults filed as T901, T902 and T903, `over` the runner's other steps.
fn drift_run(drift: &Value, over: &Value) -> (String, Vec<Value>) {
    let bundle = json!({"line": "BUNDLE", "path": CLAIMS});
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let mut runner = json!({
        "drift1 bundle": [bundle], "drift2 bundle": [bundle],
        "drift1 code 1 file": [{"line": "T901"}], "drift1 code 2 file": [{"line": "T902"}],
        "drift2 code 1 file": [{"line": "T903"}],
        "process-drift fix round file": filed, "process-drift naming round file": filed,
        "X-drift ask": [{"line": "ask:x", "path": "/b/MANIFEST.md"}],
    });
    runner
        .as_object_mut()
        .unwrap()
        .extend(over.as_object().unwrap().clone());
    let accept = json!([{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}]);
    let scene = json!({"format": [0], "drift": drift, "runner": runner, "arbiter": accept});
    scene_run(&json!({}), "", &scene)
}

#[test]
fn a_drift_claim_whose_fix_is_code_is_filed_and_settled_for_the_close() {
    let code = "DRIFTED - `sep` over-reads \"$x\"; fix: code; effect: a safe write is refused";
    let wrong = "DRIFTED - a directory is dropped; fix: code; effect: a wrong write passes: rm -r";
    let text = "DRIFTED - the card omits the shell; fix: claim; effect: none";
    let again = "DRIFTED - known (485 T901): `sep` over-reads; fix: code; effect: the same";
    let first = drifted(&[(UNSURE, code), (STRAY, wrong), (CARD, text)]);
    let second = drifted(&[(UNSURE, again), (CARD, "IN-STEP - ok")]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    let settled = "code faults filed, settled for the close: T901 T902;";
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

    // one fix round, the text's: it names the two tasks, changes no code and runs no tests
    assert_eq!(of_type(&calls, "builder"), 1);
    let sent = prompt_of(&calls, FIX_ROUND);
    let ok = [CARD, "T901 (", "T902 (", "CHANGE NO CODE", "no tests"]
        .iter()
        .all(|w| sent.contains(w));
    assert!(ok && sent.contains("docs/process/X/history.md"), "{sent}");
    // the second pass is told what was filed; the known fault goes to no arbiter
    let judge = prompt_of(&calls, "process-drift drift2");
    let told = format!("{UNSURE} (485 T901)");
    assert!(judge.contains(&told), "{judge}");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

#[test]
fn a_code_fault_alone_owes_a_round_that_names_its_task() {
    let code = "DRIFTED - x; fix: code; effect: none";
    let known = "DRIFTED - known (485 T901): x; fix: code; effect: none";
    let first = drifted(&[(UNSURE, code)]);
    let (result, calls) = drift_run(&json!([first, drifted(&[(UNSURE, known)])]), &json!({}));
    ends(&result, "; fallback none");
    assert!(prompt_of(&calls, FIX_ROUND).contains("T901 ("));

    // a fault the second pass finds is filed and named too, with no third pass; what is left of the text is the arbiter's
    let text = "CANNOT-TELL - needs y";
    let second = drifted(&[(UNSURE, known), (STRAY, code), (CARD, text)]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    assert!(result.contains("close: T901 T903;"), "{result}");
    let naming = prompt_of(&calls, NAMING);
    let ok = naming.contains("T903 (") && !naming.contains("T901 (");
    assert!(ok, "{naming}");
    let ask = prompt_of(&calls, "runner X-drift ask");
    let ok = ask.contains(CARD) && !ask.contains(STRAY) && !ask.contains(UNSURE);
    assert!(ok, "{ask}");
    assert_eq!(of_type(&calls, "process-drift"), 2);

    // a known mark naming a task this run did not file settles nothing
    let other = "DRIFTED - known (485 T5): x; fix: code; effect: none";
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
