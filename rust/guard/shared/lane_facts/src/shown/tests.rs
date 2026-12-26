// What a turn the GM did not start shows them: the marked messages alone, whole, and every doubt shown.

use std::time::Duration;

use super::{
    decision, display, gm_wrote, is_quiet, marked, quiet, verdict, verdict_within, VERDICT_CUT,
};
use l7r_os::tempdir::TempDir;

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
    quiet(&d, "s", false);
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
    quiet(&d, "s", false);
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
    quiet(&d, "s", false);
    assert!(is_quiet(&d, "s") && !is_quiet(&d, "t"));
    assert_eq!(display(&d, "t", ("a", 0), "Filed."), None);
    assert_eq!(display(&d, "s", ("", 0), "Filed."), None);
    quiet(&d, "", false);
    assert!(!is_quiet(&d, ""));
    assert_eq!(decision(&d.join("none"), Duration::from_millis(15)), None);
    // a decision that cannot be written
    quiet(&d, "s", false);
    std::fs::create_dir_all(d.join("gm-shown/m-a/x")).unwrap();
    assert_eq!(display(&d, "s", ("a", 0), "Filed."), None);
}

// Would catch a wake's verdict held back, a second one shown, the lines under it shown or lost unsaid, and one shown where no hook woke the
// session.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_wake_shows_one_verdict() {
    let d = TempDir::new("shown-verdict");
    quiet(&d, "s", true);
    let not = "NOT NEEDED: a job does it.";
    assert_eq!(
        display(
            &d,
            "s",
            ("a", 0),
            &format!("**NOT NEEDED:** a job does it.\n")
        )
        .as_deref(),
        Some(&*format!("{not}\n"))
    );
    assert_eq!(
        display(&d, "s", ("a", 1), "And S1 is filed.").as_deref(),
        Some("")
    );
    assert_eq!(display(&d, "s", ("a", 2), "\n").as_deref(), Some(""));
    assert_eq!(display(&d, "s", ("b", 0), not).as_deref(), Some(""));
    assert_eq!(gm_wrote(&d), ["And S1 is filed.", not]);
    // the verdict a wake never gave is not the next turn's to give
    quiet(&d, "s", true);
    quiet(&d, "s", false);
    assert_eq!(display(&d, "s", ("c", 0), not).as_deref(), Some(""));
}

// Would catch a verdict longer than its line, or one read inside a sentence.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_verdict_is_one_short_line() {
    let long = format!("NEEDED: {}\nmore", "x".repeat(200));
    assert_eq!(verdict(&long).map(|v| v.len()), Some(VERDICT_CUT));
    assert_eq!(
        verdict("NEEDED: read it.\nmore").as_deref(),
        Some("NEEDED: read it.")
    );
    for none in ["", "It was NEEDED: yes", "Needed: yes"] {
        assert_eq!(verdict(none), None, "{none}");
    }
}

// Would catch a verdict under a marked message left uncounted, one read inside a sentence, and the later of two taken.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_verdict_is_found_on_whichever_line_it_stands() {
    let closes = "CHANGED: the map is up.\n\n**NOT NEEDED:** a job does it.\nNEEDED: no";
    assert_eq!(verdict(closes), None);
    assert_eq!(
        verdict_within(closes).as_deref(),
        Some("NOT NEEDED: a job does it.")
    );
    assert_eq!(verdict_within("CHANGED: up.\nIt was NEEDED: yes"), None);
}
