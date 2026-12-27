// What of a row is asked before the change it names, on text alone; and the prefixes brought and asked on the git in memory, the first
// pass and `make quick` answered by the test (`run/described.rs`).

use super::*;
use crate::attribute::{self, Refusal};
use crate::run::bare::{redden, reds, row, strings};
use crate::run::described::{words, world, World};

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

const ROW: &str = "push-checks: f/t2.md:1: no such page";
const SIZE: &str = "md-size: f/t2.md is 21000 bytes, past its bar\n";

// A world whose main holds `f/t2.md`: the first pass refuses that file while the tree holds `rule.txt`, and `make quick` its size while
// the tree holds `bar.txt`.
fn refusing(tag: &str) -> World {
    world(tag, &[("f/t2.md", "held\n")], |tree, cmd| {
        let quick = words(cmd).ends_with(" quick");
        let (on, said) = if quick {
            ("bar.txt", SIZE.to_owned())
        } else {
            ("rule.txt", row(ROW))
        };
        if tree.join(on).is_file() {
            return (2, said);
        }
        (0, "clean\n".to_owned())
    })
}

// The changes `of` with the first pass's refusal, or the gate's red, `text`, ejected as [`refused`] places them.
fn placed(w: &World, of: &[HandIn], text: &str) -> Out {
    let todo: Vec<&HandIn> = of.iter().collect();
    let changes: Vec<Change> = of.iter().map(|h| change_of(&w.tree, h, false)).collect();
    let reds = reds(&[], text);
    let Refusal::Named(named) = attribute::refusal(&reds, &changes) else {
        panic!("names no change: {reds:?}")
    };
    let r = redden(&reds, &changes);
    refused(&w.lane(), &w.snap(), &todo, &r, &named, None).unwrap()
}

// A refusal that an earlier change brought is searched back past a change that did not bring it, and ejects the one that did in the
// place of the file's editor.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_an_earlier_change_brought_ejects_that_one_and_spares_the_file_s_editor() {
    let w = refusing("lane-rows-earlier");
    let of = [
        w.change("T01", &[("a.txt", "1\n")]),
        w.change("T03", &[("rule.txt", "1\n")]),
        w.change("T02", &[("f/t2.md", "more\n")]),
    ];
    let out = placed(&w, &of, &row(ROW));
    assert_eq!((out.gone, out.end), (vec![of[1].commit.clone()], None));
    assert_eq!(w.each("eject", "change"), [json!(of[1].commit)]);
    assert_eq!(w.each("eject", "why"), ["refusal"]);
    assert_eq!(w.each(ROWS_AGAIN, "k"), [2, 1]);
    assert_eq!(w.each("spared", "change"), [json!(of[2].commit)]);
    assert_eq!(w.each("spared", "by"), [json!(of[1].commit)]);
    assert_eq!(w.each("spared", "later"), [json!(false)]);
}

// A row that does not stand before its change is that change's own, and so is one on a file the change made, for which nothing is
// asked.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_that_does_not_stand_before_a_change_is_its_own() {
    let w = refusing("lane-rows-own");
    let of = [
        w.change("T01", &[("a.txt", "1\n")]),
        w.change("T02", &[("f/t2.md", "more\n"), ("rule.txt", "1\n")]),
        w.change("T04", &[("f/t4.md", "4\n")]),
    ];
    let both = format!("{}  push-checks: f/t4.md:1: no such page\n", row(ROW));
    let mut gone = placed(&w, &of, &both).gone;
    gone.sort_by_key(|c| *c == of[2].commit);
    assert_eq!(gone, [of[1].commit.clone(), of[2].commit.clone()]);
    // before the change, and with it
    assert_eq!(w.each(ROWS_AGAIN, "k"), [1, 2]);
    assert!(w.of("spared").is_empty());
}

// Where the commit that brought the row is no change of the batch nothing is ejected, and the batch ends on it: a filing is named on the
// batch's line, and for a merge that took main one repair of main's is filed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_brought_by_a_filing_or_a_merge_ejects_nothing() {
    for merge in [false, true] {
        let w = refusing("lane-rows-no-change");
        let one = w.change("T01", &[("a.txt", "1\n")]);
        let by = if merge {
            let main = w.main_moves(&[("m.txt", "main\n")]);
            git(&w.tree, &["checkout", "-q", "--detach", &one.commit]);
            let took = ["merge", "-q", "--no-ff", "--no-commit", &main];
            assert_eq!(git(&w.tree, &took).0, Some(0));
            // the merge that takes main lays the rule itself
            let sha = w.commit_here("main taken", &[("rule.txt", "1\n")]);
            w.stands_at(&sha);
            sha
        } else {
            w.filing("rule.txt", "1\n")
        };
        let of = [one, w.change("T02", &[("f/t2.md", "more\n")])];
        let out = placed(&w, &of, &row(ROW));
        assert!(out.gone.is_empty() && w.of("eject").is_empty());
        assert_eq!(w.each("spared", "by"), [json!(by)]);
        let end = out.end.unwrap();
        let repairs = crate::repairs::read(&w.common).to_vec();
        if merge {
            assert_eq!(repairs[0]["why"], "main", "{repairs:?}");
            assert!(end.contains("the merge that took main"), "{end}");
        } else {
            assert!(repairs.is_empty(), "{repairs:?}");
            assert!(end.contains("cannot eject"), "{end}");
        }
    }
}

// A file past its size bar is asked by `make quick`, which the first pass does not say: the change that lowered the bar is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_file_s_size_is_asked_of_the_prefix_before_by_make_quick() {
    let w = refusing("lane-rows-size");
    let of = [
        w.change("T01", &[("bar.txt", "1\n")]),
        w.change("T02", &[("f/t2.md", "more\n")]),
    ];
    // the gate says the size as the named change leaves it
    let said = SIZE.replace("21000", "21400");
    let text = format!("GATE FAILED: preflight - make quick\n{said}");
    assert_eq!(placed(&w, &of, &text).gone, [of[0].commit.clone()]);
    assert_eq!(w.each(ROWS_AGAIN, "target"), ["quick"]);
}

// A prefix that holds no change to land has no first pass to run: the row stays the named change's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_with_no_change_before_the_one_it_names_is_that_one_s() {
    let w = refusing("lane-rows-first");
    w.filing("rule.txt", "1\n");
    let of = [w.change("T02", &[("f/t2.md", "more\n")])];
    assert_eq!(placed(&w, &of, &row(ROW)).gone, [of[0].commit.clone()]);
    assert!(w.of(ROWS_AGAIN).is_empty());
}

// A refusal that a later change brought, by altering the check, ejects that one: the prefix that ends with the file's editor is not
// refused. Said of a file the editor made too, and never of the change whose prefix cannot be asked.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_a_later_change_brought_ejects_that_one_and_spares_the_file_s_editor() {
    let w = refusing("lane-rows-later");
    let of = [
        w.change("T02", &[("f/t2.md", "more\n")]),
        w.change("T01", &[("a.txt", "1\n")]),
        w.change("T03", &[("rule.txt", "1\n")]),
        w.change("T04", &[("b.txt", "1\n")]),
    ];
    let out = placed(&w, &of, &row(ROW));
    assert_eq!((out.gone, out.end), (vec![of[2].commit.clone()], None));
    assert_eq!(w.each(ROWS_AGAIN, "k"), [1, 2, 3]);
    assert_eq!(w.each("spared", "change"), [json!(of[0].commit)]);
    assert_eq!(w.each("spared", "by"), [json!(of[2].commit)]);
    assert_eq!(w.each("spared", "later"), [json!(true)]);
}

// A prefix that said nothing at all was not asked, and shows no change innocent.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_prefix_that_said_nothing_spares_no_change() {
    let b = crate::run::bare::bare("lane-rows-silent");
    let (l, d) = (b.lane(), Desc::default());
    let s = Snap {
        id: crate::run::bare::ID,
        d: "d1",
        tree: &b.tree,
    };
    let said = |text: &str| BTreeMap::from([((1, false), text.to_owned())]);
    let of = |text: &str| {
        let mut asked = Asked {
            l: &l,
            s: &s,
            todo: &[],
            fix: None,
            n: 1,
            d: &d,
            said: said(text),
        };
        asked.silent(1, &[("no page".to_owned(), "f/a.md".to_owned())])
    };
    assert_eq!(
        ["", "clean", "no page"].map(of),
        [Ok(false), Ok(true), Ok(false)]
    );
}
