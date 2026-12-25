// The question lists as a task holds them, over the two real pages: which questions each sort of work gets, and which block of a task is a
// list nobody has answered.

use std::path::{Path, PathBuf};

use super::super::lint::decide_findings;
use super::super::template::{stub_block, without_stub, TEMPLATE};
use super::{lists, List, ANSWER, LISTS, PROMPT};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .to_owned()
}

// `list`'s block for `sort`, for task T07.
fn block(list: &List, sort: &str) -> String {
    let mut sorts = vec!["other".to_owned(), sort.to_owned()];
    let out = list.attached(&root(), &mut sorts, false).unwrap().unwrap();
    assert_eq!(sorts, ["other"]);
    out.replace("{T}", "T07")
}

// The numbers of the questions a block holds.
fn numbers(block: &str) -> Vec<usize> {
    let lines = block.lines().filter(|l| l.contains(". **"));
    lines
        .filter_map(|l| l.split_once(". **")?.0.parse().ok())
        .collect()
}

// Would catch: a column of a page's table read wrong, or a lighter way that no longer says what its page does.
#[test]
fn each_sort_of_work_gets_the_questions_its_page_asks_of_it() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing, QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less.
    let [hook, measure] = &LISTS;
    let all: Vec<usize> = (1..=10).collect();
    for (list, sort, asked) in [
        (hook, "New", vec![1, 2, 3, 4, 5, 6, 7, 9, 10]),
        (hook, "changed", all.clone()),
        (hook, "standing", vec![1, 2, 4, 5, 6, 9, 10]),
        (hook, "small change", vec![1]),
        (hook, "Small change: 10 5", vec![1, 5, 10]),
        (measure, "one figure", vec![1, 2, 3, 4, 5, 7, 8, 9, 10]),
        (measure, "two compared", all),
        (measure, "a tool", vec![1, 2, 3, 4, 5, 9, 10]),
        (measure, "quick count", vec![1, 3, 4, 10]),
    ] {
        let block = block(list, sort);
        assert_eq!(numbers(&block), asked, "{sort}");
        for part in [
            "- **SETTLED BY**: ",
            "- **DEEPER WHEN**: ",
            &format!("{ANSWER}{PROMPT}"),
        ] {
            assert_eq!(block.matches(part).count(), asked.len(), "{sort} {part}");
        }
        assert_eq!(
            block.contains("touches as well"),
            sort.to_lowercase().starts_with("small")
        );
        // no link of the page, which would lead nowhere from a task's file
        assert!(!block.contains("](") && !block.contains("What happened"));
    }
    let page = std::fs::read_to_string(root().join(hook.page())).unwrap();
    assert!(page.contains(
        "**A small change to a hook** answers question 1 and the questions the change touches"
    ));
    let page = std::fs::read_to_string(root().join(measure.page())).unwrap();
    assert!(page.contains("**A quick count** answers questions 1, 3, 4 and 10 alone"));
    assert!(
        block(measure, "a tool").contains("1. **What will be decided from it?** (when: before)\n")
    );
    assert!(block(hook, "new").contains(
        "\n1. **Is it needed at all?** What would go wrong without it? Can that still happen?"
    ));
}

// Would catch: a word that is no sort taken for one, a quick count that names more questions, and a small change that names none there is.
#[test]
fn a_word_that_is_no_sort_of_the_list_attaches_nothing() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let [hook, measure] = &LISTS;
    for (list, sort) in [
        (hook, "one figure"),
        (hook, "small change: 11"),
        (hook, "small change ten"),
        (measure, "changed"),
        (measure, "quick count 5"),
    ] {
        let mut sorts = vec![sort.to_owned()];
        let got = list.attached(&root(), &mut sorts, false);
        assert_eq!(got, Ok(None), "{sort}");
        assert_eq!(sorts, [sort]);
    }
    let whole = hook
        .attached(&root(), &mut Vec::new(), true)
        .unwrap()
        .unwrap();
    assert_eq!(numbers(&whole).len(), 10);
    assert!(whole.contains("### {T} Questions: Hook, sort not said ("));
    assert!(whole.contains("**Having fixed the fault we were shown, did we look for others like it?** (asked of: changed)"));
    assert_eq!(
        hook.sorts(&root()).unwrap(),
        "Hook: new | changed | standing | small change <the numbers of the questions it touches> (docs/process/question-lists/hooks.md)"
    );
    assert!(measure
        .sorts(&root())
        .unwrap()
        .contains("one figure | two compared | a tool | quick count ("));
}

#[test]
fn a_type_has_its_list_and_a_section_that_carries_it_is_seen() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let of = |types: &str| lists(types).iter().map(|l| l.of).collect::<Vec<_>>();
    assert_eq!(of("Lane, measurement,hook"), ["Hook", "Measurement"]);
    assert!(of("Lane").is_empty() && of("").is_empty());
    let [hook, measure] = &LISTS;
    let written = hook
        .attached(&root(), &mut vec!["new".to_owned()], false)
        .unwrap()
        .unwrap();
    assert!(hook.carried(&written) && !measure.carried(&written));
}

// Would catch: a page that cannot be read, or whose questions do not match its table, attached as an empty or a short list.
#[test]
fn a_page_that_does_not_read_as_a_list_is_an_error() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let dir = l7r_base::tempdir::TempDir::new("questions-page");
    let hook = &LISTS[0];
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
    }
}

// Would catch: a task just filed read as one whose plan is written, so that it owes a review of questions nobody has answered; and an
// answered list taken for a stub and removed.
#[test]
fn a_list_is_part_of_the_stub_until_a_question_is_answered() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let written = format!(
        "{}{}",
        block(&LISTS[0], "changed"),
        block(&LISTS[1], "a tool")
    );
    let blocks = l7r_base::plan_text::blocks(&written);
    assert_eq!(blocks.len(), 3);
    for (_, text, _) in &blocks[1..] {
        assert!(stub_block("T07", text) && !stub_block("T08", text));
        assert!(stub_block(
            "T07",
            &format!("{text}<!-- plan-archive: T01 moved -->\n")
        ));
        assert!(!stub_block(
            "T07",
            &text.replacen(PROMPT, "the test `x`", 1)
        ));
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
    let dir = l7r_base::tempdir::TempDir::new("questions-lint");
    for (list, sort) in [(&LISTS[0], "changed"), (&LISTS[1], "two compared")] {
        let section = block(list, sort).replace(PROMPT, "the test `x` says it");
        let found = decide_findings(dir.path(), &section, &["T07".to_owned()]);
        assert_eq!(found.len(), 0, "{sort}");
        // an answer is the author's own, and read where it stands
        let section = section.replacen("the test `x` says it", "It has 183 lines.", 1);
        let found = decide_findings(dir.path(), &section, &["T07".to_owned()]);
        let at = section.find("It has 183").unwrap();
        assert_eq!(found.len(), 1, "{sort}");
        assert!(found[0].start.abs_diff(at) < 40, "{sort}");
    }
}
