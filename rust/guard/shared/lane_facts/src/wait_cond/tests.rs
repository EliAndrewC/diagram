// Each form a condition takes, read and printed back, and what is none.

use super::{parse, Cond};

fn tasks(feature: &str, ids: &[&str]) -> Vec<String> {
    let _ = feature;
    ids.iter().map(|s| (*s).to_owned()).collect()
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_form_parses_and_anything_else_is_no_condition() {
    let on = parse("on-develop:483 T38/T39").unwrap().unwrap();
    assert_eq!(
        on,
        Cond::OnDevelop {
            feature: "483".into(),
            tasks: tasks("483", &["T38", "T39"])
        }
    );
    assert_eq!(on.to_string(), "on-develop:483 T38,T39");
    let landed = parse(" landed:477 T397, T398 ").unwrap().unwrap();
    assert_eq!(landed.to_string(), "landed:477 T397,T398");
    let r = parse("ref:develop 1f4f7bdfe5").unwrap().unwrap();
    assert_eq!(
        r,
        Cond::Ref {
            name: "develop".into(),
            commit: "1f4f7bdfe5".into()
        }
    );
    assert_eq!(r.to_string(), "ref:develop 1f4f7bdfe5");
    assert_eq!(
        parse("batch:lane-423").unwrap().unwrap().to_string(),
        "batch:lane-423"
    );
    // the standalone list's own tasks, `S<n>`, are a feature's like any
    let own = format!("on-develop:{} S3,S3a", karo_text::names::STANDALONE);
    assert_eq!(parse(&own).unwrap().unwrap().to_string(), own);
    // a date, a trigger in words and an unknown word before a colon are no condition
    for plain in [
        "2026-12-12",
        "2026-12-12T14:30",
        "once 483 T38 lands",
        "note: later",
        "",
    ] {
        assert_eq!(parse(plain), None, "{plain}");
    }
    // a form's word with the form broken is refused, naming the forms
    for broken in [
        "on-develop:T38",
        "landed:483",
        "landed:483 38",
        "ref:develop",
        "ref:develop zz12345",
        "ref:a b c",
        "batch:",
        "batch:a b",
    ] {
        let e = parse(broken).unwrap().unwrap_err();
        let named = e.contains("is no condition") && e.contains("on-develop:<feature>");
        assert!(named, "{broken}: {e}");
    }
}
