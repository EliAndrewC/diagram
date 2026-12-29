// What a filing by hand says of the research its task's own work does, and what one that is asked nothing gets.

use serde_json::{json, Value};

use super::{filed, BOXES};

fn field(words: &str, asked: bool) -> Result<(String, String), String> {
    let input = json!({"words": words, "asked": asked}).to_string();
    let said = filed(&mut input.as_bytes());
    if said.code != 0 {
        assert_eq!(said.code, 2, "{}", said.stderr);
        return Err(said.stderr);
    }
    let said: Value = serde_json::from_str(&said.stdout).unwrap();
    let of = |key: &str| said[key].as_str().unwrap().to_owned();
    Ok((of("field"), of("boxes")))
}

// Asserts RESEARCH_WAITS_ON_SWITCH.asked_at_filing.
// Catches a filing by hand that says nothing of its research, or a drawing task filed without its boxes.
#[test]
fn a_filing_by_hand_says_what_research_its_task_does() {
    for (words, field_of, boxes) in [
        ("rendering", "rendering", ""),
        ("sources", "sources", ""),
        ("sources, physical", "physical, sources", BOXES),
        ("physical", "physical", BOXES),
    ] {
        let want = Ok((field_of.to_owned(), boxes.to_owned()));
        assert_eq!(field(words, true), want);
    }
    for (words, why) in [
        ("", "say what research"),
        ("web", "RESEARCH=web is no word"),
        ("rendering sources", "stands alone"),
    ] {
        let no = field(words, true).unwrap_err();
        let whole = no.contains(why) && no.contains("RESEARCH=sources (it searches");
        assert!(whole, "{no}");
    }
    // one that is asked nothing searches nothing
    let plain = ("rendering".to_owned(), String::new());
    assert_eq!(field("", false), Ok(plain));
    let unread = filed(&mut "{}".as_bytes());
    assert_eq!(unread.code, 1);
    assert!(
        unread.stderr.contains("names no `words`"),
        "{}",
        unread.stderr
    );
}
