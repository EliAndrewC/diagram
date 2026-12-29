// A triage's reply refused line by line, and its rows recorded.

use serde_json::{json, Map, Value};

use super::{read_reply, record_triage, refused, stamp};

fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

// A claim's heading may hold ` - ` itself: the reply's key is read whole, by the triage's own units, and a key that is none of them
// is still refused.
#[test]
fn a_reply_names_a_claim_whose_heading_holds_a_dash() {
    let key = "docs/loop.md::Run the WHOLE file - not a `-k` subset#RUNS_WHOLE";
    let units = serde_json::json!({ key: {"pages": "p"} });
    let units = units.as_object().unwrap();
    for shown in [key.to_owned(), format!("`{key}`")] {
        let reply = format!("TOUCHES {shown} - its rule - reworded\n");
        assert_eq!(super::refused(&reply, units), None);
        let (_, msgs) =
            super::record_triage(&Default::default(), units, &reply, "2026-12-24", &[], &[]);
        assert_eq!(msgs, [format!("touched: {key} - its rule - reworded")]);
    }
    let stray = super::refused("TOUCHES docs/loop.md::Run - other - words\n", units).unwrap();
    assert!(stray.contains("`docs/loop.md::Run` is not a claim of this triage"));
}

// Would catch a line passed over, which would clear the claim it names with no one told.
#[test]
fn a_reply_with_a_line_that_does_not_read_is_refused_whole() {
    let units = obj(&json!({"a::b#C": {}}));
    assert_eq!(refused("NONE\n\n", &units), None);
    let said = refused("- TOUCHES a::b#C - why\nTOUCHES a::b#C - why\nNONE", &units).unwrap();
    assert!(said.contains("line 1: `- TOUCHES a::b#C - why` is not in the form"));
    assert!(said.contains("`NONE` stands beside TOUCHES lines"));
}

#[test]
fn a_named_claim_is_owed_a_check_and_the_rest_are_cleared() {
    let units = obj(&json!({
        "k#1": {"cited": "r2", "pages": {"P": 1}, "code": "c2", "reads": "v"},
        "k#2": {"cited": "r2", "pages": {}, "reads": ""},
        "k#3": {"cited": "r2", "pages": {}},
        "k#4": {"cited": "r2", "pages": {}},
    }));
    let was = json!({"triage": "touched", "reads": "old", "build": {"commit": "x"}});
    let index = obj(&json!({"k#1": was, "k#2": was, "k#3": was}));
    let mixed = "{\"commit\": \"c1\", \"dirty\": {\"rust/gate/x.rs\": \"b7\"}}";
    let record = |build| {
        karo_gate_core::build::with(build, false, || {
            record_triage(
                &index,
                &units,
                "TOUCHES k#3 - its rule",
                "2026-12-28",
                &["k#4".to_owned()],
                &["cited", "pages", "code"],
            )
        })
    };
    let (rows, msgs) = record(None);
    assert_eq!(
        rows["k#1"],
        json!({"reads": "v", "cited": "r2", "pages": {"P": 1}, "triaged": "2026-12-28", "code": "c2"})
    );
    assert!(rows["k#2"].get("reads").is_none());
    assert_eq!(
        (&rows["k#3"]["triage"], &rows["k#4"]["triage"]),
        (&json!("touched"), &json!("touched"))
    );
    assert_eq!(msgs.len(), 2);
    assert_eq!(record(Some(mixed)).0["k#1"]["build"]["commit"], "c1");
    let mut row = obj(&json!({"reads": "old"}));
    stamp(&mut row, None);
    assert_eq!(row["reads"], "old");
}

#[test]
fn an_empty_reply_is_said() {
    let root = karo_gate_core::checks::scratch("claims-triage-empty");
    std::fs::write(root.join("r.md"), " \n").unwrap();
    let path = root.join("r.md").to_string_lossy().into_owned();
    let mut warned = String::new();
    assert_eq!(
        read_reply(&root, &path, "cmd", "again", &mut warned).unwrap(),
        " \n"
    );
    assert!(warned.starts_with("cmd: refused - no reply text in "));
}
