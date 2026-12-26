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

// What a prefix said is read once, its numbers left out; and a change is spared nothing where no prefix stands before it, a row names
// no file of it, or the prefix lacks the file. A prefix that holds no change says nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_change_is_asked_only_of_a_prefix_before_it_that_holds_the_row_s_file() {
    use crate::run::bare::{bare, hand_ins, ID};
    let b = bare("lane-rows-asked");
    let (l, all) = (b.lane(), hand_ins("ab"));
    let todo: Vec<&HandIn> = all.iter().collect();
    let point = |h: &HandIn| super::super::step::Point {
        sha: h.commit.clone(),
        change: Some(h.commit.clone()),
        merge: false,
    };
    let d = Desc {
        chain: all.iter().map(point).collect(),
        ..Desc::default()
    };
    let s = Snap {
        id: ID,
        d: "d1",
        tree: &b.tree,
    };
    let mut asked = Asked {
        l: &l,
        s: &s,
        todo: &todo,
        fix: None,
        n: 1,
        d: &d,
        said: BTreeMap::from([((1, false), unnumbered("f/a.md:9: no page"))]),
    };
    let part = |text: &str| vec![(text.to_owned(), "f/a.md".to_owned())];
    assert_eq!(asked.shows(1, &part("f/a.md:3: no page")), Ok(true));
    assert_eq!(asked.shows(1, &part("f/a.md:3: no label")), Ok(false));
    let files = strings(&["f/a.md"]);
    let row = strings(&["push-checks: f/a.md:3: no page"]);
    assert_eq!(asked.brought_by(0, &row, &files), Ok(None));
    assert_eq!(asked.brought_by(1, &strings(&["T02"]), &files), Ok(None));
    assert_eq!(asked.brought_by(1, &row, &files), Ok(None));
    // the prefix's changes all landed already or none the batch's: nothing to tell the first pass
    asked.todo = &[];
    assert_eq!(asked.run(1, false), Ok(String::new()));
    assert_eq!(asked.shows(2, &part("f/a.md:3: no page")), Ok(false));
    assert_eq!(asked.said[&(2, false)], "");
    assert!(b.lines().is_empty());
}
