// A small change's hand-in read from the log, on a clone whose commits the test makes.

use std::path::Path;

use super::super::super::super::rule_first::tests::{put as write, world};
use super::super::super::super::tests::git;
use super::super::super::{rule_waits, sum_waits};
use super::*;

const SMALL: &str = "\n**Small change.** a word goes.\n\n### S7 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **q**\n   - **Answer**: changes A.one\n";

const BY: &str = "\n\nLedger-rows: written by the hand-in (486 T09)";

// A commit that closes the task `id` with `rule` and `kind` beside a change of a script; `by` is its trailer.
fn close(root: &Path, id: &str, rule: &str, kind: &str, by: &str) {
    let text = format!("---\nid: {id}\nkind: {kind}\nrule: {rule}\n---\n{SMALL}");
    let closed = root.join("specs/closed/standalone-tasks");
    write(&closed, &format!("{id}.md"), &text);
    write(root, "scripts/x.mk", &format!("# {id}\n"));
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", &format!("{id}: a word{by}")]);
}

// Would catch a small change that lands judged by nobody, map work or a fix by hand taken for one, a task closed before asked again, and a
// verdict lost when the same commits are read twice.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn each_small_process_change_that_landed_is_kept_once() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let head = || git_line(&root, &["rev-parse", "HEAD"]);
    let from = head();
    let by = BY;
    close(&root, "S7", "changes A.one", "local/tooling", by);
    let id = head();
    close(&root, "S8", "changes A.one", "local/map", by);
    close(&root, "S9", "changes A.one", "local/tooling", "");
    close(&root, "S7", "changes A.two", "local/tooling", by);
    let keep = || keep_landed(&root, &common, &from, "HEAD");
    keep().unwrap();
    let rows = all(&common);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["commit"], id.as_str());
    assert_eq!(rows[0]["rule"], "changes A.one");
    assert!(rows[0]["answers"].as_str().unwrap().contains("**Answer**"));
    let mut judged = rows[0].clone();
    judged["verdict"] = json!({"verdict": "CLEAR"});
    put(&kept_at(&root, &id), &judged).unwrap();
    keep().unwrap();
    assert_eq!(all(&common), [judged]);
    std::fs::remove_dir_all(common.join("karo-hand-fixes")).unwrap();
    std::fs::write(common.join("karo-hand-fixes"), "a file").unwrap();
    assert!(keep().unwrap_err().contains("was not kept"));
}

// Would catch: a small change that changes no process rule sent to a reviewer after it has landed, and one let off by a field that says
// `serves` or `none` while its commit changes a card.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_small_change_of_no_rule_is_kept_only_where_it_touches_a_card() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let from = git_line(&root, &["rev-parse", "HEAD"]);
    close(&root, "S7", "serves A.one", "local/tooling", BY);
    close(
        &root,
        "S8",
        "none: a word alone is mended",
        "local/tooling",
        BY,
    );
    keep_landed(&root, &common, &from, "HEAD").unwrap();
    assert!(all(&common).is_empty());
    for (id, rule) in [
        ("S10", "serves A.one"),
        ("S11", "none: a word alone is mended"),
    ] {
        write(&root, "docs/process/A/CLAUDE.md", id);
        close(&root, id, rule, "local/tooling", BY);
    }
    keep_landed(&root, &common, &from, "HEAD").unwrap();
    let mut rules: Vec<_> = all(&common).iter().map(|r| r["rule"].to_string()).collect();
    rules.sort();
    assert_eq!(
        rules,
        ["\"none: a word alone is mended\"", "\"serves A.one\""]
    );
}

// The file of T7 of the feature 900, done, with `form` in place of its plan review.
fn of_feature(form: &str) -> String {
    let six = SMALL.split_once("### S7").unwrap().1;
    format!("---\nid: F900.T7\nkind: docs/tooling\nrule: changes A.one\n---\n\n{form}\n### T7{six}")
}

// Would catch a change let off by its filing checklist, or any of a feature still open, that lands judged by nobody, and every closed task
// of a feature asked for again by the hand-in that closes the feature.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_feature_s_checklist_is_kept_when_done_and_not_when_its_feature_closes() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let from = git_line(&root, &["rev-parse", "HEAD"]);
    let list = "### T7 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";
    let commit = |what: &str| {
        write(&root, "docs/process/A/CLAUDE.md", what);
        git(&root, &["add", "-A"]);
        let by = "Ledger-rows: written by the hand-in (486 T09)";
        git(&root, &["commit", "-qm", &format!("900 {what}\n\n{by}")]);
    };
    let open = root.join("specs/open/features/900-a");
    write(&open, "tasks/closed/F900.T7.md", &of_feature(list));
    commit("T7");
    let closed = root.join("specs/closed/features");
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::rename(&open, closed.join("900-a")).unwrap();
    let small = of_feature("**Small change.** a word goes.\n");
    write(&closed, "900-a/tasks/closed/F900.T8.md", &small);
    write(&closed, "900-a/plan.md", &small);
    commit("T8");
    keep_landed(&root, &common, &from, "HEAD").unwrap();
    let mut rows = all(&common);
    rows.sort_by_key(|r| r["subject"].to_string());
    let told: Vec<_> = rows
        .iter()
        .map(|r| (r["subject"].as_str().unwrap(), r["checklist"] == true))
        .collect();
    assert_eq!(told, [("900 T7", true), ("900 T8", false)]);
    assert!(rows.iter().all(|r| r["rule"] == "changes A.one"));
}

// Would catch: a small speed-up that changes a process rule landing with its sum judged by nobody, one with no sum passed over, one that
// changes none kept, the sum judged by the agent that judges its rule, or a verdict on one taken for one on both.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look, PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_small_speed_up_is_kept_for_the_judge_of_its_sum() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let from = git_line(&root, &["rev-parse", "HEAD"]);
    let closed = root.join("specs/closed/standalone-tasks");
    let sum = "**Should take.** 3 reads of 1 MB, 0.03 s";
    for (id, way, line) in [
        ("S7", "changes", sum),
        ("S8", "changes", ""),
        ("S9", "serves", sum),
    ] {
        let text = format!("---\nid: {id}\ntype: Speed-up\nkind: speed/tooling\nrule: {way} A.one\n---\n\n**Small change.** x.\n\n{line}\n");
        write(&closed, &format!("{id}.md"), &text);
    }
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "commit",
            "-qm",
            "S7 S8: faster\n\nLedger-rows: by the hand-in",
        ],
    );
    keep_landed(&root, &common, &from, "HEAD").unwrap();
    let row = || all(&common).remove(0);
    assert_eq!(
        row()["sum"],
        "S7: 3 reads of 1 MB, 0.03 s\n\nS8: none given"
    );
    assert_eq!(row()["rule"], "changes A.one; changes A.one");
    let run = |words: &[&str]| super::super::super::super::tests::run(&root, words);
    // the rule and the sum are judged apart, each shown what it judges alone
    let manifest = |part: &str| {
        let prompt = run(&["hand-fix", part, "HEAD"]).stdout;
        let at = prompt.split("read ").nth(1).unwrap();
        let at = std::path::PathBuf::from(at.split(" and the").next().unwrap());
        let sum = at.with_file_name("sum.md").exists();
        let answers = at.with_file_name("open-last.md").exists();
        (std::fs::read_to_string(at).unwrap(), sum, answers)
    };
    let (rule, sum, answers) = manifest("bundle");
    assert!(rule.contains("Judge its process rule and nothing else") && !sum && answers);
    assert!(rule.contains("AS=rule-check"));
    let (of_sum, sum, answers) = manifest("bundle-sum");
    assert!(of_sum.contains("Judge the sum of its speed-up and nothing else") && sum && !answers);
    assert!(of_sum.contains("AS=spec-fidelity"));
    let task = git_line(&root, &["rev-parse", "HEAD"])[..12].to_owned();
    let record = |ids: &[&str], who: &str| {
        let found = json!([{"task": task, "rule": "A.one", "searched": ["read"], "attempts": []}]);
        let all: Vec<_> = ids
            .iter()
            .map(|id| json!({"id": id, "summary": "s", "class": "within"}))
            .collect();
        let v = json!({"decisions": all, "process_rule": found});
        std::fs::write(root.join("v.json"), v.to_string()).unwrap();
        let file = root.join("v.json").display().to_string();
        run(&["hand-fix", "record", "HEAD", &file, "--as", who])
    };
    let (own, on_sum) = ("Process rule", "Should take S7");
    for (ids, who) in [
        (&[own][..], "spec-fidelity"),
        (&[on_sum], "rule-check"),
        (&[own, on_sum], "spec-fidelity"),
    ] {
        assert!(record(ids, who)
            .stderr
            .contains("each in a verdict of its own"));
    }
    let waits = || (rule_waits(&row()), sum_waits(&row()));
    assert_eq!(waits(), (true, true));
    let done = record(&[own], "rule-check");
    assert!(
        done.stdout.starts_with("plan-verdict: CLEAR"),
        "{}",
        done.stderr
    );
    assert_eq!(waits(), (false, true));
    assert_eq!(record(&[on_sum], "spec-fidelity").code, 0);
    assert_eq!(waits(), (false, false));
    assert_eq!(row()["verdict"]["decisions"][0]["id"], own);
    // one judged before the two were parted, its sum among the rule's decisions, is judged
    let old = json!({"sum": "S1: 1 s", "verdict": {"decisions": [{"id": own}, {"id": on_sum}]}});
    assert!(!sum_waits(&old));
}
