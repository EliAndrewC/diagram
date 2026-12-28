// A small change's hand-in read from the log, on a clone whose commits the test makes.

use std::path::Path;

use super::super::super::super::rule_first::tests::{put as write, world};
use super::super::super::super::tests::git;
use super::*;

const SMALL: &str = "\n**Small change.** a word goes.\n\n### S7 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **q**\n   - **Answer**: changes A.one\n";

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
    let by = "\n\nLedger-rows: written by the hand-in (486 T09)";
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
    std::fs::remove_dir_all(common.join("l7r-hand-fixes")).unwrap();
    std::fs::write(common.join("l7r-hand-fixes"), "a file").unwrap();
    assert!(keep().unwrap_err().contains("was not kept"));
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
