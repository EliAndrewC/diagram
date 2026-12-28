// The close-out's last steps: it may not end `recorded` where its filing was refused, its figures must be named by an audit entry, and
// the claims records must be committed.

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
        r#"grep -rhE "^- \[.\] T136 " /dev/null $(find specs -type d -name "485-*")"#,
        "Trial <n> (485 T136, X; figures: `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/<that date>/citation-trials/`)",
        "write /t/docs/process/audits/citation-trials/485-T136.md, this one paragraph the whole file",
        "-- <the figures file> docs/process/audits/citation-trials/485-T136.md. Return",
    ] {
        assert!(figures.contains(want), "{figures}");
    }
}

// Catches the time from the brief to now written as working minutes: 524 T56 read 536, its close-out's own runs about 15 of them.
#[test]
fn the_figures_step_tells_working_minutes_from_elapsed_ones() {
    let (_, calls) = dry_run(&json!({}), "");
    let figures = prompt_of(&calls, "runner figures");
    for want in [
        "the working minutes make spent prints below, and apart from them the elapsed minutes from z to now",
        "working min (<the minutes from brief to now> elapsed), <turns> turns",
    ] {
        assert!(figures.contains(want), "{figures}");
    }
}

// Catches a figures step whose agent searches for the run's transcripts itself, which took most of its five minutes.
#[test]
fn the_figures_step_is_given_its_tokens_by_one_command() {
    let (_, calls) = dry_run(&json!({}), "");
    let figures = prompt_of(&calls, "runner figures");
    let command = r#"cd /t && make spent TASK="485 T136" - its tables"#;
    assert!(figures.contains(command), "{figures}");
    let searches = figures.contains("prompt-head") || figures.contains(".jsonl");
    assert!(!searches, "{figures}");
}

// Two close-outs that each write a paragraph at one place of a shared entry conflict, and the second's filing stops. Catches a figures step
// that writes a file another trial's step writes too: two trials' files, filed from one base, merge.
#[test]
fn two_trials_figures_steps_write_no_file_in_common() {
    let dir = l7r_os::tempdir::TempDir::new("gate-reviews-two-trials");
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

// `make procedure-take` holds the pool tree the close-out runs in, so that no handout takes the tree from under it, and the close-out's
// last step drops the hold, after its filing. Catches a hold left after the record, one dropped before the filing, or a refused free said
// recorded.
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

// In the pool tree held for it, a close-out task's run commits, ticks and files nothing: its builder's hand-in does. The run in a tree of
// its own keeps every one of them. Catches a commit, `make tick` or `make file-staged` sent in a pool tree, where each is refused, and a
// verdict-apply sent without `HELD=1`, which would commit.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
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
    let alone = json!({"tree": "/diagram/.worktrees/light1", "feature": "standalone", "task": "S136", "as": "S140"});
    let (result, _) = dry_run(&alone, "");
    let owed = result.contains("owed: make builder-done T=S140 F=standalone");
    assert!(owed, "{result}");
    let applied = |c: &str| c.contains(" VERDICT=") && !c.contains(" HELD=1");
    assert!(!calls.iter().any(|c| applied(&c.to_string())), "{sent}");
}

// A pool tree without the close-out task, that task named in another tree, or a malformed id is refused before any step runs.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
#[test]
fn a_pool_tree_and_a_close_out_task_go_together_or_nothing_runs() {
    for (tree, own) in [
        ("/diagram/.worktrees/light1", ""),
        ("/diagram/.worktrees/b12/", ""),
        ("/w/diagram-b3", ""),
        ("/diagram/.worktrees/lightly", "T140"),
        ("/diagram/.worktrees/light1", "500 T140"),
        ("/diagram/.worktrees/light1", "500:S140"),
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

// The tests kept on real programs, each saying why nothing stands in for them.
mod e2e {
    use super::*;

    // The records step's own command, run in a repository of its own as the script sends it, on real `git` and `bash`: the command's own text
    // is what it tests.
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
        sh("echo b | tee docs/process/claims-index.json docs/process/claims-blocks.json other");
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

    // Catches a claims record left uncommitted for a later step: a resume's take, run after staging moved the same lines, then stopped on
    // it. In a held tree the hand-in makes the one commit, so there each is staged.
    #[test]
    fn each_step_that_writes_the_claims_records_keeps_them() {
        let d = l7r_gate_core::ci::fixtures::scratch("close-out-kept");
        let at: &Path = &d;
        let sh = |cmd: &str| {
            let mut bash = Command::new("bash");
            let out = bash.args(["-c", cmd]).current_dir(at).output().unwrap();
            assert!(out.status.success(), "{cmd}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        sh("git init -q && git config user.name t && git config user.email t@t && mkdir -p docs/process \
            && echo a | tee docs/process/claims-index.json docs/process/claims-blocks.json && git add . && git commit -qm one");
        let staged = "M  docs/process/claims-index.json\n";
        for (own, after) in [
            (json!({}), ""),
            (json!({"tree": "/d/b1", "as": "T140"}), staged),
        ] {
            let owed = json!({"line": "BUNDLE", "path": "/c/b"});
            let touches = json!([{"verdict": "TOUCHES", "count": 1, "text": "TOUCHES rust/a.rs::f#X - its rule"}]);
            let (_, calls) = scene_run(
                &own,
                "",
                &json!({"triage": touches, "format": [0], "runner": {"triage1 bundle": [owed], "drift1 bundle": [owed]}}),
            );
            for make in ["make claims-triaged ", "make claims-checked "] {
                let sent = calls.iter().filter_map(|c| c["prompt"].as_str());
                let line = sent
                    .flat_map(str::lines)
                    .find(|l| l.contains(make))
                    .unwrap();
                let (_, ran) = line.split_once(make).unwrap();
                let (_, kept) = ran.split_once(" && ").unwrap();
                sh(&format!(
                    "echo '{make}' >> docs/process/claims-index.json && {kept}"
                ));
                assert_eq!(sh("git status --porcelain"), after, "{kept}");
                // a record that changed nothing is no fault
                sh(kept);
            }
        }
    }
}
