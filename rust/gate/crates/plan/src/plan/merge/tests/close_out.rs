// A procedure task's close-out row is kept by every merge of the record (485 T174): 485 T136's row (`"as": "procedure"`, written by
// `make procedure-close` in 3ea992d338) was lost when that commit was replayed onto `staging` (a03f5598ca holds none of its record
// change) and again after its first restore, every later 485 tick and batch held on it until a third hand restore (9567d9abed).

use serde_json::{json, Value};

use super::super::{merge_beside, Carried};

fn base() -> Value {
    json!({
        "feature": "485-x",
        "tasks": {"T01": {"section_sha256": "t1", "verdict": "CLEAR", "reviewed": "2026-12-12"}}
    })
}

// The row as `procedure/close.rs`'s `recorded` writes it: no digest, `recorded` in place of `reviewed`.
fn close_out() -> Value {
    json!({"verdict": "CLEAR", "as": "procedure", "recorded": "2026-12-16T11:20:01Z",
           "evidence": {"format": "f.md", "triage": "t.md"}})
}

fn with(task: &str, entry: Value) -> Value {
    let mut v = base();
    v["tasks"][task] = entry;
    v
}

fn merge(ours: &Value, theirs: &Value, carried: Option<&Carried>) -> Value {
    let text = |v: &Value| v.to_string();
    merge_beside(&text(&base()), &text(ours), &text(theirs), None, carried).unwrap()
}

const PLAN: &str = "# Plan\n\n## Summary\n\nthe lane.\n\n";

// RED FIRST: a carried commit that only writes the close-out row (its plan unchanged, no ref naming its task) lost it - the row is
// not the commit's own by its plan, and an entry the clone lacks was kept only where the merged plan holds its digest, which a
// close-out row has none of.
#[test]
fn a_carry_keeps_the_close_out_row_its_commit_adds() {
    let tasks: Vec<String> = Vec::new();
    let carried = Carried {
        plan: PLAN,
        base: PLAN,
        theirs: PLAN,
        tasks: &tasks,
    };
    let got = merge(&base(), &with("T136", close_out()), Some(&carried));
    assert_eq!(got["tasks"]["T136"], close_out(), "{got}");
    assert_eq!(got["tasks"]["T01"], base()["tasks"]["T01"]);
}

// RED FIRST: one side's close-out against the other's entry for the same task (a section verdict of a later day) went to the later
// `reviewed`, which a close-out row lacks - so the section's entry won and the close-out was gone. A close-out stands on either side,
// as git's driver and as a carry, and of two close-outs the later `recorded` stands.
#[test]
fn a_close_out_wins_over_the_other_side_s_entry_on_either_side() {
    let section = json!({"section_sha256": "t136", "verdict": "CLEAR", "reviewed": "2026-12-17"});
    let (closed, reviewed) = (with("T136", close_out()), with("T136", section));
    assert_eq!(
        merge(&closed, &reviewed, None)["tasks"]["T136"],
        close_out()
    );
    assert_eq!(
        merge(&reviewed, &closed, None)["tasks"]["T136"],
        close_out()
    );
    let named = vec!["T136".to_owned()];
    let carried = Carried {
        plan: PLAN,
        base: PLAN,
        theirs: PLAN,
        tasks: &named,
    };
    assert_eq!(
        merge(&closed, &reviewed, Some(&carried))["tasks"]["T136"],
        close_out()
    );
    let mut later = close_out();
    later["recorded"] = json!("2026-12-16T13:40:00Z");
    let got = merge(&with("T136", later.clone()), &closed, None);
    assert_eq!(got["tasks"]["T136"], later);
}
