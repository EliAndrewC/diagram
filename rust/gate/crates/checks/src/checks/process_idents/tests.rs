// The check on scratch trees (479 T05's fixtures): an ident directory and its citations, each rule broken once, and what is owed.
// A citation is written through [`cite`], never as a literal, so this file holds none of its own for the real tree's run to read.

use std::path::Path;
use std::process::Command;

use super::{cli, judge, landed, DIR};
use crate::checks::tests::{based, commit, put, repo};
use crate::checks::Outcome;

// An ident that passes: a convention, its trigger an event, its enforcement a tool, its self-assessment none with a why.
const GOOD: &str = r#"{"label": "CONVENTION", "triggers": [{"kind": "event", "case": "the first case that arises"}], "enforcement": [{"kind": "tool", "what": "make quick"}], "self_assessment": {"none": "no procedure yet"}}"#;

// A comment citing `words` in a Rust or shell file's own syntax (`marker` `//` or `#`).
fn cite(marker: &str, words: &str) -> String {
    format!("{marker} {}: {words}\n", "PROCESS")
}

fn ident(root: &Path, name: &str, json: &str) {
    put(
        root,
        &format!("{DIR}/{name}/decision.md"),
        "# The decision\n\nWhat it is, and why.\n",
    );
    put(
        root,
        &format!("{DIR}/{name}/history.md"),
        "- 2026-12-07: written.\n",
    );
    put(root, &format!("{DIR}/{name}/ident.json"), json);
}

// `GOOD` with `key`'s value replaced by `value` (a JSON text), or dropped where `value` is empty.
fn with(key: &str, value: &str) -> String {
    let mut v: serde_json::Value = serde_json::from_str(GOOD).unwrap();
    let map = v.as_object_mut().unwrap();
    if value.is_empty() {
        map.remove(key);
    } else {
        map.insert(key.to_owned(), serde_json::from_str(value).unwrap());
    }
    v.to_string()
}

fn run(root: &Path, args: &[&str]) -> Outcome {
    let mut all: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    all.push(root.display().to_string());
    cli(&all)
}

fn refused(out: &Outcome, says: &str) {
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(says), "{}", out.stderr);
}

fn refused_for(json: &str, says: &str) {
    let root = repo("pi-json");
    ident(&root, "SOME_RULE", json);
    refused(&run(&root, &[]), says);
}

#[test]
fn a_well_formed_ident_and_its_citations_in_each_kind_of_file_pass() {
    let root = repo("pi-good");
    ident(&root, "SOME_RULE", GOOD);
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        "rust/gate/a.rs",
        &format!("fn a() {{}}\n{}", cite("//", "SOME_RULE, OTHER_RULE")),
    );
    put(
        &root,
        "rust/guard/b.rs",
        &format!("    {}", cite("//", "GUESS")),
    );
    put(&root, "scripts/c.sh", &cite("#", "NONE"));
    put(&root, "scripts/run", &cite("#", "SOME_RULE"));
    put(
        &root,
        "Makefile",
        &format!("X = 4  {}", cite("#", "OTHER_RULE")),
    );
    put(
        &root,
        ".claude/agents/d.md",
        &format!("<!-- {}: SOME_RULE -->\n", "PROCESS"),
    );
    put(&root, "docs/e.md", &format!("<!--{}:GUESS-->\n", "PROCESS"));
    put(&root, "rust/gate/f.toml", &cite("#", "NONE"));
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("2 ident(s), 9 citation(s) in 8 file(s)"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("none owed"), "{}", out.stdout);
}

#[test]
fn a_tree_with_no_ident_and_the_ledger_s_files_at_the_top_passes() {
    let root = repo("pi-empty");
    put(&root, &format!("{DIR}/reviewer-notes.md"), "# notes\n");
    put(
        &root,
        &format!("{DIR}/coverage.jsonl"),
        "{\"id\": \"RN-001\", \"status\": \"UNCOVERED\"}\nnot json\n",
    );
    put(
        &root,
        &format!("{DIR}/scratch/notes.md"),
        "a directory not of an ident's form, holding no ident.json\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("0 ident(s)"), "{}", out.stdout);
    let bare = repo("pi-bare");
    assert_eq!(run(&bare, &[]).code, 0);
}

#[test]
fn a_missing_required_file_an_unknown_file_and_a_misnamed_ident_are_refused() {
    let root = repo("pi-files");
    ident(&root, "SOME_RULE", GOOD);
    std::fs::remove_file(root.join(format!("{DIR}/SOME_RULE/history.md"))).unwrap();
    put(&root, &format!("{DIR}/SOME_RULE/measurement.jsonl"), "{}\n");
    put(
        &root,
        &format!("{DIR}/SOME_RULE/assessments/2026-12-07/run.md"),
        "a run\n",
    );
    put(
        &root,
        &format!("{DIR}/SOME_RULE/measurements/2026-12-07/unit/results.md"),
        "a unit\n",
    );
    ident(&root, "Lower_Rule", GOOD);
    put(&root, &format!("{DIR}/NO_JSON_RULE/decision.md"), "what\n");
    put(&root, &format!("{DIR}/NO_JSON_RULE/history.md"), " \n");
    let out = run(&root, &[]);
    refused(&out, "SOME_RULE/ has no history.md");
    refused(
        &out,
        "SOME_RULE/measurement.jsonl is not one of an ident's files",
    );
    assert!(!out.stderr.contains("assessments is not"), "{}", out.stderr);
    assert!(
        !out.stderr.contains("measurements is not"),
        "{}",
        out.stderr
    );
    refused(
        &out,
        "docs/process/Lower_Rule/ holds an ident.json but its name is not an ident's form",
    );
    refused(&out, "NO_JSON_RULE/ has no ident.json");
    refused(&out, "NO_JSON_RULE/history.md is empty");
}

#[test]
fn an_ident_json_that_is_no_object_or_no_json_is_refused() {
    refused_for("[1]", "SOME_RULE/ident.json is not a JSON object");
    refused_for("{oops", "SOME_RULE/ident.json does not parse");
}

#[test]
fn an_unknown_label_is_refused_and_measured_needs_its_measurements() {
    refused_for(
        &with("label", "\"PROVEN\""),
        "label PROVEN is not one of MEASURED, RULED, CONVENTION, GUESS, UNMEASURED",
    );
    refused_for(&with("label", ""), "label (none) is not one of");
    refused_for(
        &with("label", "\"MEASURED\""),
        "SOME_RULE is MEASURED with no measurements.jsonl",
    );
    let root = repo("pi-measured");
    ident(&root, "SOME_RULE", &with("label", "\"MEASURED\""));
    put(
        &root,
        &format!("{DIR}/SOME_RULE/measurements.jsonl"),
        "{\"date\": \"2026-12-07\", \"command\": \"make x\"}\n{\"date\": \"2026-12-07\"}\nnope\n\n",
    );
    let out = run(&root, &[]);
    refused(&out, "measurements.jsonl:2 has no date or no command");
    refused(&out, "measurements.jsonl:3 has no date or no command");
    assert!(
        !out.stderr.contains("measurements.jsonl:1 "),
        "{}",
        out.stderr
    );
    assert!(
        !out.stderr.contains("measurements.jsonl:4 "),
        "{}",
        out.stderr
    );
}

#[test]
fn the_two_declarations_are_each_required_and_checked_apart() {
    refused_for(
        &with("enforcement", ""),
        "SOME_RULE declares no enforcement",
    );
    refused_for(
        &with("self_assessment", ""),
        "SOME_RULE declares no self_assessment",
    );
    refused_for(
        &with("self_assessment", "{\"none\": \" \"}"),
        "SOME_RULE's self_assessment is none with no why",
    );
    refused_for(
        &with("enforcement", "{\"none\": 3}"),
        "SOME_RULE's enforcement is none with no why",
    );
    refused_for(
        &with(
            "enforcement",
            "[{\"kind\": \"meeting\", \"what\": \"a talk\"}]",
        ),
        "SOME_RULE's enforcement names the kind meeting",
    );
    refused_for(
        &with("enforcement", "[{\"kind\": \"tool\"}]"),
        "SOME_RULE's enforcement entry 1 says not what",
    );
    refused_for(
        &with("self_assessment", "[]"),
        "SOME_RULE's self_assessment lists nothing",
    );
    refused_for(
        &with("self_assessment", "\"a checklist\""),
        "SOME_RULE's self_assessment is neither a list of",
    );
    refused_for(
        &with("enforcement", "[3]"),
        "SOME_RULE's enforcement names the kind (none)",
    );
    let root = repo("pi-three");
    ident(&root, "SOME_RULE", &with("self_assessment", "[{\"kind\": \"tool\", \"what\": \"a\"}, {\"kind\": \"checklist\", \"what\": \"b\"}, {\"kind\": \"reviewer\", \"what\": \"c\"}]"));
    put(
        &root,
        &format!("{DIR}/SOME_RULE/self-assessment.md"),
        &checklist(),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// A self-assessment checklist of the form T08 checks, tagged for `SOME_RULE` (its tag built, so this file holds no literal one).
fn checklist() -> String {
    format!("# SOME_RULE: self-assessment\n<!-- {}: SOME_RULE -->\n\n- [ ] The rule held.\n  evidence: a figure\n  origin: CR-1\n\n## What is wrong that no item covers?\n", "PROCESS")
}

#[test]
fn a_self_assessment_checklist_declared_wants_its_file() {
    let declares = |kinds: &str| with("self_assessment", kinds);
    // 479 T23: a checklist declared with no self-assessment.md is refused, the fix named
    refused_for(
        &declares("[{\"kind\": \"checklist\", \"what\": \"the steps\"}]"),
        "SOME_RULE declares a self-assessment checklist but docs/process/SOME_RULE/ holds no self-assessment.md",
    );
    // the file present, it passes; a self-assessment of another kind, or a checklist only enforcing, wants none
    let root = repo("pi-sa-file");
    ident(
        &root,
        "SOME_RULE",
        &declares("[{\"kind\": \"checklist\", \"what\": \"the steps\"}]"),
    );
    put(
        &root,
        &format!("{DIR}/SOME_RULE/self-assessment.md"),
        &checklist(),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    for json in [
        declares("[{\"kind\": \"reviewer\", \"what\": \"a reader\"}]"),
        with(
            "enforcement",
            "[{\"kind\": \"checklist\", \"what\": \"the steps\"}]",
        ),
    ] {
        let root = repo("pi-sa-none");
        ident(&root, "SOME_RULE", &json);
        let out = run(&root, &[]);
        assert_eq!(out.code, 0, "{}", out.stderr);
    }
}

#[test]
fn values_triggers_and_retired_are_checked() {
    refused_for(&with("triggers", ""), "SOME_RULE names no trigger");
    refused_for(&with("triggers", "[]"), "SOME_RULE names no trigger");
    refused_for(
        &with("triggers", "[{\"kind\": \"moon\"}]"),
        "SOME_RULE's trigger 1 is of kind moon, not date, landings, figure or event",
    );
    refused_for(
        &with("triggers", "[{\"kind\": \"date\", \"due\": \"soon\"}]"),
        "SOME_RULE's trigger 1 (date) wants due",
    );
    refused_for(
        &with(
            "triggers",
            "[{\"kind\": \"landings\", \"count\": 0, \"since\": \"2026-12-01\"}]",
        ),
        "SOME_RULE's trigger 1 (landings) wants count",
    );
    refused_for(
        &with(
            "triggers",
            "[{\"kind\": \"figure\", \"target\": \"x\", \"figure\": \"(\"}]",
        ),
        "SOME_RULE's trigger 1 (figure) wants target",
    );
    refused_for(
        &with("triggers", "[{\"kind\": \"event\"}]"),
        "SOME_RULE's trigger 1 (event) wants case",
    );
    refused_for(
        &with(
            "values",
            "[{\"name\": \"N\", \"value\": 5, \"date\": \"2026-12-07\", \"at\": \"Makefile:N\"}]",
        ),
        "SOME_RULE's value 1 wants name, value, date, measurement and at",
    );
    refused_for(&with("values", "{}"), "SOME_RULE's values is not a list");
    refused_for(
        &with(
            "retired",
            "{\"date\": \"2026-12-07\", \"replaced_by\": \"NEW_RULE\", \"why\": \"a new rule\"}",
        ),
        "SOME_RULE is retired, replaced by NEW_RULE, which has no directory",
    );
    refused_for(
        &with("retired", "{\"date\": \"2026-12-07\", \"why\": \"\"}"),
        "SOME_RULE's retired wants date, why",
    );
    let root = repo("pi-values");
    ident(&root, "SOME_RULE", &with("values", "[{\"name\": \"N\", \"value\": 5, \"date\": \"2026-12-07\", \"measurement\": null, \"at\": \"Makefile:N\"}]"));
    ident(
        &root,
        "OLD_RULE",
        &with(
            "retired",
            "{\"date\": \"2026-12-07\", \"replaced_by\": null, \"why\": \"dropped\"}",
        ),
    );
    let figure = "[{\"kind\": \"figure\", \"target\": \"x\", \"figure\": \"n (\\\\d+)\", \"below\": 2}, {\"kind\": \"date\", \"due\": \"2099-01-01\"}, {\"kind\": \"landings\", \"count\": 3, \"since\": \"2026-12-01\"}]";
    ident(&root, "FIG_RULE", &with("triggers", figure));
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_citation_of_no_ident_is_refused_and_a_quoted_one_is_none() {
    let root = repo("pi-cite");
    ident(&root, "SOME_RULE", GOOD);
    put(
        &root,
        "rust/gate/a.rs",
        &format!(
            "{}{}{}",
            cite("//", "NO_SUCH_RULE"),
            cite("//", "lower_case"),
            cite("//", "")
        ),
    );
    put(
        &root,
        "rust/gate/b.rs",
        &format!("let x = \"{}\";\n", cite("//", "NO_SUCH_RULE").trim_end()),
    );
    put(
        &root,
        "docs/c.md",
        &format!(
            "`<!-- {}: <IDENT> -->` and <!-- {}: GUESS, WORD -->\n",
            "PROCESS", "PROCESS"
        ),
    );
    put(&root, "l7r/d.rs", &cite("//", "NO_SUCH_RULE"));
    put(&root, "rust/gate/e.json", &cite("#", "NO_SUCH_RULE"));
    let out = run(&root, &[]);
    refused(
        &out,
        "rust/gate/a.rs:1 cites NO_SUCH_RULE, which has no directory docs/process/NO_SUCH_RULE/",
    );
    refused(
        &out,
        "rust/gate/a.rs:2 cites lower_case, not an ident's form",
    );
    refused(&out, "rust/gate/a.rs:3 cites nothing");
    refused(&out, "docs/c.md:1 cites WORD, not an ident's form");
    assert!(!out.stderr.contains("b.rs"), "{}", out.stderr);
    assert!(!out.stderr.contains("l7r/d.rs"), "{}", out.stderr);
    assert!(!out.stderr.contains("e.json"), "{}", out.stderr);
    assert!(!out.stderr.contains("IDENT"), "{}", out.stderr);
    // a kind that cites nothing, read alone: the walk passes it over before it reaches here
    assert!(super::cite::of("rust/gate/e.json", &cite("#", "NO_SUCH_RULE")).is_empty());
}

#[test]
fn a_ledger_row_covered_by_no_ident_is_refused() {
    let root = repo("pi-ledger");
    ident(&root, "SOME_RULE", GOOD);
    put(&root, &format!("{DIR}/coverage.jsonl"), "{\"id\": \"RN-001\", \"status\": \"COVERED\", \"by\": [\"SOME_RULE\", \"GONE_RULE\", \"bad\"]}\n{\"id\": \"RN-002\", \"status\": \"COVERED\"}\n");
    let out = run(&root, &[]);
    refused(&out, "docs/process/coverage.jsonl:1: RN-001 is COVERED by GONE_RULE, which has no directory docs/process/GONE_RULE/");
    assert!(!out.stderr.contains("SOME_RULE,"), "{}", out.stderr);
    assert!(!out.stderr.contains("bad"), "{}", out.stderr);
}

#[test]
fn a_due_date_and_a_retired_ident_s_citer_are_owed() {
    let root = repo("pi-owed");
    ident(&root, "SOME_RULE", &with("triggers", "[{\"kind\": \"date\", \"due\": \"2026-12-07\"}, {\"kind\": \"date\", \"due\": \"2099-01-01\"}]"));
    ident(
        &root,
        "OLD_RULE",
        &with(
            "retired",
            "{\"date\": \"2026-12-01\", \"replaced_by\": \"SOME_RULE\", \"why\": \"a new rule\"}",
        ),
    );
    put(
        &root,
        "scripts/a.sh",
        &format!("x\n{}", cite("#", "OLD_RULE")),
    );
    let verdict = judge(&root, "2026-12-07", None);
    assert!(verdict.problems.is_empty(), "{:?}", verdict.problems);
    assert_eq!(
        verdict.owed,
        vec![
            "scripts/a.sh:2 cites OLD_RULE, retired 2026-12-01 for SOME_RULE - check the citation against the new rule".to_owned(),
            "SOME_RULE: its date trigger fell due on 2026-12-07 - measure it again".to_owned(),
        ]
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("owed: scripts/a.sh:2 cites OLD_RULE"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("2 owed"), "{}", out.stdout);
}

fn tick(root: &Path, subject: &str) {
    assert!(Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["commit", "-q", "--allow-empty", "-m", subject])
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn landings_are_counted_from_main_s_tick_commits() {
    assert_eq!(landed("479-process-idents: T05 T06 ticked (make land)\n477-x: T05 ticked (make land)\nnot one\n479-process-idents: T05 ticked (make land)\n477 T32 ticked (the lane)\n"), 3);
    let root = repo("pi-landed");
    ident(
        &root,
        "SOME_RULE",
        &with(
            "triggers",
            "[{\"kind\": \"landings\", \"count\": 3, \"since\": \"2000-01-01\"}]",
        ),
    );
    ident(
        &root,
        "LATER_RULE",
        &with(
            "triggers",
            "[{\"kind\": \"landings\", \"count\": 1, \"since\": \"2999-01-01\"}]",
        ),
    );
    // refused for its count, so never owed: a count of 0 would be due on every run
    ident(
        &root,
        "ZERO_RULE",
        &with(
            "triggers",
            "[{\"kind\": \"landings\", \"count\": 0, \"since\": \"2000-01-01\"}]",
        ),
    );
    commit(&root);
    tick(&root, "479-process-idents: T05 T06 ticked (make land)");
    let before = judge(&root, "2026-12-07", None);
    assert!(before.owed.is_empty(), "{:?}", before.owed);
    tick(&root, "480-x: T01 ticked (make land)");
    based(&root);
    let after = judge(&root, "2026-12-07", None);
    assert_eq!(after.owed, vec!["SOME_RULE: 3 task(s) landed on origin/main since 2000-01-01, its trigger 3 - measure it again".to_owned()]);
}

// `root`'s HEAD, abbreviated as a measurements.jsonl line's `base` is.
fn head(root: &Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

// 479 T40: a landings trigger counts from its ident's last measurement's base commit, so a re-measure clears it whatever the
// day; with no base this clone holds, it counts from its `since` day.
#[test]
fn a_landings_trigger_counts_from_its_last_measurement_s_base() {
    let root = repo("pi-landed-base");
    let trigger = "[{\"kind\": \"landings\", \"count\": 2, \"since\": \"2000-01-01\"}]";
    for name in ["SOME_RULE", "UNKNOWN_BASE", "NO_BASE", "ODD_BASE"] {
        ident(&root, name, &with("triggers", trigger));
    }
    commit(&root);
    tick(&root, "479-x: T01 T02 ticked (make land)");
    let base = head(&root);
    let line = |b: &str| format!("{{\"date\": \"2026-12-07\", \"command\": \"make x\"{b}}}\n");
    put(
        &root,
        &format!("{DIR}/SOME_RULE/measurements.jsonl"),
        &format!(
            "{}{}",
            line(",\"base\": \"0000000000\""),
            line(&format!(",\"base\": \"{base}\""))
        ),
    );
    put(
        &root,
        &format!("{DIR}/UNKNOWN_BASE/measurements.jsonl"),
        &line(",\"base\": \"0000000000\""),
    );
    put(
        &root,
        &format!("{DIR}/NO_BASE/measurements.jsonl"),
        &format!("{}\n", line("")),
    );
    put(
        &root,
        &format!("{DIR}/ODD_BASE/measurements.jsonl"),
        &line(",\"base\": \"--all\""),
    );
    commit(&root);
    tick(&root, "480-x: T01 ticked (make land)");
    based(&root);
    let since = |name: &str| {
        format!("{name}: 3 task(s) landed on origin/main since 2000-01-01, its trigger 2 - measure it again")
    };
    let one = judge(&root, "2026-12-07", None);
    // SOME_RULE measured after the first tick: 1 landed since its base, under its 2
    assert_eq!(
        one.owed,
        vec![since("NO_BASE"), since("ODD_BASE"), since("UNKNOWN_BASE")]
    );
    tick(&root, "480-x: T02 ticked (make land)");
    based(&root);
    let two = judge(&root, "2026-12-07", None);
    assert!(two.owed.contains(&format!("SOME_RULE: 2 task(s) landed on origin/main since {base}, its last measurement's base, its trigger 2 - measure it again")), "{:?}", two.owed);
}

#[test]
fn the_owed_listing_runs_figure_targets_and_names_events() {
    let root = repo("pi-figure");
    let figure = |name: &str, target: &str, cross: &str| {
        ident(&root, name, &with("triggers", &format!("[{{\"kind\": \"figure\", \"target\": \"{target}\", \"figure\": \"builders (\\\\d+)\", {cross}}}]")));
    };
    figure("HIGH_RULE", "count", "\"above\": 6");
    figure("LOW_RULE", "count", "\"below\": 6");
    figure("ODD_RULE", "count", "\"below\": 7.5");
    figure("BROKEN_RULE", "nothing", "\"above\": 6");
    ident(&root, "EVENT_RULE", GOOD);
    put(&root, "Makefile", "count:\n\t@echo 'builders 7'\n");
    let quick = run(&root, &[]);
    assert_eq!(quick.code, 0, "{}", quick.stderr);
    assert!(quick.stdout.contains("none owed"), "{}", quick.stdout);
    let out = run(&root, &["--owed"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("owed: HIGH_RULE: make count's figure 7 is above 6 - measure it again"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout
            .contains("owed: ODD_RULE: make count's figure 7 is below 7.5"),
        "{}",
        out.stdout
    );
    assert!(!out.stdout.contains("LOW_RULE"), "{}", out.stdout);
    assert!(
        out.stdout
            .contains("owed: BROKEN_RULE: make nothing printed no figure matching"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout
            .contains("never due: EVENT_RULE: its event trigger, the first case that arises"),
        "{}",
        out.stdout
    );
}

#[test]
fn a_bad_argument_is_a_usage_error() {
    assert_eq!(cli(&["--bogus".to_owned()]).code, 2);
    assert_eq!(cli(&["a".to_owned(), "b".to_owned()]).code, 2);
    assert_eq!(
        cli(&["--owed".to_owned(), "a".to_owned(), "b".to_owned()]).code,
        2
    );
}

mod capture;
mod criteria;
mod delta;
mod expand;
mod format;
mod history_gaps;
mod history_parts;
mod later_run;
mod layouts;
mod measurement;
mod new_layout;
mod refresh;
mod refs;
mod review;
mod rewrite;
mod rules;
mod speed;
mod summary;
mod tested;
mod untested;
mod view;
