// 485 T145: the saved close-out workflow on a dry run - node runs `.claude/workflows/close-out.js` against a stubbed `agent()` -
// in a session started before its agent types existed. With `fallback: true`, or once a typed call is refused as not found,
// each stage of a type the session lacks runs as `general-purpose`, its prompt opening `Read .claude/agents/<type>.md and act as
// that agent.`; the run's line names the fallback.

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};

// The stub: each call recorded (its type, model, prompt's first two lines); a runner step returns a clean `NONE`, the first
// process-format run one finding and the next none, so the apply step runs; a call of type `failType` throws as the Agent tool
// does for a type the session lacks.
const HARNESS: &str = r#"
const fs = require('fs')
const [file, argsJson, failType] = process.argv.slice(1)
const body = fs.readFileSync(file, 'utf8').replace('export const meta', 'const meta')
const AsyncFunction = (async () => {}).constructor
const calls = []
let formats = 0
const agent = async (prompt, opts) => {
  const lines = prompt.split('\n')
  calls.push({ type: opts.agentType, model: opts.model || '', first: lines[0], second: lines[1] || '' })
  if (opts.agentType === failType) throw new Error(`Agent type '${failType}' not found`)
  const as = opts.agentType === 'general-purpose' ? (lines[0].match(/^Read \.claude\/agents\/([\w-]+)\.md /) || [])[1] : opts.agentType
  if (as === 'close-out-runner') return { label: opts.label, ok: true, line: 'NONE', prompt: 'p', path: '/t', text: 'sha', count: 0 }
  if (as === 'process-format') return { label: opts.label, verdict: 'v', count: formats++ === 0 ? 1 : 0, text: 't' }
  return { label: opts.label, verdict: 'v', count: 0, text: 't' }
}
new AsyncFunction('args', 'agent', 'phase', 'log', body)(JSON.parse(argsJson), agent, () => {}, () => {})
  .then(r => console.log(JSON.stringify({ result: r, calls })), e => console.log(JSON.stringify({ result: 'THREW ' + e, calls })))
"#;

fn dry_run(extra: &Value, fail: &str) -> (String, Vec<Value>) {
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
    let typed = types
        .iter()
        .filter(|(t, _)| t == "close-out-runner")
        .count();
    assert_eq!(typed, 1);

    // the builder is the session's own type, never stood in for
    let (result, _) = dry_run(&json!({"fallback": ["builder"]}), "");
    let refused = result.starts_with("THREW") && result.contains("builder");
    assert!(refused, "{result}");
}

fn gp_of(types: &[(String, String)], of: &str) -> bool {
    types.contains(&("general-purpose".to_owned(), of.to_owned()))
}
