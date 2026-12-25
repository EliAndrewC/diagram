// The GM's format standards, the checked ones: each checked rule of `docs/process/process-format.md` held by a module, and each
// this module holds refused on a test ident breaking it, the refusal naming the rule; an old-layout ident not read but for
// `no_ok_ident`.

use std::path::Path;

use super::super::format::{CHECKED_HERE, HELD_ELSEWHERE, STANDARDS};
use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{ident, refused, run, Outcome, GOOD};
use crate::checks::tests::{held as repo, put};

// `NEW_RULE`, passing, with `file` of its directory replaced by `text` and its refs.json written again.
fn with_file(name: &str, file: &str, text: &str) -> l7r_base::tempdir::TempDir {
    let root = repo(name);
    new_ident(&root, "NEW_RULE");
    put(&root, &format!("{DIR}/NEW_RULE/{file}"), text);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    root
}

// The run's refusals, each holding `says` and naming `rule`.
fn refused_by(root: &Path, says: &str, rule: &str) {
    names(&run(root, &[]), says, rule);
}

// `out`, one run's, refuses with a line holding `says` and naming `rule`: a test of several refusals of one tree runs the check once.
fn names(out: &Outcome, says: &str, rule: &str) {
    refused(out, says);
    let line = out.stderr.lines().find(|l| l.contains(says)).unwrap();
    assert!(line.contains(&format!("({STANDARDS} `{rule}`)")), "{line}");
}

// The standards file names each checked rule once, and the check holds every one: written once, refused where it is testable.
// Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
#[test]
fn the_standards_file_s_checked_rules_are_each_held_by_the_check() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = std::fs::read_to_string(top.join(STANDARDS)).unwrap();
    let mut checked: Vec<&str> = Vec::new();
    let mut judged = 0;
    for line in text.lines() {
        let Some((name, rest)) = line.strip_prefix("- `").and_then(|r| r.split_once("` (")) else {
            continue;
        };
        if rest.starts_with("checked):") {
            checked.push(name);
        } else {
            assert!(rest.starts_with("judged):"), "{line}");
            judged += 1;
        }
    }
    let mut held: Vec<&str> = CHECKED_HERE
        .iter()
        .chain(&HELD_ELSEWHERE)
        .copied()
        .collect();
    held.sort_unstable();
    checked.sort_unstable();
    assert_eq!(checked, held);
    assert!(judged >= 7, "{judged}");
}

#[test]
fn a_passing_new_layout_ident_passes_the_format() {
    let root = with_file(
        "pf-pass",
        "why.md",
        "Why the rule exists.\n\n```\n# not a title, COORDINATOR_EDIT_OK in a block\n```\n\nIts escape, `CARRY_HERE_OK`; its `CLAUDE.md` card.\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_title_heading_and_an_index_of_the_standard_files_are_refused() {
    let root = with_file(
        "pf-title",
        "CLAUDE.md",
        &format!("{NEW_SUMMARY}\n\n# NEW_RULE\n\nFiles here:\n\n- `why.md`: why.\n- **history.md**: the choices.\n- `refs.json`: generated.\n"),
    );
    refused_by(
        &root,
        "NEW_RULE/CLAUDE.md:3: a title heading, # NEW_RULE",
        "no_title",
    );
    refused_by(
        &root,
        "NEW_RULE/CLAUDE.md:5: a \"Files here\" index",
        "no_file_index",
    );
    refused_by(
        &root,
        "NEW_RULE/CLAUDE.md:8: a list of the standard files",
        "no_file_index",
    );
    // the list is refused once, at its second line
    assert!(!run(&root, &[]).stderr.contains("CLAUDE.md:9: a list"));
    // one file named on a list line is no index, nor a word opening with a file's name
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\n- `why.md` says why.\n- whymdx\n- `measurements_kept`: a rule.\n- `measurements_two`: a rule.\n"),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_new_layout_ident_with_no_summary_is_refused() {
    let root = with_file("pf-summary", "CLAUDE.md", "The rule.\n");
    let json = std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/ident.json"))).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    v.as_object_mut().unwrap().shift_remove("summary");
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    refused_by(
        &root,
        "NEW_RULE/ident.json holds no summary",
        "summary_first",
    );
}

#[test]
fn history_entries_are_bold_labeled_bullets_each_run_under_one_entry() {
    let history = "stray opening\n\n## First (2026-12-08, 483 T06)\n\n- **Weighed**: two ways,\n  over two lines.\n- **Decided**: one.\n- plain\n  - nested outside\n\nloose text\n\n## Empty\n\n## Measurement runs\n\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n";
    let root = with_file("pf-history", "history.md", history);
    let at = "NEW_RULE/history.md";
    let out = run(&root, &[]);
    names(
        &out,
        &format!("{at}:1: a line before the first entry"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:7: a bullet with no bold label"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:8: a bullet with no bold label"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:9: a nested bullet outside Measurements"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:11: a line outside a bullet"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:13: the entry Empty holds no bullet"),
        "history_bullets",
    );
    names(
        &out,
        &format!("{at}:15: a \"Measurement runs\" section"),
        "history_bullets",
    );
    assert!(
        out.stderr.contains("check-process-idents: 7 problem(s)"),
        "{}",
        out.stderr
    );
    // a run under no entry, and one under two
    let run_dir = format!("{DIR}/NEW_RULE/measurements/results/2026-12-10T00-00-00Z/counts.tsv");
    let root = with_file(
        "pf-runs",
        "history.md",
        "## One\n\n- **Taken**: it.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - counts,\n    and `2026-12-10T00-00-00Z`.\n\n## Two\n\n- **Measurements**:\n  - `2026-12-10T00-00-00Z` again.\n",
    );
    put(&root, &run_dir, "x\n");
    refused_by(&root, "NEW_RULE/measurements/results/2026-12-10T00-00-00Z/ is named under 2 entries of history.md (One; Two)", "runs_under_entries");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## One\n\n- **Taken**: it.\n",
    );
    refused_by(
        &root,
        "NEW_RULE/measurements/results/2026-12-09T08-13-54Z/ is named under no entry",
        "runs_under_entries",
    );
}

#[test]
fn why_md_holds_no_origin_line_and_no_task_id() {
    let root = with_file(
        "pf-why",
        "why.md",
        "Why it exists, since 461 T129.\n\nOrigin: the guard.\n- **Origin:** a list form.\n",
    );
    refused_by(
        &root,
        "NEW_RULE/why.md:1: the task id 461 T129",
        "why_no_ids",
    );
    refused_by(&root, "NEW_RULE/why.md:3: an Origin line", "why_no_ids");
    refused_by(&root, "NEW_RULE/why.md:4: an Origin line", "why_no_ids");
}

#[test]
fn clone_words_are_refused_but_in_weighed_bullets_and_run_lines() {
    let root = with_file("pf-clone", "why.md", "Each Clone's tree.\n");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\nIn its clone.\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## One\n\n- **Weighed**: the clone of its day.\n- **Taken**: the coordinator's tree,\n  not the clones.\n- **Reopens**: a clone again.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - the clone's reflog.\n",
    );
    // the tools' card describes the system as it stands, so the word "clone", of a system no longer used, is refused there too
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/CLAUDE.md"),
        "Run in a clone.\n",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &[]);
    for at in [
        "NEW_RULE/why.md:1: \"Clone\"",
        "NEW_RULE/CLAUDE.md:3: \"clone\"",
        "NEW_RULE/history.md:5: \"clones\"",
        "NEW_RULE/history.md:6: \"clone\"",
        "NEW_RULE/measurements/CLAUDE.md:1: \"clone\"",
    ] {
        refused_by(&root, at, "no_clone_words");
    }
    assert!(
        out.stderr.contains("check-process-idents: 5 problem(s)"),
        "{}",
        out.stderr
    );
    // "cloned" and "clonal" are other words
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), "A cloned list.\n");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/CLAUDE.md"),
        "Run in the lane's tree.\n",
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## One\n\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - counts.\n",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn an_unbackticked_escape_and_an_ident_ending_ok_are_refused() {
    let root = with_file(
        "pf-escape",
        "measurements/CLAUDE.md",
        "Run with `A_OK` or B_OK, then `C_OK` and LAND_HERE_OK; NOT_OKAY is no token.\n",
    );
    refused_by(
        &root,
        "NEW_RULE/measurements/CLAUDE.md:1: the escape B_OK outside backticks",
        "escapes_backticked",
    );
    refused_by(
        &root,
        "NEW_RULE/measurements/CLAUDE.md:1: the escape LAND_HERE_OK outside backticks",
        "escapes_backticked",
    );
    let out = run(&root, &[]);
    assert!(
        out.stderr.contains("check-process-idents: 2 problem(s)"),
        "{}",
        out.stderr
    );
    // an ident ending _OK, old layout or new, is refused; an old-layout ident's files are not read for the format
    let root = repo("pf-ok-ident");
    ident(&root, "SOME_EDIT_OK", GOOD);
    put(
        &root,
        &format!("{DIR}/OLD_RULE/decision.md"),
        "# OLD_RULE\n\nIn its clone, LAND_HERE_OK, 461 T129.\n",
    );
    put(
        &root,
        &format!("{DIR}/OLD_RULE/history.md"),
        "- 2026-12-07: written.\n",
    );
    put(&root, &format!("{DIR}/OLD_RULE/ident.json"), GOOD);
    refused_by(
        &root,
        "docs/process/SOME_EDIT_OK/ is an ident ending _OK",
        "no_ok_ident",
    );
    let out = run(&root, &[]);
    assert!(
        out.stderr.contains("check-process-idents: 1 problem(s)"),
        "{}",
        out.stderr
    );
}
