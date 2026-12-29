// What the project has wait, asked of a stand-in of its program.

use super::super::memo::Scope;
use super::{of, Parked};

// Would catch a parked task offered for a tag or a space more before its words, or another task held for a word that opens alike.
// Asserts SESSION_SET_DOWN_CHECKED.parked_unnamed.
#[test]
fn a_title_is_held_by_the_words_it_opens_with() {
    let parked = Parked::told("phase: homesteads\tthe stage waits\nphase: ways\tthose too\n");
    let parked = parked.unwrap();
    for held in [
        "phase: homesteads",
        "phase:homesteads - every household",
        "[perf] [touches: none] phase:  homesteads, parked",
    ] {
        assert_eq!(parked.why(held), Some("the stage waits"), "{held}");
    }
    assert_eq!(parked.why("phase: ways"), Some("those too"));
    for free in [
        "phase: homesteads_two",
        "phase: seat",
        "the reader of phase: homesteads",
        "[perf]",
        "",
    ] {
        assert_eq!(parked.why(free), None, "{free}");
    }
    for broken in ["phase: ways", "\twhy", "phase: ways\t "] {
        let said = Parked::told(broken).unwrap_err();
        assert!(said.contains("is not `<opening><tab><why>`"), "{said}");
    }
}

// Would catch a program started for each task of a ranking, a project that lists none held up, or a failed one that stops the pick.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn the_project_is_asked_once_a_ranking_and_one_that_fails_holds_nothing() {
    karo_os::log::quiet();
    let root = karo_os::testkit::clone_at("parked-asked");
    assert_eq!(*of(&root), Parked::default());
    let count = root.join("asked");
    let lists = |script: &str| crate::testkit::parks(&root, script);
    lists(&format!(
        "echo x >> {}; printf 'phase: ways\\tit waits\\n'",
        count.display()
    ));
    let ranking = Scope::begin();
    assert_eq!(of(&root).why("phase: ways"), Some("it waits"));
    assert_eq!(of(&root).why("phase: seat"), None);
    drop(ranking);
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "x\n");
    for (script, why) in [
        ("echo broke >&2; exit 1", "broke"),
        ("echo ways", "is not"),
        ("exit 127", "could not be started"),
    ] {
        lists(script);
        assert_eq!(*of(&root), Parked::default(), "{script}");
        let said = super::asked(&root).unwrap_err();
        assert!(said.contains("`parked`") && said.contains(why), "{said}");
    }
}
