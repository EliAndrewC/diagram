// The research switch's reader on each shape of the file.

use serde_json::json;

use super::{research, research_of, FILE};

#[test]
fn a_thrown_entry_reads_with_its_reason() {
    let r = research_of(Some(
        &json!({"research": {"state": "deferred", "why": "the GM", "who": "E", "utc": "t"}}),
    ));
    assert!(r.deferred());
    assert_eq!(
        (r.why.as_str(), r.who.as_str(), r.utc.as_str()),
        ("the GM", "E", "t")
    );
    assert!(!research_of(Some(&json!({"research": {"state": "open"}}))).deferred());
}

// Asserts RESEARCH_WAITS_ON_SWITCH.open_is_silent.
#[test]
fn missing_and_malformed_read_open() {
    let none = research_of(Some(&json!({"claims": {"state": "report"}})));
    assert_eq!((none.state.as_str(), none.why.as_str()), ("open", ""));
    for bad in [
        json!({"research": {"state": "later"}}),
        json!({"research": "deferred"}),
    ] {
        let r = research_of(Some(&bad));
        assert!(!r.deferred());
        assert!(r.why.contains("MALFORMED"), "{}", r.why);
    }
    assert!(research_of(Some(&json!([]))).why.contains("MALFORMED"));
    assert!(research_of(None).why.contains("MALFORMED"));
}

// Asserts RESEARCH_WAITS_ON_SWITCH.open_is_silent.
#[test]
fn read_from_a_tree() {
    let dir = l7r_base::tempdir::TempDir::new("switches");
    assert_eq!(research(dir.path()).state, "open");
    std::fs::create_dir_all(dir.path().join("docs/settings")).unwrap();
    std::fs::write(dir.path().join(FILE), "not json").unwrap();
    assert!(research(dir.path()).why.contains("MALFORMED"));
    std::fs::write(
        dir.path().join(FILE),
        r#"{"research": {"state": "deferred"}}"#,
    )
    .unwrap();
    assert!(research(dir.path()).deferred());
}

// Asserts RESEARCH_WAITS_ON_SWITCH.missing_record_refused.
// Asserts MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile.
#[test]
fn a_record_missing_from_a_tree_of_this_project_reads_open_and_says_it_is_missing() {
    let dir = l7r_base::tempdir::TempDir::new("switches-missing");
    // a scratch world: no manifest, so a missing record reads as never set
    assert_eq!(research(dir.path()), super::Research::open(String::new()));
    std::fs::create_dir_all(dir.path().join("rust")).unwrap();
    std::fs::write(dir.path().join(l7r_base::settings::PROJECT_MARK), "").unwrap();
    let r = research(dir.path());
    assert!(!r.deferred() && r.missing);
    assert_eq!(
        r.why,
        l7r_base::settings::missing(dir.path(), FILE).unwrap()
    );
}
