// Every `make task-add` command in the prompts of the saved close-out workflow, taken through this crate's own checks. The
// workflow's dry run (`wait_reply`'s `close_out_dry.rs`) gives its filings canned replies, so it stays green when `make task-add`
// begins to ask for an answer the workflow does not give, and a close-out would then stop at its first filing.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use fancy_regex::Regex;
use l7r_gate_core::ci::fixtures::put;
use l7r_text::regex::build;
use serde_json::{json, Value};

use super::{landed, quick_repo};
use crate::held::one_check;
use crate::tests::env_of;

// The dry run's stub of `agent()`, the one `wait_reply` runs: a line of JSON in, a line out.
const HARNESS: &str =
    include_str!("../../../../wait_reply/src/wait_reply/close_out_dry/harness.js");

// A filing, to the close of its title; a value before it may stand in quotes.
const FILING: &str = r#"make task-add F=(?:[^\n"]|"[^"\n]*")*? TITLE="[^"\n]*""#;

fn workflow() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/workflows/close-out.js")
}

fn found(text: &str) -> Vec<String> {
    let each = build(FILING).unwrap();
    each.find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// The filings the workflow's source writes, comments aside, each as a pattern its rendered command matches.
fn written() -> Vec<Regex> {
    let source = std::fs::read_to_string(workflow()).unwrap();
    let code: Vec<&str> = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    let hole = build(r"\\\$\\\{.*?\\\}").unwrap();
    found(&code.join("\n"))
        .iter()
        .map(|c| {
            let quoted = fancy_regex::escape(c);
            build(&format!("^{}$", hole.replace_all(&quoted, ".*"))).unwrap()
        })
        .collect()
}

// The filings in the prompts of a dry run whose process-drift finds a fault that lets no wrong write through, one that does, a claim whose
// fix is the text and a citation, so that a builder is sent the rule of the fix round.
fn rendered() -> BTreeSet<String> {
    rendered_in("rust/guard/a.rs", "rust/guard/b.rs")
}

// [`rendered`] with its two code faults in the files `a` and `b`.
pub(super) fn rendered_in(a: &str, b: &str) -> BTreeSet<String> {
    let verdicts = "VERDICT rust/guard/a.rs::sep#X DRIFTED - `sep` over-reads \"$x\"; decided: \"one word\"; fix: code; effect: a safe write is refused\n\
        VERDICT rust/guard/b.rs::(file)#X DRIFTED - a directory is dropped; decided: \"none dropped\"; fix: code; effect: a wrong write passes: rm -r\n\
        VERDICT rust/guard/c.rs::(file)#X MISLABELED - should be GUESS"
        .replace("rust/guard/a.rs", a)
        .replace("rust/guard/b.rs", b);
    let brief = "BUILDER-BRIEF 9001 T999 KIND=fix JOBS=1 TREE=/b9\nTHE TASK: 9001 T999";
    let scene = json!({
        "format": [0],
        "drift": [{"count": 3, "text": verdicts}],
        "runner": {
            "drift1 bundle": [{"line": "BUNDLE", "path": "/claims"}],
            "drift1 code 1 file": [{"line": "T901"}],
            "drift1 code 2 file": [{"line": "T902"}],
            "process-drift fix round file": [{"line": "T999", "prompt": brief}],
        },
    });
    let args = json!({"tree": "/t", "feature": "9001", "task": "T05", "ident": "X", "procedure": "process-decision-conversion", "brief_at": "z"});
    let asked = json!({"args": args, "failType": "", "scene": scene});
    let mut node = Command::new("node")
        .args(["-e", HARNESS])
        .arg(workflow())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // the one ask, its stdin closed after it, which ends the node
    writeln!(node.stdin.take().unwrap(), "{asked}").unwrap();
    let out = node.wait_with_output().unwrap();
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    let calls = said["calls"].as_array().unwrap();
    calls
        .iter()
        .flat_map(|c| found(c["prompt"].as_str().unwrap()))
        .collect()
}

// `make task-add`'s reply to `command`, its variables handed on as the Makefile's recipe hands them.
pub(super) fn filed(command: &str, root: &std::path::Path) -> crate::Reply {
    let (head, title) = command.split_once(" TITLE=").unwrap();
    let (mut words, mut env) = (Vec::new(), Vec::new());
    // the values of two words
    let mut head = head.to_owned();
    for name in ["TYPE", "SORT", "LANDS_CODE", "SPEEDUP"] {
        if let Some((before, after)) = head.clone().split_once(&format!(" {name}=\"")) {
            let (value, rest) = after.split_once('"').unwrap();
            env.push((format!("TASK_{name}"), value.to_owned()));
            head = format!("{before}{rest}");
        }
    }
    for given in head.split_whitespace().skip(2) {
        let (name, value) = given.split_once('=').unwrap();
        match name {
            "F" => words.insert(0, value.to_owned()),
            "DETECTION" => words.push("--detection".to_owned()),
            _ => env.push((format!("TASK_{name}"), value.to_owned())),
        }
    }
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    super::super::cli_kind_with(&words, root, title.trim_matches('"'), &env_of(&env))
}

// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn every_filing_the_close_out_makes_passes_task_add_s_own_checks() {
    let commands = rendered();
    // no filing the source writes goes unrun: one added needs its place in `rendered`'s scene
    let source = written();
    assert_eq!(source.len(), 3, "{source:?}");
    for site in &source {
        let ran = commands.iter().any(|c| site.is_match(c).unwrap());
        assert!(ran, "{site}: {commands:?}");
    }
    // its no is told apart from a filer's where the answers are counted
    let own = format!(" SPEEDUP=\"{}\" ", super::super::speed_up::CLOSE_OUT);
    for command in &commands {
        assert!(command.contains(&own), "{command}");
    }
    // both ranks a code fault is filed with
    for rank in [
        " BLOCKING=0 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=\"X: ",
        " DETECTION=1 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=\"X: ",
    ] {
        assert!(commands.iter().any(|c| c.contains(rank)), "{commands:?}");
    }
    let (_dir, root) = quick_repo("task-add-close-out-filings");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T05 the close-out\n");
    put(&root, "specs/9001-x/plan.md", "");
    let page = "docs/process/question-lists/rule-text.md";
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    put(
        &root,
        page,
        &std::fs::read_to_string(here.join(page)).unwrap(),
    );
    landed(&root);
    for command in &commands {
        let r = filed(command, &root);
        assert_eq!(r.code, 0, "{command}: {}", r.stderr);
    }
    // and in the features' new layout, where a filing without its type is refused
    // the fixture's own `make quick` reads the feature at its old path
    one_check("true", |_| (0, String::new()));
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    let moved = root.join("specs/open/features/9001-x");
    std::fs::rename(root.join("specs/9001-x"), moved).unwrap();
    landed(&root);
    for command in &commands {
        let r = filed(command, &root);
        assert_eq!(r.code, 0, "{command}: {}", r.stderr);
        let r = filed(&command.replace(" TYPE=\"Rule text\"", ""), &root);
        assert!(r.stderr.contains("give TYPE=, "), "{}", r.stderr);
        // a verdict or a fault that speaks of time stops no close-out
        let timed = command.replace(" TITLE=\"", " TITLE=\"a 5 minutes' wait, ");
        let r = filed(&timed, &root);
        assert_eq!(r.code, 0, "{timed}: {}", r.stderr);
        let r = filed(&command.replace(" SORT=\"put right\"", ""), &root);
        assert!(r.stderr.contains("give SORT=, "), "{}", r.stderr);
    }
    // the check bites: a code fault's filing with its rank left out is refused
    let ranked = commands.iter().find(|c| c.contains(" BLOCKING=0 "));
    let r = filed(&ranked.unwrap().replace(" BLOCKING=0", ""), &root);
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(r.stderr.contains("BLOCKING=1 where it stops"));
}
