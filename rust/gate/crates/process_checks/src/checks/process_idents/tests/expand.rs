// `--rule`: a rule citation expanded - per `<IDENT>.<rule>` the decision's title, its card bullet and
// its why.md bullet; a bare `<IDENT>` its card's summary line; an unknown ident or rule refused naming the decision's rules.

use std::path::Path;

use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{ident, refused, run, GOOD};
use crate::checks::tests::{held as repo, put};

// A card naming three rules, `held_writes` running on to a second line.
const CARD: &str = "the rule's summary\n\n**Refused:**\n\n- `held_writes`: a write of a held file,\n  judged by its paths;\n- `carries`: `make carry` in its tree.\n- `escapes`: a reason under two words.\n\nThe others.\n";

// Its why.md: `held_writes` with a sub-bullet, `carries` and `escapes` sharing one bullet, a bullet whose prose alone names
// `held_writes`.
const WHY: &str = "The opening.\n\n- **`held_writes`: a held file is the session's.** Its reason,\n  on two lines.\n  - Its limit: one.\n- **`carries` and `escapes`: a carry states both.** Their reason.\n- **Other: prose naming `held_writes`.** Not it.\n";

fn decision(root: &Path) {
    new_ident(root, "NEW_RULE");
    put(root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), CARD);
    put(root, &format!("{DIR}/NEW_RULE/why.md"), WHY);
}

// Asserts PROCESS_CITATION_FORM.citation_bare.
#[test]
fn a_rule_prints_its_title_card_bullet_and_why_bullet_whole() {
    let root = repo("pi-expand-rule");
    decision(&root);
    let out = run(&root, &["--rule", "NEW_RULE.held_writes"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let card = format!("{DIR}/NEW_RULE/CLAUDE.md:5");
    let why = format!("{DIR}/NEW_RULE/why.md:3");
    assert_eq!(
        out.stdout,
        format!("NEW_RULE.held_writes - {NEW_SUMMARY}\ncard, {card}:\n- `held_writes`: a write of a held file,\n  judged by its paths;\nwhy, {why}:\n- **`held_writes`: a held file is the session's.** Its reason,\n  on two lines.\n  - Its limit: one.\n")
    );
}

// Asserts PROCESS_CITATION_FORM.citation_bare.
#[test]
fn several_rules_print_in_order_and_a_shared_why_bullet_serves_each() {
    let root = repo("pi-expand-several");
    decision(&root);
    let out = run(
        &root,
        &["--rule", "NEW_RULE.escapes, NEW_RULE.carries\tNEW_RULE"],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    let blocks: Vec<&str> = out.stdout.split("\n\n").collect();
    assert_eq!(blocks.len(), 3, "{}", out.stdout);
    assert!(
        blocks[0].starts_with("NEW_RULE.escapes - "),
        "{}",
        out.stdout
    );
    assert!(
        blocks[0].contains("- `escapes`: a reason under two words."),
        "{}",
        out.stdout
    );
    assert!(
        blocks[0].ends_with("- **`carries` and `escapes`: a carry states both.** Their reason."),
        "{}",
        out.stdout
    );
    assert!(
        blocks[1].starts_with("NEW_RULE.carries - "),
        "{}",
        out.stdout
    );
    assert!(
        blocks[1].contains("- **`carries` and `escapes`"),
        "{}",
        out.stdout
    );
    // a bare ident: its summary line alone
    assert_eq!(blocks[2], format!("NEW_RULE - {NEW_SUMMARY}\n"));
}

// Asserts PROCESS_CITATION_FORM.citation_bare.
#[test]
fn a_rule_no_why_bullet_names_prints_its_card_and_says_so() {
    let root = repo("pi-expand-nowhy");
    decision(&root);
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Why, and nothing named.\n",
    );
    let out = run(&root, &["--rule", "NEW_RULE.carries"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("- `carries`: `make carry` in its tree.\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.ends_with(&format!(
            "why: no bullet of {DIR}/NEW_RULE/why.md names `carries`\n"
        )),
        "{}",
        out.stdout
    );
}

#[test]
fn an_unknown_rule_is_refused_naming_the_decisions_rules_and_the_rest_still_print() {
    let root = repo("pi-expand-unknown-rule");
    decision(&root);
    let out = run(&root, &["--rule", "NEW_RULE.nothing NEW_RULE.carries"]);
    refused(
        &out,
        "NEW_RULE.nothing: no rule of NEW_RULE - its rules are held_writes, carries, escapes",
    );
    assert!(
        out.stdout.starts_with("NEW_RULE.carries - "),
        "{}",
        out.stdout
    );
}

#[test]
fn an_unknown_ident_is_refused() {
    let root = repo("pi-expand-unknown-ident");
    decision(&root);
    let out = run(&root, &["--rule", "NO_SUCH.carries"]);
    refused(
        &out,
        &format!("NO_SUCH.carries: no decision NO_SUCH - {DIR}/NO_SUCH/ does not exist"),
    );
    assert_eq!(out.stdout, "");
}

#[test]
fn an_old_layout_decision_prints_its_title_and_has_no_rules() {
    let root = repo("pi-expand-old");
    ident(&root, "OLD_RULE", GOOD);
    put(
        &root,
        &format!("{DIR}/OLD_RULE/decision.md"),
        "# OLD_RULE: the old title\n\nIts text.\n",
    );
    ident(&root, "BARE_HEAD", GOOD);
    let out = run(&root, &["--rule", "OLD_RULE OLD_RULE.some BARE_HEAD"]);
    refused(&out, &format!("OLD_RULE.some: no rule of OLD_RULE - it names none (an old-layout decision, {DIR}/OLD_RULE/decision.md)"));
    // the title after the ident's own name, else the heading whole
    assert_eq!(
        out.stdout,
        "OLD_RULE - the old title\n\nBARE_HEAD - The decision\n"
    );
}

#[test]
fn a_new_layout_card_naming_no_rules_is_refused_naming_its_card() {
    let root = repo("pi-expand-no-rules");
    new_ident(&root, "NO_RULES");
    let out = run(&root, &["--rule", "NO_RULES.any"]);
    refused(
        &out,
        &format!("NO_RULES.any: no rule of NO_RULES - it names none (its card, {DIR}/NO_RULES/CLAUDE.md)"),
    );
    assert_eq!(out.stdout, "");
}

#[test]
fn no_rule_named_is_a_usage_error() {
    let root = repo("pi-expand-usage");
    let out = run(&root, &["--rule", " , "]);
    assert_eq!(out.code, 2, "{}", out.stderr);
    assert!(out.stderr.contains("--rule"), "{}", out.stderr);
    assert_eq!(super::cli(&["--rule".to_owned()]).code, 2);
}
