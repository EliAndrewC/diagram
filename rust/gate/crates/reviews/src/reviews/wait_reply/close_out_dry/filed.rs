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
        order[order.len() - 3..],
        ["runner records", "runner filing", "runner free"]
    );
    let step = prompt_of(&calls, "runner records");
    let cmd = step.lines().find_map(|l| l.strip_prefix("Run: ")).unwrap();
    sh(cmd);
    assert_eq!(sh("git status --porcelain"), " M other\n");
    sh(cmd);
    assert_eq!(sh("git rev-list --count HEAD"), "2\n");
}

// 500 T06: make procedure-take (procedure-hold in a held task's tree) holds the pool tree the close-out runs in (task_tree's
// `builder_tree/close_out.rs`), so the close-out's last step drops the hold, after its filing - a handout evicted 495 T97's close-out
// from light2 at 04:11Z on 2026-12-21. Catches a hold left after the record, one dropped before the filing, a held task's tree left
// unheld, or a refused free said recorded.
#[test]
fn the_close_out_s_hold_is_dropped_after_its_filing_and_a_refused_free_stops_it() {
    let (result, calls) = dry_run(&json!({}), "");
    ends(&result, "; fallback none");
    let free = prompt_of(&calls, "runner free");
    let frees = free.contains("\nRun: cd /t && make procedure-free F=485 T=T136\n");
    assert!(frees, "{free}");
    let take = prompt_of(&calls, "runner take");
    assert!(take.contains("make procedure-take F=485 T=T136"), "{take}");
    // a held task's tree takes nothing but is held, and freed the same
    let (_, held) = dry_run(&json!({"held": true}), "");
    let take = prompt_of(&held, "runner take");
    let holds = take.contains("Run: cd /t && make procedure-hold F=485 T=T136\n")
        && !take.contains("procedure-take");
    assert!(holds, "{take}");
    assert_eq!(labels(&held).last(), Some(&"runner free".to_owned()));
    // a free refused stops the close-out at its step
    let no =
        json!({"runner": {"free": [{"ok": false, "line": "procedure-free: refused", "text": ""}]}});
    let (result, _) = scene_run(&json!({}), "", &no);
    let stop =
        result.starts_with("close-out 485 T136: STOPPED at step 9 - procedure-free: refused");
    assert!(stop, "{result}");
}
