// What a turn the GM did not start shows them: the marked messages alone, whole, and every doubt shown.

use std::time::Duration;

use super::{decision, display, gm_wrote, is_quiet, marked, quiet};
use l7r_base::tempdir::TempDir;

// Would catch a mark not read in bold, one read inside a sentence, or the mark left before the words.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_mark_opens_a_message_and_is_taken_off() {
    for (text, rest) in [
        ("CHANGED: it is in.", Some("it is in.")),
        ("\n**FAULT:** the lane stopped", Some("the lane stopped")),
        ("**ANSWER: yes.** It was", Some("**yes.** It was")),
        ("QUESTION: Q7", Some("Q7")),
        ("The save CHANGED: no", None),
        ("Changed: a", None),
        ("", None),
    ] {
        assert_eq!(marked(text).as_deref(), rest, "{text}");
    }
}

// Would catch a routine line shown, a marked message cut to its first line, or a held one whose later lines come through.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_quiet_turn_shows_its_marked_messages_whole() {
    let d = TempDir::new("shown-quiet");
    quiet(&d, "s");
    assert_eq!(
        display(&d, "s", ("a", 0), "Filed as S1.\n").as_deref(),
        Some("")
    );
    assert_eq!(display(&d, "s", ("a", 1), "More.").as_deref(), Some(""));
    assert_eq!(
        display(&d, "s", ("b", 0), "CHANGED: in.\n").as_deref(),
        Some("in.\n")
    );
    assert_eq!(display(&d, "s", ("b", 1), "More."), None);
    quiet(&d, "s");
    let long = "x".repeat(300);
    assert_eq!(display(&d, "s", ("c", 0), &long).as_deref(), Some(""));
    assert_eq!(gm_wrote(&d), ["Filed as S1.".to_owned(), "x".repeat(70)]);
    // the GM has the turn now, and what was listed is not listed again
    assert_eq!(display(&d, "s", ("d", 0), "Filed."), None);
    assert!(gm_wrote(&d).is_empty());
}

// Would catch a text withheld where nothing says that the turn is a quiet one, or where its decision is lost.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn every_doubt_shows_the_text() {
    let d = TempDir::new("shown-doubt");
    assert_eq!(display(&d, "s", ("a", 0), "Filed."), None);
    quiet(&d, "s");
    assert!(is_quiet(&d, "s") && !is_quiet(&d, "t"));
    assert_eq!(display(&d, "t", ("a", 0), "Filed."), None);
    assert_eq!(display(&d, "s", ("", 0), "Filed."), None);
    quiet(&d, "");
    assert!(!is_quiet(&d, ""));
    assert_eq!(decision(&d.join("none"), Duration::from_millis(15)), None);
    // a decision that cannot be written
    quiet(&d, "s");
    std::fs::create_dir_all(d.join("gm-shown/m-a/x")).unwrap();
    assert_eq!(display(&d, "s", ("a", 0), "Filed."), None);
}
