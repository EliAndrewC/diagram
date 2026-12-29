use std::path::Path;

use serde_json::{json, Value};

use super::to_rule;
use crate::checks::{common_dir, OWED};
use karo_os::testkit::clone_at;
use karo_text::names::{LANE_DIR, LANE_LOG};

fn git(root: &Path, args: &[&str]) {
    let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let said = karo_os::tool::ask(root, "git", &[&who[..], args].concat(), "");
    assert!(said.ok(), "{}", said.err);
}

// Commits feature 500's `tasks` and points `branch` at it.
fn branch(root: &Path, branch: &str, tasks: &str) {
    let dir = root.join("specs/open/features/500-next");
    std::fs::create_dir_all(&dir).unwrap();
    karo_os::testkit::tasks::put(&dir, tasks);
    git(root, &["add", "-A"]);
    git(root, &["-c", "commit.gpgsign=false", "commit", "-qm", "c"]);
    git(root, &["branch", "-f", branch]);
}

// The triggers of `rows`, each a trigger and its row, that are the session's to rule.
fn ruled(root: &Path, rows: &[(&str, Value)]) -> Vec<String> {
    let map: serde_json::Map<String, Value> = rows
        .iter()
        .map(|(t, v)| ((*t).to_owned(), v.clone()))
        .collect();
    std::fs::write(common_dir(root).join(OWED), Value::Object(map).to_string()).unwrap();
    let got = to_rule(root, &|_| None);
    got.into_iter().map(|(t, _)| t).collect()
}

fn ask() -> Value {
    json!({"kind": "ask", "feature": "500-next"})
}

fn round() -> Value {
    json!({"kind": "round", "feature": "500-next"})
}

// The prompt named three triggers of tasks ticked up to a day before, which no ruling could change, at every prompt of 2026-12-24.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn a_trigger_is_the_session_s_only_while_a_task_it_names_is_open_on_staging() {
    let d = clone_at("to-rule-tasks");
    let rows = [
        ("round:spec-fidelity|plan:500-next#T1@3", round()),
        ("round:spec-fidelity|plan:500-next#T1-r640@3", round()),
        ("round:spec-fidelity|plan:500-next#T2@3", round()),
        ("round:spec-fidelity|plan:500-next#T2-r640@3", round()),
        ("round:spec-fidelity|plan:500-next#T1-rule@3", round()),
        ("ask:500-T1-route", ask()),
        ("ask:t1-route", ask()),
        ("ask:500-T1-T2-order", ask()),
        // about no task, and of a feature the branch does not hold
        ("ask:refs-cascade", ask()),
        ("cascade:500", json!({"kind": "cascade"})),
        ("ask:499-T1-route", ask()),
    ];
    // no branch to read: every one stands
    assert_eq!(ruled(&d, &rows).len(), rows.len());
    branch(&d, "develop", "- [ ] T1 a\n- [ ] T2 b\n");
    branch(&d, "staging", "- [x] T1 a\n- [ ] T2 b\n");
    let open = [
        "round:spec-fidelity|plan:500-next#T2@3",
        "round:spec-fidelity|plan:500-next#T2-r640@3",
        "ask:500-T1-T2-order",
        "ask:refs-cascade",
        "cascade:500",
        "ask:499-T1-route",
    ];
    assert_eq!(ruled(&d, &rows), open);
    // opened again, as an ejection does: named again, its row never having gone
    branch(&d, "staging", "- [ ] T1 a\n- [ ] T2 b\n");
    assert_eq!(ruled(&d, &rows).len(), rows.len());
}

// The hand-in ticks a task on staging, so the lane's ask about its change says nothing by that box: the tier's goes once develop holds
// the change it was stuck on, and the tripwire's stays until it is ruled, since the change gets no repair before.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn the_lane_s_own_ask_is_not_closed_by_its_task_s_tick() {
    let d = clone_at("to-rule-lane");
    let rows = [("ask:tier-500-T1-stuck", ask()), ("ask:lane-500-T1", ask())];
    // ticked on develop too, as a change ejected on its way to main can be
    branch(&d, "develop", "- [x] T1 a\n");
    branch(&d, "staging", "- [x] T1 again\n");
    // an ask made by hand has no line in the lane log
    assert_eq!(ruled(&d, &rows).len(), 2);
    let said = karo_os::tool::ask(&d, "git", &["rev-parse", "staging"], "");
    let log = common_dir(&d).join(LANE_DIR);
    std::fs::create_dir_all(&log).unwrap();
    let line =
        |stuck: &str| json!({"event": "owed", "stuck": stuck, "trigger": "ask:tier-500-T1-stuck"});
    let lines = format!("{}\n{}\n", line(said.out.trim()), line(""));
    std::fs::write(log.join(LANE_LOG), lines).unwrap();
    assert_eq!(ruled(&d, &rows).len(), 2);
    git(&d, &["branch", "-f", "develop", "staging"]);
    assert_eq!(ruled(&d, &rows), ["ask:lane-500-T1"]);
}

// The ones another rules: a builder's own reversal, and a research page's round. The session's own reversal is its to rule.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn a_trigger_another_rules_is_left_to_it() {
    let d = clone_at("to-rule-others");
    let page = |unit: &str| json!({"kind": "round", "unit": unit});
    let rows = [
        ("reversal:/a", json!({"kind": "reversal", "by": "a1"})),
        ("reversal:/b", json!({"kind": "reversal", "by": ""})),
        ("round:quote-check|q:1@3", page("quote-check|q:1")),
        ("round:modal-form|modal:a/b@3", page("modal-form|modal:a/b")),
    ];
    let mine = ["reversal:/b", "round:modal-form|modal:a/b@3"];
    assert_eq!(ruled(&d, &rows), mine);
}
