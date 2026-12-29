// The program's two verbs as the lane asks them, over the site of the reader's tests.

use karo_gate_core::Reply;
use serde_json::{json, Value};

use super::places::tests::Site;
use super::{answer, dispatch, NAME};

fn ask(verb: &str, told: &str) -> Reply {
    answer(&["lane", verb].map(str::to_owned), &mut told.as_bytes())
}

// The names in the project's list are the program's verbs, each started from this package.
#[test]
fn the_project_s_list_names_each_verb() {
    let list = include_str!("../../../../.settings/project/lane.toml");
    for verb in ["sweep", "idle"] {
        let line =
            format!("{verb} = \"scripts/gates/karo-gate.sh project rust/maps/lane lane {verb}\"");
        assert!(list.lines().any(|l| l == line), "{line}");
        assert_eq!(ask(verb, "{}").code, 1);
        assert_eq!(ask(verb, "no JSON").code, 1);
    }
    let usage = dispatch(&["lane".to_owned()]).unwrap();
    assert_eq!(usage.code, 2);
    assert!(usage.stderr.starts_with(&format!("usage: {NAME} ")));
}

// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn idle_says_what_waits_and_a_sweep_with_no_shell_starts_none_of_it() {
    let s = Site::new("lane-verbs", &[("507-dues", &["T02 [kind: docs/map] a"])]);
    let mut told = json!({"common": s.common(), "proc": s.proc(), "now": "2026-12-24T20:00:00Z"});
    let idle = ask("idle", &told.to_string());
    let said: Value = serde_json::from_str(&idle.stdout).unwrap();
    assert_eq!((idle.code, &said["name"]), (0, &json!("research")));
    let line = said["line"].as_str().unwrap();
    let brief = s.tree("coordinator").join(super::places::BRIEF);
    let held_2 = line.contains(&format!("BRIEF={}", brief.display()));
    assert!(held_2, "{line}");
    let held = ask("sweep", &told.to_string());
    assert_eq!((held.code, held.stdout.as_str()), (0, ""));
    // with a shell it starts one, and says the line it wrote: here that there is no brief
    told["shell"] = json!("sh");
    let made = ask("sweep", &told.to_string());
    let line: Value = serde_json::from_str(&made.stdout).unwrap();
    assert_eq!(line["move"], super::places::start::REFUSED);
}
