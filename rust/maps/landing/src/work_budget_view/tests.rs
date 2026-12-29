// The work budget's standing: the record's summary, what moved between the two newest runs, and a record that cannot be read.

use karo_gate_core::ci::fixtures::{put, scratch};
use serde_json::json;

use super::lines;

#[test]
fn the_view_summarizes_the_record_and_what_moved() {
    let dir = scratch("todo-view");
    assert_eq!(lines(&dir).unwrap().len(), 1);
    put(
        &dir,
        "docs/generated/work-budget.md",
        "# Work budget\n\n| stage | ops @40 | exponent | budget @40 | ops @40 | status |\n|---|---|---|---|---|---|\n| **the whole roll** | 1 | 1.1 | 9 | 2,000 | WITHIN |\n| streets | - | - | - | 5 | WITHIN |\n| walls | - | - | - | - | OVER |\n| wells | 1 | 1 | 1 | 3 | WITHIN |\n",
    );
    assert_eq!(
        lines(&dir).unwrap(),
        [
            "work budget (docs/generated/work-budget.md): the whole roll 2,000 counted operations @40, exponent 1.1, budget 9, WITHIN",
            "  WITHIN (2): streets (5), wells (3)",
            "  OVER (1): walls",
            "  moved since the previous run (@40): none",
        ]
    );
    let run40 = |stages: serde_json::Value| json!({"summary": {"stages": stages}}).to_string();
    put(
        &dir,
        ".tooling/logs/work-budget/1.json",
        &run40(
            json!({"a": {"per": {"40": {"ops": 1500.5}}}, "b": {"per": {"40": {"ops": 7}}}, "roll": {"per": {"40": {"ops": 1}}}}),
        ),
    );
    // one run moves nothing
    assert!(lines(&dir).unwrap().last().unwrap().ends_with("none"));
    put(
        &dir,
        ".tooling/logs/work-budget/2.json",
        &run40(
            json!({"c": {"per": {"40": {"ops": -2_500_000}}}, "b": {"per": {"40": {"ops": 7.0}}}, "roll": {"per": {"40": {"ops": 2}}}, "d": {"per": {}}, "e": {"per": {"40": {"ops": true}}}}),
        ),
    );
    assert_eq!(
        lines(&dir).unwrap().last().unwrap(),
        "  moved since the previous run (@40): c 0 -> -2,500,000; e 0 -> 1; a 1,500 -> 0"
    );
    put(
        &dir,
        "docs/generated/work-budget.md",
        "| stage | x |\n| **the whole roll** | 1 |\n",
    );
    assert_eq!(lines(&dir).unwrap()[0], "work budget (docs/generated/work-budget.md): the whole roll - counted operations @40, exponent -, budget -, -");
    for bad in [
        json!([]).to_string(),
        json!({"summary": [1]}).to_string(),
        json!({"summary": {"stages": [1]}}).to_string(),
        run40(json!({"a": 1})),
        run40(json!({"a": {"per": [1]}})),
        run40(json!({"a": {"per": {"40": {"x": 1}}}})),
        run40(json!({"a": {"per": {"40": {"ops": "many"}}}})),
        "not json".to_owned(),
    ] {
        put(&dir, ".tooling/logs/work-budget/3.json", &bad);
        assert!(lines(&dir).is_err(), "{bad}");
    }
    put(
        &dir,
        ".tooling/logs/work-budget/3.json",
        &json!({"summary": {}}).to_string(),
    );
    assert!(lines(&dir)
        .unwrap()
        .last()
        .unwrap()
        .ends_with("c -2,500,000 -> 0; b 7 -> 0; e 1 -> 0"));
    std::fs::write(dir.join(".tooling/logs/work-budget/3.json"), b"\xff").unwrap();
    assert!(lines(&dir).is_err());
    std::fs::remove_file(dir.join(".tooling/logs/work-budget/3.json")).unwrap();
    std::fs::create_dir_all(dir.join(".tooling/logs/work-budget/3.json")).unwrap();
    assert!(lines(&dir).is_err());
    std::fs::write(dir.join("docs/generated/work-budget.md"), b"\xff").unwrap();
    assert!(lines(&dir).is_err());
}
