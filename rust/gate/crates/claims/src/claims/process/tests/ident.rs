// An ident's owed citations bundled by the ident: `claims bundle --kind process --ident <IDENT>` takes every claim citing it that owes
// process-drift, a triage-only one left to the triage. And a Makefile citation's unit is named by its rule's target alone, so that no
// key carries a recipe's help text, whose commas would break `UNITS=`.

use std::path::Path;

use super::{has, in_step, put, run, world, P, WAIT, WAITS};

fn units(out: &Path) -> Vec<String> {
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("units.json")).unwrap()).unwrap();
    data["units"].as_object().unwrap().keys().cloned().collect()
}

fn other(root: &Path) {
    put(
        root,
        "rust/gate/src/other.rs",
        &format!("// {P} OTHER_RULE\npub fn more() {{}}\n"),
    );
    put(
        root,
        "docs/process/OTHER_RULE/decision.md",
        "# Other\n\nOne block.\n",
    );
    put(
        root,
        "docs/process/OTHER_RULE/ident.json",
        "{\"label\": \"MEASURED\"}\n",
    );
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.new_citations_judged.
#[test]
fn an_ident_bundles_its_own_owed_citations_alone() {
    let root = world("process-ident");
    other(&root);
    let out = root.join("b-ident");
    let (code, said) = run(
        &root,
        &[
            "bundle",
            "--ident",
            "SLOW_RULE",
            "--out",
            &out.to_string_lossy(),
        ],
    );
    assert_eq!(code, 0, "{said}");
    has(&said, "2 claim(s); dispatch the `process-drift` agent");
    assert_eq!(units(&out), [WAIT, WAITS]);
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.new_citations_judged.
#[test]
fn an_ident_owing_nothing_says_so_and_one_cited_nowhere_is_refused() {
    let root = world("process-ident-none");
    other(&root);
    let (code, said) = run(&root, &["bundle", "--ident", "NOWHERE_RULE"]);
    assert_eq!(code, 1, "{said}");
    has(&said, "no process claim cites NOWHERE_RULE");
    let more = "rust/gate/src/other.rs::more#OTHER_RULE";
    let (code, said) = super::judge(
        &root,
        &format!("VERDICT {WAIT} IN-STEP - four\nVERDICT {WAITS} IN-STEP - reads it\nVERDICT {more} IN-STEP - one\n"),
    );
    assert_eq!(code, 0, "{said}");
    let (code, said) = run(&root, &["bundle", "--ident", "SLOW_RULE"]);
    assert_eq!(code, 0, "{said}");
    has(&said, "no claim citing SLOW_RULE owes process-drift");
    // a decision edit owes its citers a triage, not a judging: the ident's bundle leaves them to `claims-triage`
    put(
        &root,
        "docs/process/SLOW_RULE/decision.md",
        "# Slow rule\n\nBuilders wait five minutes.\n",
    );
    let (code, said) = run(&root, &["bundle", "--ident", "SLOW_RULE"]);
    assert_eq!(code, 0, "{said}");
    has(&said, "2 claim(s) citing SLOW_RULE owe only a triage first");
}

// A retired decision no code cites: the close-out reads these words as none owed. A path to it, or a directory that is no decision's, is
// refused as a misspelled name is.
#[test]
fn a_decision_nothing_cites_owes_nothing() {
    let root = world("process-ident-uncited");
    put(
        &root,
        "docs/process/RETIRED_RULE/ident.json",
        "{\"label\": \"RULED\"}\n",
    );
    put(&root, "docs/process/procedures/a.md", "# A\n");
    let (code, said) = run(&root, &["bundle", "--ident", "RETIRED_RULE"]);
    assert_eq!(code, 0, "{said}");
    has(&said, "no claim citing RETIRED_RULE owes process-drift");
    for ident in ["RETIRED_RULES", "RETIRED_RULE/", "procedures"] {
        let (code, said) = run(&root, &["bundle", "--ident", ident]);
        assert_eq!(code, 1, "{said}");
        has(&said, &format!("no process claim cites {ident}, and no"));
    }
}

#[test]
fn an_ident_with_another_selection_is_refused() {
    let root = world("process-ident-both");
    let (code, said) = run(&root, &["bundle", "--ident", "SLOW_RULE", "--owed"]);
    assert_eq!(code, 1, "{said}");
    has(&said, "one of OWED=1, UNITS= or IDENT=");
    in_step(&root);
}

#[test]
fn a_makefile_citation_is_keyed_by_its_target_alone() {
    let root = world("process-makefile");
    let mk = format!(
        "# The gate.\n# {P} SLOW_RULE - builders wait\ndone:          ## [tests] tier 3, the whole gate: lint, every test   FULL=1\n\t@echo done\n\n# {P} SLOW_RULE\n_quick:\n\t@true\n\n# {P} SLOW_RULE\nbuild test: deps\n\t@true\n\n# {P} SLOW_RULE\nWAIT := 4\n"
    );
    let keys: Vec<String> = super::super::found::of_file(&root, "Makefile", &mk)
        .into_iter()
        .map(|c| c.key)
        .collect();
    assert_eq!(
        keys,
        [
            "Makefile::done#SLOW_RULE",
            "Makefile::_quick#SLOW_RULE",
            "Makefile::build#SLOW_RULE",
            "Makefile::WAIT := 4#SLOW_RULE"
        ]
    );
    let inc = super::super::found::of_file(
        &root,
        "scripts/rules.mk",
        &format!("# {P} SLOW_RULE\nlint:: ## twice, once\n\t@true\n"),
    );
    assert_eq!(inc[0].key, "scripts/rules.mk::lint#SLOW_RULE");
    // a script's run is named by its first line that is no comment, a colon in it or not
    let sh =
        super::super::found::of_file(&root, "scripts/a.sh", &format!("# {P} SLOW_RULE\nx: y\n"));
    assert_eq!(sh[0].key, "scripts/a.sh::x: y#SLOW_RULE");
}

#[test]
fn an_ident_on_the_research_claims_is_refused() {
    let root = world("process-ident-research");
    let got = crate::claims::tests::claims(&root, &["bundle", "--ident", "SLOW_RULE"]);
    assert_eq!(got.code, 2, "{}", got.stderr);
    has(
        &got.stderr,
        "argument --ident: the process claims' alone - KIND=process",
    );
}

// Catches a close-out triaging the claims of a decision another close-out is on, which gave one claim two answers.
#[test]
fn an_ident_triages_its_own_claims_alone_and_leaves_the_others_owed() {
    let root = world("process-ident-triage");
    other(&root);
    let more = "rust/gate/src/other.rs::more#OTHER_RULE";
    let (code, said) = super::judge(
        &root,
        &format!("VERDICT {WAIT} IN-STEP - four\nVERDICT {WAITS} IN-STEP - reads it\nVERDICT {more} IN-STEP - one\n"),
    );
    assert_eq!(code, 0, "{said}");
    let edit = |ident: &str| {
        let path = format!("docs/process/{ident}/decision.md");
        put(&root, &path, "# Rule\n\nOther words.\n");
    };
    edit("OTHER_RULE");
    let out = root.join("t-ident");
    let dir = out.to_string_lossy().into_owned();
    let ask = |ident: &str| run(&root, &["triage", "--ident", ident, "--out", &dir]);
    let (code, said) = ask("SLOW_RULE");
    assert_eq!(code, 0, "{said}");
    has(&said, "1 claim(s) citing other decisions owe a triage too");
    has(&said, "no process claim is owed a triage");
    edit("SLOW_RULE");
    let (code, said) = ask("SLOW_RULE");
    assert_eq!(code, 0, "{said}");
    has(&said, "2 claim(s); dispatch the `claims-triage` agent");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    assert!(!manifest.contains("OTHER_RULE"), "{manifest}");
    let reply = root.join("reply.md");
    std::fs::write(&reply, "NONE\n").unwrap();
    let reply = reply.to_string_lossy();
    let (code, said) = run(&root, &["triaged", "--bundle", &dir, "--reply", &reply]);
    assert_eq!(code, 0, "{said}");
    has(&said, "0 named, 2 cleared");
    let (_, said) = run(&root, &["owed"]);
    has(&said, more);
    assert!(!said.contains(WAIT), "{said}");
    let (code, said) = ask("NOWHERE_RULE");
    assert_eq!(code, 1, "{said}");
    has(
        &said,
        "claims-triage KIND=process: no process claim cites NOWHERE_RULE",
    );
}
