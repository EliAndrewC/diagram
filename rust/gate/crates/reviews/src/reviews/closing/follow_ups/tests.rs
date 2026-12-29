// Which open standalone task holds a check, and the task the closing writes.

use super::super::super::tests::{dir, put, sh};
use super::{
    checks_filed, file, held, next_standalone, of_reason, or_held, Item, Kind, CLAIMS_OWED,
};

const OWED: &str =
    "385-x owes its implementation check (feature 378): 0018: cite it in a claim: so";

fn task(id: &str, more: &str, text: &str) -> String {
    format!("---\nid: {id}\ntitle: t\ntype: Research\n{more}---\n\n{text}\n")
}

// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn an_implementation_check_is_a_follow_up_and_no_other_reason_is() {
    let item = of_reason(OWED).unwrap();
    assert_eq!(item.key, "F385 question 0018");
    assert_eq!(item.said, "cite it in a claim: so");
    // with the way out added it is the same follow-up
    let said = or_held(OWED, &item);
    assert!(said.ends_with("; or leave it to a standalone task: make impl-check F=385 FILE=1"));
    assert_eq!(of_reason(&said), Some(item));
    for other in [
        "385-x has no report.md",
        "385-x owes its implementation check (feature 378): no question",
        "385-x owes its implementation check (feature 378): 18: x",
        "385-x owes its implementation check (feature 378): abcd: x",
    ] {
        assert_eq!(of_reason(other), None, "{other}");
    }
}

// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn an_open_standalone_task_alone_holds_what_its_lines_name() {
    let d = dir("follow-ups-held");
    let home = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let holds = "- Holds: `F385 question 0018` - x\n- Holds: `a.rs::f#the wall - 4 ft` - y\nHolds: `no line of its own`";
    put(&d, &home("S1"), &task("S1", "", holds));
    put(
        &d,
        &home("S2"),
        &task("S2", "", "- Holds: `F385 question 0018` - again"),
    );
    put(
        &d,
        &home("S3"),
        &task("S3", "verify: DONE. it\n", "- Holds: `ticked` - x"),
    );
    put(&d, &home("S4"), "no header, - Holds: `malformed`");
    let closed = "specs/closed/standalone-tasks/S5.md";
    put(&d, closed, &task("S5", "", "- Holds: `closed` - x"));
    let found = held(&d).unwrap();
    let found: Vec<(&str, &str)> = found.iter().map(|(k, v)| (&**k, &**v)).collect();
    let both = [
        ("F385 question 0018", "S1"),
        ("a.rs::f#the wall - 4 ft", "S1"),
    ];
    assert_eq!(found, both);
}

// The task is written whole, under the next id, in the index of git, and then holds what it was filed for.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
// Asserts TASK_ID_FROM_ONE_WRITER.id_past_every_branch.
// Asserts TASK_ID_FROM_ONE_WRITER.reserved_before_written.
#[test]
fn the_task_filed_holds_its_items_and_its_id_is_given_once() {
    let r = dir("follow-ups-file");
    sh(&r, "git init -q");
    put(
        &r,
        "specs/open/standalone-tasks/S7.md",
        &task("S7", "", "x"),
    );
    let items = [of_reason(OWED).unwrap()];
    let said = checks_filed(&r, "385-x", &items).unwrap();
    assert!(said.starts_with("S8 filed: it holds the implementation check of 1 question(s)"));
    let at = "specs/open/standalone-tasks/S8.md";
    let text = std::fs::read_to_string(r.join(at)).unwrap();
    // documentation, which runs while research is off
    for line in [
        "\ntype: Rule text\n",
        "\nkind: docs/tooling\n",
        "\nresearch: rendering\n",
        "\n- Holds: `F385 question 0018` - cite it in a claim: so\n",
    ] {
        assert!(text.contains(line), "{line}: {text}");
    }
    assert_eq!(held(&r).unwrap()["F385 question 0018"], "S8");
    sh(&r, &format!("git ls-files --error-unmatch {at}"));
    // an id handed out is not given again though its file is gone
    std::fs::remove_file(r.join(at)).unwrap();
    assert_eq!(
        next_standalone(&r, &r.join("specs/open/standalone-tasks")),
        "S9"
    );
    // nor is one that went into a feature, whose id the task map alone holds
    put(&r, "specs/task-map.tsv", "S11\t489 T7\t2026-12-25\n");
    let home = r.join("specs/open/standalone-tasks");
    assert_eq!(next_standalone(&r, &home), "S12");
    // a late note's lettered id holds its number too
    let late = "---\nid: S14a\ntitle: t\ntype: Lane\n---\n";
    put(&r, "specs/open/standalone-tasks/S14a.md", late);
    assert_eq!(next_standalone(&r, &home), "S15");
    let one = Item {
        key: "k".to_owned(),
        said: "over\n two lines".to_owned(),
    };
    let id = file(&r, Kind::Research, "t", "why", &[one]).unwrap();
    let text = std::fs::read_to_string(r.join(format!("specs/open/standalone-tasks/{id}.md")));
    let text = text.unwrap();
    let fields = "\ntype: Research\nkind: docs/map\nresearch: sources\n";
    assert!(text.contains(fields), "{text}");
    let end = "\nwhy\n\n- Holds: `k` - over two lines\n";
    assert!(text.ends_with(end), "{text}");
}

// A folder that is a file refuses the filing, saying where.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn a_task_that_cannot_be_written_is_an_error() {
    let r = dir("follow-ups-refused");
    put(&r, "specs/open/standalone-tasks", "a file\n");
    let items = [of_reason(OWED).unwrap()];
    assert!(checks_filed(&r, "385-x", &items).is_err());
}

// A claims round is filed for the session and held from every builder, apart from what a builder can write; each is filed alone where
// there is only the one. Would catch S1626's case: a builder handed a task of which it may do nothing.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn a_claims_round_is_the_session_s_task_and_is_held_from_the_builders() {
    use karo_lane::pool_hold::{holding, path, read};
    let r = dir("follow-ups-session");
    sh(&r, "git init -q");
    let common = karo_text::layout::common_dir(&r).unwrap();
    let round = Item {
        key: "F385 question 0061".to_owned(),
        said: format!("2 {CLAIMS_OWED} - `make claims-owed` names them"),
    };
    let both = [round.clone(), of_reason(OWED).unwrap()];
    let said = checks_filed(&r, "385-x", &both).unwrap();
    assert_eq!(said, "S1 filed: it holds the implementation check of 1 question(s) that 385-x closes without; S2 filed for the session, held from the builders: it holds the claims round on 1 question(s) that 385-x closes without");
    let found = held(&r).unwrap();
    assert_eq!(found["F385 question 0018"], "S1");
    assert_eq!(found["F385 question 0061"], "S2");
    let holds = read(&common);
    assert!(holding(&holds, "standalone S1").is_none());
    assert_eq!(holding(&holds, "standalone S2").unwrap().on, ["session"]);
    let alone = checks_filed(&r, "386-y", std::slice::from_ref(&round)).unwrap();
    assert!(alone.starts_with("S3 filed for the session"), "{alone}");
    // a hold that cannot be written says the command that holds the task
    std::fs::remove_file(path(&common)).unwrap();
    std::fs::create_dir(path(&common)).unwrap();
    let why = checks_filed(&r, "387-z", &[round]).unwrap_err();
    let way = "make pool-hold TASKS=\"standalone S4\" ON=session";
    assert!(why.contains(way), "{why}");
}
