// A decision's named rules: a new-layout card's list lines `` - `<name>`: ``, each name lowercase and unique within its decision, no
// item lettered; a rule cited `DECISION.rule` outside the decision's own files, a `PROCESS:` line's among them, and bare inside them;
// refs.json listing each reference outside; an old-layout ident's lettered items passing.

use std::path::Path;

use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{cite, ident, refused, run, GOOD};
use crate::checks::tests::{held as repo, put};

// A card naming two rules, `held_writes` and `carries`.
const CARD: &str = "the rule's summary\n\n**The rule.** The session hands work off.\n\n- `held_writes`: a write of a held file;\n- `carries`: `make carry` in its tree.\n\nThe others.\n";

// `NEW_RULE` with `card` as its CLAUDE.md, its refs.json written after.
fn card(root: &Path, card: &str) {
    new_ident(root, "NEW_RULE");
    put(root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), card);
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
}

fn refs(root: &Path) {
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
}

#[test]
fn named_rules_cited_in_full_outside_and_bare_inside_pass_and_are_listed() {
    let root = repo("pi-rules-pass");
    card(&root, CARD);
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "- **`held_writes` lists what is kept.** Why.\n",
    );
    put(
        &root,
        "rust/guard/src/guards/some_hooks.rs",
        &format!(
            "{}fn a() {{}}\n// `NEW_RULE.carries`: the carry.\n",
            cite("//", "NEW_RULE.held_writes")
        ),
    );
    refs(&root);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let stored: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(
        stored["rules"],
        serde_json::json!([
            {"file": "rust/guard/src/guards/some_hooks.rs", "rule": "NEW_RULE.carries"},
            {"file": "rust/guard/src/guards/some_hooks.rs", "rule": "NEW_RULE.held_writes"},
        ])
    );
    assert_eq!(stored["citations"].as_array().unwrap().len(), 1);
    // a rule's citation carrying the summary is refused, and process-cite strips it keeping the rule
    put(
        &root,
        "rust/guard/src/guards/some_hooks.rs",
        &cite("//", &format!("`NEW_RULE.held_writes` - {NEW_SUMMARY}")),
    );
    refs(&root);
    refused(
        &run(&root, &[]),
        &format!(
            "a citation is bare (485 T54): // {}: NEW_RULE.held_writes -",
            "PROCESS"
        ),
    );
    assert!(run(&root, &["--cite", "NEW_RULE"])
        .stdout
        .contains("1 citation(s) stripped"));
    let text = std::fs::read_to_string(root.join("rust/guard/src/guards/some_hooks.rs")).unwrap();
    assert_eq!(text, cite("//", "`NEW_RULE.held_writes`"));
    assert!(run(&root, &["--cite", "NEW_RULE"])
        .stdout
        .contains("0 citation(s) stripped"));
    refs(&root);
    assert_eq!(run(&root, &[]).code, 0);
}

#[test]
fn a_malformed_a_twice_named_and_a_lettered_rule_are_refused() {
    let root = repo("pi-rules-card");
    card(
        &root,
        "the rule's summary\n\n- `held_writes`: a write;\n- `Held-Writes`: a write again;\n- `held_writes`: twice;\n- (c) a carry;\n- plain prose, no rule.\n",
    );
    let out = run(&root, &[]);
    refused(&out, "docs/process/NEW_RULE/CLAUDE.md:4: the rule name `Held-Writes` is not a rule's form - lowercase letters, digits and underscores, opening with a letter");
    refused(&out, "docs/process/NEW_RULE/CLAUDE.md:5: the rule `held_writes` is named twice, first at line 3 - a rule's name is unique within its decision");
    refused(
        &out,
        "docs/process/NEW_RULE/CLAUDE.md:6: a lettered item, (c) - name it as a rule",
    );
    assert!(out.stderr.contains("3 problem(s)"), "{}", out.stderr);
}

#[test]
fn a_reference_to_no_rule_of_its_decision_is_refused_a_process_line_s_too() {
    let root = repo("pi-rules-unknown");
    card(&root, CARD);
    put(
        &root,
        "rust/guard/src/guards/some_hooks.rs",
        &format!(
            "{}// `NEW_RULE.held_writes` stands, `NEW_RULE.no_such` does not\n",
            cite("//", "NEW_RULE.gone_rule")
        ),
    );
    refs(&root);
    let out = run(&root, &[]);
    refused(&out, "rust/guard/src/guards/some_hooks.rs:1 names NEW_RULE.gone_rule, no rule of NEW_RULE - its rules are carries, held_writes (docs/process/NEW_RULE/CLAUDE.md)");
    refused(
        &out,
        "rust/guard/src/guards/some_hooks.rs:2 names NEW_RULE.no_such, no rule of NEW_RULE",
    );
    assert!(out.stderr.contains("2 problem(s)"), "{}", out.stderr);
}

// Would catch: a rule renamed held on the verdict recorded under its old name, which only a claims round writes again; and the citation
// itself, under the old name, let through with it.
#[test]
fn a_recorded_verdict_naming_a_rule_since_renamed_is_not_refused_and_the_citation_is() {
    let root = repo("pi-rules-verdict");
    card(&root, CARD);
    let old = "PROCESS: NEW_RULE.gone_rule";
    put(
        &root,
        super::super::rules::VERDICTS,
        &format!("{{\n \"claim\": \"// {old}\"\n}}\n"),
    );
    put(&root, "docs/elsewhere.md", &format!("<!-- {old} -->\n"));
    refs(&root);
    let out = run(&root, &[]);
    refused(
        &out,
        "docs/elsewhere.md:1 names NEW_RULE.gone_rule, no rule of NEW_RULE",
    );
    assert!(!out.stderr.contains("claims-index.json"), "{}", out.stderr);
}

// Would catch: a look's record refused for the words an agent wrote in it, a retired rule's name or its own decision's in full, so that no
// look and no reading is filed (S2713); the same words let through in another file of that name or of that folder; or the record rewritten.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn the_words_quoted_in_a_look_s_record_are_not_asked_and_other_files_are() {
    let root = repo("pi-rules-looks");
    card(&root, CARD);
    let record = format!("{DIR}/NEW_RULE/measurements/looks.jsonl");
    let said = "{\"how\":\"rests on NEW_RULE.gone_rule, not NEW_RULE.carries\"}\n";
    let other = format!("{DIR}/NEW_RULE/measurements/other.jsonl");
    for at in [&record, &other, "docs/looks.jsonl"] {
        put(&root, at, said);
    }
    refs(&root);
    let out = run(&root, &[]);
    for at in [&other, "docs/looks.jsonl"] {
        refused(
            &out,
            &format!("{at}:1 names NEW_RULE.gone_rule, no rule of"),
        );
    }
    assert!(!out.stderr.contains(&record), "{}", out.stderr);
    let changed = [record.clone(), other.clone()];
    let wrote = super::super::own_rules::settle(&root, &changed).unwrap();
    assert_eq!(wrote, [other]);
    assert_eq!(std::fs::read_to_string(root.join(&record)).unwrap(), said);
}

#[test]
fn the_full_form_inside_its_own_files_is_refused_refs_json_aside() {
    let root = repo("pi-rules-own");
    card(&root, CARD);
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Why.\n\n- `NEW_RULE.carries` is the hook's.\n",
    );
    put(&root, "docs/elsewhere.md", "Held by `NEW_RULE.carries`.\n");
    // a patch a saved measurement tried stays as it was tried
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/2026-12-25/trial/tried.patch"),
        "+// NEW_RULE.carries\n",
    );
    refs(&root);
    let out = run(&root, &[]);
    refused(&out, "docs/process/NEW_RULE/why.md:3 names NEW_RULE.carries in its own decision's files - write it bare there, `carries`; the full form is for files outside docs/process/NEW_RULE/");
    // refs.json, which lists docs/elsewhere.md's reference in full, is not refused for it
    assert!(out.stderr.contains("1 problem(s)"), "{}", out.stderr);
}

#[test]
fn an_old_layout_ident_s_lettered_items_and_references_pass_until_the_rollout() {
    let root = repo("pi-rules-old");
    ident(&root, "OLD_RULE", GOOD);
    put(
        &root,
        &format!("{DIR}/OLD_RULE/decision.md"),
        "# The decision\n\n- (a) a write;\n- (b) a carry.\n",
    );
    put(&root, "docs/elsewhere.md", "Held by `OLD_RULE.no_such`.\n");
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// A reference is the ident whole, a word boundary before it, and never a file name: `NEW_RULE.json`, `NEW_RULE.md` or a path's
// `ident.json` names no rule.
#[test]
fn a_file_name_and_a_longer_ident_are_no_rule_reference() {
    let root = repo("pi-rules-files");
    card(&root, CARD);
    put(
        &root,
        "docs/elsewhere.md",
        "See `NEW_RULE.json`, NEW_RULE.md, NOT_NEW_RULE.no_such, XNEW_RULE.no_such and docs/process/NEW_RULE/ident.json.\n",
    );
    refs(&root);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let stored: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(stored["rules"], serde_json::json!([]));
    // nor may a card name a rule a file's extension, which no reference could reach
    card(
        &root,
        "the rule's summary\n\n- `json`: a rule named as a file's type;\n",
    );
    refused(
        &run(&root, &[]),
        "docs/process/NEW_RULE/CLAUDE.md:3: the rule name `json` is a file's extension",
    );
}

#[test]
fn a_reference_to_a_card_naming_no_rule_says_so() {
    let root = repo("pi-rules-none");
    card(&root, "the rule's summary\n\nThe rule, no list.\n");
    put(&root, "docs/elsewhere.md", "Held by `NEW_RULE.carries`.\n");
    refs(&root);
    refused(
        &run(&root, &[]),
        "docs/elsewhere.md:1 names NEW_RULE.carries, no rule of NEW_RULE - it names none",
    );
}
