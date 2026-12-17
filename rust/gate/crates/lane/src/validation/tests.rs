// `make lane`'s line of the validation switch (489 T08): none while it is on; off, its reason and age, the batch it parks and what
// goes on.

use l7r_gate_core::ci::fixtures::repo;
use serde_json::json;

use crate::lane::tests::ask;
use crate::log;

// RED FIRST (489 T08): the old `make lane` said nothing of the switch.
#[test]
fn make_lane_opens_with_the_switch_and_the_batch_it_parks() {
    let dir = repo("lane-status-validation");
    let common = dir.path().join(".git");
    assert!(!ask(&["status"], dir.path()).stdout.contains("validation"));
    std::fs::create_dir_all(dir.path().join("docs/settings")).unwrap();
    let record = json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": "2026-12-17T19:00:00Z"}});
    std::fs::write(
        dir.path().join(l7r_shared::switches::FILE),
        record.to_string(),
    )
    .unwrap();
    let at = l7r_shared::iso::parse("2026-12-17T19:00:00Z").unwrap();
    assert_eq!(
        super::status_line(&common, at + 600.0),
        "lane: validation is OFF by the switch (10 min, by E: the GM: main can wait) - the landing tier forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair; the run list's builders and the promotion to develop go on, and main not moving is no stall - make tiers SET=validation=on REASON=\"<why>\" resumes it\n"
    );
    log::append(
        &common,
        "2026-12-17T18:00:00Z",
        "batch",
        &json!({"batch": "lane-569", "changes": ["aaaaaaa1"]}),
    )
    .unwrap();
    assert!(super::status_line(&common, at)
        .contains("repair; batch lane-569 parked as it stands; the run list's"));
    let said = ask(&["status"], dir.path()).stdout;
    let head = "lane: validation is OFF by the switch (";
    assert!(said.starts_with(head), "{said}");
}
