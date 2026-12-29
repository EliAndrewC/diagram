// `make task-add` says all that a filing lacks in one refusal, with the line to run again.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::put;

use super::super::wrote::Wrote;
use super::own_file::{changed, put_lists, world};
use super::{landed, words};
use crate::tests::env_of;

// [`world`] in the features' new layout, with the pages of the lists, where a filing is asked its type.
pub(super) fn laid(tag: &str) -> (karo_gate_task_tree::told::Told, std::path::PathBuf) {
    let (dir, root) = world(tag);
    let spec = "# Y\n\n**Status**: Open\n";
    put(&root, "specs/open/features/9002-y/spec.md", spec);
    let tasks = "- [ ] T01 one\n";
    task_files(&root.join("specs/open/features/9002-y"), tasks);
    put_lists(&root);
    landed(&root);
    (dir, root)
}

// The filing by hand of `title` by `args`, with `env` and nothing answered for it.
pub(super) fn by_hand(
    root: &Path,
    args: &[&str],
    title: &str,
    env: &[(&str, &str)],
) -> crate::Reply {
    let (args, env) = (words(args), env_of(env));
    super::super::cli_into(&args, root, title, &env, &mut Wrote::default(), true)
}

// The last line of a refusal, which is the line to run again.
pub(super) fn last(said: &crate::Reply) -> &str {
    said.stderr.lines().last().unwrap()
}

// What a filing by hand is asked for a title that names a hook and a time, less its home.
const ASKED: [&str; 10] = [
    "KIND='<",
    "PRIORITY='<",
    "BLOCKING='<",
    "RESEARCH='<",
    "LANDS_CODE='<",
    "DOCS_MINUTES='<",
    "TYPE='<",
    "SORT='<",
    "SPEEDUP='<",
    "RULE='<",
];

// The answers that file it.
pub(super) const ANSWERS: [(&str, &str); 10] = [
    ("TASK_KIND", "local/tooling"),
    ("TASK_PRIORITY", "no"),
    ("TASK_BLOCKING", "0"),
    ("TASK_RESEARCH", "rendering"),
    ("TASK_LANDS_CODE", "the hook's code"),
    ("TASK_DOCS_MINUTES", "0"),
    ("TASK_TYPE", "Hook"),
    ("TASK_SORT", "changed"),
    ("TASK_SPEEDUP", "no: it tells what a fault cost"),
    ("TASK_RULE", "none: a test's own task"),
];

// Would catch: a filing refused once for each field it lacks, and one that is asked for a field only after another is given.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_title_alone_is_told_every_field_it_lacks_and_files_once_they_are_given() {
    let (_dir, root) = laid("asks-all");
    super::research::judged(&root);
    let before = changed(&root);
    let title = "mend a hook that costs 5 minutes";
    let said = by_hand(&root, &[], title, &[]);
    assert_eq!(said.code, 2);
    let line = last(&said);
    let homes = "make task-add F='<feature, or standalone>' KIND='<";
    assert!(line.starts_with(homes), "{line}");
    let places = ASKED.iter().filter(|p| line.contains(*p)).count();
    assert_eq!((places, line.matches("='<").count()), (10, 12), "{line}");
    assert!(line.ends_with(" TITLE='mend a hook that costs 5 minutes'"));
    let all = "task-add: refused, nothing written - all of these:\n- it names no feature: ";
    assert!(said.stderr.starts_with(all), "{}", said.stderr);
    assert!(
        said.stderr.contains("\n    Hook: new | changed | "),
        "{}",
        said.stderr
    );
    // the twelve places are told by nine refusals: a type with its sort, the code with its minutes, and a speed-up with its figure
    assert_eq!(said.stderr.matches("\n- ").count(), 9, "{}", said.stderr);
    assert_eq!(changed(&root), before);
    // any one left out is the one that is asked for
    for (at, (var, _)) in ANSWERS.iter().enumerate() {
        let rest: Vec<_> = ANSWERS.iter().copied().filter(|(v, _)| v != var).collect();
        let said = by_hand(&root, &["standalone"], title, &rest);
        let line = last(&said);
        let asked = 1 + usize::from(*var == "TASK_SPEEDUP");
        // a sort is asked for by the type it is of
        let line = line.replace("SORT='Hook: <", "SORT='<");
        assert_eq!(line.matches("='<").count(), asked, "{var}: {line}");
        assert!(line.contains(ASKED[at]), "{line}");
    }
    let filed = by_hand(&root, &["standalone"], title, &ANSWERS);
    assert_eq!(filed.code, 0, "{}", filed.stderr);
}

// Would catch: the line run as it was printed, its places unfilled, filed with `<...>` for an answer or read as other flags.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_place_left_unfilled_is_no_answer() {
    let (_dir, root) = laid("asks-unfilled");
    let title = "mend a hook that costs 5 minutes";
    let said = by_hand(&root, &[], title, &[]);
    // as the make line hands them on
    let places: Vec<(&str, &str)> = super::super::asks::FIELDS
        .iter()
        .filter(|(_, _, place)| !place.is_empty())
        .map(|(_, var, place)| (*var, *place))
        .collect();
    let args = ["<feature, or standalone>", "--blocking", "--physical"];
    let again = by_hand(&root, &args, title, &places);
    assert_eq!(again.stderr, said.stderr);
}

// Would catch: a wrong feature, a missing file and a word that is none each told on a try of its own, a place that hides what was given,
// and a wait on a task of the wrong feature refused as naming none.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn what_is_given_and_wrong_is_told_with_the_rest() {
    let (_dir, root) = laid("asks-wrong");
    super::research::judged(&root);
    let env = [
        ("TASK_RESEARCH", "web"),
        ("TASK_TYPE", "Other"),
        ("TASK_PRIORITY", "no"),
        ("TASK_LANDS_CODE", "none"),
    ];
    let args = ["9009", "--section", "gone.md"];
    let title = "[kind: huge/map] (waits: T07 lands) x";
    let said = by_hand(&root, &args, title, &env);
    for why in [
        "- the title's kind tag: ",
        "- no single feature 9009 with a plan.md under ",
        "- SECTION=gone.md is not a file\n",
        "- TYPE=: `Other` is no type of work: ",
        "so give what the work is on beside them, and SORT=, one for each type given that is listed here, as SORT=\"Lane: changed, Move: split\":\n    Hook: ",
        "- RESEARCH=web is no word of it",
    ] {
        assert!(said.stderr.contains(why), "{why}: {}", said.stderr);
    }
    assert!(!said.stderr.contains("(waits: ...)"), "{}", said.stderr);
    assert_eq!(last(&said), "make task-add F='9009' SECTION='gone.md' PRIORITY='no' RESEARCH='web' LANDS_CODE='none' TYPE='Other' SORT='<the sort of work>' TITLE='[kind: huge/map] (waits: T07 lands) x'");
}

// Would catch: a value that the shell or make changes on its way back in, and a flag or an escape lost from the line.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn the_line_holds_all_that_was_given() {
    let (_dir, root) = laid("asks-line");
    let args = [
        "9001",
        "--performance",
        "--bugfix",
        "--detection",
        "--blocking",
        "--physical",
    ];
    let env = [
        ("TASK_KIND", " local/tooling\n"),
        ("BENEFIT_OK", "nobody has counted it"),
    ];
    let said = by_hand(&root, &args, "a hook's $HOME\n`x` \"y\"", &env);
    assert_eq!(
        last(&said),
        r#"make task-add F='9001' KIND='local/tooling' PRIORITY='<first, last: reason, or no>' BLOCKING='1' BUGFIX='<severity> <day it happened>' RESEARCH='physical' LANDS_CODE='<what code, or none>' DOCS_MINUTES='<whole minutes>' TYPE='<what the work is on>' SORT='<the sort of work>' RULE='<serves, changes or adds IDENT.rule, or none: why>' BENEFIT_OK='nobody has counted it' PERF='1' DETECTION='1' TITLE='a hook'\''s $$HOME `x` "y"'"#
    );
}

// The answers of [`ANSWERS`] with these types and sorts.
fn typed<'a>(types: &'a str, sorts: &'a str) -> Vec<(&'a str, &'a str)> {
    let own = |(var, value)| match var {
        "TASK_TYPE" => (var, types),
        "TASK_SORT" => (var, sorts),
        _ => (var, value),
    };
    ANSWERS.into_iter().map(own).collect()
}

// Would catch the filing of 2026-12-26 again, refused for a type beside Move, then for the sort of Move, then for that of Lane; a sort
// given that is lost from the line; and a line that does not file once its places are filled in.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_move_with_nothing_to_move_is_told_both_types_and_both_sorts_at_once() {
    let (_dir, root) = laid("asks-move");
    let place = "<the sort of work>";
    let move_alone =
        format!("TYPE='Move, <what the work is on>' SORT='Move: {place}, <its type>: {place}' ");
    let sorted = format!("TYPE='Move, <what the work is on>' SORT='split, <its type>: {place}' ");
    let speed = format!("TYPE='Speed-up, <what the work is on>' SORT='<its type>: {place}' ");
    let two = format!("TYPE='Lane, Move' SORT='Lane: {place}, Move: {place}' ");
    let one = format!("TYPE='Lane, Move' SORT='split, Lane: {place}' ");
    for (types, sorts, line, table) in [
        ("Move", "", &move_alone, true),
        ("Move", "split", &sorted, true),
        ("Speed-up", "", &speed, true),
        ("Lane, Move", "", &two, false),
        ("Lane, Move", "split", &one, false),
    ] {
        let env = [
            typed(types, sorts),
            vec![("TASK_FIGURE", "none: a test's own task")],
        ]
        .concat();
        let said = by_hand(&root, &["standalone"], "a list", &env);
        assert!(last(&said).contains(line.as_str()), "{}", said.stderr);
        assert!(
            said.stderr
                .contains("Lane: new | changed | mended | standing"),
            "{}",
            said.stderr
        );
        assert_eq!(
            said.stderr.contains("\n    Map: "),
            table,
            "{}",
            said.stderr
        );
        assert!(
            !said.stderr.contains("\n    Measurement: "),
            "{}",
            said.stderr
        );
    }
    // the line as printed is asked for the same again, and files once it is filled in
    let unfilled = typed(
        "Move, <what the work is on>",
        "Move: <the sort of work>, <its type>: <the sort of work>",
    );
    let again = by_hand(&root, &["standalone"], "a list", &unfilled);
    assert!(last(&again).contains(&move_alone), "{}", again.stderr);
    let whole = typed("Move, Lane", "Move: split, Lane: changed");
    let filed = by_hand(&root, &["standalone"], "a list", &whole);
    assert_eq!(filed.code, 0, "{}", filed.stderr);
}

// Would catch the filings of 2026-12-26 again that gave no type, took the one their line was said to show and were refused for it, standing alone.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_filing_with_no_type_is_told_which_types_do_not_stand_alone() {
    let (_dir, root) = laid("asks-no-type");
    let title = "a list renamed";
    let said = by_hand(&root, &["standalone"], title, &typed("", ""));
    for told in [
        "its line shows TYPE=\"Move, <what the work is on>\"; Speed-up, Token-efficiency and Move say what is done, so give",
        "\n    Lane: new | changed | mended | standing\n",
        "\n    Move: moved or renamed | split | deleted\n",
    ] {
        assert!(said.stderr.contains(told), "{told}: {}", said.stderr);
    }
    let places = "TYPE='<what the work is on, and Move>' SORT='<the sort of work>' ";
    assert!(last(&said).contains(places), "{}", said.stderr);
    let unfilled = typed("<what the work is on, and Move>", "<the sort of work>");
    let again = by_hand(&root, &["standalone"], title, &unfilled);
    assert_eq!(again.stderr, said.stderr);
    let whole = typed("Lane, Move", "Lane: changed, Move: moved or renamed");
    let filed = by_hand(&root, &["standalone"], title, &whole);
    assert_eq!(filed.code, 0, "{}", filed.stderr);
}

// Would catch: a kind that is asked other fields still told one at a time; and a line printed for a program, or
// where nothing is missing.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_docs_task_and_a_speed_up_are_told_all_too() {
    let (_dir, root) = laid("asks-forms");
    super::research::judged(&root);
    let nine = ["9001"];
    let docs = by_hand(&root, &nine, "a page", &[("TASK_KIND", "docs/tooling")]);
    assert_eq!(last(&docs), "make task-add F='9001' KIND='docs/tooling' PRIORITY='<first, last: reason, or no>' RESEARCH='<sources, physical or rendering>' TYPE='<what the work is on>' SORT='<the sort of work>' RULE='<serves, changes or adds IDENT.rule, or none: why>' FIGURES='<each figure and its method>' POPULATION='<what is counted>' BEFORE='<what it must run before>' TITLE='a page'");
    let speed = by_hand(&root, &nine, "a page", &[("TASK_KIND", "speed/tooling")]);
    for place in ["BLOCKING='<", "BENEFIT='<", "LANDS_CODE='<"] {
        assert!(last(&speed).contains(place), "{}", speed.stderr);
    }
    // wrong and not missing: told alone, with no line
    let priced = [("TASK_KIND", "docs/map"), ("TASK_REGRESSES", "T01")];
    let twice = [&priced[..], &ANSWERS[1..4]].concat();
    let checked = [
        ("TASK_FIGURES", "a"),
        ("TASK_POPULATION", "b"),
        ("TASK_BEFORE", "c"),
    ];
    let typed = [("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
    let twice = [&twice[..], &checked, &typed].concat();
    let title = "[regresses: T01] a page";
    let wrong = by_hand(&root, &nine, title, &twice);
    assert!(
        wrong.stderr.contains("REGRESSES= given, and"),
        "{}",
        wrong.stderr
    );
    assert!(
        !wrong.stderr.contains("make task-add F="),
        "{}",
        wrong.stderr
    );
    // a program's filing
    let none = env_of(&[]);
    let two = words(&["9002"]);
    let (carried, _) = super::super::cli_wrote_with(&two, &root, "a find", &none);
    assert_eq!(carried.code, 2);
    assert!(
        !carried.stderr.contains("Run it again"),
        "{}",
        carried.stderr
    );
}

// Would catch: a stand-in kind that is asked no rank, or put beside a tag of the title's own, which would hide what is wrong with it.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one.
#[test]
fn a_stand_in_is_the_kind_asked_most_and_a_title_s_own_tag_stands() {
    use super::super::kind::stand_in;
    assert_eq!(stand_in("t"), "[kind: local/tooling] t");
    assert_eq!(stand_in("[kind: huge/map] t"), "[kind: huge/map] t");
}

// The class marks as the make line has them, with the flag and the variable the recipe hands on.
const MARKS: [(&str, &str, &str); 4] = [
    ("PERF", "--performance", "TASK_PERF"),
    ("BUGFIX", "--bugfix", "TASK_BUGFIX"),
    ("DETECTION", "--detection", "TASK_DETECTION"),
    ("BLOCKING", "--blocking", "TASK_BLOCKING"),
];

// Would catch: a mark given as 0 written on the task, which ranked 29 tasks of 2026-12-25 ahead of ordinary work, and a 1 not written.
// Asserts TASK_IS_ITS_OWN_FILE.mark_yes_or_no.
#[test]
fn a_mark_given_as_0_is_a_no_and_as_1_a_yes() {
    for (value, marked) in [("0", false), (" 0 ", false), ("1", true)] {
        for (name, flag, var) in MARKS {
            let env = [(var, value)];
            let env = env_of(&env);
            let given = super::super::asks::filled(&words(&["9001", flag]), &env);
            assert_eq!(given.contains(&flag.to_owned()), marked, "{name}={value}");
            assert!(super::super::asks::marks_read(&env).is_ok());
        }
    }
}

// Would catch: a mark's other value read as a yes, one of several left untold, and a wrong value changed in the line to run again.
// Asserts TASK_IS_ITS_OWN_FILE.mark_yes_or_no.
#[test]
fn a_mark_given_as_any_other_value_is_refused() {
    let (_dir, root) = laid("asks-marks");
    let env = MARKS.map(|(_, _, var)| (var, "no"));
    let args = [&["9001"][..], &MARKS.map(|(_, flag, _)| flag)].concat();
    let said = by_hand(&root, &args, "a page", &env);
    assert_eq!(said.code, 2);
    let why = "- PERF=no, DETECTION=no, BLOCKING=no: give 1 for yes, 0 for no\n";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    for given in ["PERF='no'", "DETECTION='no'", "BLOCKING='no'"] {
        assert!(last(&said).contains(given), "{}", said.stderr);
    }
}

// Would catch: a mark whose value the recipe keeps to itself, so that a 0 comes through as the bare flag, a yes.
// Asserts TASK_IS_ITS_OWN_FILE.mark_yes_or_no.
#[test]
fn the_recipe_hands_on_each_mark_with_its_value() {
    let makefile = include_str!("../../../../../../../scripts/make/tasks.mk");
    for (name, flag, var) in MARKS {
        for part in [
            format!("task-add: export {var} = $({name})\n"),
            format!("$(if $({name}),{flag},)"),
        ] {
            assert!(makefile.contains(&part), "{part}");
        }
    }
}
