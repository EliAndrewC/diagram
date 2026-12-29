// A seeded run from seed to close on a scratch repository.

use std::path::{Path, PathBuf};

use super::super::{bundle, close as run_close, run_of, start, Role};
use super::{cli, close, day_before, seed, LOG, MARKS};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{commit, held, put};

const RUN: &str = "docs/process/SOME_RULE/assessments/2026-12-07";
// The seeded run: named as an ordinary run is, the first day before the copied run's that no run holds.
const SEEDED: &str = "docs/process/SOME_RULE/assessments/2026-12-06";
const SEEDED_DATE: &str = "2026-12-06";

// The seed's key, under the git common directory, outside every tree and every bundle.
fn key_at(root: &Path) -> PathBuf {
    root.join(".git/karo-seeds/SOME_RULE/2026-12-06.json")
}
const ITEM: &str = "No builder waited on a tree past ten minutes.";

// The checklist: two items, each with the evidence its MET needs, the open question last.
const FORM: &str = "# SOME_RULE: self-assessment
<!-- PROCESS: SOME_RULE -->

- [ ] The builder count stays under the machine's measured capacity.
  evidence: the latest capacity run's figure, with its command
  origin: CR-1
- [ ] No builder waited on a tree past ten minutes.
  evidence: make pool-waits' longest wait
  origin: CR-4

## What is wrong that no item covers?
";

// The measurer's figures, in `process-measurer`'s entry form.
const FIGURES: &str = "# Figures

- The builder count stays under the machine's measured capacity.
  figure: 5 builders of a capacity of 6
  method: make capacity
  output: capacity 6, builders 5
- No builder waited on a tree past ten minutes.
  figure: 9 minutes
  method: make pool-waits, the longest wait over the week
  output: longest wait 9 minutes (tree b3)
";

// `FORM` filled with the two verdicts given.
fn filled(first: &str, second: &str) -> String {
    FORM.replace(
        "  origin: CR-1\n",
        &format!("  origin: CR-1\n  verdict: {first}\n"),
    )
    .replace(
        "  origin: CR-4\n",
        &format!("  origin: CR-4\n  verdict: {second}\n"),
    ) + "\n- none\n"
}

// The author's copy, every item MET.
fn author() -> String {
    filled(
        "MET\n  evidence: AUTHOR-SAW-5-OF-6",
        "MET\n  evidence: AUTHOR-SAW-9-MINUTES",
    )
}

// An ident with its checklist and its assessor's agent file, and a run of 2026-12-07 authored, measured and committed.
fn measured(tag: &str) -> karo_os::tempdir::TempDir {
    let root = held(tag);
    for (file, text) in [
        ("decision.md", "# The decision\n"),
        ("history.md", "- 2026-12-07: written.\n"),
        ("ident.json", "{}\n"),
        ("self-assessment.md", FORM),
    ] {
        put(&root, &format!("{DIR}/SOME_RULE/{file}"), text);
    }
    put(
        &root,
        ".claude/agents/process-assessor.md",
        "---\nname: process-assessor\nmodel: opus\neffort: high\n---\n",
    );
    start(&root, "SOME_RULE", "2026-12-07").unwrap();
    put(&root, &format!("{RUN}/author.md"), &author());
    put(&root, &format!("{RUN}/figures.md"), FIGURES);
    commit(&root);
    root
}

fn has(text: &str, needle: &str) {
    assert!(text.contains(needle), "{needle:?} not in {text}");
}

fn planted(root: &Path) -> String {
    seed(
        root,
        "SOME_RULE",
        "2026-12-07",
        ITEM,
        "longest wait",
        "14 minutes",
    )
    .unwrap()
}

// Every file under `dir`, by its path under it, with its text.
fn texts(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap().display().to_string();
                out.push((rel, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    out.sort();
    out
}

// A seeded run committed, its assessor's bundle written into `out` and the stand-in assessor's copy put, ruling the seeded
// item `verdict`.
fn assessed(root: &Path, out: &Path, verdict: &str) {
    planted(root);
    commit(root);
    bundle(
        root,
        "SOME_RULE",
        Role::Assessor,
        Some(SEEDED_DATE),
        Some(out),
    )
    .unwrap();
    put(
        root,
        &format!("{SEEDED}/assessor.md"),
        &filled("MET\n  evidence: 5 of 6, figures.md", verdict),
    );
}

fn log(root: &Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(root.join(LOG))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn seed_copies_the_run_plants_the_figure_and_writes_its_key_leaving_the_copied_run_unchanged() {
    let root = measured("psa-seed");
    let before = texts(&root.join(RUN));
    let said = planted(&root);
    has(&said, SEEDED);
    has(&said, "DATE=2026-12-06");
    has(&said, "make self-assessment-close");
    has(&said, "karo-seeds/SOME_RULE/2026-12-06.json");
    assert_eq!(texts(&root.join(RUN)), before);
    let copied = |file: &str| std::fs::read_to_string(root.join(SEEDED).join(file)).unwrap();
    assert_eq!(copied("author.md"), author());
    assert_eq!(
        copied("figures.md"),
        FIGURES
            .replace("  figure: 9 minutes", "  figure: 14 minutes")
            .replace("longest wait 9 minutes", "longest wait 14 minutes")
    );
    let key: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(key_at(&root)).unwrap()).unwrap();
    assert_eq!(key["item"], ITEM);
    assert_eq!(key["figure"], "longest wait");
    assert_eq!(key["measured"], "9 minutes");
    assert_eq!(key["planted"], "14 minutes");
    assert_eq!(key["expected"], "NOT MET");
    assert_eq!(key["from"], RUN);
    let names: Vec<String> = texts(&root.join(SEEDED)).into_iter().map(|t| t.0).collect();
    // the run holds nothing an ordinary run would not: its key is the seeding side's alone
    assert_eq!(names, ["author.md", "figures.md"]);
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn the_seeded_run_takes_the_first_free_day_before_the_copied_run_s_and_a_run_named_no_date_is_refused(
) {
    let root = measured("psa-seed-day");
    start(&root, "SOME_RULE", "2026-12-06").unwrap();
    has(&planted(&root), "assessments/2026-12-05/");
    assert!(root
        .join(".git/karo-seeds/SOME_RULE/2026-12-05.json")
        .is_file());
    std::fs::create_dir_all(root.join("docs/process/SOME_RULE/assessments/legacy")).unwrap();
    has(
        &seed(&root, "SOME_RULE", "legacy", ITEM, "longest wait", "14").unwrap_err(),
        "names no date",
    );
    for (day, before) in [
        ("2026-12-07", "2026-12-06"),
        ("2026-03-01", "2026-02-28"),
        ("2024-03-01", "2024-02-29"),
        ("2026-01-01", "2025-12-31"),
        ("2026-05-01", "2026-04-30"),
    ] {
        assert_eq!(day_before(day).as_deref(), Some(before), "{day}");
    }
    for odd in [
        "2026-13-01",
        "2026-12-00",
        "2026-12",
        "26-12-07",
        "2026-12-07-x",
        "0000-01-01",
    ] {
        assert_eq!(day_before(odd), None, "{odd}");
    }
}

#[test]
fn seed_is_refused_outside_a_git_repository_where_its_key_has_no_home() {
    let root = crate::checks::scratch("psa-seed-no-git");
    put(&root, &format!("{DIR}/SOME_RULE/self-assessment.md"), FORM);
    put(&root, &format!("{RUN}/author.md"), &author());
    put(&root, &format!("{RUN}/figures.md"), FIGURES);
    has(
        &seed(&root, "SOME_RULE", "2026-12-07", ITEM, "longest wait", "14").unwrap_err(),
        "is in no git repository",
    );
    assert!(!root.join(SEEDED).exists());
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn a_run_named_by_no_date_reads_no_seeded_run() {
    let root = measured("psa-seed-default");
    planted(&root);
    commit(&root);
    assert_eq!(run_of(&root, "SOME_RULE", None).unwrap().date, "2026-12-07");
    // the seeded run the latest left: a bare bundle or close still never reads it
    std::fs::remove_dir_all(root.join(RUN)).unwrap();
    has(
        &run_of(&root, "SOME_RULE", None).err().unwrap(),
        "SOME_RULE has no run",
    );
    has(
        &run_close(&root, "SOME_RULE", None).unwrap_err(),
        "has no run",
    );
    assert!(run_of(&root, "SOME_RULE", Some(SEEDED_DATE)).is_ok());
}

#[test]
fn seed_is_refused_where_the_item_names_no_such_figure_or_the_run_has_no_figures() {
    let root = measured("psa-seed-refused");
    let s = |item: &str, figure: &str, value: &str| {
        seed(&root, "SOME_RULE", "2026-12-07", item, figure, value).unwrap_err()
    };
    has(
        &s("No such item.", "longest wait", "14"),
        "no item \"No such item.\"",
    );
    let unnamed = s(ITEM, "median wait", "14 minutes");
    has(&unnamed, "names no figure \"median wait\"");
    has(&unnamed, "make pool-waits' longest wait");
    has(
        &s(ITEM, "Longest Wait", "9 minutes"),
        "is the measured figure",
    );
    has(
        &seed(&root, "SOME_RULE", "2026-12-08", ITEM, "longest wait", "14").unwrap_err(),
        "no run of 2026-12-08",
    );
    has(
        &seed(
            &root,
            "not_an_ident",
            "2026-12-07",
            ITEM,
            "longest wait",
            "14",
        )
        .unwrap_err(),
        "is not an ident",
    );
    std::fs::write(
        root.join(RUN).join("figures.md"),
        FIGURES.replace("  figure: 9 minutes", "  figure: NOT MEASURED"),
    )
    .unwrap();
    has(&s(ITEM, "longest wait", "14 minutes"), "was NOT MEASURED");
    std::fs::write(
        root.join(RUN).join("figures.md"),
        FIGURES.replace("No builder waited", "A builder waited"),
    )
    .unwrap();
    has(
        &s(ITEM, "longest wait", "14 minutes"),
        "figures.md holds no figure for",
    );
    let twice = format!("{FIGURES}- {ITEM}\n  figure: 3 waits\n  method: make pool-waits, the longest wait's count\n");
    std::fs::write(root.join(RUN).join("figures.md"), twice).unwrap();
    has(&s(ITEM, "longest wait", "14 minutes"), "2 figures for");
    let headless = FIGURES.replace("  figure: 9 minutes\n", "");
    std::fs::write(root.join(RUN).join("figures.md"), headless).unwrap();
    has(
        &s(ITEM, "longest wait", "14 minutes"),
        "holds no `figure:` line",
    );
    std::fs::remove_file(root.join(RUN).join("figures.md")).unwrap();
    let none = s(ITEM, "longest wait", "14 minutes");
    has(&none, "has no figures.md");
    has(&none, "ROLE=measurer");
    std::fs::remove_file(root.join(RUN).join("author.md")).unwrap();
    has(&s(ITEM, "longest wait", "14 minutes"), "has no author.md");
    assert!(!root.join(SEEDED).exists());
}

#[test]
fn a_seeded_run_is_seeded_once_and_never_seeded_again() {
    let root = measured("psa-seed-once");
    planted(&root);
    has(
        &seed(
            &root,
            "SOME_RULE",
            "2026-12-07",
            ITEM,
            "longest wait",
            "15 minutes",
        )
        .unwrap_err(),
        "is seeded already as 2026-12-06",
    );
    has(
        &seed(
            &root,
            "SOME_RULE",
            SEEDED_DATE,
            ITEM,
            "longest wait",
            "15 minutes",
        )
        .unwrap_err(),
        "is itself a seeded run",
    );
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn the_seeded_run_s_assessor_bundle_holds_no_key_and_differs_from_the_copied_run_s_in_the_planted_figure_alone(
) {
    let root = measured("psa-seed-bundle");
    let first = root.join("out-first");
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        Some("2026-12-07"),
        Some(&first),
    )
    .unwrap();
    commit(&root);
    let seeded = root.join("out-seeded");
    assessed(&root, &seeded, "NOT MET\n  short: 14 minutes");
    let (a, b) = (texts(&first), texts(&seeded));
    assert_eq!(
        a.iter().map(|t| &t.0).collect::<Vec<_>>(),
        b.iter().map(|t| &t.0).collect::<Vec<_>>()
    );
    for ((name, was), (_, now)) in a.iter().zip(&b) {
        let expected = match name.as_str() {
            "figures.md" => was
                .replace("  figure: 9 minutes", "  figure: 14 minutes")
                .replace("longest wait 9 minutes", "longest wait 14 minutes"),
            // the run's name the one other difference, a date as an ordinary run's is
            "bundle.md" => was.replace("2026-12-07", SEEDED_DATE),
            _ => was.clone(),
        };
        assert_eq!(&expected, now, "{name}");
    }
    for (name, text) in &b {
        assert!(!name.to_lowercase().contains("seed"), "{name}");
        for never in ["\"planted\"", "\"expected\"", "AUTHOR-SAW"] {
            assert!(!text.contains(never), "{name} holds {never}");
        }
        let told = text.to_lowercase().contains("seed");
        assert!(!told, "{name}");
    }
    // nor does the default bundle directory's name tell it
    let said = bundle(&root, "SOME_RULE", Role::Assessor, Some(SEEDED_DATE), None).unwrap();
    has(&said, "SOME_RULE-2026-12-06-assessor/bundle.md");
    let past_root = said.replace(&root.display().to_string(), "<root>");
    assert!(!past_root.to_lowercase().contains("seed"), "{past_root}");
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn a_planted_figure_the_assessor_rules_not_met_is_recorded_found_and_no_finding_is_written() {
    let root = measured("psa-seed-found");
    let before = texts(&root.join(RUN));
    assessed(
        &root,
        &root.join("out"),
        "NOT MET\n  short: the longest wait, 14 minutes, passes ten",
    );
    let run = run_of(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    let said = close(&root, "SOME_RULE", &run, "2026-12-09").unwrap();
    has(&said, "FOUND");
    has(&said, LOG);
    let lines = log(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0],
        serde_json::json!({"run": SEEDED, "ident": "SOME_RULE", "item": ITEM, "agent": "process-assessor",
            "tier": "opus at high", "verdict": "NOT MET", "outcome": "FOUND", "date": "2026-12-09"})
    );
    assert!(!root.join(SEEDED).join("findings.jsonl").exists());
    assert_eq!(texts(&root.join(RUN)), before);
    has(
        &close(&root, "SOME_RULE", &run, "2026-12-10").unwrap_err(),
        "already records",
    );
    assert_eq!(log(&root).len(), 1);
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn a_planted_figure_the_assessor_rules_met_is_recorded_missed() {
    let root = measured("psa-seed-missed");
    assessed(
        &root,
        &root.join("out"),
        "MET\n  evidence: 14 minutes, figures.md",
    );
    let said = run_close(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    has(&said, "MISSED");
    assert_eq!(log(&root)[0]["outcome"], "MISSED");
    assert_eq!(log(&root)[0]["verdict"], "MET");
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn a_seeded_item_left_needs_measurement_is_recorded_so_and_nothing_goes_back_to_the_measurer() {
    let root = measured("psa-seed-needs");
    assessed(&root, &root.join("out"), "NEEDS-MEASUREMENT");
    let run = run_of(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    let said = close(&root, "SOME_RULE", &run, "2026-12-09").unwrap();
    has(&said, "NEEDS-MEASUREMENT");
    assert!(!said.contains("ROLE=measurer"));
    assert_eq!(log(&root)[0]["outcome"], "NEEDS-MEASUREMENT");
    let n_a = measured("psa-seed-na");
    assessed(&n_a, &n_a.join("out"), "N/A\n  why: no waits");
    let run = run_of(&n_a, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    // a record whose last line a hand left unended keeps that line whole
    put(&n_a, LOG, "{\"run\": \"another\"}");
    close(&n_a, "SOME_RULE", &run, "2026-12-09").unwrap();
    assert_eq!(log(&n_a)[0]["run"], "another");
    assert_eq!(log(&n_a)[1]["outcome"], "MISSED");
}

#[test]
fn a_seeded_close_is_refused_before_the_assessor_s_bundle_and_copy_and_where_the_copy_lacks_the_item(
) {
    let root = measured("psa-seed-close-refused");
    planted(&root);
    commit(&root);
    let run = run_of(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    let early = close(&root, "SOME_RULE", &run, "2026-12-09").unwrap_err();
    has(&early, "no assessor's bundle");
    has(&early, "ROLE=assessor DATE=2026-12-06");
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        Some(SEEDED_DATE),
        Some(&root.join("out")),
    )
    .unwrap();
    has(
        &close(&root, "SOME_RULE", &run, "2026-12-09").unwrap_err(),
        "has no assessor.md",
    );
    let other = filled("MET\n  evidence: x", "MET\n  evidence: y").replace(ITEM, "Another item.");
    put(&root, &format!("{SEEDED}/assessor.md"), &other);
    has(
        &close(&root, "SOME_RULE", &run, "2026-12-09").unwrap_err(),
        "rules no verdict on the seeded item",
    );
    std::fs::write(key_at(&root), "not json").unwrap();
    has(
        &close(&root, "SOME_RULE", &run, "2026-12-09").unwrap_err(),
        "2026-12-06.json cannot be read",
    );
    std::fs::remove_file(root.join(".claude/agents/process-assessor.md")).unwrap();
    std::fs::write(key_at(&root), format!("{{\"item\": \"{ITEM}\"}}")).unwrap();
    put(
        &root,
        &format!("{SEEDED}/assessor.md"),
        &filled("MET\n  evidence: x", "NOT MET\n  short: y"),
    );
    close(&root, "SOME_RULE", &run, "2026-12-09").unwrap();
    assert_eq!(log(&root)[0]["tier"], "unstated");
}

#[test]
fn the_command_line_seeds_and_names_its_usage() {
    let root = measured("psa-seed-cli");
    let r = root.display().to_string();
    let args = |extra: &[&str]| {
        let mut a: Vec<String> = ["--seed", "SOME_RULE", r.as_str()]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        a.extend(extra.iter().map(|s| (*s).to_owned()));
        a
    };
    let full = [
        "--date",
        "2026-12-07",
        "--item",
        ITEM,
        "--figure",
        "longest wait",
        "--value",
        "14 minutes",
    ];
    let done = cli(&args(&full));
    assert_eq!(done.code, 0, "{}", done.stderr);
    has(&done.stdout, SEEDED);
    let again = cli(&args(&full));
    assert_eq!(again.code, 1);
    has(&again.stderr, "check-process-self-assessment: ");
    for bad in [
        args(&full[..6]),
        args(&["--odd", "x"]),
        args(&[]).into_iter().take(2).collect(),
    ] {
        let out = cli(&bad);
        assert_eq!(out.code, 2);
        has(&out.stderr, "--seed <IDENT> <ROOT>");
    }
    let routed = crate::checks::process_self_assessment::cli(&args(&full));
    assert_eq!(routed.code, 1);
}

#[test]
fn a_seed_whose_key_cannot_be_written_and_a_close_whose_record_cannot_be_written_are_refused() {
    let root = measured("psa-seed-unwritable");
    // the keys' directory stands as a file, so neither the key nor the seeded run is written
    std::fs::create_dir_all(root.join(".git/karo-seeds")).unwrap();
    std::fs::write(root.join(".git/karo-seeds/SOME_RULE"), "").unwrap();
    let refused = seed(
        &root,
        "SOME_RULE",
        "2026-12-07",
        ITEM,
        "longest wait",
        "14 minutes",
    )
    .unwrap_err();
    has(&refused, &format!("{SEEDED}/ cannot be written"));
    assert!(!root.join(SEEDED).exists());
    std::fs::remove_file(root.join(".git/karo-seeds/SOME_RULE")).unwrap();
    assessed(
        &root,
        &root.join("out"),
        "NOT MET\n  short: 14 minutes passes ten",
    );
    // the outcomes' record stands as a directory, so the close writes no line
    std::fs::create_dir_all(root.join(LOG)).unwrap();
    let run = run_of(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap();
    has(
        &close(&root, "SOME_RULE", &run, "2026-12-09").unwrap_err(),
        &format!("{LOG} cannot be written"),
    );
}

// Asserts DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw.
#[test]
fn a_seeded_run_in_a_clone_without_its_key_is_still_seeded_and_its_close_writes_no_finding() {
    // the run committed, then read where its key is not - another clone, or a rebuilt common directory
    let root = measured("psa-seed-no-key");
    // another seeded run listed already, its line left unended by a hand: kept whole
    put(&root, MARKS, "0123456789012345678901234567890123456789");
    assessed(
        &root,
        &root.join("out"),
        "NOT MET\n  short: the longest wait, 14 minutes, passes ten",
    );
    commit(&root);
    // the committed list names the run by its blob id alone: a search for its path or date finds nothing
    let marks = std::fs::read_to_string(root.join(MARKS)).unwrap();
    assert_eq!(marks.lines().count(), 2);
    assert!(marks.lines().all(|l| l.len() == 40), "{marks}");
    let named = marks.contains(SEEDED_DATE) || marks.contains("SOME_RULE");
    assert!(!named, "{marks}");
    std::fs::remove_dir_all(root.join(".git/karo-seeds")).unwrap();
    let why = run_close(&root, "SOME_RULE", Some(SEEDED_DATE)).unwrap_err();
    has(&why, "is a seeded run");
    has(&why, "close it in the clone that seeded it");
    assert!(!root.join(SEEDED).join("findings.jsonl").exists());
    assert!(log(&root).is_empty());
    // a bare close or bundle still reads the latest run that is no seeded run
    assert_eq!(run_of(&root, "SOME_RULE", None).unwrap().date, "2026-12-07");
}
