// `make task-add` writes the questions of a task's types into its file, by the sort of work the filing says it is.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;

use super::own_file::{
    changed, file, put_lists, refused, world, HOOK_SORTS, KIND, STANDALONE, UNTYPED,
};
use super::{landed, words};
use crate::tests::env_of;

const ANSWER: &str = "**Answer**: <";

// [`world`] in the features' new layout, with the pages of the lists.
pub(super) fn laid(tag: &str) -> (karo_gate_task_tree::told::Told, PathBuf) {
    let (dir, root) = world(tag);
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    task_files(&root.join("specs/open/features/9002-y"), "- [ ] T01 one\n");
    put_lists(&root);
    landed(&root);
    (dir, root)
}

// The file of the standalone task `id`.
pub(super) fn text(root: &Path, id: &str) -> String {
    std::fs::read_to_string(root.join(format!("{STANDALONE}/{id}.md"))).unwrap()
}

// Would catch: a hook's or a measurement's task filed with no questions, or with those of other work; and a list attached to a type whose
// list is not in force.
#[test]
fn a_filing_writes_the_questions_its_sort_of_work_is_asked() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-filed");
    let both = [
        KIND,
        ("TASK_TYPE", "Hook, Measurement"),
        ("TASK_SORT", "quick count,\nsmall change: 10"),
        ("TASK_RULE", "none: a test's own filing"),
    ];
    let (said, _) = file(&root, &[], "t", &both);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let filed = text(&root, "S1");
    for heading in [
        "\n\n### S1 Questions: Hook, small change: 10 (docs/process/question-lists/hooks.md)\n\n",
        "\n\n### S1 Questions: Measurement, quick count (docs/process/question-lists/measurements.md)\n\n",
    ] {
        assert!(filed.contains(heading), "{filed}");
    }
    assert_eq!(filed.matches(ANSWER).count(), 3 + 2 + 4, "{filed}");
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first: the aim is asked once, ahead of both lists
    let aim = "### S1 Questions: Aim, any work (docs/process/question-lists/aim.md)";
    let at = |words: &str| filed.find(words).unwrap();
    assert_eq!(filed.matches("Questions: Aim").count(), 1, "{filed}");
    assert!(at(aim) < at("### S1 Questions: Hook"), "{filed}");
    // the header names the lists, so that one taken out is missed; and no place asks for the trial's notes
    assert!(
        filed.contains("\nquestions: Aim, Hook, Measurement\n"),
        "{filed}"
    );
    assert!(!filed.contains("**Trial**") && !filed.contains("**What this list cost**"));
    // its section is the stub alone, so it owes no plan review yet
    let section = filed.split_once("\n---\n").unwrap().1;
    let left = karo_gate_plan::plan::template::without_stub(section, "S1").unwrap();
    assert_eq!(left.unwrap().trim(), "");

    // one word serves each list that has it, and a list may be named for its own
    for (id, types, sort, heads) in [
        (
            "S2",
            "Hook, Rule text",
            "changed",
            ["Hook, changed (", "Rule text, changed ("],
        ),
        (
            "S3",
            "Hook, Rule text",
            "rule text: changed, new",
            ["Hook, new (", "Rule text, changed ("],
        ),
        (
            "S4",
            "Research, Lane",
            "a finding, new, changed",
            ["Lane, new and changed (", "Research, a finding ("],
        ),
    ] {
        let env = [KIND, ("TASK_TYPE", types), ("TASK_SORT", sort)];
        let (said, _) = file(&root, &[], "t", &env);
        assert_eq!(said.code, 0, "{}", said.stderr);
        for head in heads {
            assert!(
                text(&root, id).contains(&format!("### {id} Questions: {head}")),
                "{head}"
            );
        }
    }
}

// Would catch: a filing whose questions cannot be told apart let through with none, and a mistyped sort dropped in silence.
#[test]
fn a_sort_not_said_or_not_known_is_refused_with_the_sorts() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-refused");
    let before = changed(&root);
    let ask = "its questions go by the sort of work it is (502 T04): give SORT=, one of";
    let hook = [KIND, ("TASK_TYPE", "Hook")];
    refused(&root, &[], "t", &hook, &format!("{ask} {HOOK_SORTS}\n"));
    let both = [
        KIND,
        ("TASK_TYPE", "Hook, Measurement"),
        ("TASK_SORT", "changed"),
    ];
    refused(
        &root,
        &[],
        "t",
        &both,
        &format!("{ask} Measurement: one figure | "),
    );
    let none = [KIND, ("TASK_TYPE", "Hook, Measurement")];
    refused(
        &root,
        &[],
        "t",
        &none,
        "question-lists/hooks.md); and one of Measurement: one figure | ",
    );
    let odd = [KIND, ("TASK_TYPE", "Hook"), ("TASK_SORT", "changed, odd")];
    let no_sort = "is no sort of work of a question list its type attaches";
    refused(
        &root,
        &[],
        "t",
        &odd,
        &format!("SORT=: `odd` {no_sort}: {HOOK_SORTS}\n"),
    );
    // of two lists, how each one's sort is given
    let odd = [
        KIND,
        ("TASK_TYPE", "Hook, Move"),
        ("TASK_SORT", "deleted; new"),
    ];
    let form = "(docs/process/question-lists/moves.md); one for each, as SORT=\"Lane: changed, Move: split\"\n";
    refused(&root, &[], "t", &odd, form);
    // two sorts that two lists both have: which is whose is not said
    let two = [
        KIND,
        ("TASK_TYPE", "Hook, Rule text"),
        ("TASK_SORT", "new, changed"),
    ];
    refused(
        &root,
        &[],
        "t",
        &two,
        "SORT=: `new, changed` can be read two ways",
    );
    // and beside it a sort that is none, and the list that has none yet
    let all = [
        KIND,
        ("TASK_TYPE", "Hook, Lane, Move"),
        ("TASK_SORT", "changed, new, odd"),
    ];
    for told in [
        "SORT=: `changed, new, odd` can be read two ways",
        ": say whose each is, and `odd` is no sort of work of a question list its type attaches: Hook: ",
        "; and one of Move: moved or renamed | split | deleted (docs/process/question-lists/moves.md); one for each, as ",
    ] {
        refused(&root, &[], "t", &all, told);
    }
    std::fs::write(root.join("docs/process/question-lists/hooks.md"), [0xff]).unwrap();
    refused(
        &root,
        &[],
        "a hook",
        &[KIND, UNTYPED],
        "what the work is on beside them, and SORT=, one for each type given that is listed here, as SORT=\"Lane: changed, Move: split\":\n    Lane: ",
    );
    refused(
        &root,
        &[],
        "t",
        &hook,
        "docs/process/question-lists/hooks.md: ",
    );
    assert_eq!(changed(&root), before);
}

// Would catch a refusal that breaks off, or lists nothing, where no list's page reads.
// Asserts TASK_IS_ITS_OWN_FILE.refused_in_one, QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
#[test]
fn with_no_page_to_read_the_sorts_are_told_by_their_folder() {
    let (_dir, root) = world("questions-pageless");
    let said = super::super::questions::table(&root.join("none"), None);
    assert_eq!(
        said,
        ", and SORT=, of the sorts its types' pages in docs/process/question-lists/ list"
    );
}

// How many questions a list's text holds: counted, so that one added to a page turns no test here red.
fn questions(page: &str) -> usize {
    page.lines()
        .filter_map(|l| l.strip_prefix("## ")?.split_once(". "))
        .filter(|(n, _)| n.parse::<u32>().is_ok())
        .count()
}

// Would catch: a speed task asked the old checklist, or both it and the list; one of another type asked neither; the list written twice, or a
// filer told to add the questions the filing has just written; and a PERF=1 task the scheduler does not know for performance work.
#[test]
fn a_speed_task_is_asked_the_speed_up_list_and_never_the_old_checklist() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-speed");
    let gain = ("TASK_BENEFIT", "1 min/day, GUESS");
    let perf = &["--performance"][..];
    let page =
        std::fs::read_to_string(root.join("docs/process/question-lists/speed-ups.md")).unwrap();
    let (common, map) = page
        .split_once("\n# Two more, for map work alone\n")
        .unwrap();
    let (common, map) = (questions(common), questions(map));
    assert!(common > 0 && map > 0, "{common} {map}");
    for (n, (words, types, sort, work, answers, no)) in [
        (
            perf,
            "Lane",
            "changed",
            "other work",
            common,
            "no: it only measures",
        ),
        (perf, "Lane, Speed-up", "changed", "other work", common, ""),
        (
            perf,
            "Map, Speed-up",
            "a claim alone",
            "map work",
            common + map,
            "",
        ),
        (
            &[][..],
            "Lane, Speed-up",
            "changed",
            "other work",
            common,
            "",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let rule = ("TASK_RULE", "none: a test's own filing");
        let kinds = [("TASK_TYPE", types), ("TASK_SORT", sort), rule];
        let env = [&[KIND, gain, ("TASK_SPEEDUP", no)][..], &kinds].concat();
        let (said, _) = file(&root, words, "t", &env);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""), "{types}");
        let filed = text(&root, &format!("S{}", n + 1));
        let heading = format!("Questions: Speed-up, {work} (");
        assert_eq!(filed.matches(&heading).count(), 1, "{filed}");
        let (_, speed) = filed.split_once(&heading).unwrap();
        assert_eq!(speed.matches(ANSWER).count(), answers, "{types}");
        assert!(!filed.contains("Performance checklist"), "{filed}");
        assert_eq!(
            filed.contains("\nperf: yes\n"),
            !words.is_empty(),
            "{filed}"
        );
    }
    // a sort is no word of this list's
    let sort = [
        KIND,
        ("TASK_TYPE", "Lane, Speed-up"),
        ("TASK_SORT", "map work"),
    ];
    let none = "SORT=: `map work` is no sort of work of a question list its type attaches: ";
    refused(&root, &[], "t", &sort, none);
    let both = [KIND, ("TASK_TYPE", "Hook, Speed-up")];
    let ask = format!("give SORT=, one of {HOOK_SORTS}\n");
    refused(&root, &[], "t", &both, &ask);
}

// Would catch: a tier review's find refused for a sort nobody is asked, and a list written twice.
#[test]
fn a_carry_gets_the_whole_list_and_a_section_that_has_one_no_second() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-carried");
    let nine = words(&["9002"]);
    let (said, _) = super::super::cli_wrote_with(&nine, &root, "a slow hook", &env_of(&[]));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let own = root.join("specs/open/features/9002-y/tasks/F9002.T02.md");
    let filed = std::fs::read_to_string(own).unwrap();
    assert!(
        filed.contains("### T02 Questions: Hook, sort not said ("),
        "{filed}"
    );
    let hooks = std::fs::read_to_string(root.join("docs/process/question-lists/hooks.md")).unwrap();
    assert_eq!(filed.matches(ANSWER).count(), 3 + questions(&hooks));

    put(
        &root,
        "had.md",
        "---\ntype: Hook\n---\n\n### {T} Questions: Hook, new (x)\n\nmine\n",
    );
    let (said, _) = file(&root, &["--section", "had.md"], "t", &[KIND, UNTYPED]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let filed = text(&root, "S1");
    assert!(filed.contains("mine"), "{filed}");
    // the aim is asked of a section that brought its own list
    assert_eq!(filed.matches(ANSWER).count(), 3, "{filed}");
    assert!(filed.contains("\nquestions: Aim, Hook\n"), "{filed}");
}

// Would catch: a type its line or its files show and its filer left out, never said.
#[test]
fn the_types_the_words_show_and_the_filer_left_out_are_told() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed, QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-also");
    let lane = [
        KIND,
        ("TASK_TYPE", "lane"),
        ("TASK_SORT", "changed"),
        ("TASK_FILES", "rust/guard/src/guards/a.rs"),
    ];
    let (said, _) = file(&root, &[], "a landing moved to the end", &lane);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let shown = "task-add: its words also show";
    let add = "where its work is on that too, add it to its file's `type`";
    let pages = "with the questions of docs/process/question-lists/";
    let first = |said: &crate::Reply| said.stderr.lines().next().unwrap().to_owned();
    assert_eq!(
        first(&said),
        format!(
            "{shown} Hook, Move: {add}, {pages}hooks.md and docs/process/question-lists/moves.md"
        )
    );
    let (said, _) = file(&root, &[], "a landing moved to the top", &lane[..3]);
    assert_eq!(
        first(&said),
        format!("{shown} Move: {add}, {pages}moves.md")
    );
}

// Would catch a question newly asked of a filing that the coordinating session's hand-over, or the task a busy day files by itself, does
// not answer: each would be refused, and tried again by hand.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over, COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
#[test]
fn the_hand_over_and_a_busy_day_s_task_are_filed_at_the_first_try() {
    let (_dir, root) = laid("questions-hand-over");
    let printed = karo_lane_facts::hand_over::HAND_OVER;
    let given = printed.strip_prefix("make task-add FORM=file ").unwrap();
    let mut env = Vec::new();
    let mut rest = given;
    while let Some((name, after)) = rest.split_once('=') {
        let (value, left) = match after.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"').unwrap(),
            None => after.split_once(' ').unwrap(),
        };
        env.push((format!("TASK_{}", name.trim()), value.to_owned()));
        rest = left;
    }
    // the place left open is filled in by who runs it
    let bug = env
        .iter_mut()
        .find(|(name, _)| name == "TASK_BUGFIX")
        .unwrap();
    assert!(bug.1.starts_with('<') && bug.1.ends_with('>'), "{}", bug.1);
    bug.1 = "major 2026-12-25".to_owned();
    let title = "the runner starts no builder for 10 minutes, seen in lane.jsonl; not the memory";
    let handed: Vec<(&str, &str)> = env
        .iter()
        .filter(|(k, _)| k != "TASK_TITLE")
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    // it may be told of a second type its words show, which refuses nothing
    let (said, _) = file(&root, &["--bugfix"], title, &handed);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let filed = text(&root, "S1");
    assert!(
        filed.contains("### S1 Questions: Task handling, a fault mended ("),
        "{filed}"
    );

    let busy = karo_lane_facts::busy_day::answers(
        "2026-12-25",
        "was woken 22.8 times an hour without the GM and ran 89.4 commands an hour (the lines: 12 and 80)",
    );
    let title = &busy.iter().find(|(k, _)| *k == "TASK_TITLE").unwrap().1;
    let rest: Vec<(&str, &str)> = busy
        .iter()
        .filter(|(k, _)| *k != "TASK_TITLE")
        .map(|(k, v)| (*k, v.as_str()))
        .collect();
    let (said, _) = file(&root, &[], title, &rest);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(text(&root, "S2").contains("### S2 Questions: Lane, changed ("));
    assert!(text(&root, "S2").contains("\ntype: Lane, Token-efficiency\n"));
}

// Would catch a filing of the watchdog's that `make task-add` refuses, which would then wake the session for the very command it was to spare.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing, TASK_IS_ITS_OWN_FILE.tokens_asked, COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn what_the_watchdog_leaves_is_filed_as_it_stands() {
    let (_dir, root) = laid("questions-watchdog");
    let hook = karo_lane_facts::watch_filing::Filing {
        key: "k".to_owned(),
        mark: "slow-hook a-hooks/part".to_owned(),
        hook: "a-hooks/part".to_owned(),
        title: "a-hooks/part ends in under 3 s: Stop a-hooks/part is slow in 10 of 49 run(s) of the last day, none of them in a stall of the machine: 8.9 s at the longest (session dee7e504, 2026-12-26T02:28:57Z); what it waits for is found first".to_owned(),
        note: "to 2026-12-26T02:44:12Z, past 3 s: slow in 10 of 49 run(s), 60 s of slow runs together".to_owned(),
        asks: "Find it.".to_owned(),
        benefit: "1.0 min/day, the seconds its slow runs took in the day to 2026-12-26T02:44:12Z, by the watchdog".to_owned(),
        ..Default::default()
    };
    let build = karo_lane_facts::watch_filing::Filing {
        mark: "needless-tool-build".to_owned(),
        hook: String::new(),
        benefit: String::new(),
        title: "a builder built a tool its task had not changed: what took it past the kept build is found and mended".to_owned(),
        ..hook.clone()
    };
    // a missed look whose command and measured words speak of tokens, and quote a kind tag (S1997)
    let look = karo_lane_facts::watch_filing::Filing {
        mark: "look S1 A.one works".to_owned(),
        title: "S1 did not do all it was for: `make task-time-turns-and-tokens` is 35.7, builders at the context cap, a [kind: huge/x] tag among them".to_owned(),
        ..build.clone()
    };
    let step = karo_lane_facts::watch_filing::Filing {
        mark: "a builders' step no reader adopted: brief".to_owned(),
        title: "the builders' step \"brief\": take it out of the builders".to_owned(),
        saves_tokens: true,
        ..build.clone()
    };
    for (n, (one, questions)) in [
        (&hook, "Questions: Speed-up"),
        (&build, "Questions: Lane, mended"),
        (&look, "\ntype: Lane\n"),
        (&step, "Questions: Token-efficiency"),
    ]
    .into_iter()
    .enumerate()
    {
        put(&root, "own.md", &one.text());
        let all = one.answers();
        let rest: Vec<(&str, &str)> = all[1..].iter().map(|(k, v)| (*k, v.as_str())).collect();
        let (said, _) = file(&root, &["--section", "own.md"], &all[0].1, &rest);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let filed = text(&root, &format!("S{}", n + 1));
        let head = format!("\n{}\n", one.header());
        assert!(
            filed.contains(&head) && filed.contains(questions),
            "{filed}"
        );
        assert!(filed.contains(&one.note), "{filed}");
    }
    // and its next figures are a note in that task
    let env = env_of(&[("TASK_FOLD_INTO", "S1"), ("TASK_PRIORITY", "no")]);
    let (said, _) = super::super::cli_wrote_with(&[], &root, &hook.note, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let noted = text(&root, "S1");
    assert!(
        noted.contains("folded in: to 2026-12-26T02:44:12Z"),
        "{noted}"
    );
}
