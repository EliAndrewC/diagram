// The decision a conversion replaced in its process-format bundle (500 T85): a converted ident's bundle, a first run's and a later
// one's, holds `decision.md` as it stood before the conversion, the conversion uncommitted or landed with commits since; an ident
// first written in the new layout has no such section. Each would catch a conversion judged with no sight of the rules it replaced.

use std::path::Path;

use super::super::review::bundle_text;
use super::super::DIR;
use super::layouts::new_ident;
use super::{ident, run, GOOD};
use crate::checks::tests::{commit, put, repo};

const HEAD: &str = "## The old decision this directory replaced";
const RULE: &str = "an engine edit or a commit resets it";

// `OLD_RULE` at `root` committed in the old layout, its decision holding [`RULE`], then rewritten in the new one, uncommitted.
fn converted(root: &Path) {
    ident(root, "OLD_RULE", GOOD);
    let old = format!("{DIR}/OLD_RULE/decision.md");
    put(root, &old, &format!("The rule: {RULE}.\n"));
    commit(root);
    std::fs::remove_file(root.join(old)).unwrap();
    new_ident(root, "OLD_RULE");
}

fn bundle(root: &Path, name: &str) -> String {
    bundle_text(root, name, &root.join("bundle.md"))
}

#[test]
fn a_conversion_s_bundle_holds_the_decision_it_replaced() {
    let root = repo("pf-replaced");
    converted(&root);
    let uncommitted = bundle(&root, "OLD_RULE");
    let holds = |md: &str| {
        let part = md.split(HEAD).nth(1).unwrap_or_default();
        assert!(part.contains(RULE), "{md}");
        assert!(part.contains("Rule EVERY old rule in it."), "{md}");
        assert!(part.contains("one line for each old rule ruled"), "{md}");
        assert!(
            part.contains("for EACH broken one, a whole block of its own"),
            "{md}"
        );
    };
    holds(&uncommitted);
    // landed, with a commit after it: the same text, from the conversion's base
    commit(&root);
    put(&root, &format!("{DIR}/OLD_RULE/why.md"), "Why, since.\n");
    commit(&root);
    let landed = bundle(&root, "OLD_RULE");
    holds(&landed);
    let place = |md: &str| {
        md.lines()
            .find(|l| l.starts_with(HEAD))
            .map(str::to_owned)
            .unwrap()
    };
    assert_eq!(place(&uncommitted), place(&landed));
}

#[test]
fn an_ident_first_written_in_the_new_layout_replaced_no_decision() {
    let root = repo("pf-replaced-none");
    new_ident(&root, "NEW_RULE");
    assert!(!bundle(&root, "NEW_RULE").contains(HEAD));
    commit(&root);
    assert!(!bundle(&root, "NEW_RULE").contains(HEAD));
}

#[test]
fn a_later_run_carries_it_for_the_changed_and_the_broken_rules() {
    let root = repo("pf-replaced-later");
    converted(&root);
    let first = root.join(".git/first.md");
    std::fs::write(&first, bundle_text(&root, "OLD_RULE", &first)).unwrap();
    let verdict = root.join(".git/verdict.md");
    std::fs::write(&verdict, format!("BUNDLE: {}\n", first.display())).unwrap();
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "OLD_RULE",
            "--previous",
            &verdict.display().to_string(),
        ],
    );
    let path = out
        .stdout
        .split("Read the bundle ")
        .nth(1)
        .and_then(|l| l.split(" and rule").next())
        .unwrap();
    let md = std::fs::read_to_string(path).unwrap();
    let part = md.split(HEAD).nth(1).unwrap();
    assert!(part.contains(RULE), "{md}");
    assert!(part.contains("On this later run"), "{md}");
    assert!(!part.contains("Rule EVERY old rule in it."), "{md}");
}
