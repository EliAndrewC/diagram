// A case that needs nothing done by hand (S2614): the change and its section, the bundle's own paths, the effort, the gate, and a
// headless run in the catalog.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{cli, git, lines, meta, role_tree, transcript, words, world};
use crate::measure::model_trial::Trial;

// A commit in `tree` whose date, and so its reflog's, is `seconds` after 1970.
fn commit(tree: &Path, seconds: u64, subject: &str) {
    l7r_held_git::dated(Some(seconds), || {
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", subject]);
    });
}

fn put(tree: &Path, path: &str, text: &str) {
    let file = tree.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

// A tree `work` that committed, after the recorded run started, a change that closed its task with `section`.
fn worked(t: &Trial, section: &str) -> PathBuf {
    let main = t.clone.parent().unwrap().parent().unwrap();
    let tree = role_tree(main, "work");
    put(&tree, "specs/open/f/S1.md", "---\nid: S1\n---\nstub\n");
    commit(&tree, 1_861_920_000, "S1 filed");
    std::fs::remove_file(tree.join("specs/open/f/S1.md")).unwrap();
    put(&tree, "specs/closed/f/S1.md", section);
    put(&tree, "code.rs", "fn made() {}\n");
    put(&tree, ".tooling/logs/ledger.md", "BLOCKED\n");
    put(&tree, "docs/process/X/history.md", "found it\n");
    commit(&tree, 1_924_992_000, "S1: done");
    tree
}

// A recorded run of 2030 that judged the tree `work`.
fn recorded(top: &Path, prompt: &str) -> PathBuf {
    let tr = transcript(top, prompt);
    let mut records = crate::measure::model_trial::records_of(&tr);
    records[0]["timestamp"] = json!("2030-01-01T00:00:00.000Z");
    lines(&tr, &records);
    tr
}

fn prepare(t: &Trial, tr: &Path, out: &Path, extra: &[&str]) -> crate::Reply {
    let (a, b) = (tr.display().to_string(), out.display().to_string());
    let mut args = words(&["prepare", &a, &b]);
    args.extend(words(extra));
    cli(&args, t)
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn prepare_takes_all_the_recorded_run_read() {
    let (top, mut t) = world("mt-fair");
    let work = worked(&t, "### S1\nthe approach\n");
    put(&top.join("tools"), "good/l7r-gate", "gate");
    let claude = top.join("claude");
    crate::write_executable(&claude, "#!/bin/sh\necho \"$L7R_GATE_AS_BUILT $*\"\n");
    t.claude = claude.display().to_string();
    let bundle = top.join("bundle");
    put(
        &bundle,
        "deep/MANIFEST.md",
        &format!(
            "read /diagram/.worktrees/work/code.rs and {}/deep/x",
            bundle.display()
        ),
    );
    std::fs::write(bundle.join("image.png"), [0xff_u8, 0xfe]).unwrap();
    put(
        &bundle,
        "deep/blocks.md",
        "<!-- block \"the section of S1\" sha256 0 -->\n### S1\nas judged\n",
    );
    let tr = recorded(&top, &format!("judge /diagram/.worktrees/work on {}/deep/MANIFEST.md and /diagram/.git/review-snapshot/u--x", bundle.display()));
    let out = top.join("case");
    let got = prepare(&t, &tr, &out, &["--effort", "medium"]);
    // a snapshot's rewritten path stands in the case's own folder and is no missing input
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(got.stdout.contains("change applied"), "{}", got.stdout);
    let tree = crate::measure::model_trial::case::arm_checkout(&out, "");
    assert_eq!(
        std::fs::read_to_string(tree.join("code.rs")).unwrap(),
        "fn made() {}\n"
    );
    // the section as the bundle holds it, and nothing the commit wrote of the outcome
    assert_eq!(
        std::fs::read_to_string(tree.join("specs/open/f/S1.md")).unwrap(),
        "---\nid: S1\n---\n\n### S1\nas judged\n"
    );
    for told in [
        "specs/closed/f/S1.md",
        ".tooling/logs/ledger.md",
        "docs/process/X/history.md",
    ] {
        assert!(!tree.join(told).exists(), "{told}");
    }
    assert!(
        got.stdout.contains("left out") && got.stdout.contains("from the bundle: S1"),
        "{}",
        got.stdout
    );
    // uncommitted: the case's HEAD is what the run read
    assert_eq!(
        git(&tree, &["rev-parse", "HEAD"]),
        git(&work, &["rev-parse", "HEAD^"])
    );
    let frozen = std::fs::read_to_string(out.join("inputs/deep/MANIFEST.md")).unwrap();
    assert_eq!(
        frozen,
        format!(
            "read {}/code.rs and {}/inputs/deep/x",
            tree.display(),
            out.display()
        )
    );
    let agent = std::fs::read_to_string(tree.join(".claude/agents/spec-fidelity.md")).unwrap();
    assert!(agent.contains("effort: medium"), "{agent}");
    let m: Value = meta(&out);
    assert_eq!(m["effort"], "medium");
    assert!(m["change"].is_string());
    let ran = cli(
        &words(&["run-all", &top.display().to_string(), "--runs", "1"]),
        &t,
    );
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    let said = std::fs::read_to_string(out.join("run-1.json")).unwrap();
    let gate = std::fs::canonicalize(out.join("bin/l7r-gate")).unwrap();
    assert!(said.starts_with(&gate.display().to_string()), "{said}");
    assert!(said.contains("--effort medium"), "{said}");
    // prepared again: the change and the gate stand as they were
    assert_eq!(prepare(&t, &tr, &out, &[]).code, 0);
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_change_goes_onto_a_later_base_or_is_said_not_to() {
    let (top, t) = world("mt-unfair");
    let work = worked(&t, "### S1\n");
    let head = git(&work, &["rev-parse", "HEAD"]);
    let tr = recorded(&top, "judge /diagram/.worktrees/work");
    let none = prepare(&t, &tr, &top.join("none"), &["--change", "none"]);
    assert_eq!(none.code, 0, "{}", none.stdout);
    assert!(
        none.stdout.contains("no change taken") && none.stdout.contains("no good gate"),
        "{}",
        none.stdout
    );
    // a base that is not the change's parent, and takes it cleanly
    git(&work, &["checkout", "-q", "-b", "later", "HEAD^"]);
    put(&work, "other.rs", "fn other() {}\n");
    commit(&work, 1_925_000_000, "another task");
    let later = git(&work, &["rev-parse", "HEAD"]);
    let onto = prepare(
        &t,
        &tr,
        &top.join("onto"),
        &["--at", &later, "--change", &head],
    );
    assert_eq!(onto.code, 0, "{}", onto.stdout);
    let tree = crate::measure::model_trial::case::arm_checkout(&top.join("onto"), "");
    assert!(tree.join("code.rs").is_file());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), later);
    // one that conflicts
    put(&work, "code.rs", "fn clash() {}\n");
    commit(&work, 1_925_000_001, "a clash");
    let clash = git(&work, &["rev-parse", "HEAD"]);
    let wrong = prepare(
        &t,
        &tr,
        &top.join("wrong"),
        &["--at", &clash, "--change", &head],
    );
    assert_eq!(wrong.code, 1, "{}", wrong.stdout);
    assert!(
        wrong.stdout.contains("CHANGE NOT APPLIED"),
        "{}",
        wrong.stdout
    );
    // a tree whose first move after the start landed elsewhere had nothing of the run's to give
    assert_eq!(
        crate::measure::model_trial::fair::change_after(&work, &clash, "1970-01-02T00:00:00Z"),
        None
    );
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_judged_tree_that_is_gone_gives_no_other_tree_s_change() {
    let (top, t) = world("mt-gone");
    worked(&t, "### S1\n");
    // run in a tree whose reflog reaches back, judging one that is no more
    let tr = recorded(&top, "judge /diagram/.worktrees/gone");
    let mut records = crate::measure::model_trial::records_of(&tr);
    records[0]["cwd"] = json!("/diagram/.worktrees/work");
    lines(&tr, &records);
    let got = prepare(&t, &tr, &top.join("case"), &[]);
    assert_eq!(got.code, 1, "{}", got.stdout);
    assert!(
        got.stdout.contains("THE JUDGED TREE CANNOT BE READ"),
        "{}",
        got.stdout
    );
    assert!(meta(&top.join("case"))["change"].is_null());
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_bundle_s_manifest_names_the_judged_tree_over_the_one_run_in() {
    let (top, t) = world("mt-manifest");
    let work = worked(&t, "### S1\n");
    for (name, judged, code) in [("there", "work", 0), ("gone", "gone", 1)] {
        let bundle = top.join(format!("bundle-{name}"));
        let line = format!("Built from the tree `/diagram/.worktrees/{judged}`: record there.\n");
        put(&bundle, "MANIFEST.md", &line);
        let tr = recorded(&top, &format!("judge {}/MANIFEST.md", bundle.display()));
        let mut records = crate::measure::model_trial::records_of(&tr);
        records[0]["cwd"] = json!("/diagram/.worktrees/coordinator");
        lines(&tr, &records);
        let got = prepare(&t, &tr, &top.join(name), &[]);
        assert_eq!(got.code, code, "{}", got.stdout);
    }
    assert_eq!(
        meta(&top.join("there"))["commit"].as_str().unwrap(),
        git(&work, &["rev-parse", "HEAD^"])
    );
    assert!(meta(&top.join("gone"))["change"].is_null());
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn the_catalog_lists_a_headless_run_and_no_trial_s_own() {
    let (top, t) = world("mt-headless");
    let tr = transcript(&top, "judge it headless");
    let mut records = crate::measure::model_trial::records_of(&tr);
    records.insert(
        0,
        json!({"type": "agent-setting", "agentSetting": "rule-check"}),
    );
    for project in ["-diagram-x", "-diagram--git-l7r-tmp-kept-builders-trial"] {
        let dir = t.projects.join(project);
        std::fs::create_dir_all(&dir).unwrap();
        lines(&dir.join("s1.jsonl"), &records);
    }
    let got = cli(&words(&["catalog", "rule-check"]), &t);
    assert_eq!(
        got.stdout.matches("judge it headless").count(),
        1,
        "{}",
        got.stdout
    );
    let run = crate::measure::model_trial::read(&t.projects.join("-diagram-x/s1.jsonl"));
    assert_eq!(run.agent, "rule-check");
}
