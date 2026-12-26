// Each whole-tree row a move can turn red: refused for what the move brings, not for what stood before it, and not asked of a move that
// cannot trip it.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, task_file, tasks, tasks_done, tick};
use l7r_os::tempdir::TempDir;
use l7r_records::features::task_view::set_field;

use crate::held::bare as repo;
use l7r_gate_core::write_executable;

use super::super::refused_on_develop;
use super::{brought, brought_to_develop, named, sought, Change, Files, Moved, Row};

const SPEC: &str = "specs/open/features/451-x";
// The record's pages, apart from a page's name: the pointer check reads this source too, and the page below is none of this tree.
const PAGES: &str = "research/questions";
const LEDGER: &str = "docs/process/coverage.jsonl";
const BACKFILL: &str = "specs/open/features/413-money-tooltip-on-the-record/backfill.md";

// The tree of `root` committed whole; the commit.
fn commit(root: &Path) -> String {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

// `files` written and committed on `root`; the commit.
fn on(root: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(root, rel, text);
    }
    commit(root)
}

fn world(tag: &str, files: &[(&str, &str)]) -> (TempDir, String) {
    let root = repo(tag);
    let at = on(&root, files);
    (root, at)
}

fn covered(id: &str, by: &str) -> String {
    format!("{{\"id\": \"{id}\", \"source\": \"docs/a.md\", \"anchor\": \"a\", \"status\": \"COVERED\", \"by\": [\"{by}\"], \"extent\": \"fully\", \"returns\": []}}\n")
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_covered_row_naming_no_ident_is_refused_once_and_a_task_asks_nothing() {
    let root = repo("whole-idents");
    tasks(&root, SPEC, &["T1 one"]);
    let start = commit(&root);
    // a stand that no checkout could be made for: the move can trip no row, so none is made
    tasks(&root, SPEC, &["T2 two"]);
    let line = commit(&root);
    assert_eq!(brought_to_develop(&root, &start, &line).unwrap(), [""; 0]);
    let bad = on(&root, &[(LEDGER, &covered("RN-002", "NO_SUCH"))]);
    let said = brought(&root, &line, &bad).unwrap();
    let ok =
        said.len() == 1 && said[0].contains("RN-002 is COVERED by NO_SUCH, which has no directory");
    assert!(ok, "{said:?}");
    // a rule its card does not name, in an entry; one it names asks nothing
    let ident = "docs/process/HELD_RULE";
    let card = "the summary\n\n- `first`: one\n";
    let stood = on(
        &root,
        &[
            (&format!("{ident}/CLAUDE.md"), card),
            (&format!("{ident}/why.md"), "why\n"),
            (&format!("{ident}/ident.json"), "{}\n"),
        ],
    );
    let entry = "docs/process/audits/a-check.md";
    let first = on(&root, &[(entry, "HELD_RULE.first\n")]);
    assert_eq!(brought(&root, &stood, &first).unwrap(), [""; 0]);
    let other = on(&root, &[(entry, "HELD_RULE.other\n")]);
    let said = brought(&root, &first, &other).unwrap();
    let ok = said.len() == 1 && said[0].contains("HELD_RULE.other");
    assert!(ok, "{said:?}");
    git(&root, &["checkout", "-q", &bad]);
    // moved a line down by the next filing, which brings nothing
    let rows = covered("RN-001", "NONE") + &covered("RN-002", "NO_SUCH");
    let next = on(&root, &[(LEDGER, &rows)]);
    assert_eq!(brought(&root, &bad, &next).unwrap(), [""; 0]);
}

// Catches a tick, which moves the task's file and adds no line of it, filed unasked: by the words of its title, or by its `rule`.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_ticked_task_changing_a_rule_its_history_does_not_name_is_refused() {
    let ident = "docs/process/HELD_RULE";
    let root = repo("whole-marker");
    tasks(&root, SPEC, &["T1 changes HELD_RULE.first", "T2 two"]);
    let two = root.join(task_file(SPEC, "T2"));
    set_field(&two, "rule", "adds HELD_RULE.second: a rule in a sentence").unwrap();
    let start = on(
        &root,
        &[
            (&format!("{ident}/CLAUDE.md"), "the summary\n"),
            (&format!("{ident}/why.md"), "why\n"),
            (&format!("{ident}/history.md"), "# History\n"),
        ],
    );
    tick(&root, SPEC, &["T1"]);
    let ticked = commit(&root);
    let said = brought(&root, &start, &ticked).unwrap();
    let ok = said.len() == 1 && said[0].contains("history.md") && said[0].contains("451 T1");
    assert!(ok, "{said:?}");
    tick(&root, SPEC, &["T2"]);
    let next = commit(&root);
    let said = brought(&root, &ticked, &next).unwrap();
    assert!(said.len() == 1 && said[0].contains("451 T2"), "{said:?}");
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_request_removed_that_a_page_points_at_is_refused() {
    let request = format!("{SPEC}/request.md");
    let page = format!("<!-- the GM's ruling: {request} -->\n");
    let (root, start) = world(
        "whole-attributions",
        &[
            (&request, "his words\n"),
            (&format!("{SPEC}/other.md"), "a note\n"),
            (&format!("{PAGES}/0001-a.html"), &page),
        ],
    );
    std::fs::remove_file(root.join(format!("{SPEC}/other.md"))).unwrap();
    let kept = commit(&root);
    assert_eq!(brought(&root, &start, &kept).unwrap(), [""; 0]);
    std::fs::remove_file(root.join(&request)).unwrap();
    let gone = commit(&root);
    let said = brought(&root, &kept, &gone).unwrap();
    let missing = format!("({request} does not exist)");
    assert!(said.len() == 1 && said[0].contains(&missing), "{said:?}");
    // the page is named by the directory alone, which went with its last file
    assert!(named(
        &root,
        &gone,
        &[format!("{SPEC}/other.md")],
        Moved::ByPath,
        &["research"]
    )
    .unwrap());
    assert!(!named(
        &root,
        &gone,
        &[format!("{SPEC}/other.md")],
        Moved::ByPath,
        &["docs"]
    )
    .unwrap());
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_passed_over_amount_taken_out_is_refused_and_a_check_that_cannot_run_is_said() {
    let row = "- 0001-a | 3 mon | a price of today\n";
    let (root, start) = world("whole-money", &[(BACKFILL, row)]);
    // a row moved whole to a part, or one added, takes none out
    let part = "specs/open/features/413-money-tooltip-on-the-record/backfill/01-a.md";
    let moved = on(
        &root,
        &[(BACKFILL, "- 0002-b | 1 ryo | today's\n"), (part, row)],
    );
    assert_eq!(brought(&root, &start, &moved).unwrap(), [""; 0]);
    let missing = on(&root, &[(part, "")]);
    let said = brought(&root, &start, &missing).unwrap_err();
    assert!(said.contains("l7r-gate.sh"), "{said}");
    // the launcher's own check a stand-in: an amount is owed where the backfill does not name it
    let launcher = root.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    let ask = |script: &str| {
        write_executable(&launcher, &format!("#!/bin/sh\n{script}\n"));
        brought(&root, &start, &missing)
    };
    let owed = ask(&format!(
        "grep -rq '3 mon' specs/open/features/413-money-tooltip-on-the-record || {{ echo 'no year 0001-a | 3 mon | no year'; exit 1; }}"
    ));
    let owed = owed.unwrap();
    let ok = owed.len() == 1 && owed[0].starts_with("money-candidates: no year 0001-a | 3 mon");
    assert!(ok, "{owed:?}");
    let broken = ask("echo 'no build' >&2; exit 2").unwrap_err();
    assert_eq!(broken, "the record's money check did not run: no build");
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.filing_asked.
#[test]
fn a_measurement_no_entry_of_develop_names_is_refused_there_alone() {
    let (root, start) = world("whole-register", &[("docs/a.md", "a\n")]);
    let figures = "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-20/citation-trials/NO_POLLING.md";
    let to = on(&root, &[(figures, "# Figures\n\n3 of 4.\n")]);
    assert_eq!(brought(&root, &start, &to).unwrap(), [""; 0]);
    let said = brought_to_develop(&root, &start, &to).unwrap();
    let saves = "saves the measurement `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-20/citation-trials/`";
    assert!(said.len() == 1 && said[0].contains(saves), "{said:?}");
    assert_eq!(
        refused_on_develop(&root, &start, &to).unwrap().said(),
        said[0]
    );
    let entry = "docs/process/audits/a-check.md";
    let bad = on(&root, &[(entry, "---\nkind: adopted\n---\nwhy\n")]);
    let said = brought_to_develop(&root, &to, &bad).unwrap();
    let ok = said.iter().all(|l| l.contains(entry)) && !said.is_empty();
    assert!(ok, "{said:?}");
}

// A feature that moves whole to the closed ones: its files are looked for by their old directory alone, their numbers still finding them,
// and a line it held already is none the filing adds. Catches a closing that runs the checks of the whole tree for words it did not
// change, and a grep of hundreds of words.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_feature_moved_whole_asks_for_its_old_directory_alone() {
    let (open, closed) = ("specs/open/features/451-x", "specs/closed/features/451-x");
    let marked = "- [x] T1 changes `HELD_RULE.first`\n- [x] T2 two\n- [x] T3 three\n";
    let page = "docs/process/a-page.md";
    let root = repo("whole-moved");
    tasks(&root, "specs/open/features/452-y", &["T1 a"]);
    // a task that is a file, finished before the move
    tasks_done(&root, open, &["T4 changes `HELD_RULE.first`"]);
    let start = on(
        &root,
        &[
            (&format!("{open}/tasks.md"), marked),
            (&format!("{open}/plan/01.md"), "a part\n"),
            (&format!("{open}/gone.md"), "a note\n"),
            (page, "see F451/plan/01.md\n"),
        ],
    );
    std::fs::create_dir_all(root.join("specs/closed/features")).unwrap();
    git(&root, &["mv", open, closed]);
    std::fs::remove_file(root.join(format!("{closed}/gone.md"))).unwrap();
    let to = commit(&root);
    let change = Change::read(&root, &start, &to).unwrap();
    assert!(
        !change.in_specs.contains("HELD_RULE"),
        "{}",
        change.in_specs
    );
    assert!(change.removed.len() >= 3, "{:?}", change.removed);
    let files = Files::of(&root, &to).unwrap();
    let mut none = std::collections::BTreeSet::new();
    let words: Vec<String> = sought(&change.removed, Moved::ByNumber(&none), &files)
        .into_iter()
        .collect();
    assert_eq!(words, ["F451/gone.md", open]);
    assert!(!change.asks(Row::Idents, &root, &to).unwrap());
    // one whose words changed too is looked for by its number
    none.insert(format!("{open}/tasks.md"));
    let words = sought(&change.removed, Moved::ByNumber(&none), &files);
    assert!(words.contains("F451/tasks.md"), "{words:?}");
    // the attributions find a file that moved by its old path too, so there one gone from the feature is all they are asked for
    let words: Vec<String> = sought(&change.removed, Moved::ByPath, &files)
        .into_iter()
        .collect();
    assert_eq!(
        words,
        ["F451/gone.md".to_owned(), format!("{open}/gone.md")]
    );
    // a page that names the old directory is asked, and one that names a file gone from the feature
    for text in [
        format!("see {open}/plan/01.md\n"),
        "see F451/gone.md\n".to_owned(),
    ] {
        let to = on(&root, &[(page, &text)]);
        assert!(change.asks(Row::Idents, &root, &to).unwrap(), "{text}");
        let gone = text.contains("gone.md");
        let asked = change.asks(Row::Attributions, &root, &to).unwrap();
        assert_eq!(asked, gone, "{text}");
    }
    assert!(!named(&root, &to, &[], Moved::ByPath, &["docs"]).unwrap());
    // each path found where it stands now leaves no word to look for: the commit's own id, which git would else take for the word, is
    // not looked for in the work tree
    put(&root, "docs/id.md", &to);
    git(&root, &["add", "docs/id.md"]);
    let still = [format!("{SPEC}/tasks.md")];
    assert!(!named(&root, &to, &still, Moved::ByPath, &["docs"]).unwrap());
}
