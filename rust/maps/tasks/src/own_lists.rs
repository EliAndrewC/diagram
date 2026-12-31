// What this project tells the tools of itself, as it stands in the tree: its names, its lists of programs, and the pages, agents and records
// that the tools read here and hold none of. The tools' own tests are of a made-up project (`karo_project::testkit`).

use std::path::{Path, PathBuf};

use karo_gate_plan::plan::questions;
use karo_os::kept_build::LAUNCHER;
use karo_project::listed::{read, CHECKS, COMMANDS, REVIEWS};
use karo_project::{Names, FILE};

fn top() -> PathBuf {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3);
    at.unwrap().to_owned()
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(top().join(rel)).unwrap()
}

// Catches the project's file of names gone, broken, or without a name that `karo_text` asks for: elsewhere the lack of one is silent.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_project_s_own_names_are_read_from_its_tree() {
    let names = Names::read(&text(FILE)).unwrap();
    let folders = ["data", "data-before", "guards"];
    assert_eq!(folders.map(|k| names.folder(k).is_some()), [true; 3]);
    let files = [
        "shared-sheet",
        "section-words",
        "triage-skips",
        "attempts-log",
        "claims-index",
        "claims-pages",
        "deferred",
        "budget-table",
        "budget-runs",
    ];
    assert_eq!(files.map(|k| names.file(k).is_some()), [true; 9]);
    let lists = [
        "logs",
        "settings-moved",
        "tree-records",
        "tools",
        "guard-libraries",
        "kept-as-tested",
    ];
    assert_eq!(lists.map(|k| names.list(k).is_empty()), [false; 6]);
}

// Catches the agents' census left in the project's list under another area's name than the door it is asked at: it would hold no place.
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn the_agents_census_is_a_heavy_command() {
    let list = Names::read(&text(FILE)).unwrap();
    let list = list.list_kept(karo_gate_places::LIST);
    let words = ["agent-census", "--root", "x"].map(str::to_owned);
    assert!(karo_gate_places::heavy(&list, "measure", &words).is_some());
}

// Catches a program that every caller asks by its name gone from its list, or moved with its line left behind. The launcher is the
// tools' own to test, for this tree holds none: a line that names it is held to the package it starts.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_project_s_own_programs_are_listed() {
    let asked = |kind: &str, names: &[&str]| {
        let all = read(&top(), kind).unwrap();
        for name in names {
            assert!(all.iter().any(|l| l.name == *name), "{kind}: {name}");
        }
        for l in &all {
            let tools = l.command.split_whitespace().next() == Some(LAUNCHER);
            assert!(tools || Path::new(&l.program().0).is_file(), "{l:?}");
            let package = l.folder().map(|f| top().join(f).join("Cargo.toml"));
            assert!(package.is_none_or(|p| p.is_file()), "{l:?}");
        }
    };
    asked(COMMANDS, &["reviews-owed"]);
    let checks = [
        "claims-rekey",
        "entry-headings",
        "partial-citations",
        "question-size",
        "research-pointers",
        "spec-rows",
        "tree-scans",
    ];
    asked(CHECKS, &checks);
    let reviews = [
        "owed",
        "deferred",
        "discharge",
        "prereq",
        "snapshot",
        "agent-sync",
    ];
    asked(REVIEWS, &reviews);
}

// Catches a page of questions on maps or on research that no longer reads as a list, or asks a sort of work other questions.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
#[test]
fn the_project_s_own_question_lists_are_read() {
    let root = top();
    for (of, sort, asked) in [
        ("Map", "a fault mended: 5", "Asked: 1, 2, 3, 4, 5, 6."),
        ("Research", "a finding", "Asked: 1, 2, 3, 4."),
    ] {
        let list = questions::every(&root).find(|l| l.of == of).unwrap();
        let block = list.attached(&root, ("", &[sort]), false).unwrap();
        assert!(block.contains(asked), "{block}");
        // research is new research alone (S1578): work on the record's tools or a correction is of another type
        let sorts = list.sorts(&root).unwrap().unwrap();
        assert!(of == "Map" || sorts.starts_with("Research: a finding (docs/"));
    }
}

// Catches an item of the approach checklist lost, and the twelfth, on what a reader of the map would see differently before any fix
// (`docs/process/feature-work/part-2.md`), without the mark by which it is asked only where written.
#[test]
fn the_approach_checklist_asks_its_twelve_items() {
    let page = text("docs/process/approach-checklist.md");
    let (_, part) = page.split_once("\n## A. ").unwrap();
    let part = part.split("\n## ").next().unwrap();
    let items: Vec<&str> = (part.lines())
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()) && l.contains(". **"))
        .collect();
    let numbers: Vec<&str> = items.iter().filter_map(|l| l.split('.').next()).collect();
    let want = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    assert_eq!(numbers, want);
    for (n, opens) in [
        (9, "10. **Before moving a constant.**"),
        (10, "11. **Before fitting things into room.**"),
        (11, "12. **Before any fix.** (asked where written)"),
    ] {
        assert!(items[n].starts_with(opens), "{}", items[n]);
    }
}

// Catches an agent that writes edit blocks and no longer says how it writes that it has none, in the words the parser reads.
#[test]
fn every_check_agent_names_the_no_edit_line() {
    for check in [
        "intro-check",
        "modal-depiction",
        "modal-form",
        "modal-research",
        "quote-check",
        "record-format",
        "record-style",
        "source-applicability",
        "translation-check",
    ] {
        let agent = text(&format!(".claude/agents/{check}.md"));
        let held = agent.contains(karo_check_rounds::checks::reply::NO_EDIT);
        assert!(held, "{check}");
    }
}

// The record of `main`'s rewrite stands where a landing's question of the tree's history looks for it, in the form it reads: moved or
// reformatted, it would pass every tree.
// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
#[test]
fn the_record_of_main_s_rewrite_is_where_the_question_reads_it() {
    let id = |s: &str| s.len() == 40 && s.bytes().all(|b| b"0123456789abcdef".contains(&b));
    let mut replaced = 0;
    for part in std::fs::read_dir(top().join(".tooling/logs/history-rewrite-301")).unwrap() {
        let text = std::fs::read_to_string(part.unwrap().path()).unwrap();
        let rows = text.lines().filter_map(|l| l.strip_prefix(' '));
        let rows = rows.filter_map(|l| l.trim_start().split_once(' '));
        replaced += rows
            .filter(|(old, new)| id(old) && id(new) && old != new)
            .count();
    }
    assert_eq!(replaced, 3204);
}

// Catches the engine's list of seeds merged as text, so that two tasks' new rows stop each other.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_known_seeds_are_merged_by_union() {
    let rows = text(".gitattributes");
    let mut seeds = rows
        .lines()
        .filter(|l| l.contains("rust/phases/known-seeds.txt"));
    assert!(seeds.any(|l| l.contains("merge=union")), "{rows}");
}
