use super::super::super::kept::{read, HAND};
use super::super::tests::Clone;
use crate::checks::tests::{git, put};

// Would catch a small change that is judged by nobody once it stands on develop, one judged before its first look, and everything that ever
// landed judged at the first pass of all.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_small_change_that_landed_is_judged_with_the_hand_fixes() {
    let c = Clone::new("asking-small");
    let close = |id: &str| {
        let text = format!("---\nid: {id}\nkind: local/tooling\nrule: changes A.one\n---\n\n**Small change.** a word.\n");
        put(
            &c.dir,
            &format!("specs/closed/standalone-tasks/{id}.md"),
            &text,
        );
        git(&c.dir, &["add", "-A"]);
        let said = format!("{id}: a word\n\nLedger-rows: written by the hand-in (486 T09)");
        git(&c.dir, &["commit", "-qm", &said]);
        let tip = c.head();
        git(&c.dir, &["update-ref", "refs/heads/develop", &tip]);
        tip
    };
    close("S1");
    assert_eq!(c.step(0.1).unwrap(), "");
    let tip = close("S2");
    let log = karo_text::names::lane_dir(&c.common()).join(karo_text::names::LANE_LOG);
    let was = std::fs::read_to_string(&log).unwrap();
    let line = format!(
        "{{\"utc\":\"2026-12-01T01:00:00Z\",\"event\":\"promoted\",\"develop\":\"{tip}\"}}\n"
    );
    std::fs::write(&log, was + &line).unwrap();
    assert_eq!(c.step(1.1).unwrap(), "");
    assert!(c.step(4.0).unwrap().contains("1 hand fix(es) to be judged"));
    let asked = read(&c.common(), HAND);
    assert_eq!(asked["about"], serde_json::json!([tip]));
    assert_eq!(c.step(4.1).unwrap(), "");
}
