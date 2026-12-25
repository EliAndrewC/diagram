// THE SESSION'S OWN CHECK PASS, OWED, THEN ITS FILING. The lane and a hand-in leave the pass to the session, whose filing stops on it once
// it is a day old, `staging` unmoved. A tool's filing of its own commit does not stop. The write the refusal names takes the pass, and
// the filing then carries its row onto `staging`.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_review_ledger::reviews::ledger_passes::{cli, Env};

use super::{World, SPEC, STAGING};

#[test]
fn a_session_s_old_pass_stops_its_filing_until_the_row_is_written() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let w = World::new("flow-filing-owed-pass");
    let c = &w.coordinator;
    let pass = serde_json::json!({"date": "2026-11-01", "check": "escalation-check", "agent": "flow-own", "segment": 0,
        "subject": "Judge this draft", "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    put(&w.common, "check-passes.jsonl", &format!("{pass}\n"));
    let tasks = std::fs::read_to_string(c.join(SPEC).join("tasks.md")).unwrap();
    let box_added = |id: &str| {
        put(
            c,
            &format!("{SPEC}/tasks.md"),
            &format!("{tasks}- [ ] {id} filed\n"),
        );
    };
    // a tool's own commit files
    box_added("T09");
    git(c, &["commit", "-qam", "T09 filed"]);
    let said = l7r_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    // the session's own stops
    box_added("T10");
    let tip = w.tip(STAGING);
    let home = w.home().display().to_string();
    let file =
        || l7r_gate_land_filing::file_staged::file_from_home(c, &home, "T10 filed", &[], None);
    let said = file();
    assert_eq!((said.code, w.tip(STAGING)), (2, tip), "{}", said.stdout);
    assert!(said.stderr.contains("Judge this draft"), "{}", said.stderr);
    // the write it names, then the same filing
    let ledger = c.join(l7r_records::ledger::folder::DIR);
    let write = [
        "--ledger",
        &ledger.to_string_lossy(),
        "--before",
        "2026-11-02",
        "--write",
        "a note",
        "--by-hand",
    ]
    .map(str::to_owned);
    let wrote = cli(&write, &Env::in_tree(c, &home));
    assert_eq!(wrote.code, 0, "{}", wrote.stderr);
    let said = file();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let dir = l7r_records::ledger::folder::DIR;
    let filed = git(&w.root, &["grep", "Judge this draft", STAGING, "--", dir]);
    assert!(filed.contains("a note"), "{filed}");
}
