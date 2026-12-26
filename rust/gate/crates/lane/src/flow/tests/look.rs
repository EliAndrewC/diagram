// THE LOOK AT HOW RIGHTLY NEW TASKS ARE TYPED, FILED THROUGH THE FLOW: a look on record and the setting at one, T01's hand-in is promoted
// with a task filed since, and the next look's task stands on `staging`, nothing left uncommitted in the coordinator's tree. The batch
// after it files no second one. The filing program is `again.rs`'s stand-in.

use l7r_gate_core::ci::fixtures::{git, put};

use super::again::{file, TASK};
use super::{handed, World, DEVELOP, STAGING, WORK};

const KEPT: &str = "docs/process/TASK_IS_ITS_OWN_FILE/measurements.jsonl";
const ROW: &str =
    r#"{"filing-look-every": {"takes": "count", "default": "1000", "sets": "x", "why": "x"}}"#;

// A commit of `text` at `path` on `staging`, made in the lane's tree.
fn on_staging(w: &World, path: &str, text: &str) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, path, text);
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900: a file"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
}

// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_that_is_due_is_filed_onto_staging_once() {
    let w = World::new("flow-look");
    let gate = w.root.parent().unwrap().join("gate.sh");
    l7r_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    l7r_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        l7r_os::testkit::says(said.code, &said.stdout)
    });
    put(&w.coordinator, "docs/settings/knobs.json", ROW);
    let record = w.coordinator.join("docs/settings/switches.json");
    let kept = std::fs::read_to_string(&record).unwrap_or_else(|_| "{}".to_owned());
    let mut set: serde_json::Value = serde_json::from_str(&kept).unwrap();
    set["filing-look-every"] = serde_json::json!({"state": "1"});
    put(
        &w.coordinator,
        "docs/settings/switches.json",
        &set.to_string(),
    );
    handed(&w.hand_in());
    let base = w.tip(STAGING);
    let look = format!("{{\"command\":\"make filing-labels\",\"base\":\"{base}\"}}\n");
    on_staging(&w, KEPT, &look);
    on_staging(
        &w,
        "specs/open/standalone-tasks/S4.md",
        "---\nid: S4\ntitle: a\ntype: Lane\nkind: local/tooling\nresearch: rendering\n---\n",
    );
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    git(&w.root, &["show", &format!("{DEVELOP}:{WORK}")]);
    let filed = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(filed.contains("\nlook: filing-labels\n"), "{filed}");
    let left = git(&w.coordinator, &["status", "--porcelain", "--", "specs"]);
    assert_eq!(left, "");
    // the next batch: the look is open, so none is filed beside it
    let filings = git(&w.root, &["rev-list", "--count", STAGING, "--", TASK]);
    on_staging(&w, "notes/two.txt", "later\n");
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    assert_eq!(
        git(&w.root, &["rev-list", "--count", STAGING, "--", TASK]),
        filings
    );
    let log = crate::log::read(&w.common).to_vec();
    assert!(!log.iter().any(|r| r["event"] == "owed"), "{log:?}");
}
