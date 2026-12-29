// A SMALL SPEED-UP THROUGH THE FLOW, WITH THE SUM OF WHAT ITS WORK SHOULD TAKE: its hand-in is refused without the line and the refusal
// counted. Once it is on `develop`, one that changes a process rule has its sum kept for the judge of what landed unreviewed, whose refusal is
// filed as the task that goes on; one that changes none is kept for nobody.

use karo_gate_core::ci::fixtures::put;
use karo_gate_process_checks::checks::process_idents::looks::asking;
use karo_gate_process_checks::checks::process_idents::looks::take::World as Looks;

use super::standalone::{filed, files, hand_in_as, CLOSED, OPEN, OWN};
use super::{handed, World, STAGING};

// Would catch: a small speed-up handed in with no sum, its refusal not counted, the same one counted twice, its landed sum given to no judge,
// a sum the judge refused left with no task, and a change of no rule sent to a judge.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_small_speed_up_is_handed_in_with_its_sum_and_judged_once_landed_where_it_changes_a_rule() {
    landed("flow-speed-sum", "changes");
    landed("flow-speed-sum-none", "serves");
}

// A small speed-up whose field names a rule by `way`, through the hand-in, the landing and the look after it.
fn landed(world: &str, way: &str) {
    let w = World::new(world);
    let was = filed(&w);
    let looks = Looks {
        tree: &w.coordinator,
        common: &w.common,
        now: karo_os::iso::epoch("2026-12-01T04:00:00Z"),
        before: None,
        run: &|target| Some(target.to_owned()),
        file: &|_| Ok(()),
    };
    asking::step(&looks).unwrap();
    let own = OWN.replace("type: Lane", "type: Speed-up");
    let own = own.replace("kind:", &format!("rule: {way} A.one\nkind:"));
    let six = "### S2 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **q**\n   - **Answer**: changes A.one\n7. **q**\n   - **Answer**: none on record: `make rule-history`\n";
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` shows the cause gone.";
    let section = |line: &str| {
        let text = format!(
            "{own}\n### S2 (it)\n\n**Small change.** Fewer starts.\n\n{aims}\n\n{line}\n\n{six}"
        );
        put(&w.tree, OPEN, &text);
    };
    put(&w.tree, "scripts/x.mk", "# the word\n");
    let done = || hand_in_as(&w, "S2: fewer starts\n\nDecisions: none");
    let stops = || {
        let kept = std::fs::read_to_string(w.common.join("karo-speed-aims.jsonl"));
        kept.unwrap_or_default().lines().count()
    };
    section("");
    for _ in 0..2 {
        let said = done();
        assert!(
            said.stderr.contains("`**Should take.**` is not written"),
            "{}",
            said.stderr
        );
        assert_eq!(stops(), 1);
    }
    section("**Should take.** about 1 s; 2 times above");
    assert!(done().stderr.contains("holds no sum"));
    assert_eq!(stops(), 2);
    assert_eq!(w.tip(STAGING), was);
    let sum = "3 git starts at 15 ms, 0.045 processor seconds; 2 times above";
    section(&format!("**Should take.** {sum}"));
    handed(&done());
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
    assert_eq!(stops(), 2);

    assert!(w.promote());
    asking::step(&looks).unwrap();
    let kept = karo_gate_plan::plan::hand_fix::all(&w.common);
    if way == "serves" {
        assert!(kept.is_empty());
        return;
    }
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["sum"], format!("S2: {sum}"));
    let mut row = kept[0].clone();
    row["sum_verdict"] = serde_json::json!({"verdict": "BLOCKED", "decisions": [{"id": "Should take", "summary": "the sum", "ruling": "NOT LEGITIMATE", "why": "it is what the work takes today"}]});
    let commit = row["commit"].as_str().unwrap();
    put(
        &w.common,
        &format!("karo-hand-fixes/{commit}.json"),
        &row.to_string(),
    );
    asking::step(&looks).unwrap();
    let filed = karo_lane_facts::watch_filing::waiting(&w.common);
    assert_eq!(filed.len(), 1);
    assert!(filed[0].title.starts_with("S2's speed-up goes on"));
}
