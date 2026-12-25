// A filing that only adds - a task, its plan stub, its queue line, words at the end of request.md - goes onto `develop` at once where
// its files conflict there, and the later promotion takes `develop` with it.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::git;

use super::{
    blocks, filed, holds, on, promote, sections, tiers, Track, DEVELOP, STAGING, TASKS_MD,
};

const PLAN: &str = "specs/451-x/plan.md";
const QUEUE: &str = "specs/451-x/queue.txt";
const REQUEST: &str = "specs/451-x/request.md";
const SPEC: &str = "specs/451-x/spec.md";
const LEDGER: &str = "docs/records/review-ledger/2026-12.md";
const DONE: &str = "specs/451-x/tasks-done.md";
const PART: &str = "specs/451-x/archive/plan-done/001-T12-T12.md";
const INDEX: &str = "specs/451-x/archive/index.json";
const PART_2: &str = "specs/451-x/archive/plan-done/002-T8-T8.md";

// The archive's index of the parts `names`.
fn index(names: &[&str]) -> (&'static str, String) {
    let v = serde_json::json!({"parts": {"plan-done.md": names}, "tasks": {}});
    (INDEX, format!("{v}\n"))
}

type Files = Vec<(&'static str, String)>;

fn s(text: &str) -> String {
    text.to_owned()
}

// The open tasks `ids` with the feature's review line after them, as task-add keeps it.
fn boxes(ids: &[&str]) -> String {
    format!("{}- [ ] GM review [lands-open]\n", blocks(ids))
}

fn blocks_ticked(ids: &[&str]) -> String {
    let all = blocks(ids).replace("[ ]", "[x]");
    all.split_once("\n- ")
        .map_or(String::new(), |(_, b)| format!("- {b}"))
}

fn plan(ids: &[&str]) -> String {
    format!("# P\n\n{}", sections(ids))
}

// `at` with `files`, each `(path, text)`, on top.
fn with(root: &Path, at: &str, files: &Files) -> String {
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    on(root, at, &files)
}

// One filing's world: `develop` at `d`, a hand-in over it at `tip`, the filing `to` on `staging`.
struct Filing {
    _dir: l7r_base::tempdir::TempDir,
    root: PathBuf,
    d: String,
    tip: String,
    to: String,
}

impl Filing {
    fn new(tag: &str, [develop, handed, filing]: [&Files; 3]) -> Self {
        let (dir, root) = tiers(tag);
        let start = git(&root, &["rev-parse", DEVELOP]);
        let d = with(&root, &start, develop);
        git(&root, &["update-ref", DEVELOP, &d]);
        let mut handed = handed.clone();
        handed.push(("rust/x.rs", s("fn x() {}\n")));
        let tip = with(&root, &d, &handed);
        let to = with(&root, &tip, filing);
        git(&root, &["update-ref", STAGING, &to]);
        Self {
            _dir: dir,
            root,
            d,
            tip,
            to,
        }
    }

    // Beside `got` and `want`, each of `files` as develop holds it and as it is to be.
    fn held(&self, tag: &str, files: &Files, got: &mut Vec<String>, want: &mut Vec<String>) {
        for (path, text) in files {
            // git's own words where develop lacks it
            let show = ["show", &format!("{DEVELOP}:{path}")];
            let held = super::super::super::unfinished::git(&self.root, &show).unwrap();
            got.push(format!("{tag} {path}: {}", held.1.trim_end()));
            want.push(format!("{tag} {path}: {}", text.trim_end()));
        }
    }
}

// Each shape: its tag, develop's files, the hand-in's, the filing's, what develop holds after the filing, and after the promotion.
fn shapes() -> Vec<(&'static str, [Files; 5])> {
    let written = |text: String| text.replace("text of", "written text of");
    let part = |id: &str| format!("# part\n\n{}", written(sections(&[id])));
    let done = |ids: &[&str]| format!("# 451-x - ticked\n\n{}", blocks_ticked(ids));
    let [one, two] = ["plan-done/001-T12-T12.md", "plan-done/002-T8-T8.md"];
    let develop = vec![
        (TASKS_MD, boxes(&["T7", "T8", "T12"])),
        (PLAN, plan(&["T7", "T8", "T12"])),
    ];
    let laid = vec![
        (TASKS_MD, boxes(&["T7", "T8", "T10", "T12"])),
        (PLAN, plan(&["T7", "T8", "T10", "T12"])),
    ];
    let filing = vec![
        (TASKS_MD, boxes(&["T7", "T8", "T10"])),
        (PLAN, plan(&["T7", "T8", "T10"])),
    ];
    let archived = vec![(DONE, done(&["T12"])), (PART, part("T12")), index(&[one])];
    let handed = vec![
        (TASKS_MD, boxes(&["T7", "T8"])),
        (PLAN, plan(&["T7", "T8"])),
    ];
    // T8 built too, its box and section where they stood
    let built = |ids: &[&str]| {
        let plan = plan(ids).replace("text of T8", "written text of T8");
        vec![
            (TASKS_MD, boxes(ids).replace("[ ] T8", "[x] T8")),
            (PLAN, plan),
        ]
    };
    let rolled = vec![
        (TASKS_MD, boxes(&["T7", "T10"])),
        (PLAN, plan(&["T7", "T10"])),
        (DONE, done(&["T12", "T8"])),
        (PART_2, part("T8")),
        index(&[one, two]),
    ];
    let queue = |lines: &str| (QUEUE, format!("# the queue\n{lines}"));
    let words = |more: &str| (REQUEST, format!("# R\n\nwords\n{more}"));
    let ledger = |more: &str| (LEDGER, format!("# L\n\n| a |\n{more}"));
    let both = vec![
        queue("T7 fix\nT8 fix\n"),
        words("\n## one\n\nfirst\n\n## two\n\nsecond\n"),
    ];
    vec![
        // the hand-in wrote and archived a section develop holds open
        (
            "archived-before",
            [
                develop.clone(),
                [handed, archived.clone()].concat(),
                filing.clone(),
                laid.clone(),
                filing,
            ],
        ),
        // and the filing's own roll-over archived another, which develop keeps as it has it
        (
            "archived-by-it",
            [
                develop,
                [built(&["T7", "T8"]), archived].concat(),
                rolled,
                laid,
                built(&["T7", "T8", "T10"]),
            ],
        ),
        // a queue line, the queue itself not on develop, and words, a ledger row beside them
        (
            "queue-and-words",
            [
                vec![words(""), ledger("")],
                vec![queue("T7 fix\n"), words("\n## one\n\nfirst\n")],
                [both.clone(), vec![ledger("| b |\n")]].concat(),
                vec![
                    queue("T8 fix\n"),
                    words("\n## two\n\nsecond\n"),
                    ledger("| b |\n"),
                ],
                both,
            ],
        ),
    ]
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.conflict_laid_as_addition.
#[test]
fn a_filing_that_only_adds_goes_onto_develop_where_its_files_conflict_and_the_promotion_takes_it() {
    let (mut got, mut want) = (Vec::new(), Vec::new());
    for (tag, [develop, handed, filing, laid, promoted]) in shapes() {
        let w = Filing::new(&format!("additions-{tag}"), [&develop, &handed, &filing]);
        let track = filed(&w.root, &w.tip, &w.to).unwrap();
        // what it said where it did not move
        let moved = matches!(track, Track::Moved { .. });
        got.push(if moved { String::new() } else { track.said() });
        want.push(String::new());
        w.held(tag, &laid, &mut got, &mut want);
        // the hand-in promoted over it: both, each once, and staging holds develop
        let now = git(&w.root, &["rev-parse", DEVELOP]);
        let to = promote(&w.root, &w.tip, &w.d, &now).unwrap();
        got.push(format!("{tag} promoted: {:?}", to.err()));
        want.push(format!("{tag} promoted: None"));
        assert!(holds(&w.root, DEVELOP, STAGING));
        w.held(tag, &promoted, &mut got, &mut want);
    }
    assert_eq!(got, want);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.conflict_laid_as_addition.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_filing_that_changes_what_stands_waits_for_the_promotion() {
    let words = |more: &str| (REQUEST, format!("# R\n{more}"));
    let queue = |line: &str| (QUEUE, format!("# the queue\n{line}\n"));
    let two = &["T7", "T8"];
    let develop = vec![
        (TASKS_MD, boxes(two)),
        (PLAN, plan(two)),
        (SPEC, s("# S\n\nsaid\n")),
        (LEDGER, s("# L\n\n| a |\n")),
        words(""),
        queue("T7 fix"),
    ];
    let handed = vec![words("\n## one\n")];
    let more = words("\n## one\n\n## two\n");
    let ticked = boxes(&["T7", "T8", "T10"]).replace("[ ] T10", "[x] T10");
    let changed = "a task that stands is changed";
    let stands = "(what stands there is changed)";
    // each filing adds words at the end of request.md, which conflict, beside a change of its own to something that stands, such as a
    // task's line
    let filings = [
        (
            (
                TASKS_MD,
                boxes(two).replace("T8 filed", "T8 filed, MEASURED"),
            ),
            format!("specs/451-x/ ({changed})"),
        ),
        (
            (TASKS_MD, boxes(&["T7"])),
            format!("specs/451-x/ ({changed})"),
        ),
        (
            (TASKS_MD, format!("{}a word\n", boxes(two))),
            s("specs/451-x/ (it adds `a word`, no open task)"),
        ),
        (
            (TASKS_MD, ticked),
            s("specs/451-x/ (it adds `- [x] T10 filed`, no open task)"),
        ),
        (
            (PLAN, plan(two).replace("text of T7", "edited")),
            s("specs/451-x/ (a plan section that stands is changed)"),
        ),
        (
            (PLAN, plan(&["T7", "T8", "T9"])),
            s("specs/451-x/ (it adds `### T9 section`, of no task it files)"),
        ),
        (queue("T7 fix waits=T8"), format!("{QUEUE} {stands}")),
        (
            (SPEC, s("# S\n\nsaid\n\nmore\n")),
            format!("{SPEC} {stands}"),
        ),
        ((LEDGER, s("# L\n\n| b |\n")), format!("{LEDGER} {stands}")),
    ];
    for (i, (change, why)) in filings.into_iter().enumerate() {
        let w = Filing::new(
            &format!("additions-waits-{i}"),
            [&develop, &handed, &vec![more.clone(), change]],
        );
        let said = filed(&w.root, &w.tip, &w.to).unwrap().said();
        let why = format!("; not laid as an addition: {why}");
        assert!(said.contains(&why), "{i}: {said}");
        assert_eq!(git(&w.root, &["rev-parse", DEVELOP]), w.d);
    }
}

#[test]
fn a_task_stands_after_the_last_of_a_lower_number_and_before_the_review_line() {
    use super::super::additions::put_in;
    let id = l7r_records::features::tasks::line_id;
    for (stands, filed, want) in [
        (&["- [ ] T3 c", "- [ ] T9 i", "- [ ] T4 d"][..], "T5", 3),
        (&["- [ ] T3 c", "- [ ] T9 i"], "T5", 1),
        (&["- [ ] T5 e", "- [ ] T6 f"], "T5a", 1),
        (&["# Tasks", "- [ ] T9 i"], "T5", 1),
        (&["# Tasks", "- [ ] GM review"], "T5", 1),
        (&["# Tasks"], "T5", 1),
    ] {
        let mut units: Vec<String> = stands.iter().map(|u| s(u)).collect();
        let at = put_in(&mut units, format!("- [ ] {filed} e"), id);
        assert_eq!(at, want, "{stands:?} {filed}");
        assert_eq!(units[at], format!("- [ ] {filed} e"));
    }
}

// Words for a request.md develop lacks wait: the feature itself is not there yet.
// Asserts FILING_STRAIGHT_TO_DEVELOP.conflict_laid_as_addition.
#[test]
fn words_of_a_request_develop_lacks_wait() {
    let more = vec![(REQUEST, s("# R\n\n## one\n"))];
    let w = Filing::new(
        "additions-no-request",
        [
            &vec![(LEDGER, s("a\n"))],
            &vec![(REQUEST, s("# R\n"))],
            &more,
        ],
    );
    let said = filed(&w.root, &w.tip, &w.to).unwrap().said();
    assert!(
        said.contains(&format!("{REQUEST} (a side lacks it)")),
        "{said}"
    );
    assert_eq!(git(&w.root, &["rev-parse", DEVELOP]), w.d);
}

// The promotion's merge of two sides' additions: what both hold laid once, and a side that changed what stands taken beside one
// that only added; where both changed it, the conflict is said as before.
#[test]
fn two_sides_words_and_queue_lines_are_both_kept_and_two_changes_are_still_said() {
    let (_d, root) = tiers("additions-union");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let merged = |path: &'static str, texts: [&str; 3]| {
        let base = on(&root, &start, &[(path, texts[0])]);
        let [ours, theirs] = [1, 2].map(|i| on(&root, &base, &[(path, texts[i])]));
        super::super::spec_files::merged(&root, None, &ours, &theirs)
            .unwrap()
            .map(|of| git(&root, &["show", &format!("{of}:{path}")]))
    };
    let (edited, added) = ("T7 fix waits=T8\n", "T7 fix\nT9 fix\n");
    let both = Ok(s("T7 fix waits=T8\nT9 fix"));
    assert_eq!(merged(QUEUE, ["T7 fix\n", edited, added]), both);
    assert_eq!(merged(QUEUE, ["T7 fix\n", added, edited]), both);
    let one = "# R\n\n## one\n\n1\n\n## two\n\n2\n";
    let two = "# R\n\n## two\n\n2\n\n## three\n\n3\n";
    let all = "# R\n\n## one\n\n1\n\n## two\n\n2\n\n## three\n\n3";
    assert_eq!(merged(REQUEST, ["# R\n", one, two]), Ok(s(all)));
    let why = merged(QUEUE, ["T7 fix\n", edited, "T7 fix jobs=2\n"]);
    assert_eq!(why, Err(format!("{QUEUE} (no rule merges it)")));
}

// What is laid of a filing with no plan section, of one whose section goes last in a plan that ends with no blank line, and of a
// roll-over alone, which adds nothing.
// Asserts FILING_STRAIGHT_TO_DEVELOP.conflict_laid_as_addition.
#[test]
fn a_box_alone_a_last_section_and_a_roll_over_alone_are_each_laid() {
    use super::super::additions::laid;
    let one = plan(&["T7"]).trim_end().to_owned() + "\n";
    let develop = vec![(TASKS_MD, boxes(&["T7"])), (PLAN, one.clone())];
    let two = boxes(&["T7", "T9"]);
    let part = vec![
        (PLAN, s("# P\n")),
        (PART, format!("# part\n\n{}", sections(&["T7"]))),
        index(&["plan-done/001-T12-T12.md"]),
    ];
    for (tag, filing, want) in [
        ("box", vec![(TASKS_MD, two.clone())], [&two, &one]),
        (
            "last",
            vec![(TASKS_MD, two.clone()), (PLAN, plan(&["T7", "T9"]))],
            [&two, &plan(&["T7", "T9"])],
        ),
        ("roll-over", part, [&boxes(&["T7"]), &one]),
    ] {
        let w = Filing::new(&format!("additions-{tag}"), [&develop, &vec![], &filing]);
        let of = laid(&w.root, &w.tip, &w.d, &w.to).unwrap();
        for (path, text) in [TASKS_MD, PLAN].into_iter().zip(want) {
            let held = git(&w.root, &["show", &format!("{of}:{path}")]);
            assert_eq!(held, text.trim_end(), "{tag} {path}");
        }
    }
}
