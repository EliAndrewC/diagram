use std::path::PathBuf;

use serde_json::{json, Value};

use super::{batch_triggers, queue_of, rounds_left_in};
use crate::checks::arbiter::{owed, trip};
use crate::checks::{common_dir, OWED};
use karo_os::testkit::memory_clone_at as clone_at;

fn round(unit: &str, feature: &str, queue: &str) -> Value {
    json!({"kind": "round", "unit": unit, "feature": feature, "queue": queue})
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_batch_is_one_feature_s_and_one_page_queue_s() {
    let d = clone_at("batch-queues");
    let [mine, beside, old, queue_b, other] =
        [1, 2, 3, 4, 5].map(|n| format!("round:quote-check|q:{n}@3"));
    let rows = json!({
        (mine.as_str()): round("quote-check|q:1", "998-pages", "pages5"),
        (beside.as_str()): round("quote-check|q:2", "998-pages", "pages5"),
        (old.as_str()): round("quote-check|q:3", "998-pages", ""),
        (queue_b.as_str()): round("quote-check|q:4", "998-pages", "pages"),
        (other.as_str()): round("quote-check|q:5", "997-else", "pages5"),
        "round:spec-fidelity|998-pages#1@6": round("s", "998-pages", ""),
    });
    std::fs::write(common_dir(&d).join(OWED), rows.to_string()).unwrap();
    // the named trigger's own feature and queue, and a row that names no queue; never another queue's, nor another feature's
    let batch = batch_triggers(&d, std::slice::from_ref(&mine));
    assert_eq!(batch, [mine.clone(), beside, old]);
    assert_eq!(rounds_left_in(&d, &batch, &karo_text::env::opt), 2);
    assert_eq!(
        batch_triggers(&d, std::slice::from_ref(&other)),
        [other.clone()]
    );
    // the active feature, 999-x, owes none; two named triggers bring both their features'
    assert!(batch_triggers(&d, &[]).is_empty());
    assert_eq!(batch_triggers(&d, &[mine, other]).len(), 4);
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds: the row names the page queue its batch is told by.
#[test]
fn a_row_filed_from_a_pages_tree_names_its_queue() {
    let d = clone_at("batch-filed");
    assert!(trip(
        &d,
        "round:a|q:1@3",
        "round",
        "a|q:1",
        "",
        &Value::Null,
        ""
    ));
    assert_eq!(owed(&d)["round:a|q:1@3"].get("queue"), None);
    let pages: PathBuf = d.join(".worktrees/pages5");
    std::fs::create_dir_all(pages.join("specs/open/features/999-x")).unwrap();
    std::fs::create_dir_all(pages.join(".tooling")).unwrap();
    std::fs::copy(
        d.join(".tooling/feature.json"),
        pages.join(".tooling/feature.json"),
    )
    .unwrap();
    std::fs::create_dir_all(pages.join(".git")).unwrap();
    assert_eq!(queue_of(&pages), "pages5");
    assert!(trip(
        &pages,
        "round:a|q:2@3",
        "round",
        "a|q:2",
        "",
        &Value::Null,
        ""
    ));
    assert_eq!(owed(&pages)["round:a|q:2@3"]["queue"], json!("pages5"));
}
