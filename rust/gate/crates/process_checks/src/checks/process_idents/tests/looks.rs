// A look's commit put through this check, as promotion puts it: the lists its records move written again first, as the filing onto `staging`
// writes them (`land_filing`'s `process_refs.rs`).

use std::path::Path;

use serde_json::{json, Value};

use super::super::looks::take::{take, World};
use super::super::{refresh_since, DIR};
use super::layouts::{new_ident, new_json};
use super::{refused, run};
use crate::checks::tests::{git, put, repo};

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";
// 2026-12-01T00:00:00Z, and an hour.
const T0: f64 = 1_796_083_200.0;
const HOUR: f64 = 3_600.0;

// `NEW_RULE`, whose card names the rules `one` and `two`, with a `looks` trigger for each of `rules`, all of one figure.
fn decision(root: &Path, rules: &[&str]) {
    new_ident(root, "NEW_RULE");
    let card = "the rule's summary\n\n- `one`: a rule.\n- `two`: another.\n";
    put(root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), card);
    let mut v: Value = serde_json::from_str(&new_json()).unwrap();
    let by_hand = json!({"by_hand": "the session"});
    for (n, rule) in rules.iter().enumerate() {
        let works = json!({"target": "uses", "figure": "N ([0-9]+)", "above": 1});
        let figures = json!({"works": works, "unbroken": by_hand, "used": by_hand});
        let t = json!({"kind": "looks", "task": format!("S{n}"), "rule": rule, "figures": figures});
        v["triggers"].as_array_mut().unwrap().push(t);
    }
    put(root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
}

// The looks due `hours` after the start, their commit let onto `staging` only where the check passes it.
fn looked(root: &Path, hours: f64) -> Result<String, String> {
    let file = |sha: &str| {
        git(root, &["checkout", "-q", "--detach", sha]);
        refresh_since(root, STAGING)?;
        let said = run(root, &[]);
        if said.code != 0 {
            return Err(said.stderr);
        }
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "--allow-empty", "-m", "lists"]);
        git(root, &["update-ref", STAGING, "HEAD"]);
        Ok(())
    };
    take(&World {
        tree: root,
        common: &root.join(".git"),
        now: T0 + hours * HOUR,
        before: None,
        run: &|_| Some("N 5".to_owned()),
        file: &file,
    })
}

// Would catch a record the tree's own check refuses, so that no look is ever filed, and one written so that the next run does not know it
// and takes the look again (S2019: every look of 2026-12-26 was refused so).
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_look_s_commit_passes_the_check_and_is_known_again() {
    let root = repo("pi-looks");
    decision(&root, &["one", "two"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the change"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    let lane = karo_text::names::lane_dir(&root.join(".git"));
    std::fs::create_dir_all(&lane).unwrap();
    let line = json!({"utc": "2026-12-01T00:00:00Z", "event": "promoted", "develop": tip.trim()});
    let log = lane.join(karo_text::names::LANE_LOG);
    std::fs::write(log, format!("{line}\n")).unwrap();
    let first = looked(&root, 3.0).unwrap();
    assert!(first.contains("2 look(s) taken"), "{first}");
    let text = git(
        &root,
        &[
            "show",
            &format!("{STAGING}:{DIR}/NEW_RULE/measurements/looks.jsonl"),
        ],
    );
    let rows: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        (&rows[0]["rule"], &rows[1]["rule"]),
        (&json!("one"), &json!("two"))
    );
    assert_eq!(rows[0]["figures"]["works"]["beside"], json!(["S1 (two)"]));
    let again = looked(&root, 4.0).unwrap();
    assert!(again.contains("0 look(s) taken, 2 not due"), "{again}");
    assert!(looked(&root, 72.0).unwrap().contains("S0 look 2"));
}

// Would catch a trigger whose rule was renamed or taken off the card let through, as S1572's was: its look would then be refused.
// Asserts DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed.
#[test]
fn a_trigger_that_serves_no_rule_of_its_card_is_refused() {
    let root = repo("pi-looks-rule");
    decision(&root, &["one", "gone"]);
    refused(
        &run(&root, &[]),
        "NEW_RULE's trigger 3 (looks) names `gone`, no rule of NEW_RULE - its rules are one, two; name the one that holds it now",
    );
    decision(&root, &["one"]);
    assert_eq!(run(&root, &[]).code, 0);
}
