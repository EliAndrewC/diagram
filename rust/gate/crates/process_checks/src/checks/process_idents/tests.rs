// The check on scratch trees: an ident directory and its citations, each rule broken once, and what is owed.
// A citation is written through [`cite`], never as a literal, so this file holds none of its own for the real tree's run to read.

use std::path::Path;

use super::{cli, judge, DIR};
use crate::checks::tests::{held as repo, put};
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
        "{\"id\": \"RN-001\"}\nnot json\n",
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

// Asserts DECISION_SELF_ASSESSED.declared_apart.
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

// A self-assessment checklist of the form the check asks, tagged for `SOME_RULE` (its tag built, so this file holds no literal one).
fn checklist() -> String {
    format!("# SOME_RULE: self-assessment\n<!-- {}: SOME_RULE -->\n\n- [ ] The rule held.\n  evidence: a figure\n  origin: CR-1\n\n## What is wrong that no item covers?\n", "PROCESS")
}

// Asserts DECISION_SELF_ASSESSED.declared_apart.
#[test]
fn a_self_assessment_checklist_declared_wants_its_file() {
    let declares = |kinds: &str| with("self_assessment", kinds);
    // a checklist declared with no self-assessment.md is refused, the fix named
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

// Asserts IDENT_SPLIT_WHEN_OVERGROWN.successors_named.
// Asserts DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed.
#[test]
fn values_triggers_and_retired_are_checked() {
    refused_for(&with("triggers", ""), "SOME_RULE names no trigger");
    refused_for(&with("triggers", "[]"), "SOME_RULE names no trigger");
    refused_for(
        &with("triggers", "[{\"kind\": \"moon\"}]"),
        "SOME_RULE's trigger 1 is of kind moon, not date, landings, figure, event or looks",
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
    // A split's list: the one name with no directory is said, the one that has it is not.
    refused_for(
        &with(
            "retired",
            "{\"date\": \"2026-12-07\", \"replaced_by\": [\"SOME_RULE\", \"NEW_RULE\"], \"why\": \"split\"}",
        ),
        "SOME_RULE is retired, replaced by NEW_RULE, which has no directory",
    );
    // A successor written wrong is never read as none.
    for wrong in [
        "",
        "\"replaced_by\": [], ",
        "\"replaced_by\": [\"SOME_RULE\", 5], ",
        "\"replaced_by\": 5, ",
        "\"replaced_by\": \" \", ",
    ] {
        refused_for(
            &with(
                "retired",
                &format!("{{\"date\": \"2026-12-07\", {wrong}\"why\": \"split\"}}"),
            ),
            "SOME_RULE's retired wants date, why and replaced_by",
        );
    }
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
    ident(
        &root,
        "SPLIT_RULE",
        &with(
            "retired",
            "{\"date\": \"2026-12-07\", \"replaced_by\": [\"SOME_RULE\", \"FIG_RULE\"], \"why\": \"split\"}",
        ),
    );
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
    put(&root, "karo/d.rs", &cite("//", "NO_SUCH_RULE"));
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
    assert!(!out.stderr.contains("karo/d.rs"), "{}", out.stderr);
    assert!(!out.stderr.contains("e.json"), "{}", out.stderr);
    assert!(!out.stderr.contains("IDENT"), "{}", out.stderr);
    // a kind that cites nothing, read alone: the walk passes it over before it reaches here
    assert!(super::cite::of("rust/gate/e.json", &cite("#", "NO_SUCH_RULE")).is_empty());
}

// Asserts IDENT_SPLIT_WHEN_OVERGROWN.citations_moved.
// Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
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
    // One split in two, and one dropped.
    for (name, new) in [
        ("SPLIT_RULE", "[\"SOME_RULE\", \"OLD_RULE\"]"),
        ("DROPPED_RULE", "null"),
    ] {
        let retired =
            format!("{{\"date\": \"2026-12-02\", \"replaced_by\": {new}, \"why\": \"gone\"}}");
        ident(&root, name, &with("retired", &retired));
    }
    put(
        &root,
        "scripts/a.sh",
        &format!(
            "x\n{}{}{}",
            cite("#", "OLD_RULE"),
            cite("#", "SPLIT_RULE"),
            cite("#", "DROPPED_RULE")
        ),
    );
    let verdict = judge(&root, "2026-12-07", None);
    assert!(verdict.problems.is_empty(), "{:?}", verdict.problems);
    assert_eq!(
        verdict.owed,
        vec![
            "scripts/a.sh:2 cites OLD_RULE, retired 2026-12-01 for SOME_RULE - check the citation against the new rule".to_owned(),
            "scripts/a.sh:3 cites SPLIT_RULE, retired 2026-12-02 for SOME_RULE, OLD_RULE - check the citation against the new rule".to_owned(),
            "scripts/a.sh:4 cites DROPPED_RULE, retired 2026-12-02 for no ident - check the citation against the new rule".to_owned(),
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
    assert!(out.stdout.contains("4 owed"), "{}", out.stdout);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed.
// Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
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
mod delta_reads;
mod e2e;
mod exits;
mod expand;
mod finished;
mod foretold;
mod format;
mod history_gaps;
mod history_parts;
mod landings;
mod later_run;
mod layouts;
mod looks;
mod measurement;
mod named;
mod new_layout;
mod of_ident;
mod own_rules;
mod refresh;
mod refs;
mod replaced;
mod review;
mod rewrite;
mod rules;
mod specs_alone;
mod speed;
mod streamed;
mod summary;
mod tested;
mod untested;
mod view;

// A tree git cannot be run in is the error, its command named.
#[test]
fn a_git_that_cannot_start_is_said() {
    let why = super::git_said(Path::new("/no/such/tree"), &["status"]).unwrap_err();
    assert!(why.starts_with("git status: "), "{why}");
}

// A problem's own fix command names no file of the work. Would catch every stale row of the baseline laid to an edit of the launcher,
// and an edit of the launcher let off a problem that is its own.
#[test]
fn the_command_that_mends_a_problem_is_no_file_it_names() {
    let launcher = ["scripts/gates/karo-gate.sh".to_owned()];
    let row = "b.jsonl lists rust/a.rs A (4), no longer found - drop it: scripts/gates/karo-gate.sh check process-idents --prune";
    assert!(!super::named(row, &launcher));
    assert!(super::named(row, &["rust/a.rs".to_owned()]));
    let own = "scripts/gates/karo-gate.sh:3: the setting A (4) cites no process decision";
    assert!(super::named(own, &launcher));
}
