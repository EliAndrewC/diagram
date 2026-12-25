// `staging`'s carry record, tasks.md and gm-review rows read; none where there is no `staging`.

use super::{carried, gm_reviews};
use crate::claims::tests::fixture;
use crate::record::testkit::{git, put};

// Asserts LANDING_WRITES_NO_TRACKED_FILE.filed_claims_row_answers.
#[test]
fn staging_s_rows_are_read_and_none_where_it_is_absent() {
    let root = fixture("claims-staged-read");
    let d = root.join("specs/405-claims");
    put(&d, "tasks.md", "- [ ] T01 one\n");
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
            "- [ ] T01 one\n".to_owned(),
            "{\"task\": \"T01\"}\n".to_owned()
        )
    );
    let rows = ["{}\n", "{\"own\": 1}\n"].map(str::to_owned);
    assert_eq!(gm_reviews(&root), rows);
}
