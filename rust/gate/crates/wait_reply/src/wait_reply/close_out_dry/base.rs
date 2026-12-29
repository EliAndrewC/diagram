// The text checks a close-out runs in its tree are told the base of work not yet checked, HEAD's merge base with `staging`.

use std::path::Path;
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, repo};
use serde_json::json;

use super::drift::{drift_run, drifted, CARD, NAMED};
use super::{dry_run, labels, prompt_of};

// A claim whose code is at fault, so that the runner names it filed.
const CODE: &str = "DRIFTED - it stops; fix: code; effect: a wrong write passes";
const OPENS: &str = "make process-refs IDENT=";

// The checks' command as `text` gives it: from its `make process-refs` to the end of the checks' subshell.
fn checks_of(text: &str) -> String {
    let from = &text[text.find(OPENS).unwrap()..];
    let last = "check md-size )";
    let to = from.find(last).unwrap() + last.len();
    from[..to].replace("<IDENT>", "X")
}

// What `command` asks in `root`, each check a line `<name> <the base it is told>`, then the base left in the shell after it.
fn asked(root: &Path, command: &str) -> Vec<String> {
    let ran = Command::new("sh")
        .args([
            "-c",
            &format!("make() {{ :; }}; {command}; echo \"after ${{KARO_DELTA_BASE-unset}}\""),
        ])
        .env_remove("KARO_DELTA_BASE")
        .current_dir(root)
        .output()
        .unwrap();
    let said = String::from_utf8(ran.stdout).unwrap();
    said.lines().map(str::to_owned).collect()
}

fn verdict_apply() -> String {
    let agent =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/agents/verdict-apply.md");
    std::fs::read_to_string(agent).unwrap()
}

// Catches a step between the rounds that asks the whole tree, and so stops on another task's red, and an apply that files by itself.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop.
#[test]
fn between_the_rounds_the_ident_alone_is_asked_and_nothing_is_filed() {
    let (_, calls) = drift_run(&json!([drifted(&[(CARD, CODE)])]), &json!({}));
    for (text, ident) in [
        (prompt_of(&calls, NAMED), "X"),
        (verdict_apply(), "<IDENT>"),
    ] {
        let asked = format!("check process-idents --of {ident} . &&");
        assert!(text.contains(&asked), "{text}");
        assert_eq!(text.matches("check process-idents").count(), 1, "{text}");
        assert!(!text.contains("&& make file-staged"), "{text}");
    }
}

// Catches a filing with no whole-tree run before it, and a close-out that files more than once.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop.
#[test]
fn the_whole_tree_is_judged_once_and_the_one_filing_follows_it() {
    let (_, calls) = dry_run(&json!({}), "");
    let holding = |what: &str| -> Vec<usize> {
        (0..calls.len())
            .filter(|n| calls[*n]["prompt"].as_str().unwrap().contains(what))
            .collect()
    };
    let last = holding("make file-staged");
    assert_eq!(last, holding("check process-idents --of-whole X ."));
    assert_eq!(last.len(), 1);
    assert_eq!(labels(&calls)[last[0]], "runner filing");
    let filing = prompt_of(&calls, "runner filing");
    let order = "--of-whole X . ) && make file-staged COMMITTED=1\n";
    assert!(filing.contains(order), "{filing}");
}

// Without the base each check reads everything main lacks, which can be well over a thousand commits. The base must not outlive the
// checks: the commit or the hand-in that follows them in the same shell would read it.
#[test]
fn a_close_out_s_checks_read_what_staging_lacks() {
    let passes = json!([drifted(&[(CARD, CODE)]), drifted(&[(CARD, "IN-STEP - ok")])]);
    let (_, calls) = drift_run(&passes, &json!({}));
    let dir = repo("close-out-base");
    let root: &Path = &dir;
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    let gate = root.join("scripts/gates/karo-gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\necho \"$2 $KARO_DELTA_BASE\"\n");
    let commit = || {
        git(root, &["commit", "-q", "--allow-empty", "-m", "more"]);
        git(root, &["rev-parse", "HEAD"])
    };
    let told = |base: &str| {
        let line = |check: &str| format!("{check} {base}");
        let mut all = ["process-idents", "house-style-delta", "md-size"]
            .map(line)
            .to_vec();
        all.push("after unset".to_owned());
        all
    };
    let commands = [prompt_of(&calls, NAMED), verdict_apply()].map(|text| checks_of(&text));
    // with no `staging` the base is empty, which each check reads as none named
    for command in &commands {
        assert_eq!(asked(root, command), told(""), "{command}");
    }
    let staging = commit();
    git(root, &["update-ref", "refs/heads/staging", "HEAD"]);
    commit();
    for command in &commands {
        assert_eq!(asked(root, command), told(&staging), "{command}");
    }
}
