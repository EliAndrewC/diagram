// What of a row is asked before the change it names, on text alone; the prefixes run on real git are `run::tests::snapshot::ahead`'s.

use super::*;
use crate::run::bare::strings;

// A row is asked by its parts naming a file of the change, the words of its check and the other files' parts left out; a row with no
// such part, as one naming a task, is the change's own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_row_is_asked_by_the_parts_that_name_the_change_s_files() {
    let files = strings(&["f/a.md", "f/b.md"]);
    let row = "push-checks: a pointer (docs/x.md) - it said: f/a.md:3: no page | f/c.md:1: no page | f/b.md:2: no page";
    let part = |text: &str, file: &str| (text.to_owned(), file.to_owned());
    let of = [
        part("f/a.md:3: no page", "f/a.md"),
        part("f/b.md:2: no page", "f/b.md"),
    ];
    assert_eq!(parts(&strings(&[row]), &files), Some(of.to_vec()));
    let own = "plan-gate.sh: T02 has no plan section";
    assert_eq!(parts(&strings(&[row, own]), &files), None);
}

// A line's number and a file's size move with the named change's own edit; an id does not.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_row_s_numbers_are_not_read_and_its_ids_are() {
    assert_eq!(unnumbered("f/a.md:12: 1,204 bytes"), "f/a.md:#: #,# bytes");
    assert_eq!(unnumbered("T05 and T105:7"), "T05 and T105:#");
}
