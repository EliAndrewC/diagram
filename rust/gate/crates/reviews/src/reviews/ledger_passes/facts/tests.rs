// The facts kept between runs: read back under the same root, never under another, and bounded.

use serde_json::json;

use super::{Facts, MOST};

#[test]
fn an_answer_is_read_once_and_kept_for_its_root_alone() {
    let dir = l7r_base::tempdir::beside_binary("ledger-facts");
    let costs = || Some(dir.join("cache/ledger-settled.json"));
    let mut facts = Facts::beside(costs(), "/a");
    assert_eq!(facts.or("k", || json!("read")), json!("read"));
    assert_eq!(facts.or("k", || json!("again")), json!("read"));
    facts.keep();
    let mut next = Facts::beside(costs(), "/a");
    assert_eq!(next.or("k", || json!("again")), json!("read"));
    // a run that learned nothing writes nothing
    std::fs::remove_dir_all(dir.join("cache")).unwrap();
    next.keep();
    assert!(!dir.join("cache").exists());
    facts.keep();
    assert_eq!(Facts::beside(costs(), "/b").get("k"), None);
    // a torn file is none, and with no costs kept nothing is
    std::fs::write(dir.join("cache/ledger-facts.json"), "{").unwrap();
    assert_eq!(Facts::beside(costs(), "/a").get("k"), None);
    let mut off = Facts::beside(None, "/a");
    off.put("k", json!(1));
    off.keep();
    assert_eq!(off.get("k"), Some(json!(1)));
}

#[test]
fn past_its_bound_only_what_the_run_asked_is_kept() {
    let dir = l7r_base::tempdir::beside_binary("ledger-facts-most");
    let costs = || Some(dir.join("ledger-settled.json"));
    let mut facts = Facts::beside(costs(), "/a");
    for i in 0..MOST {
        facts.put(&i.to_string(), json!(i));
    }
    facts.keep();
    let mut next = Facts::beside(costs(), "/a");
    assert_eq!(next.get("7"), Some(json!(7)));
    next.put("new", json!("n"));
    next.keep();
    let mut last = Facts::beside(costs(), "/a");
    assert_eq!(last.get("8"), None);
    assert_eq!(
        (last.get("7"), last.get("new")),
        (Some(json!(7)), Some(json!("n")))
    );
}
