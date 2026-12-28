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
