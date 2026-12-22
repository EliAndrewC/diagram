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

// 500 T62: in the pool tree held for it, a close-out task's run commits, ticks and files nothing - its builder's hand-in does - while the
// run in a tree of its own keeps every one of them. Catches a commit, `make tick` or `make file-staged` sent in a pool tree, each
// refused there (trials 13 and 14, 2026-12-21), and a verdict-apply sent without `HELD=1`, which would commit.
#[test]
fn a_close_out_task_s_run_leaves_its_one_commit_to_its_builder() {
    let own = json!({"tree": "/diagram/.worktrees/light1", "as": "T140"});
    let (result, calls) = dry_run(&own, "");
    let sent = calls
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    for never in [
        "make tick",
        "make file-staged",
        "make procedure-free",
        "git commit",
        " commit -m",
        " COMMIT=",
    ] {
        assert!(!sent.contains(never), "{never}: {sent}");
    }
    assert!(sent.contains("make procedure-close F=485 T=T136"), "{sent}");
    let owed = result.contains("owed: make builder-done T=T140 F=485");
    assert!(owed, "{result}");
    let next = json!({"tree": "/diagram/.worktrees/light1", "as": "486:T3"});
    let (result, _) = dry_run(&next, "");
    let owed = result.contains("owed: make builder-done T=T3 F=486");
    assert!(owed, "{result}");
    let applied = |c: &str| c.contains(" VERDICT=") && !c.contains(" HELD=1");
    assert!(!calls.iter().any(|c| applied(&c.to_string())), "{sent}");
}

// 500 T62: a pool tree without the close-out task, that task named in another tree, or a malformed id: refused before any step runs.
#[test]
fn a_pool_tree_and_a_close_out_task_go_together_or_nothing_runs() {
    for (tree, own) in [
        ("/diagram/.worktrees/light1", ""),
        ("/diagram/.worktrees/b12/", ""),
        ("/w/diagram-b3", ""),
        ("/diagram/.worktrees/lightly", "T140"),
        ("/diagram/.worktrees/light1", "500 T140"),
    ] {
        let (result, calls) = dry_run(&json!({"tree": tree, "as": own}), "");
        assert!(calls.is_empty(), "{tree}: {calls:?}");
        let threw = result.starts_with("THREW Error: close-out: ");
        let named = threw && result.contains("refused, nothing run");
        assert!(named, "{result}");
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
