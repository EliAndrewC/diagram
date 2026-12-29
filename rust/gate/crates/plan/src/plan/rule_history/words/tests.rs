// The search in one's own words, on the scratch tree of `make rule-history`'s own tests.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;

use super::super::tests::world;
use super::search;

// Would catch a line printed without the entry it is of, which sent reviewers into the histories to find its task and date (S2688), an entry
// whose lines cannot be opened by the place printed, more than two lines of one, and a rule that holds the words left out.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn each_hit_stands_under_its_entry_s_heading() {
    let dir = world("words");
    let said = search(&dir, &dir, "A WAKE that|cost\\|`only_to_act`: a|nowhere");
    let want = "rule-history: A WAKE that|cost\\|`only_to_act`: a|nowhere\n\nRULES ON A CARD that hold them: 0\n\nENTRIES that hold them: 1\n- WOKEN: Wakes that asked nothing (2026-12-25, 526 T20; the GM, RN-7) docs/process/WOKEN/history.md:1-8\n  > - **Reopens**: a wake that\n  > for its cost.\n";
    assert_eq!(said, want);
    let said = search(&dir, &dir, "taken|only_to_act: a");
    assert!(said.contains("hold them: 1\n- WOKEN.only_to_act: a.\n"));
    let many = search(&dir, &dir, "e");
    assert!(many.lines().filter(|l| l.starts_with("  > ")).count() > 2);
    assert!(!many.contains("  asks nothing"), "a third line: {many}");
}

// Would catch an entry of a rare word buried under those of a common one, and entries dropped with nothing said.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn the_rarest_words_come_first_and_what_is_left_out_is_counted() {
    let dir = world("words-many");
    let root: &Path = &dir;
    let many: String = (10..52)
        .map(|n| format!("## Common (2026-12-27, S{n})\n\n- zebra\n\n"))
        .collect();
    put(root, "docs/process/MANY/history.md", &many);
    let said = search(root, root, "zebra|watchdog down");
    let (_, entries) = said.split_once("them: 43\n").unwrap();
    assert!(entries.starts_with("- WOKEN: The watchdog (2026-12-26, S9)"));
    assert!(entries.ends_with(
        "(3 more, of commoner words alone, are not shown: search for narrower ones to see them)\n"
    ));
}

// Would catch a group parted at its own `|` into patterns that are none, and words that cannot be read taken for words nothing holds.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn a_group_is_one_pattern_and_bad_words_are_said() {
    let dir = world("words-bad");
    let group = search(&dir, &dir, "watchdog (up|down)|undated");
    assert!(group.contains("them: 2\n- WOKEN: The watchdog"), "{group}");
    let bad = search(&dir, &dir, "((");
    assert!(bad.starts_with("rule-history: WORDS not read: "));
}
