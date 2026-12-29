// The freeze asked by the program that writes the blocks: whose state it reads, what it leaves alone and what passes it.

use serde_json::json;

use super::super::store::page_lists::lists_path;
use super::tests::setup;
use super::write_refusal;

fn block(path: &str) -> (String, String, String) {
    (path.to_owned(), "old".to_owned(), "new".to_owned())
}

// Catches the program judging by the state alone, without the page's own file of the round's edits, or outside any repository.
// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn the_writing_program_asks_the_page_and_its_round() {
    let (root, _) = setup("verb-asks");
    let state = root.join(".git/checks-open.json");
    let page = "research/questions/0105-x.html";
    let write = |at: &str| {
        let held = json!({"dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": at, "t": 1000.0}}});
        std::fs::write(&state, held.to_string()).unwrap();
    };
    let asked = |path: &str| write_refusal(&root, &[block(path)], "", 1000.0);
    assert_eq!(asked(page), "");
    write("running");
    assert!(asked(page).contains("frozen while its checks run"));
    // a file no check reads by page, then a page of another number
    assert_eq!(asked("research/sources/a.json"), "");
    assert_eq!(asked("research/questions/0106-y.html"), "");
    write("returned");
    assert!(asked(page).contains("not one its round's checks returned"));
    let lists = lists_path(&state, "q:0105");
    std::fs::create_dir_all(lists.parent().unwrap()).unwrap();
    let own = json!({"edits": {"q:0105": [[page, "old", "new"]]}});
    std::fs::write(&lists, own.to_string()).unwrap();
    assert_eq!(asked(page), "");
    // no repository holds the tree, so no check state does
    let bare = karo_os::testkit::dir("verb-bare");
    assert_eq!(write_refusal(&bare, &[block(page)], "", 1000.0), "");
}

// Catches an escape taken with no record of it, one recorded where nothing was refused, and a reason too short let through.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor and GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn an_escape_is_recorded_only_where_it_passed_a_refusal() {
    let (root, _) = setup("verb-escape");
    let held = json!({"dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": "running", "t": 1000.0}}});
    std::fs::write(root.join(".git/checks-open.json"), held.to_string()).unwrap();
    let ask = |page: &str, why: &str| write_refusal(&root, &[block(page)], why, 1000.0);
    let recorded = |why: &str| {
        std::fs::read_dir(karo_os::log::dir())
            .unwrap()
            .flatten()
            .filter_map(|f| std::fs::read_to_string(f.path()).ok())
            .filter(|entry| entry.contains(why))
            .count()
    };
    let (open, frozen) = (
        "research/questions/0106-y.html",
        "research/questions/0105-x.html",
    );
    assert!(ask(frozen, "because").contains("frozen"));
    assert!(recorded("0105 is frozen") >= 1);
    assert_eq!(ask(open, "verb reason unneeded"), "");
    assert_eq!(recorded("verb reason unneeded"), 0);
    assert_eq!(ask(frozen, "verb reason needed"), "");
    assert_eq!(recorded("verb reason needed"), 1);
}
