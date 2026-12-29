// What `make carry` leaves to a person: it asks only the rules a decision settles, and stops on any other conflict with nothing resolved,
// though the filing's rules resolve it.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::super::super::tests::has;
use super::super::decided::UNDECIDED;
use super::super::pick::{pick, Lines, Picked};
use super::super::Rules;
use super::{carried, commit, trees, with_line, TASKS_MD};
use karo_gate_land_base::testkit::TASKS;

const PLAN: &str = "specs/open/features/451-x/plan.md";
const PART: &str = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
const MARK: &str = "<!-- plan-archive: archived 2026-12-25 -->\n";

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

// A plan of an opening and the sections `texts` of T1, T2 and on.
fn plan(texts: &[&str]) -> String {
    let sections = texts
        .iter()
        .map(|t| format!("### {t}\n\n{t} words\n\nmore\n\nmore\n\n"));
    format!("# Plan\n\n{}", sections.collect::<String>())
}

// Catches a carry that commits its own merge of a file no decision gives a rule for: each such conflict stops, its path named, with HEAD,
// the index and every file as the pick left them, a decided one beside it included. The filing's rules, asked of the same commit after,
// resolve it.
#[test]
fn a_conflict_no_decision_settles_stops_though_the_filing_resolves_it() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let request = |day: &str| format!("# Request\n\n## {day}\n\nwords\n");
    let bullets = |last: &str| format!("# Notes\n\n- one\n{last}");
    let target = |name: &str| {
        format!(
            "a:  ## [project] a\n\t@true\n\n.PHONY: {name}\n{name}:  ## [project] b\n\t@true\n\n"
        )
    };
    for (n, (path, [base, ours, theirs])) in [
        // each side adds a section at one place
        (
            PLAN,
            [
                plan(&["T1 (a)"]),
                plan(&["T1 (a)", "T2 (b)"]),
                plan(&["T1 (a)", "T3 (c)"]),
            ],
        ),
        (
            "specs/open/features/451-x/request.md",
            [
                "# Request\n".to_owned(),
                request("Monday"),
                request("Tuesday"),
            ],
        ),
        (
            "docs/log.jsonl",
            ["1\n".to_owned(), "1\n2\n".to_owned(), "1\n3\n".to_owned()],
        ),
        (
            "docs/notes.md",
            [bullets(""), bullets("- ours\n"), bullets("- theirs\n")],
        ),
        (
            "Makefile",
            [
                "a:  ## [project] a\n\t@true\n\n".to_owned(),
                target("ours"),
                target("theirs"),
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (_dir, root, builder) = trees(&format!("carry-undecided-{n}"));
        commit(&root, "the base", &[(path, &base)]);
        git(&builder, &["merge", "-q", "--ff-only", "main"]);
        commit(
            &builder,
            "T269: built",
            &[(path, &theirs), (TASKS_MD, &with_line("T269"))],
        );
        commit(
            &root,
            "landed first",
            &[(path, &ours), (TASKS_MD, &with_line("T270"))],
        );
        let head = git(&root, &["rev-parse", "HEAD"]);
        let (code, out, err) = carried(&root, &builder);
        assert_eq!((code, out.as_str()), (2, ""), "{path}: {err}");
        has(
            &err,
            &format!("does not resolve, in {path} ({UNDECIDED}) - nothing was resolved\n"),
        );
        assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
        let mut unmerged = [path, TASKS_MD];
        unmerged.sort_unstable();
        let asked = ["diff", "--name-only", "--diff-filter=U"];
        assert_eq!(git(&root, &asked), unmerged.join("\n"));
        assert!(read(&root, TASKS_MD).contains("<<<<<<<"));

        git(&root, &["cherry-pick", "--abort"]);
        let sha = git(&builder, &["rev-parse", "HEAD"]);
        let filed = pick(&root, &sha, Lines::Kept, Rules::Every).unwrap();
        assert!(matches!(filed, Picked::Done { .. }), "{path}");
    }
}

// Catches a carry that lets the tick's rule choose between two sides of one task line: the ticked line and the edited one stop.
#[test]
fn a_task_ticked_on_one_side_and_edited_on_the_other_stops() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let (_dir, root, builder) = trees("carry-ticked");
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let edited = TASKS.replace("T9 nine", "T9 [speed] nine");
    commit(&builder, "T9: ticked", &[(TASKS_MD, &ticked)]);
    commit(&root, "T9 tagged", &[(TASKS_MD, &edited)]);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        &format!("in {TASKS_MD} ({}) - nothing", super::super::CHANGED),
    );
}

// Catches a carry that merges or regenerates a file written from others, or merges a feature's archive index: each is named as a stop.
#[test]
fn a_generated_file_and_an_archive_s_index_are_left_to_a_person() {
    let (_dir, root, builder) = trees("carry-generated");
    let paths = [
        "docs/generated/make-targets.html",
        "docs/process/HELD_RULE/ident.json",
        "docs/process/HELD_RULE/refs.json",
        "specs/open/features/451-x/archive/index.json",
    ];
    let side = |text: &'static str| paths.map(|p| (p, text));
    commit(&root, "the base", &side("{}\n"));
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(&builder, "T269: built", &side("{\"theirs\": 1}\n"));
    commit(&root, "landed first", &side("{\"ours\": 1}\n"));
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    for path in paths {
        assert_eq!(
            err.matches(&format!("{path} ({UNDECIDED})")).count(),
            1,
            "{err}"
        );
    }
    assert_eq!(
        git(&root, &["diff", "--name-only", "--diff-filter=U"]),
        paths.join("\n")
    );
}

// The archived section of T2, its part committed by the builder, who took it out of the plan, while the clone edited it there. The
// builder's plan holds `theirs`, the clone's `ours`, and each side commits `more` too.
fn archived(
    tag: &str,
    [ours, theirs]: [&str; 2],
    more: [&[(&str, &str)]; 2],
) -> (i32, String, String, String, String) {
    let (_dir, root, builder) = trees(tag);
    let base = plan(&["T1 (a)", "T2 (b)", "T3 (c)"]);
    commit(&root, "the base", &[(PLAN, &base)]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let part = format!("# part\n\n{MARK}### T2 (b)\n\nT2 (b) words\n\nmore\n\nmore\n");
    let ticked = [&[(PLAN, theirs), (PART, part.as_str())], more[1]].concat();
    commit(&builder, "T2: ticked", &ticked);
    commit(&root, "T2 edited", &[&[(PLAN, ours)], more[0]].concat());
    let (code, out, err) = carried(&root, &builder);
    (code, out, err, read(&root, PLAN), read(&root, PART))
}

// Catches a carry that stops on the one plan conflict a decision settles, or that takes it as leave to merge the plan's others: the
// archived section alone is carried into its part, and beside a second conflict, in the plan or in another file, all of it stops and
// the part keeps the builder's words.
#[test]
fn a_plan_is_carried_where_its_only_conflict_is_a_section_one_side_archived() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let edited = plan(&["T1 (a)", "T2 (b)", "T3 (c)"]).replace("T2 (b) words", "T2 (b) edited");
    let ticked = plan(&["T1 (a)", "T3 (c)"]);
    let (code, out, err, text, part) = archived("carry-archived", [&edited, &ticked], [&[], &[]]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, &format!("{PLAN} (by section)"));
    assert_eq!(text, ticked);
    has(&part, "T2 (b) edited");

    let code_file = "rust/lib.rs";
    let (code, _, err, _, part) = archived(
        "carry-archived-code",
        [&edited, &ticked],
        [
            &[(code_file, "fn clone() {}\n")],
            &[(code_file, "fn builder() {}\n")],
        ],
    );
    assert_eq!(code, 2);
    has(&err, &format!("in {code_file} ({UNDECIDED}) - nothing"));
    has(&part, "T2 (b) words");

    // each side adds a section at the plan's end, which the archived section is no part of
    let (code, _, err, _, part) = archived(
        "carry-archived-plan",
        [
            &format!("{edited}### T8 (h)\n\nours\n"),
            &format!("{ticked}### T9 (i)\n\ntheirs\n"),
        ],
        [&[], &[]],
    );
    assert_eq!(code, 2);
    has(&err, &format!("in {PLAN} ({UNDECIDED}) - nothing"));
    has(&part, "T2 (b) words");
}
