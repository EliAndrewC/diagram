// `--delta` (`make builder-checks`): the check's problems the tree's delta names, and no other - a new setting uncited, a stale
// baseline row a removal leaves and an ident's own file changed refused at the builder; another task's problem left to the landing.

use std::path::Path;

use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, ident, run, GOOD};
use crate::checks::process_idents::settings::BASELINE;
use crate::checks::tests::{based, commit, held as repo, put};

#[test]
fn the_delta_form_refuses_what_the_delta_names_and_leaves_the_rest_to_the_landing() {
    let root = repo("pi-delta");
    ident(&root, "SOME_RULE", GOOD);
    // another task's problem, standing at the base
    put(&root, "rust/gate/old.rs", "pub const OLD: u32 = 4;\n");
    put(&root, "rust/gate/gone.rs", "pub const GONE: u32 = 5;\n");
    put(
        &root,
        BASELINE,
        "{\"file\":\"rust/gate/gone.rs\",\"name\":\"GONE\",\"kind\":\"rust\",\"init\":\"5\"}\n",
    );
    commit(&root);
    based(&root);
    // every ask for the untracked files is answered from one scan, the whole check's too
    let _ = karo_base::untracked::scans();
    let clean = run(&root, &["--delta"]);
    assert_eq!(karo_base::untracked::scans(), 1);
    let _ = run(&root, &[]);
    assert_eq!(karo_base::untracked::scans(), 1);
    assert_eq!(
        (clean.code, clean.stdout.as_str()),
        (0, "check-process-idents: no problem in the delta's 0 file(s); what stands elsewhere is the landing's\n"),
        "{}",
        clean.stderr
    );
    // a new setting uncited, in an untracked file
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr
            .contains("rust/gate/new.rs:1: the setting NEW (6)"),
        "{}",
        out.stderr
    );
    assert!(!out.stderr.contains("old.rs"), "{}", out.stderr);
    assert!(
        out.stderr.ends_with("check-process-idents: 1 problem(s) in the delta's 1 file(s); what stands elsewhere is the landing's\n"),
        "{}",
        out.stderr
    );
    put(
        &root,
        "rust/gate/new.rs",
        &format!("{}pub const NEW: u32 = 6;\n", cite("//", "NONE")),
    );
    assert_eq!(run(&root, &["--delta"]).code, 0);
    // the stale baseline row a removal leaves
    put(&root, "rust/gate/gone.rs", "fn f() {}\n");
    let stale = run(&root, &["--delta"]);
    assert!(
        stale.code == 1
            && stale
                .stderr
                .contains(&format!("{BASELINE} lists rust/gate/gone.rs GONE (5)")),
        "{}",
        stale.stderr
    );
    put(&root, "rust/gate/gone.rs", "pub const GONE: u32 = 5;\n");
    // an ident's own file changed: its problems name the ident, not the file
    put(
        &root,
        "docs/process/SOME_RULE/ident.json",
        &GOOD.replace("{\"label\"", "{\"summary\": \"\", \"label\""),
    );
    let card = run(&root, &["--delta"]);
    assert!(
        card.code == 1 && card.stderr.contains("SOME_RULE's summary is empty"),
        "{}",
        card.stderr
    );
    assert!(!card.stderr.contains("old.rs"), "{}", card.stderr);
}

#[test]
fn a_path_or_ident_is_named_only_whole() {
    use crate::checks::process_idents::named;
    let delta = vec![
        "rust/a.rs".to_owned(),
        "docs/process/SOME_RULE/ident.json".to_owned(),
    ];
    assert!(named("rust/a.rs:3: the setting X (1)", &delta));
    assert!(named("x.jsonl lists rust/a.rs X (1), gone", &delta));
    assert!(!named("rust/a.rs.bak:3: the setting X (1)", &delta));
    assert!(!named("crust/a.rs:3: the setting X (1)", &delta));
    assert!(named("SOME_RULE's summary is empty", &delta));
    assert!(named("docs/process/SOME_RULE/ has no history.md", &delta));
    assert!(!named("SOME_RULE_TWO's summary is empty", &delta));
}

// `NEW_RULE` with a card naming the rule `bites`, the code file `CODE` holding `code` and its module's test file `TESTS` holding
// `tests`, its references written and all of it the base the delta is read against.
fn at_base(root: &Path, code: &str, tests: &str) {
    new_ident(root, "NEW_RULE");
    put(
        root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        "the rule's summary\n\n- `bites`: it bites.\n",
    );
    put(root, CODE, code);
    put(root, TESTS, tests);
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
    commit(root);
    based(root);
}

const CODE: &str = "rust/gate/crates/y/src/q.rs";
const TESTS: &str = "rust/gate/crates/y/src/q/tests.rs";
const OLDER: &str = "#[test]\nfn older() {}\n";
const UNSTATED: &str = "1 test of the code citing NEW_RULE names no rule of its card: later - ";
// What a change adds to the tests: one that states no rule.
const LATER: &str = "#[test]\nfn later() {}\n";

// The delta's test file is the first of its kind to cite the ident, and the stored `refs.json`, which the hand-in alone regenerates,
// does not list it yet: a test it adds with no rule is refused all the same, and the one that stood is not.
#[test]
fn a_test_file_that_first_names_an_ident_is_judged_before_its_refs_are_written_again() {
    let root = repo("pi-delta-first-citation");
    at_base(&root, "fn q() {}\n", OLDER);
    assert_eq!(run(&root, &["--delta"]).code, 0);
    put(
        &root,
        TESTS,
        &format!(
            "{OLDER}\n{}// Asserts NEW_RULE.bites.\n#[test]\nfn newer() {{}}\n{LATER}",
            cite("//", "NEW_RULE")
        ),
    );
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr.contains(&format!("{TESTS}: {UNSTATED}")),
        "{}",
        out.stderr
    );
}

// An ident whose own files name another path than its stored `refs.json` lists has the list written, and passes; one whose
// list is missing too. Another problem of the delta still refuses, the list written all the same.
#[test]
fn a_stale_list_of_the_delta_is_written_and_refuses_nothing() {
    let root = repo("pi-delta-writes-refs");
    at_base(&root, "fn q() {}\n", OLDER);
    let list = format!("{DIR}/NEW_RULE/refs.json");
    let wrote = format!("check-process-idents: written: {list}\n");
    let own = format!("{DIR}/NEW_RULE/why.md");
    put(&root, &own, &format!("Why: `{CODE}`.\n"));
    assert!(run(&root, &[]).stderr.contains("refs.json is stale"));
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.starts_with(&wrote), "{}", out.stdout);
    assert!(!run(&root, &[]).stderr.contains("refs.json"));
    // a second run has nothing to write
    assert!(!run(&root, &["--delta"]).stdout.contains("written"));
    std::fs::remove_file(root.join(&list)).unwrap();
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.starts_with(&wrote), "{}", out.stderr);
    assert!(out.stderr.contains("the setting NEW (6)"), "{}", out.stderr);
    assert!(root.join(&list).exists());
}

// A citation added to a code file asks a rule of the test its change adds and none of the one that stood; one taken out leaves the
// `untested_by_design` entry that listed them naming no test, which is refused, though the delta names no test file.
#[test]
fn a_citation_added_or_taken_out_is_judged_on_the_tests_of_its_code() {
    let root = repo("pi-delta-code-citation");
    at_base(&root, "fn q() {}\n", OLDER);
    let cites = format!("fn q() {{}}\n{}", cite("//", "NEW_RULE"));
    put(&root, CODE, &cites);
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    put(&root, TESTS, &format!("{OLDER}{LATER}"));
    let out = run(&root, &["--delta"]);
    assert!(
        out.code == 1 && out.stderr.contains(&format!("{TESTS}: {UNSTATED}")),
        "{}{}",
        out.stdout,
        out.stderr
    );
    // listed by design, and that the base: clean, until the citation is taken out
    let path = root.join(format!("{DIR}/NEW_RULE/ident.json"));
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    v["untested_by_design"] = serde_json::json!([{"tests": TESTS, "why": "a seam"}]);
    std::fs::write(&path, v.to_string()).unwrap();
    commit(&root);
    based(&root);
    assert_eq!(run(&root, &["--delta"]).code, 0);
    put(&root, CODE, "fn q() {}\n");
    let out = run(&root, &["--delta"]);
    assert!(
        out.code == 1
            && out.stderr.contains(&format!(
                "the untested_by_design entry {TESTS} names no test of the code citing NEW_RULE"
            )),
        "{}{}",
        out.stdout,
        out.stderr
    );
}

// Another task's problem with an ident is not the delta's where the delta holds that ident's generated `refs.json` alone, as every
// hand-in naming the ident does; it is the delta's where the delta holds a file of the ident written by hand.
#[test]
fn a_regenerated_refs_json_takes_no_red_of_another_task_s() {
    let root = repo("pi-delta-refs-alone");
    let cites = format!("fn q() {{}}\n{}", cite("//", "NEW_RULE"));
    at_base(&root, &cites, OLDER);
    let json = format!("{DIR}/NEW_RULE/ident.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(&json)).unwrap()).unwrap();
    v["untested_by_design"] = serde_json::json!([{"tests": "tests/none.rs", "why": "a seam"}]);
    put(&root, &json, &v.to_string());
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    put(&root, "docs/named.md", "under NEW_RULE\n");
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &["--delta"]);
    assert_eq!(
        (out.code, out.stdout.as_str()),
        (0, "check-process-idents: no problem in the delta's 2 file(s); what stands elsewhere is the landing's\n"),
        "{}",
        out.stderr
    );
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), "Why not.\n");
    let out = run(&root, &["--delta"]);
    assert!(
        out.code == 1 && out.stderr.contains("entry tests/none.rs names no test"),
        "{}",
        out.stderr
    );
}

// Would catch an unstated test of an ident whose card names no rule told to name one of none: it is told to name a rule on the card.
#[test]
fn a_test_of_an_ident_whose_card_names_no_rule_is_told_to_name_one_there() {
    let root = repo("pi-delta-no-rule");
    at_base(&root, "fn q() {}\n", OLDER);
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        "the rule's summary\n",
    );
    let cites = format!("fn q() {{}}\n{}", cite("//", "NEW_RULE"));
    put(&root, CODE, &cites);
    put(&root, TESTS, LATER);
    let out = run(&root, &["--delta"]);
    let told = out
        .stderr
        .contains("its card names no rule - name the rule each states on ");
    assert!(out.code == 1 && told, "{}{}", out.stdout, out.stderr);
}

// Catches a rule taken off a decision's card while an unchanged file still names it: that file is in no change, and only the decision's
// stored list leads to it. Where a list is missing none can be trusted, and every file is read.
#[test]
fn a_rule_taken_out_is_met_in_the_unchanged_file_naming_it() {
    let root = repo("pi-delta-rule-gone");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    let card = format!("{DIR}/NEW_RULE/CLAUDE.md");
    let kept = std::fs::read_to_string(root.join(&card)).unwrap();
    put(&root, &card, &format!("{kept}\n- `carries`: a carry.\n"));
    put(&root, "docs/a.md", "held by NEW_RULE.carries here\n");
    for name in ["NEW_RULE", "SECOND_RULE"] {
        assert_eq!(run(&root, &["--refs", name]).code, 0);
    }
    commit(&root);
    based(&root);
    put(&root, &card, &kept);
    let red = |out: &crate::checks::Outcome| {
        out.code == 1 && out.stderr.contains("docs/a.md:1 names NEW_RULE.carries")
    };
    let out = run(&root, &["--delta"]);
    assert!(red(&out), "{}{}", out.stdout, out.stderr);
    std::fs::remove_file(root.join(format!("{DIR}/SECOND_RULE/refs.json"))).unwrap();
    std::fs::write(root.join(format!("{DIR}/NEW_RULE/refs.json")), "{}").unwrap();
    let out = run(&root, &["--delta"]);
    assert!(red(&out), "{}{}", out.stdout, out.stderr);
}

// Catches a base git cannot read taken for a change of nothing.
#[test]
fn a_base_git_cannot_read_is_refused() {
    let root = karo_os::tempdir::TempDir::new("pi-delta-no-git");
    let out = super::super::delta(&root);
    assert_eq!(out.code, 1);
    assert!(
        out.stderr.starts_with("check-process-idents: git diff"),
        "{}",
        out.stderr
    );
}

// A page under `docs/process/process-idents/` lays no other problem to the delta: that folder's name stands in the fix command of
// another task's stale row, and in the page many problems point to. A misnamed ident's own problem is still the delta's.
#[test]
fn a_folder_of_pages_is_no_ident_its_problems_name() {
    let root = repo("pi-delta-pages");
    ident(&root, "SOME_RULE", GOOD);
    put(
        &root,
        BASELINE,
        "{\"file\":\"rust/gate/gone.rs\",\"name\":\"GONE\",\"kind\":\"rust\",\"init\":\"5\"}\n",
    );
    commit(&root);
    based(&root);
    put(&root, "docs/process/process-idents/part-1.md", "a page\n");
    let page = run(&root, &["--delta"]);
    assert_eq!(
        (page.code, page.stdout.as_str()),
        (0, "check-process-idents: no problem in the delta's 1 file(s); what stands elsewhere is the landing's\n"),
        "{}",
        page.stderr
    );
    put(&root, "docs/process/Misnamed/ident.json", GOOD);
    let misnamed = run(&root, &["--delta"]);
    assert!(
        misnamed.code == 1
            && misnamed
                .stderr
                .contains("docs/process/Misnamed/ holds an ident.json but its name"),
        "{}",
        misnamed.stderr
    );
    assert!(!misnamed.stderr.contains("GONE"), "{}", misnamed.stderr);
}
