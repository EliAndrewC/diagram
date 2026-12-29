// A PROCESS CHANGE'S LOOK, FILED THROUGH THE FLOW: a trigger stands on `develop`, its look is taken, and the record stands on `staging` by
// the same filing a handout starts beside itself, the coordinator's tree left as it was.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_filing::file_staged::file_beside;
use karo_gate_process_checks::checks::process_idents::looks::take::{take, World as Looks};

use super::{World, DEVELOP, STAGING};

const DIR: &str = "docs/process/SOME_RULE";

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_look_s_record_is_filed_onto_staging() {
    let w = World::new("flow-looks");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let by_hand = r#"{"by_hand": "the session"}"#;
    let text = format!(
        r#"{{"triggers": [{{"kind": "event", "case": "x"}}, {{"kind": "looks", "task": "T1", "rule": "one", "figures": {{"works": {by_hand}, "unbroken": {by_hand}, "used": {by_hand}}}}}]}}"#
    );
    put(&lane, &format!("{DIR}/ident.json"), &text);
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900: a trigger"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    git(&lane, &["update-ref", DEVELOP, "HEAD"]);
    let log = karo_text::names::lane_dir(&w.common).join(karo_text::names::LANE_LOG);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    let tip = w.tip(DEVELOP);
    let line = format!(
        "{{\"utc\":\"2026-12-01T00:00:00Z\",\"event\":\"promoted\",\"develop\":\"{tip}\"}}\n"
    );
    std::fs::write(&log, had + &line).unwrap();
    let before = git(&w.coordinator, &["status", "--porcelain"]);
    let file = |sha: &str| {
        let said = file_beside(&w.coordinator, sha);
        (said.code == 0).then_some(()).ok_or(said.stderr)
    };
    let now = karo_os::iso::epoch("2026-12-01T04:00:00Z");
    let looks = Looks {
        tree: &w.coordinator,
        common: &w.common,
        now,
        before: None,
        run: &|_| None,
        file: &file,
    };
    let said = take(&looks).unwrap();
    assert!(said.contains("1 look(s) taken"), "{said}");
    let kept = git(
        &w.coordinator,
        &["show", &format!("{STAGING}:{DIR}/measurements/looks.jsonl")],
    );
    assert!(kept.contains("\"look\":1"), "{kept}");
    assert!(kept.contains("\"rule\":\"one\""), "{kept}");
    assert_eq!(git(&w.coordinator, &["status", "--porcelain"]), before);
}
