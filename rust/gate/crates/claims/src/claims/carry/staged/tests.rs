// `staging`'s carry record, tasks.md and gm-review rows read; none where there is no `staging`.

use super::{carried, gm_reviews};
use crate::claims::tests::fixture;
use crate::record::testkit::{git, put};
use l7r_gate_core::ci::fixtures::task_files;

// Asserts LANDING_WRITES_NO_TRACKED_FILE.filed_claims_row_answers.
#[test]
fn staging_s_rows_are_read_and_none_where_it_is_absent() {
    let root = fixture("claims-staged-read");
    let d = root.join("specs/open/features/405-claims");
    task_files(&d, "- [ ] T01 one\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "one"]);
    assert_eq!(carried(&d), (String::new(), String::new()));
    assert!(gm_reviews(&root).is_empty());
    put(&d, "claims-carried.jsonl", "{\"task\": \"T01\"}\n");
    put(&d, "gm-review.jsonl", "{}\n");
    // the standalone tasks' home holds rows too
    put(
        &root,
        "specs/open/standalone-tasks/gm-review.jsonl",
        "{\"own\": 1}\n",
    );
    // a deeper gm-review.jsonl is no feature's
    put(&d, "archive/gm-review.jsonl", "{\"deeper\": 1}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(
        carried(&d),
        (
            "# Tasks\n- [ ] T01 [touches: none] one\n".to_owned(),
            "{\"task\": \"T01\"}\n".to_owned()
        )
    );
    let rows = ["{}\n", "{\"own\": 1}\n"].map(str::to_owned);
    assert_eq!(gm_reviews(&root), rows);
}

// Would catch: a known drift recorded with its task, on `staging` or in the tree, asked for again by the claims gate.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.filed_claims_row_answers.
#[test]
fn a_drift_in_a_task_s_file_or_a_subject_s_is_read() {
    let root = fixture("claims-staged-own-file");
    let row = |claim: &str| format!("{{\"kind\": \"known-drift\", \"claim\": \"{claim}\"}}\n");
    let task = |claim: &str| {
        let rows = row(claim);
        format!(
            "---\nid: S5\ntitle: a\ntype: Lane\n---\n\nWhy.\n\n## Rulings\n\n```jsonl\n{rows}```\n"
        )
    };
    put(
        &root,
        "specs/open/standalone-tasks/S5.md",
        &task("staged-own"),
    );
    put(
        &root,
        "specs/open/features/405-claims/rulings/T07.jsonl",
        &row("staged-subject"),
    );
    // words that quote a drift's row are no place of one
    put(
        &root,
        "specs/open/features/405-claims/notes.md",
        &row("quoted"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD^"]);
    let mut rows = gm_reviews(&root);
    rows.sort();
    assert_eq!(rows, [row("staged-own"), row("staged-subject")]);
    put(&root, "specs/open/standalone-tasks/S6.md", &task("own"));
    put(
        &root,
        "specs/open/features/405-claims/rulings/a.jsonl",
        &row("subject"),
    );
    let known = super::super::recorded_known(&root).unwrap();
    for claim in ["staged-own", "staged-subject", "own", "subject"] {
        assert!(known.contains(claim), "{claim}: {known:?}");
    }
    assert!(!known.contains("quoted"));
}
