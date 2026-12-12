//! The test-derived scenario check (feature 483 T44; the GM 2026-12-12, 483 request.md): the `process-format` bundle lists, for an
//! ident whose rules cite code, the tests of that code - each Rust test's name, doc comment, comments and the cases its body
//! asserts on, each guard suite's cases with the outcome each expects - for the judged rule `tested_behaviors_stated`; an ident
//! citing no code, or code with no test found, is told the rule reads history.md's decided cases instead.

use std::path::Path;

use super::super::review::bundle_text;
use super::super::DIR;
use super::layouts::new_ident;
use crate::checks::tests::{put, repo};

/// The section of `md` the tests stand in.
fn section(md: &str) -> &str {
    md.split_once("\n## The tests of the code citing it\n")
        .map_or("", |(_, s)| s)
}

/// The test or case block of `section` naming `words`, whole.
fn block<'a>(section: &'a str, words: &str) -> &'a str {
    section
        .split("\n- ")
        .find(|b| b.contains(words))
        .unwrap_or("")
}

/// 483 T44's pin: the pilot's four last gaps in its quiz of 2026-12-12T14-37-41Z (`grades.md`: Q17 `replace_all` refused, Q19 a
/// rewrap passing, Q24 a diff-then-apply judged by its paths, Q28 the git directory not held against a subagent), each a tested
/// behavior its bundle lists, so the agent ruling `tested_behaviors_stated` sees each and asks where its card or why.md states it.
/// The ident's name is joined here, never written whole, so this file is not among its `refs.json` `named_by`.
#[test]
fn the_pilot_s_bundle_lists_the_four_behaviors_its_quiz_left_cannot_tell() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let pilot = ["COORDINATOR", "ONLY", "ORCHESTRATES"].join("_");
    let md = bundle_text(&top, &pilot, Path::new("pilot.md"));
    let tests = section(&md);
    // Q17: a replace_all Edit of a doc refused, a case of the test refusing an edit past small
    assert!(
        block(
            tests,
            "a_doc_edit_past_small_is_refused_naming_the_direct_route_first"
        )
        .contains("\"replace_all\""),
        "{tests}"
    );
    // Q19: a rewrap passes
    assert!(
        block(tests, "a_rewrap_of_a_quotation_over_new_lines_passes").contains("one space"),
        "{tests}"
    );
    // Q24: a diff then an apply in one command judged by the diff's paths
    assert!(
        tests.contains("`a_diff_then_apply_in_one_command_is_judged_by_the_diffs_files`"),
        "{tests}"
    );
    // Q28: a hand-briefed subagent's report under the git directory passes
    assert!(
        tests.contains("its Write of a report under the git directory: ok"),
        "{tests}"
    );
}

/// `NEW_RULE`'s refs.json naming `code` as its citing files.
fn cited_by(root: &Path, code: &[&str]) {
    let citations: Vec<serde_json::Value> = code
        .iter()
        .map(|f| serde_json::json!({"file": f, "citation": "c"}))
        .collect();
    put(
        root,
        &format!("{DIR}/NEW_RULE/refs.json"),
        &serde_json::json!({"citations": citations, "rules": []}).to_string(),
    );
}

/// The `NEW_RULE` bundle's tests section.
fn tests_of(root: &Path) -> String {
    let md = bundle_text(root, "NEW_RULE", Path::new("b.md"));
    section(&md).to_owned()
}

#[test]
fn an_ident_citing_no_code_or_untested_code_reads_its_decided_cases() {
    let root = repo("pf-tested-none");
    new_ident(&root, "NEW_RULE");
    cited_by(&root, &[]);
    assert!(
        tests_of(&root).starts_with("\nNo code cites this ident"),
        "{}",
        tests_of(&root)
    );
    put(&root, "scripts/w.sh", "echo w\n");
    put(&root, "rust/gate/crates/y/src/q.rs", "fn q() {}\n");
    cited_by(&root, &["scripts/w.sh", "rust/gate/crates/y/src/q.rs"]);
    assert!(
        tests_of(&root).contains("The code citing it - scripts/w.sh, rust/gate/crates/y/src/q.rs - has no test found: `tested_behaviors_stated` reads history.md's decided cases instead"),
        "{}",
        tests_of(&root)
    );
}

#[test]
fn the_tests_are_found_from_each_citing_file_and_listed_with_their_cases() {
    let root = repo("pf-tested-found");
    new_ident(&root, "NEW_RULE");
    // a guard's file with a test of its own, and its suite
    put(
        &root,
        "rust/guard/src/guards/x_hooks.rs",
        "fn f() {}\n#[cfg(test)]\nmod t {\n    /// the doc, its first line\n    /// and its second\n    #[test]\n    #[ignore]\n    fn an_inline_case() {\n        // it says so\n        let _ = ('\"', '\\n', r#\"a raw \"quoted\" case\"#, \"an \\\"escaped\\\" case\");\n    }\n}\n",
    );
    put(
        &root,
        "tests/hooks/test-x-hooks.sh",
        "#!/usr/bin/env bash\n# proves x bites\n# and passes the rest\nset -u\necho \"1. WHAT IS REFUSED\"\ncheck \"a write\" blocked \"$(e)\" 'BLOCKED'\nA=1 check \"a read\" ok \"$(e)\"\necho \"done\" ok\n",
    );
    // a library's root: its module is its directory, the tests.rs and tests/ beside it, a file there no test file
    put(&root, "rust/gate/crates/y/src/lib.rs", "mod z;\n");
    let many: String = (0..18)
        .flat_map(|n| {
            [
                "\"case number ".to_owned(),
                n.to_string(),
                "\", ".to_owned(),
            ]
        })
        .collect();
    put(
        &root,
        "rust/gate/crates/y/src/tests.rs",
        &format!("#[test]\nfn many_cases() {{\n    let _ = [{many}\"x\", \"docs/x.md\", \"--flag\", \"{{}} words\", \"a\\nb\", \"1234\"];\n}}\n"),
    );
    put(&root, "rust/gate/crates/y/src/tests/notes.txt", "#[test]\n");
    put(
        &root,
        "rust/gate/crates/y/src/tests/deep/b.rs",
        "#[test]\nfn an_open_string() {\n    let s = \"never closed;\n}\n#[test]\n",
    );
    // a module whose tests stand in its parent's tests/<stem>.rs, found once though tests/ was walked
    put(&root, "rust/gate/crates/y/src/z.rs", "fn z() {}\n");
    put(
        &root,
        "rust/gate/crates/y/src/tests/z.rs",
        "#[test]\nfn the_z_case() {}\n",
    );
    cited_by(
        &root,
        &[
            "rust/guard/src/guards/x_hooks.rs",
            "rust/gate/crates/y/src/lib.rs",
            "rust/gate/crates/y/src/z.rs",
        ],
    );
    let got = tests_of(&root);
    assert!(got.contains(": tests/hooks/test-x-hooks.sh, rust/guard/src/guards/x_hooks.rs, rust/gate/crates/y/src/tests.rs, rust/gate/crates/y/src/tests/deep/b.rs, rust/gate/crates/y/src/tests/z.rs. Each Rust test"), "{got}");
    assert!(got.contains("\n- suite `tests/hooks/test-x-hooks.sh` - proves x bites and passes the rest\n  - section 1. WHAT IS REFUSED\n  - a write: blocked\n  - a read: ok\n- `an_inline_case`"), "{got}");
    assert!(got.contains("- `an_inline_case` (rust/guard/src/guards/x_hooks.rs) - the doc, its first line and its second\n  - says: it says so\n  - cases: \"a raw \"quoted\" case\", \"an \\\"escaped\\\" case\"\n"), "{got}");
    assert!(
        got.contains(
            "- `many_cases` (rust/gate/crates/y/src/tests.rs)\n  - cases: \"case number 0\","
        ),
        "{got}"
    );
    assert!(got.contains("\"case number 15\", and 2 more\n"), "{got}");
    assert!(got.contains("- `an_open_string` (rust/gate/crates/y/src/tests/deep/b.rs)\n  - cases: \"never closed;\n\"\n"), "{got}");
    assert!(
        got.contains("- `the_z_case` (rust/gate/crates/y/src/tests/z.rs)\n"),
        "{got}"
    );
    assert!(
        !got.contains("docs/x.md") && !got.contains("--flag") && !got.contains("words\""),
        "{got}"
    );
}
