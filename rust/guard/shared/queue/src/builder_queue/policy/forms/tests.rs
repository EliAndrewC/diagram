use super::super::Form;
use super::{form, lines, read, set, FILE};

#[test]
fn a_form_is_read_and_any_other_word_refused() {
    assert_eq!(form("first"), Ok(Form::First));
    assert_eq!(form("all"), Ok(Form::All));
    assert_eq!(form("share"), Ok(Form::Share));
    assert_eq!(form("floor 2"), Ok(Form::Floor(2)));
    assert!(form("floor 0").unwrap_err().contains("1 or more"));
    assert!(form("bogus").unwrap_err().contains("is no form"));
}

#[test]
fn a_feature_s_form_is_set_replaced_and_taken_away_and_a_bad_line_hides_no_other() {
    let dir = l7r_base::tempdir::TempDir::new("feature-forms");
    let c: &std::path::Path = &dir;
    assert_eq!(read(c), (std::collections::BTreeMap::new(), String::new()));
    assert!(set(
        c,
        "491",
        Some(("first", "the GM 2026-12-16:\n  \"faster\""))
    )
    .unwrap());
    assert!(set(c, "500", Some(("floor 2", "the GM"))).unwrap());
    assert_eq!(lines(c)[0], "491 first note=the GM 2026-12-16: \"faster\"");
    assert!(set(c, "491", Some(("all", "the GM"))).unwrap());
    let (forms, why) = read(c);
    assert_eq!((forms["491"], forms["500"]), (Form::All, Form::Floor(2)));
    assert!(why.is_empty());
    let text = std::fs::read_to_string(c.join(FILE)).unwrap();
    std::fs::write(c.join(FILE), text + "7 first\nx first note=w\n8 y note=w\n").unwrap();
    let (forms, why) = read(c);
    assert_eq!((forms.len(), why.lines().count()), (2, 3), "{why}");
    assert!(why.contains("it carries no note=") && why.contains("`x` is no feature's number"));
    assert!(set(c, "491", None).unwrap() && !set(c, "491", None).unwrap());
    assert!(set(&c.join("none"), "1", None).is_err());
}
