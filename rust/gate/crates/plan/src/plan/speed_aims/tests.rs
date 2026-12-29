// The figures of `make speed-aims`, over a repository whose tasks and verdicts the test writes.

use super::super::rule_first::tests::{put, world};
use super::super::tests::{git, run};
use super::*;

fn aim(task: &str, passed: Option<bool>, waits: bool) -> Aim {
    let sum = format!("sum of {task}");
    Aim {
        task: task.to_owned(),
        sum,
        passed,
        waits,
        let_off: false,
    }
}

// Would catch: a speed-up awaiting its judge, or a small one owed none, counted as unjudged, the same refusal counted twice, and a second reader's word lost.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn the_figures_tell_judged_from_unjudged_and_waiting() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let mut all = vec![
        aim("S1", Some(true), false),
        aim("S2", Some(false), false),
        aim("S3", None, true),
        aim("S4", None, false),
    ];
    for line in ["", "", "1 s"] {
        add(&common, &json!({"stopped": "S1", "line": line})).unwrap();
    }
    add(&common, &json!({"stopped": "S2", "line": ""})).unwrap();
    let mut small = aim("S7", None, false);
    small.let_off = true;
    all.push(small);
    let said = count(&common, &all);
    for part in [
        "\nUNJUDGED 33% (1 of 3; 1 more landed and wait for their judge, 1 small ones owe none)",
        "\nUNSOUND not read",
        "\nSTOPPED 20% ± 17.07 (1 of 5)",
        "\nJUDGED 2\n",
    ] {
        assert!(said.contains(part), "{said}");
    }
    let door = |words: &[&str]| run(&root, words);
    let kept = door(&["speed-aims", "keep", "S1 S5", "S6"]);
    assert_eq!(kept.stdout, "speed-aims: 3 second reading(s) kept\n");
    assert!(count(&common, &all).contains("\nUNSOUND 1 of 3 passed"));
    let asked = second(&all);
    assert!(asked.contains("## S1\n\nsum of S1"));
    assert!(!asked.contains("## S2"));
    let none = door(&["speed-aims", "count"]).stdout;
    assert!(none.contains("UNJUDGED 0%"));
    assert!(none.contains("\nJUDGED 0\n"));
    assert!(door(&["speed-aims", "second"])
        .stdout
        .contains("no sum has passed yet"));
    std::fs::remove_file(common.join(KEPT)).unwrap();
    std::fs::create_dir(common.join(KEPT)).unwrap();
    assert_eq!(door(&["speed-aims", "keep", "S1", ""]).code, 2);
}

// Would catch: a finished speed-up passed over, another type or an open one counted, a verdict of either judge not found, and a small one that
// changes a process rule held to owe no judge.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn a_verdict_is_found_where_either_judge_wrote_it() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let task = |id: &str, kind: &str, verify: &str| {
        let text = format!("---\nid: {id}\ntitle: t\ntype: {kind}\n{verify}---\n\n### {id} (t)\n\n**Should take.** 3 reads\n");
        put(
            &root.join("specs/open/standalone-tasks"),
            &format!("{id}.md"),
            &text,
        );
    };
    for id in ["S1", "S2", "S3"] {
        task(id, "Speed-up", "verify: DONE. x\n");
    }
    task("S4", "Speed-up", "");
    task("S5", "Hook", "verify: DONE. x\n");
    for (id, way) in [("S6", "serves"), ("S7", "changes")] {
        let small = format!("rule: {way} A.one\nverify: DONE. x\n");
        task(id, "Speed-up", &small);
        let at = root.join(format!("{STANDALONE}/{id}.md"));
        let text = std::fs::read_to_string(&at).unwrap();
        std::fs::write(at, text + "\n**Small change.** x.\n").unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "filed"]);
    let filed = filed_since(&root, "2000-01-01");
    assert!(filed.contains("S1") && filed.contains("S5"));
    let ruled = json!({"decisions": [{"id": "Should take", "ruling": "NOT LEGITIMATE"}]});
    let row = |id: &str, verdict: &Value| {
        let row = json!({"commit": id, "sum": format!("{id}: 3 reads"), "verdict": verdict});
        put(
            &common.join("karo-hand-fixes"),
            &format!("{id}.json"),
            &row.to_string(),
        );
    };
    row("S1", &ruled);
    row("S2", &Value::Null);
    let found = aims(&root, &common, &filed);
    let told: Vec<_> = found
        .iter()
        .map(|a| (a.task.as_str(), a.passed, a.waits, a.let_off))
        .collect();
    assert_eq!(
        told,
        [
            ("S1", Some(false), false, false),
            ("S2", None, true, false),
            ("S3", None, false, false),
            ("S6", None, false, true),
            ("S7", None, false, false)
        ]
    );
    assert_eq!(found[0].sum, "3 reads");
    assert_eq!(ruling(&json!({"decisions": [{"id": "Aim 1"}]})), None);
}

// Would catch: a refusal over something else kept, the same one kept twice, and two features' T01 taken for one task.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn a_refusal_over_the_line_is_kept_once() {
    let (root, _dir) = world();
    let dir = root.join("specs/open/features/999-x");
    let note = |why: &str| note_stop(&root, &dir, "T01", None, why);
    note("its aims");
    assert!(rows(&root.join(".git")).is_empty());
    let why = format!("its line {}` is not written", should::MARK);
    note(&why);
    note(&why);
    let kept = rows(&root.join(".git"));
    assert_eq!(kept, [json!({"stopped": "F999.T01", "line": ""})]);
    assert_eq!(whole_id(Path::new(STANDALONE), "S1"), "S1");
}
