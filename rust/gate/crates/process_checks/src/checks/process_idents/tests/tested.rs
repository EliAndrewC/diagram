// The checked rule `tested_behaviors_stated`: each test of the code citing a new-layout ident - a Rust `#[test]` of the files found
// from its citing code, or a guard suite's case - names a rule of the ident's card, or of another decision's, as `<IDENT>.<rule>`, or the ident's `ident.json`
// lists it `untested_by_design` with why; else `check process-idents --delta` refuses its file, where the change adds or edits the test.

use std::path::Path;

use super::super::tested::listed;
use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, run};
use crate::checks::tests::{based, commit, held, put};

// The test ident's name, which no real ident has, so no real ident's `named_by` lists this file for it.
const ID: &str = "NEW_RULE";

// A repository whose base holds one page, so that all a test puts there is its change.
fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    let root = held(tag);
    put(&root, "docs/a.md", "a\n");
    commit(&root);
    based(&root);
    root
}

// `NEW_RULE` with a card naming the rule `bites`, its code `rust/gate/crates/y/src/q.rs` citing it, the test file `tests_rs`
// beside that code, and its references written as `make process-refs` writes them.
fn tested_ident(root: &Path, tests_rs: &str) {
    new_ident(root, ID);
    put(
        root,
        &format!("{DIR}/{ID}/CLAUDE.md"),
        "the rule's summary\n\n- `bites`: it bites.\n",
    );
    put(
        root,
        "rust/gate/crates/y/src/q.rs",
        &format!("fn q() {{}}\n{}", cite("//", ID)),
    );
    put(root, "rust/gate/crates/y/src/q/tests.rs", tests_rs);
    refs(root);
}

fn refs(root: &Path) {
    assert_eq!(run(root, &["--refs", ID]).code, 0);
}

// `NEW_RULE`'s ident.json with `key` set to `value` (JSON).
fn json_with(root: &Path, key: &str, value: &str) {
    let path = root.join(format!("{DIR}/{ID}/ident.json"));
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    v[key] = serde_json::from_str(value).unwrap();
    put(root, &format!("{DIR}/{ID}/ident.json"), &v.to_string());
}

// A builder's own check's refusals naming `tested_behaviors_stated`.
fn tested_problems(root: &Path) -> Vec<String> {
    run(root, &["--delta"])
        .stderr
        .lines()
        .filter(|l| l.contains("`tested_behaviors_stated`"))
        .map(|l| l.trim_start_matches("check-process-idents: ").to_owned())
        .collect()
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_test_naming_no_rule_of_the_card_is_refused_at_its_file_and_one_citing_a_rule_passes() {
    let root = repo("pf-tested-refused");
    tested_ident(
        &root,
        &format!("#[test]\nfn unstated() {{}}\n\n// it bites\n// Asserts {ID}.bites.\n#[test]\nfn stated_in_its_doc() {{}}\n\n#[test]\nfn stated_in_its_body() {{\n    // Asserts {ID}.bites.\n}}\n"),
    );
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("rust/gate/crates/y/src/q/tests.rs: 1 test of the code citing NEW_RULE names no rule of its card: unstated - "), "{}", got[0]);
    assert!(
        got[0].contains("`// Asserts NEW_RULE.bites.` (one of NEW_RULE.bites)")
            && got[0].contains("untested_by_design"),
        "{}",
        got[0]
    );
    // the one unstated test cites the rule: the run passes
    tested_ident(
        &root,
        &format!("// Asserts {ID}.bites.\n#[test]\nfn unstated() {{}}\n"),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// Code citing two decisions has tests of either: one naming the other's rule passes, whether alone on its line or beside more
// words, and one naming a rule no card has, or the other decision alone, is refused.
// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_test_naming_another_decision_s_rule_passes_and_one_naming_a_rule_no_card_has_is_refused() {
    let root = repo("pf-tested-another");
    tested_ident(
        &root,
        "// Asserts OTHER_RULE.holds.\n#[test]\nfn of_the_other() {}\n\n// Asserts what it says, OTHER_RULE.holds and more.\n#[test]\nfn in_words() {}\n\n// Asserts OTHER_RULE.gone.\n#[test]\nfn of_no_rule() {}\n\n// Asserts NO_SUCH.holds.\n#[test]\nfn of_no_decision() {}\n\n// Asserts OTHER_RULE alone.\n#[test]\nfn of_no_name() {}\n\n// it holds, OTHER_RULE.holds\n#[test]\nfn in_no_asserts() {}\n",
    );
    put(
        &root,
        "docs/process/OTHER_RULE/CLAUDE.md",
        "Another rule\n\n- `holds`: it holds.\n",
    );
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    let named = "4 tests of the code citing NEW_RULE names no rule of its card: of_no_rule, of_no_decision, of_no_name, in_no_asserts - ";
    assert!(got[0].contains(named), "{got:?}");
    assert!(got[0].contains("or the rule of another decision it does assert"));
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_suite_case_is_stated_by_its_section_s_comment_and_a_case_of_another_section_is_not() {
    let root = repo("pf-tested-suite");
    tested_ident(&root, "");
    put(
        &root,
        "rust/guard/src/guards/x_hooks.rs",
        &format!("fn f() {{}}\n{}", cite("//", ID)),
    );
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        &format!("#!/usr/bin/env bash\n# proves x bites\necho \"1. WHAT IS REFUSED\"\n# Asserts {ID}.bites.\ncheck \"a write\" blocked \"$(e)\"\necho \"2. WHAT PASSES\"\nA=1 check \"a read\" ok \"$(e)\"\n"),
    );
    refs(&root);
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].starts_with("tests/hooks/test-x-hooks.sh: 1 test of the code citing NEW_RULE names no rule of its card: a read - "),
        "{}",
        got[0]
    );
}

// A test beside code that cites no decision may state a decision's rule, and the tests beside it owe none; the same file citing
// the decision, or naming its rule on any other line, is code citing it, and they do.
// An `untested_by_design` entry for them is refused as one nothing asks for, whether it names the test, the file or its
// directory, and passes once a test it covers owes a rule.
// Would catch one `Asserts` line making every other test of its file owe a rule, or an entry nobody needs passing in silence.
// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_file_naming_a_rule_on_asserts_lines_alone_owes_none_from_its_other_tests() {
    let root = repo("pf-tested-asserts-alone");
    tested_ident(&root, "");
    let file = "rust/gate/crates/y/src/other/tests.rs";
    let own = format!(
        "// Asserts {ID}.bites.\n#[test]\nfn states() {{}}\n\n#[test]\nfn of_its_own_code() {{}}\n"
    );
    put(&root, file, &own);
    refs(&root);
    assert_eq!(tested_problems(&root), Vec::<String>::new());
    let list = |tests: &str| format!(r#"[{{"tests": "{tests}", "why": "its own code's"}}]"#);
    let dir = "rust/gate/crates/y/src/";
    for tests in [file, &format!("{file}::of_its_own_code"), dir] {
        json_with(&root, "untested_by_design", &list(tests));
        let got = tested_problems(&root);
        assert_eq!(got.len(), 1, "{tests}: {got:?}");
        let want = format!("{DIR}/{ID}/ident.json: the untested_by_design entry {tests} covers only tests that owe {ID} no rule, their files naming it on `Asserts` lines alone - take it out ");
        assert!(got[0].starts_with(&want), "{}", got[0]);
    }
    // the directory's entry is asked for by one test there of code citing the decision
    let citing = "rust/gate/crates/y/src/q/tests.rs";
    put(&root, citing, "#[test]\nfn a_seam() {}\n");
    assert_eq!(tested_problems(&root), Vec::<String>::new());
    put(&root, citing, "");
    // and the file's own, once the file cites the decision
    json_with(&root, "untested_by_design", &list(file));
    put(&root, file, &format!("{own}{}", cite("//", ID)));
    refs(&root);
    assert_eq!(tested_problems(&root), Vec::<String>::new());
    json_with(&root, "untested_by_design", "[]");
    for more in [cite("//", ID), format!("// as {ID}.bites has it\n")] {
        put(&root, file, &format!("{own}{more}"));
        refs(&root);
        let got = tested_problems(&root).join("\n");
        assert!(
            got.contains("names no rule of its card: of_its_own_code - "),
            "{more}: {got}"
        );
    }
}

// A suite case under no heading is stated by the comment run directly above it, and that comment states no other
// case: a blank line or a case between ends the run. Some suites have no headings, and otherwise none of their cases could state a
// rule.
#[test]
fn a_suite_case_under_no_heading_is_stated_by_the_comment_directly_above_it_and_no_other_case_by_it(
) {
    let root = repo("pf-tested-suite-above");
    tested_ident(&root, "");
    put(
        &root,
        "rust/guard/src/guards/x_hooks.rs",
        &format!("fn f() {{}}\n{}", cite("//", ID)),
    );
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        &format!("#!/usr/bin/env bash\n# Asserts {ID}.bites.\ncheck \"a write\" blocked \"$(e)\"\ncheck \"a second write\" blocked \"$(e)\"\n# Asserts {ID}.bites.\n\ncheck \"a move\" blocked \"$(e)\"\necho \"1. WHAT PASSES\"\n# it reads\n# Asserts {ID}.bites.\ncheck \"a read\" ok \"$(e)\"\n"),
    );
    refs(&root);
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].starts_with("tests/hooks/test-x-hooks.sh: 2 tests of the code citing NEW_RULE names no rule of its card: a second write, a move - "),
        "{}",
        got[0]
    );
    assert!(
        got[0]
            .contains("a suite case's section or, under no heading, the comment directly above it"),
        "{}",
        got[0]
    );
}

// A guard that stands in a shared crate has its suite's cases read as the guard crate's own do.
#[test]
fn a_shared_crate_s_guard_has_its_suite_s_cases_read() {
    let root = repo("pf-tested-shared");
    tested_ident(&root, "");
    put(
        &root,
        "rust/guard/shared/hooks/src/guards/x_hooks.rs",
        &format!("fn f() {{}}\n{}", cite("//", ID)),
    );
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        "#!/usr/bin/env bash\necho \"1. WHAT PASSES\"\ncheck \"a read\" ok \"$(e)\"\n",
    );
    refs(&root);
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].starts_with("tests/hooks/test-x-hooks.sh: 1 test of the code citing NEW_RULE names no rule of its card: a read - "),
        "{}",
        got[0]
    );
}

// Each form a suite asserts a case in, read by its label: a form the reader does not know leaves its suite's cases unfound, and so
// never asked for a rule.
#[test]
fn a_suite_s_cases_are_read_through_the_helpers_it_defines_and_a_pass_counted_in_place() {
    let root = repo("pf-tested-forms");
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        r#"#!/usr/bin/env bash
pass=0 fail=0
ok() { echo "  ok $1"; pass=$((pass+1)); }
bad() { fail=$((fail+1)); echo "FAIL: $1"; }
check() { if eval "$2"; then ok; else bad "$1"; fi; }
says() { [ "$RC" -eq 0 ] && ok "$1" || bad "$1"; }  # says <label>
run() {  # run <command>
  OUT=$("$HOOK" <<< "$1")
}
expect_block() {  # <command> <words>
  run "$1"
  if [ "$RC" -eq 2 ]; then pass=$((pass + 1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK for: $1"; fi
}
expect_both() {
  expect_block "$1" x
}
# --- what is refused
# Asserts NEW_RULE.bites.
[ "$RC" -eq 2 ] && ok "an ok" || bad "not blocked"
[ "$A" = b ]   && ok "a split line" || bad "split"
check "a test to run" '[ -s x ]'
A=1 says "a named helper"
for c in a b; do expect_block "$c in a loop" 'words'; done
expect_block 'a single-quoted command' 'words'
expect_both "through two helpers"
expect_block a1 Write "$(w "$C/x")"
case_01() {  # a part
  if [ -s x ]; then ok; else bad "a bare ok"; fi
}
#--- no heading
echo "2. WHAT PASSES"
case "$OUT" in x) ok "one of two arms" ;; *) ok "never counted" ;; esac
[ -s x ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: told by its failure"; }
[ -s x ] && { echo "  ok  told by its pass"; pass=$((pass+1)); } || echo "FAIL: not this"
[ -s x ] && pass=$((pass+1))
# [ 1 ] && ok "a comment"
awk '{ ok = 0; n = 1 }'
sourced "a named outcome" refused "$(e)"
echo "done" ok
torn() {
"#,
    );
    put(&root, "rust/guard/src/guards/x_hooks.rs", "fn f() {}\n");
    let code = ["rust/guard/src/guards/x_hooks.rs".to_owned()];
    let got: Vec<String> = listed(&root, &code, None)
        .iter()
        .map(|t| format!("{} [{}]", t.name, t.text.replace('\n', " ")))
        .collect();
    let refused = "[what is refused Asserts NEW_RULE.bites. --- no heading]";
    let passes = r#"[2. WHAT PASSES [ 1 ] && ok "a comment"]"#;
    assert_eq!(
        got,
        [
            format!("an ok {refused}"),
            format!("a split line {refused}"),
            format!("a test to run {refused}"),
            format!("a named helper {refused}"),
            format!("$c in a loop {refused}"),
            format!("a single-quoted command {refused}"),
            format!("through two helpers {refused}"),
            format!("a1 Write \"$(w \"$C/x\")\" {refused}"),
            format!("a bare ok {refused}"),
            format!("one of two arms {passes}"),
            format!("told by its failure {passes}"),
            format!("told by its pass {passes}"),
            format!("[ -s x ] && pass=$((pass+1)) {passes}"),
            format!("a named outcome {passes}"),
        ],
        "{got:#?}"
    );
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn an_untested_by_design_entry_passes_its_tests_and_one_with_no_why_or_matching_none_is_refused() {
    let root = repo("pf-tested-design");
    tested_ident(
        &root,
        "#[test]\nfn a_seam() {}\n#[test]\nfn a_parser_corner() {}\n",
    );
    put(
        &root,
        "rust/gate/crates/y/src/q/tests/more.rs",
        "#[test]\nfn one() {}\n#[test]\nfn two() {}\n",
    );
    json_with(
        &root,
        "untested_by_design",
        r#"[{"tests": "rust/gate/crates/y/src/q/tests.rs::a_seam", "why": "a seam"}, {"tests": "rust/gate/crates/y/src/q/tests/more.rs", "why": "the module's plumbing"}]"#,
    );
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("tests.rs: 1 test of the code citing NEW_RULE names no rule of its card: a_parser_corner"),
        "{}",
        got[0]
    );
    json_with(
        &root,
        "untested_by_design",
        r#"[{"tests": "rust/gate/crates/y/src/q/tests.rs"}, {"tests": "rust/gate/crates/y/src/q/gone.rs", "why": "gone"}, {"why": "names nothing"}]"#,
    );
    let got = tested_problems(&root).join("\n");
    assert!(got.contains("docs/process/NEW_RULE/ident.json: the untested_by_design entry rust/gate/crates/y/src/q/tests.rs gives no why"), "{got}");
    assert!(
        got.contains(
            "docs/process/NEW_RULE/ident.json: an untested_by_design entry names no tests - write"
        ),
        "{got}"
    );
    assert!(got.contains("docs/process/NEW_RULE/ident.json: the untested_by_design entry rust/gate/crates/y/src/q/gone.rs names no test of the code citing NEW_RULE - take it out"), "{got}");
    // the entry with no why still covers nothing; more.rs's two tests are unstated again
    assert!(
        got.contains(
            "more.rs: 2 tests of the code citing NEW_RULE names no rule of its card: one, two"
        ),
        "{got}"
    );
}

// Code that stood with its tests gains a citation: none of those is asked for a rule, nor one moved to another file with other
// comments. One added, one whose code is edited and one that loses its `Asserts` line are, in a suite too. The whole check, which has
// no base to tell them by, asks none.
// Would catch a citation making every older test beside it owe a rule, or a new or edited test passing unasked.
// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_test_that_stood_before_the_change_owes_no_rule_and_one_added_or_edited_does() {
    let root = repo("pf-tested-stood");
    tested_ident(&root, "");
    let (code, guard) = (
        "rust/gate/crates/y/src/q.rs",
        "rust/guard/src/guards/x_hooks.rs",
    );
    let (rs, sh) = (
        "rust/gate/crates/y/src/q/tests.rs",
        "tests/hooks/test-x-hooks.sh",
    );
    let moved = "rust/gate/crates/y/src/q/tests/moved.rs";
    let test = |name: &str, body: &str| format!("#[test]\nfn {name}() {{\n    {body}\n}}\n");
    let said = format!("// Asserts {ID}.bites.\n{}", test("said", "c();"));
    let old = test("old", "a();") + &test("goes", "b();");
    let suite =
        "echo \"1. WHAT PASSES\"\ncheck \"a read\" ok \"$(e)\"\ncheck \"a look\" ok \"$(e)\"\n";
    for (file, text) in [(code, "fn q() {}\n"), (guard, "fn f() {}\n"), (sh, suite)] {
        put(&root, file, text);
    }
    put(&root, rs, &(old.clone() + &said));
    refs(&root);
    commit(&root);
    based(&root);
    // the citations alone
    put(&root, code, &format!("fn q() {{}}\n{}", cite("//", ID)));
    put(&root, guard, &format!("fn f() {{}}\n{}", cite("//", ID)));
    refs(&root);
    assert_eq!(tested_problems(&root), Vec::<String>::new());
    // a test moved, its comment new, beside one added
    put(
        &root,
        moved,
        &format!(
            "// said anew\n{}{}",
            test("goes", "b();"),
            test("new", "b();")
        ),
    );
    put(&root, rs, &(test("old", "a();") + &said));
    let more = suite.to_owned() + "check \"a write\" ok \"$(e)\"\n";
    put(&root, sh, &more.replace("look\" ok", "look\" blocked"));
    let got = tested_problems(&root).join("\n");
    assert!(got.contains("moved.rs: 1 test of the code citing NEW_RULE names no rule of its card: new - new or edited here: "), "{got}");
    assert!(got.contains("test-x-hooks.sh: 2 tests of the code citing NEW_RULE names no rule of its card: a look, a write - "), "{got}");
    assert!(!got.contains("q/tests.rs: "), "{got}");
    // one edited, and one whose `Asserts` line is gone
    put(&root, rs, &(test("old", "z();") + &test("said", "c();")));
    let got = tested_problems(&root).join("\n");
    assert!(got.contains("q/tests.rs: 2 tests of the code citing NEW_RULE names no rule of its card: old, said - "), "{got}");
    let whole = run(&root, &[]);
    assert_eq!(whole.code, 0, "{}", whole.stderr);
}

#[test]
fn an_ident_citing_no_code_owes_nothing() {
    let root = repo("pf-tested-none");
    new_ident(&root, ID);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn the_tests_are_found_from_each_citing_file() {
    let root = repo("pf-tested-found");
    new_ident(&root, ID);
    // a guard's file with a test of its own, and its suite
    put(
        &root,
        "rust/guard/src/guards/x_hooks.rs",
        "fn f() {}\n#[cfg(test)]\nmod t {\n    // the doc\n    #[test]\n    #[ignore]\n    fn an_inline_case() {\n        // it says so\n    }\n}\n",
    );
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        "#!/usr/bin/env bash\n# proves x bites\necho \"1. WHAT IS REFUSED\"\ncheck \"a write\" blocked \"$(e)\" 'BLOCKED'\necho \"done\" ok\n",
    );
    // a library's root: its module is its directory, the tests.rs and tests/ beside it, a file there no test file
    put(&root, "rust/gate/crates/y/src/lib.rs", "mod z;\n");
    put(
        &root,
        "rust/gate/crates/y/src/tests.rs",
        "#[test]\nfn a_root_case() {}\n",
    );
    put(&root, "rust/gate/crates/y/src/tests/notes.txt", "#[test]\n");
    put(
        &root,
        "rust/gate/crates/y/src/tests/deep/b.rs",
        "#[test]\nfn an_open_body() {\n    let s = 1;\n#[test]\n",
    );
    // a module whose tests stand in its parent's tests/<stem>.rs, found once though tests/ was walked
    put(&root, "rust/gate/crates/y/src/z.rs", "fn z() {}\n");
    put(
        &root,
        "rust/gate/crates/y/src/tests/z.rs",
        "#[test]\nfn the_z_case() {}\n",
    );
    // cited code with no test of its own, and a script
    put(&root, "scripts/w.sh", "echo w\n");
    let code = [
        "rust/guard/src/guards/x_hooks.rs",
        "rust/gate/crates/y/src/lib.rs",
        "rust/gate/crates/y/src/z.rs",
        "scripts/w.sh",
    ]
    .map(str::to_owned);
    let got: Vec<String> = listed(&root, &code, None)
        .iter()
        .map(|t| {
            format!(
                "{} {} [{}]",
                t.file,
                t.name,
                t.text.replace('\n', " ").trim()
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            "tests/hooks/test-x-hooks.sh a write [1. WHAT IS REFUSED]",
            "rust/guard/src/guards/x_hooks.rs an_inline_case [the doc it says so]",
            "rust/gate/crates/y/src/tests.rs a_root_case []",
            "rust/gate/crates/y/src/tests/deep/b.rs an_open_body []",
            "rust/gate/crates/y/src/tests/z.rs the_z_case []",
        ],
        "{got:#?}"
    );
}

// An entry naming a directory covers every test under it, at any depth, a file added there later asking no second
// entry; one beside the directory, whose name opens with the directory's, is not under it.
// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn an_entry_naming_a_directory_covers_every_test_under_it_and_none_beside_it() {
    let root = repo("pf-tested-directory");
    tested_ident(&root, "");
    let at = "rust/gate/crates/y/src/q/tests";
    for rel in ["one.rs", "deep/two.rs"] {
        put(&root, &format!("{at}/{rel}"), "#[test]\nfn a_case() {}\n");
    }
    for entry in [format!("{at}/"), at.to_owned()] {
        json_with(
            &root,
            "untested_by_design",
            &format!(r#"[{{"tests": "{entry}", "why": "the module's plumbing"}}]"#),
        );
        assert_eq!(tested_problems(&root), Vec::<String>::new(), "{entry}");
    }
    put(
        &root,
        &format!("{at}/three.rs"),
        "#[test]\nfn a_later_case() {}\n",
    );
    assert_eq!(tested_problems(&root), Vec::<String>::new());
    put(
        &root,
        "rust/gate/crates/y/src/q/tests.rs",
        "#[test]\nfn beside() {}\n",
    );
    let got = tested_problems(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("q/tests.rs: 1 test"), "{}", got[0]);
}

// A rule named on no line opening `Asserts` is refused here, the line to write given for each test in its file's own comment form,
// whatever `untested_by_design` entry covers the test - the hand-in reads that form alone, and would refuse the file later. The
// lines written as told pass.
// Asserts DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule.
#[test]
fn a_rule_named_bare_is_refused_with_the_line_to_write_even_under_an_entry() {
    let root = repo("pf-tested-bare");
    let rs = "rust/gate/crates/y/src/q/tests.rs";
    let sh = "tests/hooks/test-x-hooks.sh";
    tested_ident(
        &root,
        &format!("// it bites, {ID}.bites\n#[test]\nfn one() {{}}\n\n// So it Asserts {ID}.bites.\n#[test]\nfn two() {{}}\n"),
    );
    let guard = "rust/guard/src/guards/x_hooks.rs";
    put(&root, guard, &format!("fn f() {{}}\n{}", cite("//", ID)));
    let suite = |said: &str| {
        format!("#!/usr/bin/env bash\necho \"1. WHAT IS REFUSED\"\n# {said}\ncheck \"a write\" blocked \"$(e)\"\n")
    };
    put(&root, sh, &suite(&format!("{ID}.bites: it bites")));
    refs(&root);
    let entry = format!(r#"[{{"tests": "{rs}", "why": "the module's plumbing"}}]"#);
    json_with(&root, "untested_by_design", &entry);
    let got = tested_problems(&root);
    let line = |m: &str| format!("(`{m} Asserts {ID}.bites.`)");
    assert_eq!(got.len(), 3, "{got:?}");
    let told = "a rule of NEW_RULE named on no comment line opening `Asserts`, the one form a test states a rule in - write each test's line:";
    let (one, two) = (format!("one {}", line("//")), format!("two {}", line("//")));
    let mention = "; a test that only mentions the rule names NEW_RULE without it ";
    let want = format!("{rs}: {told} {one}, {two}{mention}");
    assert!(got.iter().any(|g| g.starts_with(&want)), "{got:?}");
    let want = format!("{sh}: {told} a write {}{mention}", line("#"));
    assert!(got.iter().any(|g| g.starts_with(&want)), "{got:?}");
    // the entry covers no unstated test: both name the rule, if bare
    assert!(got.iter().any(|g| g.contains("names no test")), "{got:?}");
    json_with(&root, "untested_by_design", "[]");
    put(
        &root,
        rs,
        &format!("// Asserts {ID}.bites.\n#[test]\nfn one() {{}}\n"),
    );
    put(&root, sh, &suite(&format!("Asserts {ID}.bites: it bites")));
    refs(&root);
    assert_eq!(tested_problems(&root), Vec::<String>::new());
}
