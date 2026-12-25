// The validation switch: `off` only where the clone's record says so; said with its age, setter and reason.

use super::{off, restore, said};
use l7r_base::tempdir::TempDir;

// A clone with its own git directory and, where given, a record holding `validation` at `state`, set at `utc`.
fn clone(state: Option<&str>, utc: &str) -> TempDir {
    let root = TempDir::new("validation");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    if let Some(state) = state {
        let body = format!(
            "{{\"validation\": {{\"state\": \"{state}\", \"why\": \"the GM: main can wait\", \"who\": \"E\", \"utc\": \"{utc}\"}}}}"
        );
        std::fs::write(root.join(l7r_lane_facts::switches::FILE), body).unwrap();
    }
    root
}

// Asserts VALIDATION_STOPS_APART.landing_tier_stopped.
// Asserts VALIDATION_STOPS_APART.on_by_default.
#[test]
fn the_switch_is_off_only_where_the_record_says_off() {
    let utc = "2026-12-17T19:00:00Z";
    assert!(off(&clone(Some("off"), utc).join(".git")));
    assert!(!off(&clone(Some("on"), utc).join(".git")));
    // no entry, and a value the knob does not take, leave the landing tier on
    assert!(!off(&clone(None, utc).join(".git")));
    assert!(!off(&clone(Some("maybe"), utc).join(".git")));
}

// Asserts VALIDATION_STOPS_APART.switch_said.
#[test]
fn an_off_switch_is_said_with_its_age_setter_and_reason_and_an_on_one_not_at_all() {
    let at = l7r_base::iso::parse("2026-12-17T19:00:00Z").unwrap();
    let c = clone(Some("off"), "2026-12-17T19:00:00Z");
    assert_eq!(
        said(&c.join(".git"), at + 125.0 * 60.0).unwrap(),
        "validation is OFF by the switch (125 min, by E: the GM: main can wait)"
    );
    // a time that does not read is said so
    let bad = clone(Some("off"), "yesterday");
    assert_eq!(
        said(&bad.join(".git"), at).unwrap(),
        "validation is OFF by the switch (since an unread time, by E: the GM: main can wait)"
    );
    assert_eq!(said(&clone(Some("on"), "").join(".git"), at), None);
    assert_eq!(
        restore(),
        "make tiers SET=validation=on REASON=\"<why>\" resumes it"
    );
}
