// A block put first moves to the run list's head, the rest kept in their order and every record of the run kept; the names
// prioritized are carried; a follow-up of a prioritized task joins beside it, not at the end, and is prioritized in turn; a re-set
// keeps the prioritized names it lists.

use std::collections::BTreeMap;

use super::super::super::hold_filed_by;
use super::*;

// A run of `477 T1` to `477 T5`, FOLLOW on at depth 2.
fn five(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let (d, common) = common(tag);
    set(
        &common,
        &parse("477 T1 477 T2 477 T3 477 T4 477 T5").unwrap(),
        ("a set", "u"),
        (true, 2, 10),
    )
    .unwrap();
    (d, common)
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_block_put_first_moves_to_the_head_and_is_carried() {
    let (_d, common) = five("first");
    let kinds = BTreeMap::from([("477 T9".to_owned(), "local".to_owned())]);
    let block = [
        ("477 T4".to_owned(), 2),
        ("477 T9".to_owned(), 1),
        ("477 T2".to_owned(), 2),
    ];
    let r = prioritize(&common, &block, &kinds).unwrap().unwrap();
    assert_eq!(
        names(&r),
        ["477 T4", "477 T9", "477 T2", "477 T1", "477 T3", "477 T5"]
    );
    assert_eq!(r.priority, ["477 T4", "477 T9", "477 T2"]);
    // a name new to the list takes the depth and kind given; one listed keeps its own
    assert_eq!(r.depth["477 T9"], 1);
    assert_eq!(r.kind["477 T9"], "local");
    assert_eq!(read(&common).unwrap(), r);
    // a second priority goes before the first, the first kept prioritized behind it
    let r = prioritize(&common, &[("477 T5".to_owned(), 2)], &BTreeMap::new())
        .unwrap()
        .unwrap();
    assert_eq!(names(&r)[..4], ["477 T5", "477 T4", "477 T9", "477 T2"]);
    assert_eq!(r.priority, ["477 T5", "477 T4", "477 T9", "477 T2"]);
    // a re-set keeps the prioritized names it lists, and only those
    set(
        &common,
        &parse("477 T5 477 T4 477 T1").unwrap(),
        ("again", "v"),
        (true, 2, 10),
    )
    .unwrap();
    assert_eq!(read(&common).unwrap().priority, ["477 T5", "477 T4"]);
    // no run standing: nothing written, none answered
    clear(&common).unwrap();
    assert_eq!(prioritize(&common, &block, &kinds).unwrap(), None);
    assert_eq!(read(&common), None);
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_prioritized_task_s_follow_up_joins_beside_it_not_at_the_end() {
    let (_d, common) = five("beside");
    prioritize(&common, &[("477 T3".to_owned(), 2)], &BTreeMap::new()).unwrap();
    let by = |p: &str| [p.to_owned()];
    let line = hold_filed_by(&common, "477 T40", "u", (&by("477 T3"), None))
        .unwrap()
        .unwrap();
    assert_eq!(line, "pool-run: 477 T40 joins the run list beside 477 T3, prioritized (make prioritize), a follow-up of it (depth left 1) - make pool-run lists it\n");
    // a second follow-up goes after the first; a follow-up's own follow-up beside it; an unprioritized parent's at the end
    hold_filed_by(&common, "477 T41", "u", (&by("477 T3"), None)).unwrap();
    hold_filed_by(&common, "477 T42", "u", (&by("477 T40"), None)).unwrap();
    let line = hold_filed_by(&common, "477 T43", "u", (&by("477 T1"), None))
        .unwrap()
        .unwrap();
    assert!(line.contains("joins the end of the run list"), "{line}");
    let r = read(&common).unwrap();
    assert_eq!(
        names(&r),
        [
            "477 T3", "477 T40", "477 T41", "477 T42", "477 T1", "477 T2", "477 T4", "477 T5",
            "477 T43"
        ]
    );
    assert_eq!(r.priority, ["477 T3", "477 T40", "477 T41", "477 T42"]);
    assert_eq!(r.joined, ["477 T40", "477 T41", "477 T42", "477 T43"]);
}

// With no run standing, a prioritized task's follow-up joins the priority beside it, after its follow-ups already there, and is
// prioritized in turn; a filing by no prioritized task's builder is left as it was.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn with_no_run_a_prioritized_task_s_follow_up_joins_the_priority_beside_it() {
    let (_d, common) = common("alone");
    let by = |p: &str| [p.to_owned()];
    assert_eq!(beside(&common, "477 T40", &by("477 T3"), "u"), Ok(None));
    write_priority(&common, &["477 T3".to_owned(), "477 T4".to_owned()], "u").unwrap();
    let line = hold_filed_by(&common, "477 T40", "u", (&by("477 T3"), None))
        .unwrap()
        .unwrap();
    assert_eq!(line, "prioritize: 477 T40 joins the priority beside 477 T3, a follow-up of it (make prioritize) - the scheduling policy ranks it with them, first after an owed repair and [blocking] work\n");
    hold_filed_by(&common, "477 T41", "u", (&by("477 T3"), None)).unwrap();
    hold_filed_by(&common, "477 T42", "u", (&by("477 T40"), None)).unwrap();
    // filed again: no second place; by a task not prioritized: nothing
    assert_eq!(
        beside(&common, "477 T41", &by("477 T3"), "u"),
        Ok(Some("477 T3".to_owned()))
    );
    assert_eq!(
        hold_filed_by(&common, "477 T43", "u", (&by("477 T9"), None)),
        Ok(None)
    );
    assert_eq!(
        standing_priority(&common),
        ["477 T3", "477 T40", "477 T41", "477 T42", "477 T4"]
    );
    // a rewrite keeps the joined it still names
    write_priority(&common, &["477 T3".to_owned(), "477 T41".to_owned()], "u").unwrap();
    hold_filed_by(&common, "477 T44", "u", (&by("477 T3"), None)).unwrap();
    assert_eq!(standing_priority(&common), ["477 T3", "477 T41", "477 T44"]);
}

// A priority file that cannot be written or removed - a directory standing in its place - is an error naming its path.
#[test]
fn a_priority_that_cannot_be_written_or_removed_is_an_error_naming_its_file() {
    let (_d, common) = common("priority-stuck");
    let file = common.join(PRIORITY_FILE);
    std::fs::create_dir_all(file.join("x")).unwrap();
    let named = |got: Result<(), String>| got.unwrap_err().starts_with(&file.display().to_string());
    assert!(named(write_priority(&common, &[], "u")));
    assert!(named(write_priority(&common, &["477 T3".to_owned()], "u")));
    std::fs::remove_dir_all(&file).unwrap();
}

// None given removes the priority, and one already gone is no error.
#[test]
fn a_priority_of_no_task_removes_the_file_and_one_absent_is_no_error() {
    let (_d, common) = common("priority-none");
    write_priority(&common, &["477 T3".to_owned()], "u").unwrap();
    assert_eq!(standing_priority(&common), ["477 T3"]);
    assert_eq!(write_priority(&common, &[], "u"), Ok(()));
    assert!(!common.join(PRIORITY_FILE).exists());
    assert_eq!(write_priority(&common, &[], "u"), Ok(()));
}

// At the end of the priority: behind the last prioritized task of a run list, whose other tasks keep their order, else of the
// standing list; a name prioritized already keeps its place.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_name_put_last_goes_behind_the_prioritized_ones_and_one_listed_stays() {
    let (_d, common) = five("first-last");
    // ahead of every plain task while none is prioritized
    assert_eq!(last(&common, "477 T5", "u"), Ok(1));
    assert_eq!(last(&common, "477 T9", "u"), Ok(2));
    assert_eq!(last(&common, "477 T5", "u"), Ok(1));
    let r = read(&common).unwrap();
    let order = ["477 T5", "477 T9", "477 T1", "477 T2", "477 T3", "477 T4"];
    assert_eq!(names(&r), order);
    assert_eq!(r.priority, ["477 T5", "477 T9"]);
    // with no run standing, the standing list
    clear(&common).unwrap();
    write_priority(&common, &["477 T2".to_owned()], "u").unwrap();
    assert_eq!(last(&common, "477 T1", "u"), Ok(2));
    assert_eq!(standing_priority(&common), ["477 T2", "477 T1"]);
}

// Catches a name another writer put on the list while a block was looked up: it stays, behind the block, and only the ticked go. A name
// is said to stand where the list that is worked holds it, the run list's own over the standing one.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_block_put_first_keeps_a_name_added_meanwhile_and_the_list_read_back_says_who_stands() {
    let (_d, common) = common("put-first");
    let own = |names: &[&str]| -> Vec<String> { names.iter().map(|&n| n.to_owned()).collect() };
    write_priority(&common, &own(&["477 T8", "477 T1", "477 T2"]), "u").unwrap();
    let ticked = std::iter::once("477 T2".to_owned()).collect();
    let list = put_first(&common, &own(&["477 T3", "477 T1"]), &ticked, "u").unwrap();
    assert_eq!(list, ["477 T3", "477 T1", "477 T8"]);
    assert_eq!(standing_priority(&common), list);
    assert_eq!(stands(&common, "477 T3"), Ok(()));
    let no = stands(&common, "477 T2").unwrap_err();
    assert!(no.starts_with("477 T2 is not on"), "{no}");
    let (_d, common) = five("put-first-run");
    write_priority(&common, &own(&["477 T1"]), "u").unwrap();
    assert!(stands(&common, "477 T1").is_err());
    last(&common, "477 T1", "u").unwrap();
    assert_eq!(stands(&common, "477 T1"), Ok(()));
}
