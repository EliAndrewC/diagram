// A change citing a process decision whose `ident.json` names the tier reviewer in a `reviewer` entry carries that decision's
// criteria into the batch's bundle and the fix-up check's, under a heading of their own; a change citing none bundles nothing
// new. A citation is written through `cite`, never as a literal, so that this file holds none.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_reviews::reviews::tier_review::{self, Change};
use karo_gate_task_tree::told::repo;

use super::super::{check_path, criteria_text, write_bundle, write_check, AGENT};

const HEADING: &str = "## The process decisions' reviewer criteria";

fn cite(words: &str) -> String {
    format!("// {}: {words}\n", "PROCESS")
}

fn commit(tree: &Path, file: &str, text: &str, message: &str) -> String {
    put(tree, file, text);
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", message]);
    git(tree, &["rev-parse", "HEAD"]).trim().to_owned()
}

// `SOME_RULE`'s directory: one criterion for the tier reviewer, one for another agent.
fn ident(tree: &Path, criterion: &str) {
    let json = format!(
        r#"{{"label": "CONVENTION", "triggers": [{{"kind": "event", "case": "c"}}], "enforcement": [{{"kind": "reviewer", "what": "No count above the measured", "agent": "{AGENT}"}}, {{"kind": "reviewer", "what": "Another's", "agent": "impl-drift"}}], "self_assessment": {{"none": "n"}}}}"#
    );
    put(tree, "docs/process/SOME_RULE/ident.json", &json);
    put(
        tree,
        "docs/process/SOME_RULE/criteria.md",
        &format!("# Criteria\n\n## No count above the measured\n\n{criterion}\n\n## Another's\n\nNot the tier review's.\n"),
    );
}

// Asserts REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria.
#[test]
fn a_change_citing_an_ident_with_a_criterion_bundles_it_and_one_citing_none_bundles_nothing_new() {
    let dir = repo("lane-review-criteria");
    let tree = dir.path();
    let common = tree.join(".git");
    ident(tree, "The count is read before.");
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", "the ident"]);
    let plain = commit(
        tree,
        "rust/plain.rs",
        "fn a() {}\n",
        "479: T90 plain\n\nDecisions: none",
    );
    let (file, ..) = write_bundle(&common, tree, "b-none", &[plain.clone()]).unwrap();
    let bundled = std::fs::read_to_string(file).unwrap();
    assert!(!bundled.contains(HEADING), "{bundled}");

    // the criterion as the citing change leaves it, at that change's commit
    ident(
        tree,
        "A change that sets the count above the measured is a finding.",
    );
    let citing = commit(
        tree,
        "rust/gate/x.rs",
        &format!("{}const N: u32 = 5;\n", cite("SOME_RULE, GUESS")),
        "479: T91 citing\n\nDecisions: none",
    );
    let (file, ..) =
        write_bundle(&common, tree, "b-cite", &[plain.clone(), citing.clone()]).unwrap();
    let bundled = std::fs::read_to_string(file).unwrap();
    let at = bundled.find(HEADING).expect(&bundled);
    let want = format!(
        "### SOME_RULE (cited by {})\n\n#### No count above the measured\n\nA change that sets the count above the measured is a finding.\n",
        &citing[..10]
    );
    assert!(bundled[at..].contains(&want), "{bundled}");
    // the criteria come before the changes they judge, and hold neither the earlier text nor another agent's criterion
    let end = bundled.find(&format!("## {}", &plain[..10])).unwrap();
    assert!(at < end, "{bundled}");
    assert!(
        !bundled[at..end].contains("The count is read before."),
        "{bundled}"
    );
    assert!(
        !bundled[at..end].contains("Not the tier review's."),
        "{bundled}"
    );

    // a cited ident naming no criterion for the tier reviewer, or with no directory, bundles nothing
    let shown = super::super::shown(&common, tree, &[citing.clone()]).unwrap();
    assert_eq!(shown[0].cites.iter().collect::<Vec<_>>(), ["SOME_RULE"]);
    let other = commit(
        tree,
        "rust/gate/y.rs",
        &cite("NO_DIRECTORY"),
        "479: T92 other",
    );
    let shown = super::super::shown(&common, tree, &[other]).unwrap();
    assert_eq!(criteria_text(tree, &shown.iter().collect::<Vec<_>>()), "");

    // the fix-up check of a batch carries the criteria its fix-up's own citations name
    let change = Change {
        commit: plain.clone(),
        feature: "479".to_owned(),
        tasks: vec!["T90".to_owned()],
    };
    tier_review::record(
        &common,
        "t",
        "b-cite",
        &[change],
        &format!(
            "FINDING {} | edge | dependent: no | occurred: no | x\nVERDICT: FINDINGS\n",
            &plain[..7]
        ),
    )
    .unwrap();
    let fx = commit(
        tree,
        "rust/gate/x.rs",
        &format!("{}const N: u32 = 4;\n", cite("SOME_RULE")),
        "479: the fix-up",
    );
    write_check(&common, tree, "b-cite", &fx).unwrap();
    let check = std::fs::read_to_string(check_path(&common, "b-cite")).unwrap();
    assert!(check.contains(&format!("{HEADING}\n")), "{check}");
    let named = format!("### SOME_RULE (cited by {})", &fx[..10]);
    assert!(check.contains(&named), "{check}");
}
