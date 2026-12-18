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
// over the clean one.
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
  if (as === 'process-format') return { label: opts.label, verdict: 'v', count: scene.format ? next(scene.format, 0) : formats++ === 0 ? 1 : 0, text: 't' }
  if (as === 'round-arbiter' && scene.arbiter) return { label: opts.label, ...next(scene.arbiter, {}) }
  if (as === 'verdict-apply') return { label: opts.label, verdict: 'v', count: next(scene.apply, 0), text: 't' }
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
    let named = l7r_shared::regex::build(r"agentType: '([\w-]+)'").unwrap();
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
