// The question lists as a task holds them, over the real pages: which questions each sort of work gets, how they are shown, and which
// block of a task is a list nobody has answered.

use std::path::{Path, PathBuf};

use super::super::lint::decide_findings;
use super::super::template::{stub_block, without_stub, TEMPLATE};
use super::{
    every, held, lists, shown, List, AFTER, AFTER_PROMPT, AIM, ANSWER, CHANGE, COST, COST_PROMPT,
    LISTS, PROMPT, TRIAL, TRIAL_PROMPT,
};

pub(in crate::plan) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .to_owned()
}

pub(in crate::plan) fn of(name: &str) -> &'static List {
    let mut all = std::iter::once(&AIM).chain(LISTS);
    all.find(|l| l.of == name).unwrap()
}

// The block of the list of type `name` for `sorts`, for task T07.
pub(in crate::plan) fn block(name: &str, sorts: &[&str]) -> String {
    let out = of(name).attached(&root(), ("", sorts), true).unwrap();
    out.replace("{T}", "T07")
}

// `block` as a task filed before S2681 holds it, with the places of the lists' trial, unfilled.
pub(super) fn with_trial(block: &str) -> String {
    let mut out = String::new();
    let mut lines = block.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        out += line;
        let more = lines.peek().is_some_and(|l| l.starts_with(AFTER));
        if (line.starts_with(ANSWER) && !more) || line.starts_with(AFTER) {
            out += &format!("{TRIAL}{TRIAL_PROMPT}\n");
        }
    }
    out + &format!("\n{COST}{COST_PROMPT}\n")
}

// The numbers of the questions a block holds.
pub(super) fn numbers(block: &str) -> Vec<usize> {
    let lines = block.lines().filter(|l| l.contains(". **"));
    lines
        .filter_map(|l| l.split_once(". **")?.0.parse().ok())
        .collect()
}

// Would catch: a column of a page's table read wrong, a question named as touched left out, or a lighter way that no longer says what its
// page does.
#[test]
fn each_sort_of_work_gets_the_questions_its_page_asks_of_it() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing, QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less.
    let all: Vec<usize> = (1..=10).collect();
    let compared: Vec<usize> = (1..=11).collect();
    for (name, sorts, asked) in [
        ("Hook", &["New"][..], vec![1, 2, 3, 4, 5, 6, 7, 9, 10]),
        ("Hook", &["changed"], all.clone()),
        ("Hook", &["standing"], vec![1, 2, 4, 5, 6, 9, 10]),
        ("Hook", &["small change"], vec![1]),
        ("Hook", &["Small change: 10 5"], vec![1, 5, 10]),
        (
            "Measurement",
            &["one figure"],
            vec![1, 2, 3, 4, 5, 7, 8, 9, 10, 11],
        ),
        (
            "Measurement",
            &["an analysis"],
            vec![1, 2, 3, 4, 5, 7, 8, 9, 10, 11],
        ),
        ("Measurement", &["two compared"], compared),
        ("Measurement", &["quick count"], vec![1, 3, 4, 10]),
        ("Measurement", &["quick count: 11"], vec![1, 3, 4, 10, 11]),
        ("Check", &["changed"], vec![1, 2, 5]),
        ("Check", &["changed: 4 6"], vec![1, 2, 4, 5, 6]),
        ("Check", &["small change 3"], vec![1, 3, 5]),
        ("Lane", &["mended"], vec![3, 6, 7]),
        (
            "Task handling",
            &["a fault mended", "an order or a limit"],
            vec![1, 2, 4, 6, 7, 8, 9, 10],
        ),
        ("Review", &["told"], vec![2, 4, 5, 6, 8, 9, 10]),
        ("Rule text", &["put right"], vec![2, 4, 5]),
        ("Move", &["moved or renamed"], vec![1, 2, 3, 4, 5, 8]),
    ] {
        let block = block(name, sorts);
        assert_eq!(numbers(&block), asked, "{name} {sorts:?}");
        assert_eq!(
            block.matches(&format!("{ANSWER}{PROMPT}\n")).count(),
            asked.len()
        );
        assert!(!block.contains(TRIAL) && !block.contains(COST), "{name}");
        let after = block.matches(&format!("{AFTER}{AFTER_PROMPT}\n")).count();
        assert_eq!(after, block.matches("(when: both)\n").count(), "{name}");
    }
    let says = |name: &str, words: &str| {
        let page = std::fs::read_to_string(root().join(of(name).page())).unwrap();
        assert!(page.contains(words), "{words}");
    };
    says(
        "Hook",
        "**A small change to a hook** answers question 1 and the questions the change touches",
    );
    says(
        "Measurement",
        "**A quick count** answers questions 1, 3, 4 and 10 alone, and 11 as well where it reports a cost",
    );
    says(
        "Check",
        "**A small change to a check** answers questions 1 and 5 and those the change touches",
    );
    let touches = "touches as well, added here in the same form.";
    assert!(block("Check", &["changed"]).contains(touches));
    assert!(!block("Check", &["new"]).contains(touches));
    let two = block("Task handling", &["A fault mended", "an order or a limit"]);
    let heading = "### T07 Questions: Task handling, a fault mended and an order or a limit (docs/";
    assert!(two.contains(heading), "{two}");
    assert!(two.contains(" Asked: 1, 2, 4, 6, 7, 8, 9, 10.\n"));
}

// Would catch: a word that is no sort taken for one, a quick count that names a question there is not, a small change that names none there is, and
// one list's sort given to another.
#[test]
fn a_list_takes_its_own_sorts_and_no_other_word() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let takes = |name: &str, given: &[&str]| -> Vec<(usize, String, bool)> {
        let given: Vec<String> = given.iter().map(|s| (*s).to_owned()).collect();
        let took = of(name).takes(&root(), &given).unwrap();
        took.into_iter()
            .map(|(at, s, own)| (at, s.to_owned(), own))
            .collect()
    };
    for (name, sort) in [
        ("Hook", "one figure"),
        ("Hook", "small change: 11"),
        ("Hook", "small change ten"),
        ("Hook", "changed 4"),
        ("Hook", "Check: changed"),
        ("Measurement", "quick count 12"),
    ] {
        assert_eq!(takes(name, &[sort]), [], "{sort}");
    }
    let given = ["one figure", "changed", "hook: Small change: 5"];
    assert_eq!(
        takes("Rule text", &given),
        [(1, "changed".to_owned(), false)]
    );
    let own = (2, "Small change: 5".to_owned(), true);
    assert_eq!(takes("Hook", &given), [own]);
    assert_eq!(
        of("Hook").sorts(&root()).unwrap().unwrap(),
        "Hook: new | changed | standing | small change <the numbers of the questions it touches> (docs/process/question-lists/hooks.md)"
    );
    let sorts = of("Check").sorts(&root()).unwrap().unwrap();
    assert!(sorts.starts_with(
        "Check: new | changed <the numbers of the questions it touches> | standing |"
    ));
    let whole = of("Hook").attached(&root(), ("", &[]), true).unwrap();
    assert_eq!(numbers(&whole).len(), 10);
    assert!(whole.contains("### {T} Questions: Hook, sort not said ("));
    assert!(whole.contains(
        "\n1. **Is it needed at all?** (asked of: new, changed, standing, small change)\n"
    ));
}

// The Speed-up list goes by the types: a task of the maps is asked two questions more, and no sort is asked for or taken.
// Would catch: a tooling speed-up asked how its work grows with a settlement, a map one not asked it, either not asked what it should take, and a comment of the page written
// into a task.
#[test]
fn a_speed_up_is_asked_by_its_types_whether_or_not_it_is_map_work() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let speed = of("Speed-up");
    let other: Vec<usize> = (1..=9).chain([12]).collect();
    for (types, sort, asked) in [
        ("Lane, Speed-up", "other work", other.clone()),
        ("", "other work", other),
        ("map,Speed-up", "map work", (1..=12).collect()),
    ] {
        let block = speed
            .attached(&root(), (types, &["map work"]), false)
            .unwrap();
        assert_eq!(numbers(&block), asked, "{types}");
        let should =
            "\n12. **What should the work take, and how far from that is it?** (when: both)\n";
        assert!(block.contains(should), "{block}");
        let heading = format!(
            "### {{T}} Questions: Speed-up, {sort} (docs/process/question-lists/speed-ups.md)"
        );
        assert!(block.contains(&heading), "{block}");
        assert!(!block.contains("PROCESS:") && !block.contains("]("));
        assert!(!block.contains("touches as well") && !block.contains("asked of"));
        assert!(stub_block("T07", block.replace("{T}", "T07").trim_start()));
    }
    assert_eq!(speed.sorts(&root()), Ok(None));
    assert_eq!(
        speed.takes(&root(), &["map work".to_owned()]),
        Ok(Vec::new())
    );
    let page = std::fs::read_to_string(root().join(speed.page())).unwrap();
    assert!(page.contains("whose types name both Map and Speed-up is map work"));

    // a table with no column for the work the types show
    let dir = karo_os::tempdir::TempDir::new("questions-speed");
    let path = dir.path().join(speed.page());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, page.replace("| Map work |", "| Maps |")).unwrap();
    let got = speed.attached(dir.path(), ("Map", &[]), true);
    let why = "docs/process/question-lists/speed-ups.md: its table has no column `map work`";
    assert_eq!(got, Err(why.to_owned()));
}

// Would catch: a type of work with no list, and a list whose name is no type.
#[test]
fn every_type_has_its_list_and_a_section_that_carries_it_is_seen() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let all = karo_records::features::work_type::all();
    let elsewhere = karo_project::testkit::elsewhere("question lists");
    for list in LISTS {
        assert!(all.contains(list.of), "{}", list.of);
        let there = root().join(list.page()).is_file();
        let its = elsewhere.iter().any(|e| e == list.of);
        assert!(there || its, "{}", list.of);
    }
    let types = all.split_once(" of ").unwrap().1;
    let types = types.split_once(", parted by").unwrap().0;
    assert_eq!(types.split(", ").count(), LISTS.len(), "{all}");
    let named = |types: &str| {
        lists(&root(), types)
            .iter()
            .map(|l| l.of)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        named("Lane, measurement,hook"),
        ["Aim", "Hook", "Lane", "Measurement"]
    );
    assert!(named("Other").is_empty() && named("").is_empty());
    let written = of("Hook").attached(&root(), ("", &["new"]), true).unwrap();
    assert!(of("Hook").carried(&written) && !of("Measurement").carried(&written));
    assert!(held(&written) && !held("### T07 Questions: mine\n"));
}

// Would catch: a filing refused, or given an empty list, for a type whose page the repository does not hold.
#[test]
fn a_list_whose_page_is_not_there_is_no_list() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let dir = karo_os::tempdir::TempDir::new("questions-no-page");
    let named = |types: &str| -> Vec<&str> {
        let of = lists(dir.path(), types);
        of.iter().map(|l| l.of).collect()
    };
    assert_eq!(named("Map, Lane"), Vec::<&str>::new());
    for of in ["Aim", "Lane"] {
        let page = dir.path().join(self::of(of).page());
        std::fs::create_dir_all(page.parent().unwrap()).unwrap();
        std::fs::write(page, "").unwrap();
    }
    assert_eq!(named("Map, Lane"), ["Aim", "Lane"]);
    assert_eq!(named("Map"), Vec::<&str>::new());
}

// Would catch: a type whose tasks are not asked the three questions of the aim, or not first, a list written later among them; one asked them
// twice, or by a sort its filer must say; and the wording that asks whether a fault is hidden lost.
#[test]
fn whatever_its_types_a_task_with_a_list_is_asked_the_aim_first_and_once() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first.
    let aims = |types: &str| -> Vec<usize> {
        let of = lists(&root(), types).into_iter().enumerate();
        of.filter(|(_, l)| l.of == "Aim").map(|(n, _)| n).collect()
    };
    for list in every(&root()).filter(|l| l.of != AIM.of) {
        assert_eq!(aims(list.of), [0], "{}", list.of);
        assert_eq!(aims(&format!("{}, Hook, Lane", list.of)), [0]);
    }
    assert_eq!(of("Aim").sorts(&root()), Ok(None));
    for types in ["Hook", "Lane, Move"] {
        let asked = of("Aim").attached(&root(), (types, &[]), true).unwrap();
        assert_eq!(numbers(&asked), [1, 2, 3]);
        assert!(asked.contains("### {T} Questions: Aim, any work ("));
        assert!(asked
            .contains("**Does the change take the cause away, or leave it broken and hide it?**"));
        assert!(!asked.contains(TRIAL) && !asked.contains(COST));
        let seen = shown(&root(), &asked);
        assert_eq!(seen.matches("   - **SETTLED BY**: ").count(), 3);
    }
}

// Would catch: a page that cannot be read, or whose questions do not match its table, attached as an empty or a short list.
#[test]
fn a_page_that_does_not_read_as_a_list_is_an_error() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let dir = karo_os::tempdir::TempDir::new("questions-page");
    let hook = of("Hook");
    assert!(hook
        .sorts(dir.path())
        .unwrap_err()
        .starts_with("docs/process/question-lists/hooks.md: "));
    let path = dir.path().join(hook.page());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let table = "| # | The question | New |\n|---|---|---|\n| 1 | a | yes |\n";
    for text in [
        "words alone\n".to_owned(),
        table.to_owned(),
        format!("{table}\n## 1. A?\n\n- **SETTLED BY**: a look.\n"),
        "| # | The question | When |\n|---|---|---|\n| 1 | a | now |\n\n## 1. A?\n\n- **SETTLED BY**: a.\n- **DEEPER WHEN**: b.\n".to_owned(),
    ] {
        std::fs::write(&path, text).unwrap();
        assert!(hook.sorts(dir.path()).unwrap_err().contains("do not read as a question list's"));
        assert!(hook.attached(dir.path(), ("", &[]), true).is_err());
        assert!(hook.takes(dir.path(), &[]).is_err());
    }
}

// Would catch: a task just filed read as one whose plan is written, so that it owes a review of questions nobody has answered; and an
// answered list taken for a stub and removed.
#[test]
fn a_list_is_part_of_the_stub_until_a_place_is_filled() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let written = format!(
        "{}{}",
        block("Hook", &["changed"]),
        with_trial(&block("Measurement", &["a tool"]))
    );
    let blocks = karo_os::plan_text::blocks(&written);
    assert_eq!(blocks.len(), 3);
    // the second as a task filed before S2681 holds it
    for (_, text, _) in &blocks[1..] {
        assert!(stub_block("T07", text) && !stub_block("T08", text));
        assert!(stub_block(
            "T07",
            &format!("{text}<!-- plan-archive: T01 moved -->\n")
        ));
        for prompt in [PROMPT, TRIAL_PROMPT, COST_PROMPT] {
            let filled = text.replacen(prompt, "the test `x`", 1);
            assert_eq!(stub_block("T07", &filled), !text.contains(prompt));
        }
        assert!(!stub_block("T07", &format!("{text}A note.\n")));
    }
    let stub = TEMPLATE.replace("{T}", "T07");
    let plan = format!("# Plan\n\n{stub}{written}");
    assert_eq!(
        without_stub(&plan, "T07"),
        Ok(Some("# Plan\n\n".to_owned()))
    );
    assert_eq!(
        without_stub(&plan.replacen(PROMPT, "the test `x`", 1), "T07"),
        Err(())
    );
}

// Would catch: a list whose own words `make decide` refuses, which whoever answers it cannot mend.
#[test]
fn the_words_of_the_lists_pass_the_plan_lint() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let dir = karo_os::tempdir::TempDir::new("questions-lint");
    for list in every(&root()).chain([&CHANGE]) {
        let filed = list.attached(&root(), ("", &[]), true).unwrap();
        let section = with_trial(&filed)
            .replace("{T}", "T07")
            .replacen(PROMPT, "the test `x` says it", 1)
            .replace(COST_PROMPT, "12 minutes and 3,000 tokens");
        let found = decide_findings(dir.path(), &section, &["T07".to_owned()]);
        assert_eq!(found.len(), 0, "{}", list.of);
        // an answer is the author's own, and read where it stands
        let section = section.replacen("the test `x` says it", "It has 183 lines.", 1);
        let found = decide_findings(dir.path(), &section, &["T07".to_owned()]);
        let at = section.find("It has 183").unwrap();
        assert_eq!(found.len(), 1, "{}", list.of);
        assert!(found[0].start.abs_diff(at) < 40, "{}", list.of);
    }
}

// Would catch: a file of three types over the size bar on a .md file (20,000 bytes) once its questions are answered.
#[test]
fn the_three_longest_lists_leave_most_of_a_file_for_the_answers() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let whole = |l: &List| l.attached(&root(), ("", &[]), true).unwrap().len();
    let mut sizes: Vec<usize> = every(&root()).map(whole).collect();
    sizes.sort_unstable();
    let three: usize = sizes.iter().rev().take(3).sum();
    let filed = TEMPLATE.len() + three + whole(of("Aim")) + whole(&CHANGE);
    assert!(filed < 14_200, "{filed} {sizes:?}");
}

// Would catch: a question shown with no word of what settles it, or with another list's.
#[test]
fn a_shown_list_has_what_settles_each_question_under_it() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let text = format!(
        "1. **Not a question.** x\n{}\n### T07 Approach\n\n1. **Mine.** x\n",
        block("Hook", &["new"])
    );
    let seen = shown(&root(), &text);
    assert_eq!(seen.matches("   - **SETTLED BY**: ").count(), 9);
    assert_eq!(seen.matches("   - **DEEPER WHEN**: ").count(), 9);
    assert!(seen.contains(
        "\n1. **Is it needed at all?**\n   What would go wrong without it? Can that still happen?"
    ));
    assert!(!seen.contains("](") && !seen.contains("What happened"));
    let nowhere = karo_os::tempdir::TempDir::new("questions-shown");
    assert_eq!(shown(nowhere.path(), &text), text);
}

// Would catch: a builder shown the empty places of the lists' trial, which nothing asks for since it was read, or a filled one hidden.
#[test]
fn a_place_of_the_trial_is_shown_only_where_it_is_filled() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let bare = block("Hook", &["new"]);
    let old = with_trial(&bare);
    assert_eq!(old.matches(TRIAL).count(), 9);
    let seen = shown(&root(), &old);
    assert_eq!(seen.trim_end(), shown(&root(), &bare).trim_end());
    let filled = old
        .replacen(TRIAL_PROMPT, "yes; no", 1)
        .replace(COST_PROMPT, "6 minutes");
    let seen = shown(&root(), &filled);
    assert_eq!(seen.matches(TRIAL).count(), 1);
    assert!(seen.contains(&format!("{COST}6 minutes")));
}
