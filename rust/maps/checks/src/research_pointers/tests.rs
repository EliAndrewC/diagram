// Each form over a record of its own, and the walk of a tree.

use super::super::tests::{commit, put, repo};
use super::selftest::{own_record, wrong_rows, SELFTEST};
use super::{cli, exempt};

fn record(dir: &std::path::Path) {
    put(dir, "research/questions/0412-a.html", "x");
    put(
        dir,
        "research/contents.json",
        r#"{"sections": [{"id": "water"}]}"#,
    );
    put(
        dir,
        "research/moved-303.json",
        r#"{"pages": {"water": "water"}, "numbers": {"water 120": "0412"}}"#,
    );
}

fn run(dir: &std::path::Path) -> super::Outcome {
    cli(&[dir.display().to_string()])
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
#[test]
fn the_self_test_passes() {
    assert!(cli(&["--selftest".to_owned()])
        .stdout
        .contains("selftest ok"));
}

#[test]
fn a_tree_with_no_record_has_no_pointers_to_be_wrong_about() {
    assert_eq!(run(&repo("norec")).code, 0);
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.source_named.
#[test]
fn a_bad_pointer_is_named_with_its_file_and_line() {
    let dir = repo("bad");
    record(&dir);
    put(
        &dir,
        "docs/a.md",
        "first\nsee research/questions/0499-gone.html\n",
    );
    commit(&dir);
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(refused
        .stderr
        .contains("docs/a.md:2: `research/questions/0499-gone.html` - no such question file"));
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn a_fixture_names_its_own_record_refusal_data_is_data_and_a_landed_spec_keeps_history() {
    let dir = repo("kinds");
    record(&dir);
    put(&dir, "tests/x.py", "research/questions/0499-made-up.html\n");
    put(&dir, "tests/tooling/test_attempts.py", "research/water/\n");
    put(
        &dir,
        "specs/open/features/1-x/a.md",
        "PAGE=water SECTION=121\n",
    );
    commit(&dir);
    assert_eq!(run(&dir).code, 0);
    put(&dir, "tests/y.py", "research/water/\n");
    commit(&dir);
    assert!(run(&dir).stderr.contains("tests/y.py:1:"));
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart.
#[test]
fn the_label_scans_tests_name_their_own_record_and_the_scan_itself_does_not() {
    let dir = repo("scan");
    record(&dir);
    let made_up = "\"research/questions/0300-other.html\"\n";
    put(&dir, "rust/gate/crates/registry/src/scan/tests.rs", made_up);
    commit(&dir);
    assert_eq!(run(&dir).code, 0);
    put(&dir, "rust/gate/crates/registry/src/scan.rs", made_up);
    commit(&dir);
    let refused = run(&dir).stderr;
    assert!(refused.contains("registry/src/scan.rs:1:"), "{refused}");
    assert!(!refused.contains("scan/tests.rs"), "{refused}");
}

// A pointer that ends its sentence, unquoted, was never looked up, nor was a question's name with no number.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn a_pointer_that_ends_its_sentence_or_has_no_number_is_looked_up() {
    let dir = repo("sentence");
    record(&dir);
    let text = "see research/questions/0412-a.html.\nsee research/questions/0499-gone.html.\nsee research/questions/gone.html\nsee research/water/120-a.html.\nsee research/water/.\n";
    put(&dir, "docs/a.md", text);
    // a scratch record's tests may name one, the code beside them not
    let modal = "\"research/questions/x.html\"\n";
    put(&dir, "rust/gate/crates/registry/src/cli/tests.rs", modal);
    put(&dir, "rust/gate/crates/registry/src/cli.rs", modal);
    commit(&dir);
    let refused = run(&dir).stderr;
    for want in [
        "docs/a.md:2: `research/questions/0499-gone.html` - no such question file",
        "docs/a.md:3: `research/questions/gone.html` - no such question file",
        "docs/a.md:4: `research/water/120-a.html` - the page directories are retired",
        "docs/a.md:5: `research/water/` - the page directories are retired",
        "registry/src/cli.rs:1: `research/questions/x.html` - no such question file",
    ] {
        assert!(refused.contains(want), "{refused}");
    }
    assert_eq!(refused.lines().count(), 6, "{refused}");
}

// The claims index keeps each reviewer's note as written, and a note about a dead pointer quotes it.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked.
#[test]
fn a_reviewers_note_in_the_claims_index_is_not_read() {
    assert!(exempt("docs/process/claims-index.json"));
    assert!(!exempt("docs/process/x/claims-index.json"));
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked.
#[test]
fn quotations_source_blocks_and_exempt_files_are_not_read() {
    let dir = repo("quoted");
    record(&dir);
    put(&dir, "docs/a.md", "the GM: *\"a research/citations directory in research/water/\"*\n<!-- SOURCE: GM NOTES\nresearch/water/\n<!-- END SOURCE -->\nclean\n");
    put(
        &dir,
        "specs/open/features/1-x/request.md",
        "research/water/\n",
    );
    put(&dir, "tests/hooks/fixtures/x.json", "research/water/\n");
    put(&dir, "x/research/site/a.html", "research/water/\n");
    std::fs::write(dir.join("binary.bin"), [0xff, 0xfe]).unwrap();
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    assert!(
        exempt("x.png") && exempt("specs/open/features/451-x/archive/plan-review/001-T1-T2.json")
    );
}

// The records a feature's sessions write name a page still in its checks: on 2026-12-23 one line of 513's handoff turned a correctness
// batch red. A feature's own documents, and a file of the same name elsewhere, are still asked.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked.
#[test]
fn a_features_briefs_and_arbiter_rows_may_name_a_page_not_landed() {
    let dir = repo("records");
    record(&dir);
    let pending = "see research/questions/0456-london-1820s.html\n";
    for path in [
        "specs/open/features/513-x/briefs/qa-handoff.md",
        "specs/open/features/510-x/arbiter.jsonl",
        "specs/open/features/513-y/briefs/deeper/c3-checks.md",
        "specs/closed/features/510-y/arbiter.jsonl",
        "specs/open/features/513-y/rulings/a.jsonl",
        "specs/open/standalone-tasks/rulings/a.jsonl",
    ] {
        put(&dir, path, pending);
    }
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    let asked = [
        "docs/briefs/a.md",
        "docs/arbiter.jsonl",
        "specs/open/features/513-x/plan.md",
        "specs/open/features/513-x/spec.md",
        "specs/open/features/513-x/briefs.md",
        "specs/open/features/513-x/audit/arbiter.jsonl",
        "specs/open/features/513-x/audit/rulings/a.jsonl",
        "specs/open/standalone-tasks/S9.md",
    ];
    for path in asked {
        put(&dir, path, pending);
    }
    commit(&dir);
    let refused = run(&dir).stderr;
    for path in asked {
        assert!(refused.contains(&format!("{path}:1: ")), "{path}");
    }
    assert_eq!(
        refused.matches("no such question file").count(),
        asked.len()
    );
}

#[test]
fn a_long_list_is_cut_at_sixty() {
    let dir = repo("many");
    record(&dir);
    put(&dir, "docs/a.md", &"research/water/\n".repeat(61));
    commit(&dir);
    assert!(run(&dir).stderr.ends_with("  ... and 1 more\n"));
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn a_line_with_no_pointer_but_an_old_number_is_still_asked() {
    let dir = repo("number");
    record(&dir);
    put(&dir, "docs/a.md", "see water 120 there, and a glued xwater 120 is not one\nresearch/water not/120x PAGE=nothing\n");
    commit(&dir);
    let refused = run(&dir);
    assert!(refused
        .stderr
        .contains("docs/a.md:1: `water 120` - a question's old page and number; it is now 0412"));
    assert_eq!(refused.stderr.matches("docs/a.md:1:").count(), 1);
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn a_record_with_no_moved_files_has_no_old_names_to_refuse() {
    let dir = repo("nomap");
    put(&dir, "research/questions/0412-a.html", "x");
    put(&dir, "research/contents.json", r#"{"sections": []}"#);
    put(
        &dir,
        "docs/a.md",
        "see research/questions/0412-a.html and water 120\n",
    );
    commit(&dir);
    assert_eq!(run(&dir).code, 0);
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn a_full_rendering_page_is_found_and_an_unknown_one_names_the_contents() {
    let dir = repo("rendering");
    record(&dir);
    put(
        &dir,
        "research/moved-303.json",
        r#"{"pages": {"rendering/roads": "roads"}}"#,
    );
    let mapping = super::Mapping::new(&dir.join("research"));
    assert_eq!(
        mapping.section_of("rendering/roads"),
        "research/contents.json#roads"
    );
    assert_eq!(
        mapping.section_of("nowhere"),
        "a section of research/contents.json"
    );
}

#[test]
fn a_self_test_row_with_the_wrong_verdict_is_named() {
    let (forms, mapping) = own_record();
    let rows = [
        ("research/water/", false, false, false, ""),
        ("clean", false, false, false, "something"),
    ];
    assert_eq!(
        wrong_rows(&rows, &forms, &mapping),
        ["research/water/", "clean"]
    );
}

// A shorter name never wins over a longer one it opens: the alternation lists the longest first, and none matches nothing.
#[test]
fn the_alternation_puts_a_longer_name_first() {
    assert_eq!(super::alternation(vec!["ab", "abc", "a"]), "abc|ab|a");
    assert_eq!(super::alternation(Vec::new()), "(?!)");
}

// A crate's `research/` directory, a site's, is no pointer into the record; a path from the repository's root, absolute, relative, from a
// worktree, through a variable or on its GitHub page, still is. The rows are the self-test's own, its last six.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.root_read.
#[test]
fn only_a_path_from_the_repository_root_is_a_pointer() {
    let (forms, mapping) = own_record();
    let rows = &SELFTEST[SELFTEST.len() - 6..];
    assert!(rows[0].0.contains("rust/gate/crates/research/src/"));
    assert_eq!(wrong_rows(rows, &forms, &mapping), Vec::<&str>::new());
}

// The download list's parts folder is a current directory of the record, never a retired page directory.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused.
#[test]
fn the_download_lists_parts_folder_is_a_current_directory() {
    let dir = repo("todownload");
    record(&dir);
    put(
        &dir,
        "docs/a.md",
        "see `research/citation-rules/`, `research/to-download/` and research/to-download/part-001.md\n",
    );
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    put(&dir, "docs/b.md", "see `research/water/`\n");
    commit(&dir);
    assert!(run(&dir).stderr.contains("docs/b.md:1:"));
}

// Only the tests under a listed directory may name a record of their own: a dead pointer in the tools' own code there is refused.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves.
#[test]
fn a_tool_s_own_code_beside_the_tests_is_asked() {
    let dir = repo("own-code");
    record(&dir);
    let (question, section) = (
        "// research/questions/0499-gone.html\n",
        "// research/contents.json#nowhere\n",
    );
    let tools = "rust/gate/crates/record/src/record";
    for test in [
        "a/tests.rs",
        "a/tests/b.rs",
        "a/b_tests.rs",
        "testkit.rs",
        "a/selftest.rs",
    ] {
        put(&dir, &format!("{tools}/{test}"), question);
    }
    put(
        &dir,
        "rust/gate/crates/claims/src/claims/ports/flow.rs",
        section,
    );
    let inline = format!("#[cfg(test)]\nmod tests {{\n    {question}    fn a() {{\n    }}\n}}\n");
    put(&dir, &format!("{tools}/inline.rs"), &inline);
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    put(&dir, &format!("{tools}/after.rs"), &(inline + section));
    put(&dir, &format!("{tools}/code.rs"), question);
    // a test module of its own file opens no region, nor does an item only tests are built with
    let declared = format!("#[cfg(test)]\nmod flow;\n#[cfg(test)]\nuse a::b;\n{section}");
    put(&dir, &format!("{tools}/declared.rs"), &declared);
    put(&dir, &format!("{tools}/CLAUDE.md"), question);
    commit(&dir);
    let said = run(&dir).stderr;
    let named: Vec<&str> = said
        .lines()
        .filter_map(|l| l.trim().strip_prefix(tools)?.split(": ").next())
        .collect();
    assert_eq!(
        named,
        [
            "/CLAUDE.md:1",
            "/after.rs:7",
            "/code.rs:1",
            "/declared.rs:5"
        ]
    );
}

// A built page is refused wherever a reader would follow it, its place alone and a template not; the build and its tests name one.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.source_named.
#[test]
fn a_page_of_the_built_site_is_refused_outside_the_build() {
    let dir = repo("site");
    record(&dir);
    let page = "see research/site/q/a.html.\n";
    for named in [
        "rust/gate/crates/research/src/record/site.rs",
        "rust/gate/crates/owed/src/record/leaves/tests.rs",
        "tests/hooks/a.sh",
        "scripts/make/maps.mk",
        "docs/generated/placement-stages-frozen/a.html",
    ] {
        put(&dir, named, page);
    }
    let place = "built in research/site/, a page research/site/q/<heading id>.html\n";
    put(&dir, "docs/a.md", place);
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    put(
        &dir,
        "docs/b.md",
        &format!("{page}research/site/all.html\n"),
    );
    // a file that may name a built page is still asked every other pointer
    let part = "scripts/make/maps.mk";
    put(
        &dir,
        part,
        &format!("{page}research/questions/0499-gone.html\n"),
    );
    commit(&dir);
    let refused = run(&dir).stderr;
    for want in [
        "docs/b.md:1: `research/site/q/a.html` - a page of the built site",
        "docs/b.md:2: `research/site/all.html` - a page of the built site",
        "maps.mk:2: `research/questions/0499-gone.html` - no such question file",
    ] {
        assert!(refused.contains(want), "{refused}");
    }
    assert_eq!(refused.lines().count(), 4, "{refused}");
}

// A source's file is looked up as a question's is, and one that moved is named where it stands now.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked.
#[test]
fn a_source_file_is_looked_up_in_the_registry() {
    let dir = repo("sources");
    record(&dir);
    let entry = "research/sources/010-works-cited/00000/0010-fei-1939.html";
    put(&dir, entry, "x");
    put(&dir, "research/sources/010-works-cited.html", "x");
    let good = format!("{entry}. research/sources/010-works-cited.html research/sources/<file>.html research/sources/*/*fei.html\n");
    put(&dir, "docs/a.md", &good);
    let gone = "research/sources/040-uncited-works/0020-gone.html\n";
    put(&dir, "rust/gate/crates/uncited/src/cli/tests.rs", gone);
    put(&dir, ".tooling/logs/review-ledger/a.md", gone);
    commit(&dir);
    assert_eq!(run(&dir).stderr, "");
    let moved = "research/sources/040-uncited-works/0300-fei-1939.html\n";
    put(&dir, "docs/b.md", &format!("{moved}{gone}"));
    commit(&dir);
    let refused = run(&dir).stderr;
    let now = format!(
        "docs/b.md:1: `{}` - no such source file; it is now `{entry}`\n",
        moved.trim()
    );
    assert!(refused.contains(&now), "{refused}");
    let lost = format!("docs/b.md:2: `{}` - no such source file\n", gone.trim());
    assert!(refused.contains(&lost), "{refused}");
}

// The filing's question of a copy: the pages are known by name alone, and what the copy says of another directory is not asked.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves.
#[test]
fn a_copy_s_directory_is_asked_against_the_names_it_is_given() {
    let dir = karo_gate_core::checks::scratch("spec-rows");
    let feature = "specs/open/features/1-x";
    let source = "research/sources/010-works-cited/00000/0010-a.html";
    let good = format!("see research/questions/0412-a.html\nand {source}\n");
    let gone = "see research/sources/010-works-cited/00000/0020-gone.html\n";
    put(&dir, &format!("{feature}/plan.md"), &good);
    put(&dir, &format!("{feature}/request.md"), gone);
    put(&dir, "specs/open/features/2-y/plan.md", gone);
    let names = dir.join("names");
    let ask = || {
        let words = [
            &dir.display().to_string(),
            feature,
            &names.to_string_lossy(),
        ];
        super::spec_rows(&words.map(str::to_owned))
    };
    // no names to judge by: no answer, and none a caller could take for a finding
    assert_eq!(ask().code, 2);
    std::fs::write(&names, "").unwrap();
    assert_eq!(ask(), super::Outcome::out(String::new()));
    std::fs::write(
        &names,
        format!("research/questions/0412-a.html\0{source}\0"),
    )
    .unwrap();
    assert_eq!(ask(), super::Outcome::out(String::new()));
    put(&dir, &format!("{feature}/tasks/T1.md"), gone);
    put(
        &dir,
        &format!("{feature}/a.md"),
        "\nresearch/questions/0499-gone.html\n",
    );
    let said = ask();
    assert_eq!((said.code, said.stderr.as_str()), (1, ""));
    let want = format!("{feature}/a.md:2: `research/questions/0499-gone.html` - no such question file\n{feature}/tasks/T1.md:1: `{}` - no such source file\n", &gone[4..gone.len() - 1]);
    assert_eq!(said.stdout, want);
    assert_eq!(super::spec_rows(&[]).code, 2);
}
