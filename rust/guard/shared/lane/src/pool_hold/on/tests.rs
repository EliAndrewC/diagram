use super::super::{holding, read as held, set, set_as};
use super::{feature, parse, read, Cond};

#[test]
fn each_condition_is_read_by_its_form_and_any_other_word_is_none() {
    assert_eq!(read("GM:449#8"), Some(Cond::Gm("449".to_owned(), 8)));
    assert_eq!(read("lane:r472"), Some(Cond::Lane("r472".to_owned())));
    assert_eq!(read("F417"), Some(Cond::Feature("417".to_owned())));
    assert_eq!(read("session"), Some(Cond::Session));
    for w in [
        "GM", "GM:449", "GM:x#1", "GM:449#x", "lane:", "T4", "417", "Fx",
    ] {
        assert_eq!(read(w), None, "{w}");
    }
    assert_eq!(feature("384-the-slug").as_deref(), Some("384"));
    assert_eq!(feature("384x"), None);
}

#[test]
fn the_words_are_split_and_a_wrong_one_is_named_with_the_forms() {
    assert_eq!(parse("lane:r1, F417 lane:r1").unwrap(), ["lane:r1", "F417"]);
    let no = parse("F417 GM").unwrap_err();
    assert!(no.starts_with("ON=GM is no condition"), "{no}");
}

#[test]
fn a_hold_keeps_its_conditions_and_a_whole_feature_s_covers_each_of_its_tasks() {
    let dir = l7r_base::tempdir::TempDir::new("hold-on-conditions");
    let c: &std::path::Path = &dir;
    let on = ["F417".to_owned()];
    set_as(
        c,
        &["384".to_owned()],
        ("the claims work", "u"),
        (None, &on),
    )
    .unwrap();
    // a later hold keeps the first one's conditions
    set(c, &["468 T1".to_owned()], "the GM's go", "u").unwrap();
    let all = held(c);
    let h = holding(&all, "384 T9").unwrap();
    assert_eq!((h.name.as_str(), h.on.as_slice()), ("384", &on[..]));
    assert_eq!(
        h.said("held for the GM's go", ""),
        "held on F417, make pool-hold (the claims work; it lifts itself then, make pool-hold CLEAR=1)"
    );
    assert_eq!(holding(&all, "468 T1").unwrap().on, Vec::<String>::new());
    assert!(holding(&all, "468 T2").is_none() && holding(&all, "38 T1").is_none());
    let mut own = h.clone();
    own.on = vec!["session".to_owned()];
    assert!(own.said("", "").contains("the session's to lift"));
}
