// A task's file whose folded-in notes met its filled plan section.

use super::{is_task, merged};

const STUB: &str = "### S1 (<why>)\n";
const FILLED: &str = "### S1 (a cause)\n";

fn conflict(ours: &str, base: &str, theirs: &str) -> String {
    format!("---\n\n<<<<<<< a\n{ours}||||||| b\n{base}=======\n{theirs}>>>>>>> c\n\nrest\n")
}

fn done(ours: &str, base: &str, theirs: &str) -> Option<String> {
    let text = merged(&conflict(ours, base, theirs))?;
    Some(
        text.strip_prefix("---\n\n")?
            .strip_suffix("\nrest\n")?
            .to_owned(),
    )
}

fn note(words: &str) -> String {
    format!("      folded in: {words}\n")
}

// Catches a hand-in stopped by a note its task was given while it was built, and a note or the filled section lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn notes_and_a_filled_section_are_both_kept() {
    let (one, two) = (note("one"), note("two"));
    let noted = format!("{one}\n{STUB}");
    let want = Some(format!("{one}\n{FILLED}"));
    assert_eq!(done(&noted, STUB, FILLED), want);
    assert_eq!(done(FILLED, STUB, &noted), want);
    // the builder took the first note in already, and git shows its section as unchanged below
    let both = format!("{one}{two}\n{STUB}");
    let kept = Some(format!("{one}{two}"));
    assert_eq!(done(&both, STUB, &one), kept);
    // each side added a note, and one took the base's out
    assert_eq!(
        done(&two, &one, &format!("{one}{}", note("three"))),
        Some(two.clone() + &note("three"))
    );
    assert_eq!(done(&format!("{one}{two}"), &one, ""), Some(two));
}

// Catches words lost where the passage holds more than notes and one side's section.
#[test]
fn any_other_passage_is_left() {
    let one = note("one");
    assert_eq!(done("a\n", "b\n", "c\n"), None);
    assert_eq!(done("a\n", "b\n", "b\n"), None);
    assert_eq!(done(&format!("{one}\na\n"), "b\n", "c\n"), None);
    assert_eq!(done(&format!("a\n{one}"), "", ""), None);
}

#[test]
fn a_task_s_own_file_is_told_by_its_place() {
    assert!(is_task("specs/open/standalone-tasks/S1.md"));
    assert!(is_task("specs/open/features/451-x/tasks/F451.T01.md"));
    assert!(!is_task("specs/open/features/451-x/plan.md"));
    assert!(!is_task("docs/tasks/a.md"));
}
