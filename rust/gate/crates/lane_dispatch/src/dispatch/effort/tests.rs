// The effort a run-list builder is started at, by the setting and the task's id, and that a start passes it and keeps it.

use serde_json::json;

use super::{of, FIELD, KNOB, NO_TASK};
use crate::dispatch::run::next;
use crate::dispatch::stand::{self, repo};
use crate::dispatch::PROGRAM;

// Lists the setting in the clone at `root`, its value there `state`.
fn set(root: &std::path::Path, state: &str) {
    let row = json!({KNOB: {"takes": ["session", "low", "medium", "by-turns"], "default": state, "sets": "x"}});
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), row.to_string()).unwrap();
}

// Catches a task whose builders change arm, a bundle told by a later id, and a red mended at another effort than the setting's.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn the_effort_is_the_setting_s_and_by_turns_the_first_id_s() {
    let (t, common) = repo("s2548-of");
    // a clone that does not list the setting passes no effort
    assert_eq!(of(&common, "standalone S2549"), None);
    for (state, odd, even) in [
        ("session", None, None),
        ("low", Some("low"), Some("low")),
        ("medium", Some("medium"), Some("medium")),
        ("by-turns", Some("low"), Some("medium")),
    ] {
        set(t.path(), state);
        assert_eq!(of(&common, "standalone S2549"), odd, "{state}");
        assert_eq!(of(&common, "499 T26,T27"), even, "{state}");
        assert_eq!(of(&common, "477 T455 (repair r492)"), odd, "{state}");
    }
    // by turns, a name with no id has no arm
    assert_eq!(of(&common, "standalone"), None);
    assert_eq!(of(&common, NO_TASK), None);
    assert_eq!(of(&common, "standalone Sx"), None);
}

// Catches an effort read and not passed to the builder, or passed and not kept for the trial's reader.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_start_passes_the_effort_and_its_dispatch_line_keeps_it() {
    let (t, common) = repo("s2548-start");
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"given $*\"\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let list = ["499 T27", "499 T29"].map(|n| (n.to_owned(), None));
    let set_at = ("the GM's run", "2026-12-28T17:00:00Z");
    karo_lane::pool_hold::run::set(&common, &list, set_at, (false, 2, 10)).unwrap();
    let start = |id: &str| {
        let tree = t.path().join(id);
        std::fs::create_dir_all(&tree).unwrap();
        let brief = format!(
            "printf 'BUILDER-BRIEF 499 {id} KIND=fix JOBS=1 TREE={}\\n'",
            tree.display()
        );
        let pick = Some((format!("499 {id}"), brief));
        let made = next(&common, &env, "2026-12-28T17:01:00Z", pick);
        let said = std::fs::read_to_string(made[0]["agent_log"].as_str().unwrap()).unwrap();
        (made[0].clone(), said)
    };
    let (line, said) = start("T27");
    assert!(line.get(FIELD).is_none() && !said.contains("--effort"));
    set(t.path(), "by-turns");
    let (line, said) = start("T29");
    assert_eq!(line[FIELD], "low");
    assert!(said.contains(" --effort low"), "{said}");
}
