// 495 T67: the close-out's last steps - trial 9 (495 T62) ended `recorded` though its filing was refused, its figures directory named by
// no audit entry, and trials 9 and 10 left the claims records and plan-review.json uncommitted.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{dry_run, ends, labels, prompt_of, scene_run};

// Catches a close-out that says `recorded` over a refused filing or records' commit, or hides the refusal's reasons.
#[test]
fn a_refused_filing_stops_the_close_out_with_its_refusal() {
    let line = "file-staged STOPPED: refs/heads/staging unmoved";
    let why = "audit-register: REFUSED - no entry names it";
    for step in ["filing", "records"] {
        let no = json!({"runner": {step: [{"ok": false, "line": line, "text": why}]}});
        let (result, calls) = scene_run(&json!({}), "", &no);
        let want = format!("close-out 485 T136: STOPPED at step 8 - {line} {why}; last reply none");
        assert!(result.starts_with(&want), "{result}");
        let rerun = result.ends_with(&format!("args rerun: '{step}'"));
        assert!(rerun, "{result}");
        assert_eq!(labels(&calls).last(), Some(&format!("runner {step}")));
    }
}

// Catches a trial whose figures no audit entry names, or whose number is taken from another file.
#[test]
fn the_figures_step_adds_the_trial_s_line_to_the_audit_entry() {
    let (result, calls) = dry_run(&json!({}), "");
    ends(&result, "; fallback none");
    let figures = prompt_of(&calls, "runner figures");
    for want in [
        r#"grep -rhE "^- \[.\] T136 " specs/485-*/"#,
        "Trial <n> (485 T136, X; figures: `docs/records/measurements/<that date>/citation-trials/`)",
        "-- <the figures file> docs/process/audits/citation-trials.md. Return",
    ] {
        assert!(figures.contains(want), "{figures}");
    }
    // the paragraph it is put above stands in the entry
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let entry = std::fs::read_to_string(root.join("docs/process/audits/citation-trials.md"));
    assert!(entry.unwrap().contains("\nWhen the trials end"));
}

// The records step's own command, run in a repository of its own as the script sends it.
#[test]
fn the_records_are_committed_before_the_filing_and_a_second_run_is_clean() {
    let d = l7r_gate_core::ci::fixtures::scratch("close-out-records");
    let at: &Path = &d;
    let sh = |cmd: &str| {
        let mut bash = Command::new("bash");
        let out = bash.args(["-c", cmd]).current_dir(at).output().unwrap();
        assert!(out.status.success(), "{cmd}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    sh("git init -q && git config user.name t && git config user.email t@t && mkdir -p docs/process specs/485-x \
        && echo a | tee docs/process/claims-index.json docs/process/claims-blocks.json other && git add . && git commit -qm one");
    // the claims records changed, the feature's review record new, another file's change not the close-out's
    sh("echo b | tee docs/process/claims-index.json docs/process/claims-blocks.json other specs/485-x/plan-review.json");
    let (_, calls) = dry_run(&json!({"tree": at}), "");
    let order = labels(&calls);
    assert_eq!(
        order[order.len() - 2..],
        ["runner records", "runner filing"]
    );
    let step = prompt_of(&calls, "runner records");
    let cmd = step.lines().find_map(|l| l.strip_prefix("Run: ")).unwrap();
    sh(cmd);
    assert_eq!(sh("git status --porcelain"), " M other\n");
    sh(cmd);
    assert_eq!(sh("git rev-list --count HEAD"), "2\n");
}
