// A hand-in owing a claims check says so on the lane's owed line at once.

use karo_os::tempdir::TempDir;
use karo_text::names::{lane_dir, LANE_LOG};
use serde_json::Value;

use super::*;

const SHA: &str = "3663bb8b34c2c0ca3081a04e9811a53d3e790792";

fn tasks() -> Vec<String> {
    vec!["T12".to_owned()]
}

fn commit<'a>(tree: &'a Path, tasks: &'a [String]) -> Commit<'a> {
    Commit {
        tree,
        base: "HEAD",
        sha: SHA,
        feature: "496",
        tasks,
    }
}

fn owed_of(n: usize) -> Result<Vec<Owed>, String> {
    let owed = (0..n).map(|i| Owed {
        key: format!("rust/phases/src/field/landuse.rs::f{i}#c"),
        why: "code changed".to_owned(),
    });
    Ok(owed.collect())
}

// A commit's 2 owed claims are written as one owed line of the lane's log that asks the session to act (no `info`), naming the
// change, its claims and the round's commands, and its builder is told in a notice.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told.
#[test]
fn a_hand_in_owing_claims_writes_one_owed_line_for_the_session() {
    let dir = TempDir::new("hand-in-claims-owed");
    let t = tasks();
    let c = commit(dir.path(), &t);
    let said = notice(&c, Some(dir.path()), &owed_of(2));
    assert!(said.starts_with("hand-in: NOTICE (a flag, not a refusal - the work is handed in): 2 claim(s) it changed owe a check (owed (code changed): rust/phases/src/field/landuse.rs::f0#c | owed (code changed): rust/phases/src/field/landuse.rs::f1#c); the lane's owed line tells the session now"), "{said}");
    let log = std::fs::read_to_string(lane_dir(dir.path()).join(LANE_LOG)).unwrap();
    let lines: Vec<Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "{log}");
    let l = &lines[0];
    assert_eq!(l["event"], "owed");
    assert!(l.get("info").is_none(), "{l}");
    assert_eq!(l["handed_in"], SHA);
    assert_eq!(l["claims"].as_array().unwrap().len(), 2);
    let line = l["line"].as_str().unwrap();
    assert!(line.starts_with("lane: 496 T12 handed in (3663bb8b34) owing a claims check on 2 claim(s): owed (code changed): "), "{line}");
    assert!(line.contains("run it now (make claims-triage; make claims-bundle OWED=1; make claims-triaged; make claims-checked) (497 T59)"), "{line}");
}

// No owed claim, no notice and no line; a line that cannot be written is said, the builder asked to name the claims instead; past
// three claims the rest are counted.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told.
#[test]
fn nothing_owed_says_nothing_and_an_unwritable_line_is_said() {
    let dir = TempDir::new("hand-in-claims-none");
    let t = tasks();
    let c = commit(dir.path(), &t);
    assert_eq!(notice(&c, Some(dir.path()), &owed_of(0)), "");
    assert!(!lane_dir(dir.path()).join(LANE_LOG).exists());
    let said = notice(&c, None, &owed_of(5));
    assert!(said.contains("::f2#c and 2 more)"), "{said}");
    let unwritten = said.contains("could not be written") && said.contains("FOR THE SESSION");
    assert!(unwritten, "{said}");
}

// What the commit owes is the project's to say, given the files it changed; none where the project lists none. An answer that does
// not read, or none, is said and never taken for nothing owed.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn the_owed_claims_are_the_project_s_and_no_answer_is_said() {
    use karo_gate_core::ci::fixtures::put;
    let dir = TempDir::new("hand-in-claims-read");
    let t = tasks();
    let c = commit(dir.path(), &t);
    assert_eq!(owed(&c), Ok(Vec::new()));
    let line = format!("claims-owed = \"sh {}/owed.sh\"\n", dir.display());
    put(&dir, ".settings/project/landing.toml", &line);
    put(
        &dir,
        "owed.sh",
        "echo '[{\"key\": \"k\", \"why\": \"new\"}]'\n",
    );
    let (key, why) = ("k".to_owned(), "new".to_owned());
    assert_eq!(owed(&c), Ok(vec![Owed { key, why }]));
    for (script, why) in [("echo no", "no answer that reads"), ("exit 1", "failed: ")] {
        put(&dir, "owed.sh", script);
        let said = notice(&c, None, &owed(&c));
        let held = said.contains("could not be read") && said.contains(why);
        assert!(held, "{said}");
    }
}
