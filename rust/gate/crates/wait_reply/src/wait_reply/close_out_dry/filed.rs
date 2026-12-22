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
        "write /t/docs/process/audits/citation-trials/485-T136.md, this one paragraph the whole file",
        "-- <the figures file> docs/process/audits/citation-trials/485-T136.md. Return",
    ] {
        assert!(figures.contains(want), "{figures}");
    }
}

// 500 T89: 500 T58's and T59's close-outs each put a paragraph at one place of the shared entry, and the second's filing stopped on it.
// Catches a figures step that writes a file another trial's step writes too: two trials' files, filed from one base, merge.
#[test]
fn two_trials_figures_steps_write_no_file_in_common() {
    let dir = l7r_base::tempdir::TempDir::new("gate-reviews-two-trials");
    let git = |args: &[&str]| {
        let mut call = Command::new("git");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            call.env_remove(name);
        }
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let done = call.arg("-C").arg(dir.path()).args(who).args(args).output();
        assert!(done.unwrap().status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "staging"]);
    git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    for task in ["T58", "T59"] {
        let (_, calls) = dry_run(&json!({ "task": task }), "");
        let figures = prompt_of(&calls, "runner figures");
        let commit = figures.split(" commit -m ").nth(1).unwrap();
        let trial = commit.split("<the figures file> ").nth(1).unwrap();
        let file = dir.path().join(trial.split(". Return").next().unwrap());
        git(&["checkout", "-q", "-b", task, "staging"]);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, format!("Trial of {task}\n")).unwrap();
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", task]);
    }
    git(&["merge", "-q", "--no-edit", "T58"]);
}

// 500 T06: make procedure-take holds the pool tree the close-out runs in (task_tree's `builder_tree/close_out.rs`), so the
// close-out's last step drops the hold, after its filing - a handout evicted 495 T97's close-out from light2 at 04:11Z on
// 2026-12-21. Catches a hold left after the record, one dropped before the filing, or a refused free said recorded.
#[test]
fn the_close_out_s_hold_is_dropped_after_its_filing_and_a_refused_free_stops_it() {
    let (result, calls) = dry_run(&json!({}), "");
    ends(&result, "; fallback none");
    let free = prompt_of(&calls, "runner free");
    let frees = free.contains("\nRun: cd /t && make procedure-free F=485 T=T136\n");
    assert!(frees, "{free}");
    let take = prompt_of(&calls, "runner take");
    assert!(take.contains("make procedure-take F=485 T=T136"), "{take}");
    // a free refused stops the close-out at its step
    let no =
        json!({"runner": {"free": [{"ok": false, "line": "procedure-free: refused", "text": ""}]}});
    let (result, _) = scene_run(&json!({}), "", &no);
    let stop =
        result.starts_with("close-out 485 T136: STOPPED at step 9 - procedure-free: refused");
    assert!(stop, "{result}");
}

// 500 T28: a close-out in the task's own held pool tree ran no make procedure-take, so 500 T21's refusal never met it, and its record
// step's make tick and make file-staged are refused in a pool tree - trial 13 (500 T04) stopped at step 5 after its record row.
// Catches a held close-out that dispatches anything, or a refusal that does not name the hand-in and the paperwork tree.
#[test]
fn a_held_close_out_is_refused_before_any_step_runs() {
    let (result, calls) = dry_run(&json!({"held": true}), "");
    assert!(calls.is_empty(), "{calls:?}");
    let want = "THREW Error: close-out: held refused, nothing run (500 T28)";
    let names = result.starts_with(want)
        && result.contains("hand 485 T136 in")
        && result.contains("make paperwork-tree FOR=close-out-485-T136");
    assert!(names, "{result}");
    // held false is the plain close-out
    let (result, _) = dry_run(&json!({"held": false}), "");
    ends(&result, "; fallback none");
}

// 500 T31: a builder's pool tree is refused as the close-out's tree before step 0 - 500 T21's refusal stood in make procedure-take,
// which a light tree ran from develop's shared build lacking it, so trial 14 (500 T22, light1, 2026-12-21T12:49Z) stopped at step 5.
// Catches a pool tree (a Rust one, a light one, one beside an old clone) that dispatches anything, a refusal that does not name the
// paperwork tree, or a paperwork or other tree refused.
#[test]
fn a_builder_s_pool_tree_is_refused_as_the_tree_before_any_step_runs() {
    for tree in [
        "/diagram/.worktrees/light1",
        "/diagram/.worktrees/b12/",
        "/w/diagram-b3",
    ] {
        let (result, calls) = dry_run(&json!({"tree": tree}), "");
        assert!(calls.is_empty(), "{tree}: {calls:?}");
        let want = format!("THREW Error: close-out: tree {tree} refused, nothing run (500 T31)");
        let names = result.starts_with(&want)
            && result.contains("make paperwork-tree FOR=close-out-485-T136, its path as tree");
        assert!(names, "{result}");
    }
    for tree in [
        "/diagram/.worktrees/paperwork-close-out-485-T136",
        "/diagram/.worktrees/lightly",
        "/diagram/.worktrees/blight2x",
    ] {
        let (result, _) = dry_run(&json!({"tree": tree}), "");
        ends(&result, "; fallback none");
    }
}

// The tests kept on the real program (491 plan D4), each saying why no value stands in for it.
mod e2e {
    use super::*;

    // The records step's own command, run in a repository of its own as the script sends it. KEPT ON REAL
    // `git` and `bash` (491 T44, `kept-slow/T44.tsv`): the command's own text is what it tests.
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
}
