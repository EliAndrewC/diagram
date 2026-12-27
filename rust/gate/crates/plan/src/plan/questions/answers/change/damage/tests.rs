use super::super::tests::{block, WHOLE};
use super::damage_named;

fn named(sixth: &str) -> Option<String> {
    let mut said = WHOLE;
    said[5] = sixth;
    damage_named(&block(said), None)
}

// Would catch an answer that names a figure in one of the forms builders write read as naming none, so that its trigger goes unmarked.
// The answers are those of S1377, S2037, S1587, S2032, S2077 and S2088.
#[test]
fn an_answer_that_names_a_figure_is_read_so_in_each_form() {
    for (said, sentence) in [
        ("The second: a new plan waits each time.", "The second: a new plan waits each time."),
        ("The second, ongoing damage: work landed that repeats. The first is a minor miss.", "The second, ongoing damage: work landed that repeats."),
        ("Works is ongoing damage: an edit is lost. Used is a minor miss.", "Works is ongoing damage: an edit is lost."),
        ("Works: a minor miss, some minutes. Wait to `develop`: ongoing\n   damage, since it holds all.", "Wait to `develop`: ongoing damage, since it holds all."),
        ("the second: seconds a run. A setting missed: Ongoing damage.", "A setting missed: Ongoing damage."),
        ("No answer to a hand-in: ongoing damage.", "No answer to a hand-in: ongoing damage."),
    ] {
        assert_eq!(named(said).as_deref(), Some(sentence), "{said}");
    }
}

// Would catch a change whose misses are all minor held for a mark it does not owe, or an answer not yet written read as one.
// The answers are those of S1376, S2045, S1353, S2034 and S1233.
#[test]
fn an_answer_that_names_none_is_read_as_none() {
    for said in [
        "None: each is a minor miss. A round misses a change, and no work is lost.",
        "None is ongoing damage. A missed library costs one compile.",
        "A minor miss, all three: a refused reason is typed again.",
        "The second, a minor miss: a compile. None is ongoing damage: no work is lost.",
        "Works: a minor miss, seconds. Unbroken: not ongoing damage, a sync by hand.",
        "<one or two sentences>",
        "",
    ] {
        assert_eq!(named(said), None, "{said}");
    }
}

// Would catch the answers of the task whose section this is taken for those of one built inside it, or a section with none of the six, or
// with the sixth cut, held for a mark.
#[test]
fn the_answers_read_are_the_tasks_own() {
    let mut own = WHOLE;
    own[5] = "The first: work lost.";
    let head = "(docs/process/tooling-checklist.md)";
    let theirs = block(WHOLE).replacen(head, &format!("{head}, for T09"), 1);
    let both = format!("{}\n{theirs}", block(own));
    assert_eq!(damage_named(&both, None).as_deref(), Some(own[5]));
    assert_eq!(damage_named(&both, Some("T09")), None);
    assert_eq!(damage_named("words", None), None);
    let whole = block(own);
    let five = &whole[..whole.find("6. **").unwrap()];
    assert_eq!(damage_named(five, None), None);
}
