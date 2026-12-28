// The section on tasks read by both models.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::section;

// A decision that blocks on `id`.
fn on(id: &str, more: bool) -> Value {
    json!({"id": id, "ruling": "NOT LEGITIMATE", "asks_more": more})
}

// One that blocks for the attempts `left` out.
fn left(left: &[(&str, bool)]) -> Value {
    let all: Vec<Value> = left
        .iter()
        .map(|(a, more)| json!({"attempt": a, "asks_more": more}))
        .collect();
    json!({"id": "Attempts", "ruling": "NOT LEGITIMATE", "left_out": all})
}

fn verdict(by: &str, sha: &str, decisions: &[Value]) -> Value {
    json!({"by": by, "answers_sha256": sha, "decisions": decisions})
}

fn told(all: &[(&str, Vec<Value>, Value)]) -> String {
    let rounds: BTreeMap<String, Vec<Value>> = all
        .iter()
        .map(|(t, rows, _)| ((*t).to_owned(), rows.clone()))
        .collect();
    let seconds = all
        .iter()
        .map(|(t, _, s)| ((*t).to_owned(), s.clone()))
        .collect();
    section(&rounds, &seconds)
}

// Would catch a block that Sonnet let by left out, or hidden by its later round, which was told of it; one that asks for words alone put in
// the share; a point missed under a block for another reason told as seen; a false alarm unnamed; and two verdicts on different answers,
// or a plan reviewer's, told as a pair.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn the_two_verdicts_on_one_rule_are_laid_side_by_side() {
    let sonnet = |d: &[Value]| verdict("rule-check", "a", d);
    let opus = |d: &[Value]| verdict("", "a", d);
    let kept = json!({"id": "No rule", "class": "within", "asks_more": true});
    let block = [on("Reasons", true)];
    let got = told(&[
        ("S5", vec![sonnet(&[]), sonnet(&block)], opus(&block)),
        ("S10", vec![sonnet(&[])], opus(&[left(&[("S1", false)])])),
        (
            "S15",
            vec![sonnet(&[left(&[("529 T04 (possible)", true)])])],
            opus(&[left(&[("F529.T04", true), ("2026-12-01", false)])]),
        ),
        ("S20", vec![sonnet(&block)], opus(&[kept])),
        ("S25", vec![verdict("rule-check", "b", &[])], opus(&block)),
        (
            "S30",
            vec![verdict("spec-fidelity", "a", &[])],
            opus(&block),
        ),
        ("S35", vec![sonnet(&block)], opus(&block)),
        ("S40", vec![sonnet(&[])], opus(&[])),
    ]);
    for want in [
        "\n6 tasks were read by both",
        "Opus blocked: 4, of which 3 asked more of the work\n",
        "of those 3, Sonnet cleared: 1, 33.3% (its line: 10%): S5 (Reasons, asks more)\n",
        "words alone: S10 (Attempts: S1)\n",
        "did not name: S15 (Attempts: 2026-12-01)\n",
        "Opus cleared: 1: S20\n",
        "that Opus read: S25, S30\n",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
}

// Would catch a share of nothing told as 0%, which reads as Sonnet having missed none.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn no_block_to_miss_gives_no_share() {
    let got = told(&[]);
    let want = "Sonnet cleared: 0, no share yet (its line: 10%): none\n";
    assert!(got.contains(want), "{got}");
}
