// The process rule a task names: its form, the rules of a card, and a rule that is on none.

use karo_gate_core::ci::fixtures::put;

use super::{
    alters, card, cited, is_card, of_line, read, split, unknown, Named, Said, Way, UNSETTLED,
};

fn named(way: Way, ident: &str, rule: &str, sentence: &str) -> Named {
    Named {
        way,
        ident: ident.to_owned(),
        rule: rule.to_owned(),
        sentence: sentence.to_owned(),
    }
}

// Would catch a way of naming a rule that is not read, a sentence cut at its own `;`, and a backticked rule refused.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing.
#[test]
fn each_way_of_naming_a_rule_is_read() {
    let said = read("serves A_B.one_two; changes `C.three`; adds D2.four: said once; and never again; serves E.f5");
    let four = [
        named(Way::Serves, "A_B", "one_two", ""),
        named(Way::Changes, "C", "three", ""),
        named(Way::Adds, "D2", "four", "said once; and never again"),
        named(Way::Serves, "E", "f5", ""),
    ];
    assert_eq!(said, Ok(Said::Rules(four.to_vec())));
    assert_eq!(four[2].cited(), "D2.four");
    assert_eq!(
        four.map(|n| n.way.word()),
        ["serves", "changes", "adds", "serves"]
    );
    let none = read(" none: a file split; no behavior moves ");
    let why = "a file split; no behavior moves".to_owned();
    assert_eq!(none, Ok(Said::None(why)));
    assert_eq!(read(UNSETTLED), Ok(Said::Unsettled));
}

// Would catch a value refused, or stored, with the quotes its header's writer put round it, as in the files of S1680 and S2438; and a quote
// that is part of the words taken off.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing.
#[test]
fn a_value_in_quotes_is_the_value() {
    let said = "none: a file split alone";
    for quoted in [format!("\"{said}\""), format!(" '{said}' ")] {
        assert_eq!(read(&quoted), read(said), "{quoted}");
        let line = format!("- [ ] T07 [rule: {quoted}] a");
        assert_eq!(of_line(&line), Some(said));
    }
    let kept = "none: it mends the word \"red\"";
    assert_eq!(of_line(&format!("[rule: {kept}]")), Some(kept));
    assert!(read("\"").unwrap_err().contains("not of the form"));
}

// Would catch a filing that takes words naming no rule, or a `none` or a new rule with nothing said of it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card.
#[test]
fn what_names_no_rule_is_told_why() {
    for (given, why) in [
        ("A.b", "`A.b` is not of the form serves <IDENT>.<rule>"),
        ("", "`` is not of the form"),
        ("serves the lane", "`serves the lane` is not of the form"),
        ("serves a.b", "is not of the form"),
        ("serves A.B", "is not of the form"),
        ("serves .b", "is not of the form"),
        ("serves A.", "is not of the form"),
        ("serves A.b-c", "is not of the form"),
        ("serves A.b; and more", "is not of the form"),
        ("serves A.b, serves A.c", "several are parted by `;`"),
        ("none", "`none` wants its reason"),
        ("none: x", "`none` wants its reason"),
        ("adds A.b", "`adds A.b` wants the rule in a sentence"),
        ("adds A.b: x", "`adds A.b` wants the rule in a sentence"),
        ("none: it is [odd] here", "holds a square bracket"),
    ] {
        let said = read(given).unwrap_err();
        assert!(said.contains(why), "{given}: {said}");
    }
    assert_eq!(split("`A1.b_2`"), Some(("A1", "b_2")));
    assert_eq!(split("A"), None);
}

// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing.
#[test]
fn the_field_is_read_off_a_task_s_line() {
    let line = "- [ ] T01 [kind: local/tooling] [rule: changes A.b] [touches: none] x";
    assert_eq!(of_line(line), Some("changes A.b"));
    assert_eq!(of_line("- [ ] T01 x"), None);
    assert_eq!(of_line("[rule: serves A.b"), None);
}

// Would catch a rule's wrapped lines lost, and a paragraph after the list read as the last rule's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_card_gives_each_rule_with_its_whole_text() {
    let text = "What is decided\n\n- `one`: the first,\n  wrapped.\n- `two`: the second.\n\n  more of nothing\n- a plain item\n  under it\n";
    let rules = card(text);
    let of = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(
        rules,
        [of("one", "the first, wrapped."), of("two", "the second.")]
    );
    assert!(card("").is_empty());
}

// Would catch a filing under a rule that stands nowhere, or a standing one filed as new.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card.
#[test]
fn a_rule_on_no_card_is_told_with_the_ones_there_are() {
    let dir = karo_os::tempdir::TempDir::new("plan-rule");
    let root = dir.to_path_buf();
    put(
        &root,
        "docs/process/A/CLAUDE.md",
        "x\n\n- `one`: a.\n- `two`: b.\n",
    );
    let why = |given: &str| unknown(&root, &read(given).unwrap());
    for fits in [
        "serves A.one; changes A.two",
        "adds A.three: a third rule",
        "adds NEW.one: a decision to come",
        "none: no rule bears on it",
        UNSETTLED,
    ] {
        assert_eq!(why(fits), None, "{fits}");
    }
    let said = |given: &str| why(given).unwrap();
    assert!(said("serves A.one; serves A.six").starts_with(
        "`A.six` is on no card: docs/process/A/CLAUDE.md names one, two. A new one: `adds A.six: "
    ));
    assert!(said("changes GONE.x").contains("there is no decision docs/process/GONE/"));
    assert!(said("adds A.two: said again").contains("say `changes A.two`"));
}

// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_rules_that_lines_cite_are_read() {
    let of = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let text = "// PROCESS: A.one, B_2.two_x. C\n# a.rs says `A.one`.\n";
    let found: Vec<_> = cited(text).into_iter().collect();
    assert_eq!(found, [of("A", "one"), of("B_2", "two_x")]);
}

// Would catch a builder not told before its review what the hand-in asks of a process change, or one told that names none.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn the_builder_of_a_process_change_is_told_what_the_hand_in_will_ask() {
    let tasks = "- [ ] T01 [rule: serves A.one] a\n- [ ] T02 b\n- [ ] T04 [rule: none: a file split alone] d\n";
    let all = ["T01", "T02", "T04", "T99"].map(str::to_owned);
    let said = super::hand_in_owes(tasks, &all);
    assert!(said.starts_with("decide: the hand-in will ask of T01, for each rule"));
    assert_eq!(super::hand_in_owes(tasks, &all[1..]), "");
}

// Would catch a landed small change that alters a rule let off as one that alters none, by its field or by the card it touches.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_change_of_a_rule_is_told_by_its_field_or_its_card() {
    for said in ["serves A.one; changes B.two", "adds A.b: x", UNSETTLED, "?"] {
        assert!(alters(said), "{said}");
    }
    assert!(!alters("serves A.one") && !alters("none: a map alone"));
    assert!(is_card(&super::card_path("A_B")));
    for other in [
        "docs/process/CLAUDE.md",
        "docs/process/A/why.md",
        "docs/process/A/history/CLAUDE.md",
        "rust/CLAUDE.md",
    ] {
        assert!(!is_card(other), "{other}");
    }
}
