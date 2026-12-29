use super::super::{holding, read as held, set, set_as};
use super::{feature, parse, read, Cond};

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn each_condition_is_read_by_its_form_and_any_other_word_is_none() {
    assert_eq!(read("GM:449#8"), Some(Cond::Gm("449#8".to_owned())));
    assert_eq!(read("GM:Q12"), Some(Cond::Gm("Q12".to_owned())));
    assert_eq!(read("lane:r472"), Some(Cond::Lane("r472".to_owned())));
    assert_eq!(read("F417"), Some(Cond::Feature("417".to_owned())));
    assert_eq!(
        read("tools:b5cd556fc4"),
        Some(Cond::Tools("b5cd556fc4".to_owned()))
    );
    assert_eq!(read("session"), Some(Cond::Session));
    assert_eq!(read("price"), Some(Cond::Price));
    assert_eq!(read("run"), Some(Cond::Run));
    assert_eq!(read("pause"), Some(Cond::Pause));
    assert_eq!(read("filings"), Some(Cond::Filings));
    for w in [
        "GM",
        "GM:449",
        "GM:Q",
        "GM:12",
        "GM:x#1",
        "GM:449#x",
        "lane:",
        "tools:",
        "tools:develop",
        "tools:b5cd",
        "T4",
        "417",
        "Fx",
    ] {
        assert_eq!(read(w), None, "{w}");
    }
    assert_eq!(feature("384-the-slug").as_deref(), Some("384"));
    assert_eq!(feature("384x"), None);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn the_words_are_split_and_a_wrong_one_is_named_with_the_forms() {
    assert_eq!(parse("lane:r1, F417 lane:r1").unwrap(), ["lane:r1", "F417"]);
    let no = parse("F417 GM").unwrap_err();
    assert!(no.starts_with("ON=GM is no condition"), "{no}");
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_keeps_its_conditions_and_a_whole_feature_s_covers_each_of_its_tasks() {
    let dir = karo_os::tempdir::TempDir::new("hold-on-conditions");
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

// A task filed under a run list, a pause or the hold on filing is held on it alone, and offered again once it is over; one held on a
// second condition too is held on. A pause the list lifted, put back at its end, is not over meanwhile.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_filing_s_hold_ends_with_what_it_was_filed_under() {
    use super::super::{
        filings_off, filings_on, hold_filed, pause, pause_as, recorded, resume, run,
    };
    let dir = karo_os::tempdir::TempDir::new("hold-on-filing");
    let c: &std::path::Path = &dir;
    let names = || {
        let held = held(c);
        held.iter().map(|h| h.name.clone()).collect::<Vec<_>>()
    };
    let list = [("468 T9".to_owned(), None)];
    filings_on(c, "the filings wait", "u").unwrap();
    hold_filed(c, "468 T1", "u").unwrap();
    pause(c, "the GM stopped it", "u").unwrap();
    hold_filed(c, "468 T2", "u").unwrap();
    let z = resume(c).unwrap().unwrap();
    filings_off(c).unwrap();
    assert!(names().is_empty());
    // the list lifts the pause: what was filed under the pause waits for the list's end and the pause's
    run::set(c, &list, ("the list", "u"), (false, 0, 0)).unwrap();
    run::lifted(c, &z).unwrap();
    hold_filed(c, "468 T3", "u").unwrap();
    set_as(
        c,
        &["468 T4".to_owned()],
        ("two ends", "u"),
        (None, &["run".to_owned(), "F417".to_owned()]),
    )
    .unwrap();
    assert_eq!(names(), ["468 T2", "468 T3", "468 T4"]);
    run::clear(c).unwrap();
    pause_as(c, &z).unwrap();
    assert_eq!(names(), ["468 T2", "468 T4"]);
    let on: Vec<_> = recorded(c).iter().map(|h| h.on.join(" ")).collect();
    assert_eq!(on, ["filings", "pause", "run", "run F417"]);
}
