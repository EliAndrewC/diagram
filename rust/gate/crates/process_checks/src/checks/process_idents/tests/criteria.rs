// An ident's reviewer criteria: the check of an enforcement `reviewer` entry against its ident's `criteria.md` and its agent's file,
// the idents a diff cites, and the criteria an agent is fed.

use std::fmt::Write as _;
use std::path::Path;

use super::super::criteria::{cited, for_agent, Criterion};
use super::super::DIR;
use super::{cite, ident, refused, run, with};
use crate::checks::tests::{held as repo, put};

const CRITERIA: &str = "# The reviewer criteria\n\n## No count above the measured\n\nA change that sets the builder count above the last measured capacity is a finding.\n\n## Other agent's\n\nNot the tier reviewer's.\n";

fn reviewer(entries: &str) -> String {
    with(
        "enforcement",
        &format!("[{{\"kind\": \"tool\", \"what\": \"make quick\"}}, {entries}]"),
    )
}

const ENTRY: &str =
    r#"{"kind": "reviewer", "what": "No count above the measured", "agent": "spec-fidelity"}"#;

fn tree(tag: &str, json: &str, criteria: Option<&str>) -> l7r_base::tempdir::TempDir {
    let root = repo(tag);
    ident(&root, "SOME_RULE", json);
    put(
        &root,
        ".claude/agents/spec-fidelity.md",
        "---\nname: spec-fidelity\n---\n",
    );
    if let Some(text) = criteria {
        put(&root, &format!("{DIR}/SOME_RULE/criteria.md"), text);
    }
    root
}

// Asserts REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision.
// Asserts REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion.
#[test]
fn an_enforcement_reviewer_entry_names_an_agent_with_a_file_and_a_criterion_criteria_md_holds() {
    let root = tree("pi-crit-good", &reviewer(ENTRY), Some(CRITERIA));
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    // a self-assessment's reviewer is the process assessor, so no agent and no criterion are asked of it
    let root = tree(
        "pi-crit-self",
        &with(
            "self_assessment",
            r#"[{"kind": "reviewer", "what": "the assessor"}]"#,
        ),
        None,
    );
    assert_eq!(run(&root, &[]).code, 0);

    let root = tree("pi-crit-none", &reviewer(ENTRY), None);
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 names the criterion \"No count above the measured\", which docs/process/SOME_RULE/criteria.md lacks - write it there under the heading `## No count above the measured` (plan D17)",
    );
    let root = tree(
        "pi-crit-lacks",
        &reviewer(ENTRY),
        Some("# Criteria\n\n## Another\n\ntext\n"),
    );
    refused(
        &run(&root, &[]),
        "which docs/process/SOME_RULE/criteria.md lacks",
    );
    let root = tree(
        "pi-crit-noagent",
        &reviewer(r#"{"kind": "reviewer", "what": "No count above the measured"}"#),
        Some(CRITERIA),
    );
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 is a reviewer's with no agent - \"agent\": the existing agent that applies the criterion, its file .claude/agents/<agent>.md (plan D17)",
    );
    let root = tree(
        "pi-crit-unknown",
        &reviewer(
            r#"{"kind": "reviewer", "what": "No count above the measured", "agent": "no-such"}"#,
        ),
        Some(CRITERIA),
    );
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 names the agent no-such, which has no file .claude/agents/no-such.md - name an existing agent (plan D17: no new reviewer is made for a criterion)",
    );
    // an entry with no what is the declaration's own refusal, named once
    let root = tree(
        "pi-crit-nowhat",
        &reviewer(r#"{"kind": "reviewer", "agent": "spec-fidelity"}"#),
        Some(CRITERIA),
    );
    let out = run(&root, &[]);
    refused(&out, "SOME_RULE's enforcement entry 2 says not what");
    assert!(!out.stderr.contains("lacks"), "{}", out.stderr);
}

// A unified diff of `files`, each `(path, hunk lines)`.
fn diff(files: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (path, hunk) in files {
        let _ = write!(out, "diff --git a/{path} b/{path}\nindex 1..2 100644\n--- a/{path}\n+++ b/{path}\n@@ -1,3 +1,3 @@\n{hunk}");
    }
    out
}

// Asserts REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria.
#[test]
fn the_idents_a_diff_cites_are_read_from_its_hunks_in_the_cited_paths_and_kinds() {
    let d = diff(&[
        (
            "rust/gate/a.rs",
            &format!("+{}", cite("//", "SOME_RULE, GUESS")),
        ),
        (
            "docs/b.md",
            &format!(" <!-- {}: OTHER_RULE -->\n", "PROCESS"),
        ),
        ("scripts/c.sh", &format!("-{}", cite("#", "GONE_RULE"))),
        ("dev/d.rs", &format!("+{}", cite("//", "OUTSIDE_RULE"))),
        ("rust/gate/e.json", &format!("+{}", cite("#", "JSON_RULE"))),
        (
            "rust/gate/f.rs",
            "+let s = \"// PROCESS: IN_STRING\";\n+// PROCESS: <IDENT>\n+// PROCESS: lower\n",
        ),
    ]);
    let got: Vec<String> = cited(&d).into_iter().collect();
    assert_eq!(got, ["GONE_RULE", "OTHER_RULE", "SOME_RULE"]);
    // a deleted file is read by its old path; a removed line that reads like a header is still a hunk's
    let deleted = format!("diff --git a/scripts/x.sh b/scripts/x.sh\ndeleted file mode 100644\n--- a/scripts/x.sh\n+++ /dev/null\n@@ -1 +0,0 @@\n-{}--- {}", cite("#", "DROPPED_RULE"), cite("#", "HEADER_RULE"));
    let got: Vec<String> = cited(&deleted).into_iter().collect();
    assert_eq!(got, ["DROPPED_RULE", "HEADER_RULE"]);
    assert!(cited("").is_empty());
    assert!(cited("@@ -1 +1 @@\n+# PROCESS: NO_FILE_RULE\n").is_empty());
}

fn reader(root: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |p: &str| std::fs::read_to_string(root.join(p)).ok()
}

// Asserts REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria.
#[test]
fn an_agent_is_fed_the_criteria_its_entries_name_and_no_other() {
    let entries = format!("{ENTRY}, {{\"kind\": \"reviewer\", \"what\": \"Other agent's\", \"agent\": \"impl-drift\"}}");
    let root = tree("pi-crit-feed", &reviewer(&entries), Some(CRITERIA));
    let read = reader(&root);
    assert_eq!(
        for_agent(&read, "SOME_RULE", "spec-fidelity"),
        [Criterion {
            name: "No count above the measured".to_owned(),
            text: "## No count above the measured\n\nA change that sets the builder count above the last measured capacity is a finding.\n".to_owned(),
        }]
    );
    let other = for_agent(&read, "SOME_RULE", "impl-drift");
    assert_eq!(other.len(), 1);
    assert_eq!(
        other[0].text,
        "## Other agent's\n\nNot the tier reviewer's.\n"
    );
    assert!(for_agent(&read, "SOME_RULE", "nobody").is_empty());
    assert!(for_agent(&read, "NO_DIRECTORY", "spec-fidelity").is_empty());
    // a named criterion criteria.md lacks feeds nothing (the check refuses it); no criteria.md feeds nothing
    put(
        &root,
        &format!("{DIR}/SOME_RULE/criteria.md"),
        "## Another\n\nx\n",
    );
    assert!(for_agent(&read, "SOME_RULE", "spec-fidelity").is_empty());
    std::fs::remove_file(root.join(format!("{DIR}/SOME_RULE/criteria.md"))).unwrap();
    assert!(for_agent(&read, "SOME_RULE", "spec-fidelity").is_empty());
    // an enforcement of none, or an ident.json that does not parse, feeds nothing
    put(&root, &format!("{DIR}/SOME_RULE/criteria.md"), CRITERIA);
    put(
        &root,
        &format!("{DIR}/SOME_RULE/ident.json"),
        &with("enforcement", r#"{"none": "why"}"#),
    );
    assert!(for_agent(&read, "SOME_RULE", "spec-fidelity").is_empty());
    put(&root, &format!("{DIR}/SOME_RULE/ident.json"), "{");
    assert!(for_agent(&read, "SOME_RULE", "spec-fidelity").is_empty());
}
