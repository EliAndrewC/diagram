// The two forms refused, what is left as written, and what pays for a reference put back.

use std::path::Path;

use super::super::tests::{based, commit, put, repo};
use super::{cli, SELF};

fn run(dir: &Path) -> super::Outcome {
    cli(&["--delta".to_owned(), dir.to_string_lossy().into_owned()])
}

// The refusal's lines, one a reference, without the closing words.
fn found(dir: &Path) -> Vec<String> {
    let got = run(dir);
    let said = got.stderr.split("\n\n").next().unwrap_or_default();
    assert_eq!(got.code, i32::from(!said.is_empty()), "{}", got.stderr);
    said.lines().map(str::to_owned).collect()
}

fn started(tag: &str) -> l7r_os::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "docs/a.md", "old: specs/001-old/spec.md\n");
    commit(&dir);
    based(&dir);
    dir
}

#[test]
fn a_numbered_path_the_change_wrote_is_refused_with_its_number_form() {
    // Asserts FEATURE_NAMED_BY_NUMBER.number_not_path.
    let dir = started("spec-paths-numbered");
    assert_eq!(
        run(&dir).stdout,
        "check-spec-paths: no new reference by path\n"
    );
    put(
        &dir,
        "docs/a.md",
        "old: specs/001-old/spec.md\nsee specs/498-x/spec.md, and `specs/498-x`.\n",
    );
    put(
        &dir,
        "specs/closed/features/002-y/plan.md",
        "specs/open/features/498-x/tasks/F498.T06.md\nspecs/closed/standalone-tasks/S123.md\n/diagram/specs/498-x/plan/03-a.md\n",
    );
    commit(&dir);
    assert_eq!(
        found(&dir),
        [
            "docs/a.md:2: `specs/498-x/spec.md` - write F498/spec.md",
            "docs/a.md:2: `specs/498-x` - write F498",
            "specs/closed/features/002-y/plan.md:1: `specs/open/features/498-x/tasks/F498.T06.md` - write F498.T06",
            "specs/closed/features/002-y/plan.md:2: `specs/closed/standalone-tasks/S123.md` - write S123",
            "specs/closed/features/002-y/plan.md:3: `specs/498-x/plan/03-a.md` - write F498/plan/03-a.md",
        ]
    );
    let said = run(&dir).stderr;
    assert!(said.contains("spec-paths: 5 new reference(s)"));
}

// Each spelling of the pattern form SC-004's searches read; the regular expression is read in code alone.
#[test]
fn each_spelling_of_the_pattern_form_is_refused() {
    // Asserts FEATURE_NAMED_BY_NUMBER.number_not_path.
    for spelled in [
        "specs/<feature>/spec.md",
        "specs/*/request.md",
        "specs/NNN-<name>",
        "specs/[0-9]*/x.md",
        "specs/$F/x.md",
        "specs/${F}/x.md",
        "specs/$(f)/x.md",
        "specs/{name}/x.md",
        "specs/{}/x.md",
    ] {
        let dir = started("spec-paths-pattern");
        put(&dir, "docs/b.md", &format!("a {spelled} b\n"));
        let got = found(&dir);
        assert_eq!(got.len(), 1, "{spelled}");
        let new = spelled.replacen("specs/", "specs/open/features/", 1);
        assert_eq!(got[0], format!("docs/b.md:1: `{spelled}` - write {new}"));
    }
    for spelled in [
        r"specs/(\d{3})-",
        r"specs/\d+-",
        r"specs/(?:open|closed)/",
        r"(?:specs/)(\d+)",
    ] {
        let dir = started("spec-paths-regex");
        put(
            &dir,
            "rust/a.rs",
            &format!("const P: &str = r\"{spelled}\";\n"),
        );
        put(&dir, "docs/b.md", &format!("a {spelled} b\n"));
        let got = found(&dir);
        assert_eq!(got.len(), 1, "{spelled}: {got:?}");
        assert!(got[0].starts_with("rust/a.rs:1: "), "{}", got[0]);
    }
}

// Two features of one number are told apart by their names, code's pattern takes both folders, and what has no form is still refused.
#[test]
fn the_form_to_write_is_the_landing_s_own() {
    // Asserts FEATURE_NAMED_BY_NUMBER.number_not_path.
    let dir = started("spec-paths-form");
    for name in ["196-a", "196-b", "197-c"] {
        put(
            &dir,
            &format!("specs/open/features/{name}/spec.md"),
            "# S\n",
        );
    }
    let form = |path: &str, word: &str| super::by_number(&dir, path, word);
    assert_eq!(form("docs/a.md", "specs/196-a/spec.md"), "196-a/spec.md");
    assert_eq!(form("docs/a.md", "specs/197-c/spec.md"), "F197/spec.md");
    let code = form("rust/a.rs", "specs/{name}/spec.md");
    assert_eq!(code, "specs/?*/features/{name}/spec.md");
    assert_eq!(form("docs/a.md", "specs/S12"), "its number");
}

#[test]
fn records_requests_and_the_lookup_are_left_as_written() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = started("spec-paths-left");
    for path in [
        "docs/records/x/results.md",
        "specs/open/features/498-x/measurements/2026-12-01/a/run.py",
        "specs/open/standalone-tasks/measurements/2026-12-01/a.md",
        "docs/generated/page.html",
        "docs/process/SOME_IDENT/history.md",
        "docs/process/SOME_IDENT/measurements/a.txt",
        "tests/hooks/fixtures/a.json",
        "research/source-attempts.jsonl",
        "specs/498-x/request.md",
        "specs/open/features/498-x/request/01-a.md",
        "specs/498-x/plan-review.json",
        "specs/498-x/archive/plan-review/01-T01-T02.json",
        "specs/498-x/arbiter.jsonl",
        "rust/guard/shared/records/src/features/lookup.rs",
        "rust/guard/shared/records/src/features/lookup/words.rs",
    ] {
        put(&dir, path, "specs/498-x/spec.md\n");
    }
    assert_eq!(found(&dir), Vec::<String>::new());
    // a decision's list copies its history's path, which is left; any other of its paths is judged
    put(
        &dir,
        "docs/process/SOME_IDENT/refs.json",
        "specs/498-x/spec.md\n",
    );
    assert_eq!(found(&dir), Vec::<String>::new());
    let refs = "docs/process/OTHER/refs.json";
    put(&dir, refs, "specs/498-x/spec.md\n");
    assert_eq!(found(&dir).len(), 1);
    std::fs::remove_file(dir.join(refs)).unwrap();
    // the files beside them are judged
    put(
        &dir,
        "docs/process/SOME_IDENT/decision.md",
        "specs/498-x/spec.md\n",
    );
    put(&dir, "specs/498-x/tasks-done.md", "specs/498-x/spec.md\n");
    assert_eq!(found(&dir).len(), 2);
}

#[test]
fn a_quotation_and_a_review_history_are_left_and_a_path_in_quotes_is_not() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = started("spec-paths-quoted");
    put(
        &dir,
        "specs/498-x/spec.md",
        "He said \"look in specs/498-x/ first\".\n> specs/498-x/a.md\n“over\nspecs/498-x/b.md”\n<!-- SOURCE: GM NOTES -->\nspecs/498-x/c.md\n<!-- END SOURCE -->\n## Review history\n\n- specs/498-x/d.md\n\n## After\n\"specs/498-x/e.md\"\n",
    );
    put(
        &dir,
        "rust/a.rs",
        "// his words: \"see specs/498-x/ again\"\nconst A: &str = \"see specs/498-x/f.md again\";\n",
    );
    assert_eq!(
        found(&dir),
        [
            "rust/a.rs:2: `specs/498-x/f.md` - write F498/f.md",
            "specs/498-x/spec.md:13: `specs/498-x/e.md` - write F498/e.md",
        ]
    );
}

#[test]
fn a_test_s_made_up_files_are_left_and_its_comments_are_judged() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = started("spec-paths-tests");
    let text = "// at specs/498-x/a.md\nfn t() { put(\"specs/498-x/b.md\"); }\n";
    put(&dir, "rust/a/tests.rs", text);
    put(&dir, "rust/a/tests/more.rs", text);
    put(
        &dir,
        "rust/own.rs",
        &format!("const B: &str = \"specs/498-x/c.md\";\n#[cfg(test)]\nmod tests {{\n{text}}}\n"),
    );
    put(
        &dir,
        "scripts/test-a.sh",
        "# specs/498-x/a.md\nmkdir specs/498-x\n",
    );
    let at: Vec<String> = found(&dir)
        .iter()
        .map(|l| l.split(" - ").next().unwrap().to_owned())
        .collect();
    assert_eq!(
        at,
        [
            "rust/a/tests.rs:1: `specs/498-x/a.md`",
            "rust/a/tests/more.rs:1: `specs/498-x/a.md`",
            "rust/own.rs:1: `specs/498-x/c.md`",
            "rust/own.rs:4: `specs/498-x/a.md`",
            "scripts/test-a.sh:1: `specs/498-x/a.md`",
        ]
    );
}

// A test that opens a feature or a task this repository has breaks when it moves, so its code is judged there.
#[test]
fn a_test_s_code_naming_a_real_feature_or_task_is_refused() {
    // Asserts FEATURE_NAMED_BY_NUMBER.number_not_path.
    let dir = started("spec-paths-real");
    put(
        &dir,
        "specs/open/standalone-tasks/S7.md",
        "---\nid: S7\n---\n",
    );
    put(
        &dir,
        "rust/tests.rs",
        "const A: &str = \"specs/001-old/b.md\";\nconst B: &str = \"specs/001-made/b.md\";\nconst C: &str = \"specs/open/standalone-tasks/S7.md\";\nconst D: &str = \"specs/open/standalone-tasks/S8.md\";\nconst E: &str = \"specs/{name}/b.md\";\n",
    );
    put(&dir, "specs/open/features/001-old/spec.md", "# Old\n");
    assert_eq!(
        found(&dir),
        [
            "rust/tests.rs:1: `specs/001-old/b.md` - write F001/b.md",
            "rust/tests.rs:3: `specs/open/standalone-tasks/S7.md` - write S7",
        ]
    );
    // a file that reads this repository's own tree: a pattern over it is judged, a made-up name still not
    let text = format!(
        "const T: &str = env!(\"{}\");\nconst G: &str = \"specs/*/b.md\";\nconst B: &str = \"specs/001-made/b.md\";\n",
        super::OWN_TREE[0]
    );
    put(&dir, "rust/tests.rs", &text);
    let got = found(&dir);
    assert!(got.len() == 1 && got[0].starts_with("rust/tests.rs:2: `specs/*/b.md`"));
}

// A reference taken out pays for one put back, its own file's first: a line edited around it, a section moved to another file and a file
// moved whole bring none; a copy does.
#[test]
fn a_reference_moved_or_edited_around_is_not_new_and_a_copy_is() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = started("spec-paths-moved");
    put(
        &dir,
        "docs/a.md",
        "a ticked line: specs/001-old/spec.md, and more\n",
    );
    assert_eq!(found(&dir), Vec::<String>::new());
    put(&dir, "docs/a.md", "gone\n");
    put(&dir, "docs/b.md", "moved: specs/001-old/spec.md\n");
    commit(&dir);
    assert_eq!(found(&dir), Vec::<String>::new());
    put(&dir, "docs/a.md", "old: specs/001-old/spec.md\n");
    assert_eq!(
        found(&dir),
        ["docs/b.md:1: `specs/001-old/spec.md` - write F001/spec.md"]
    );
}

// A path that changed by its folder alone is the same reference: a feature that closes moves, and its row of the md-size baseline with it.
#[test]
fn a_reference_that_follows_its_feature_to_another_folder_is_not_new() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = repo("spec-paths-shelved");
    put(&dir, "docs/a.md", "row: specs/open/features/001-old/a.md\n");
    commit(&dir);
    based(&dir);
    put(
        &dir,
        "docs/a.md",
        "row: specs/closed/features/001-old/a.md\n",
    );
    assert_eq!(found(&dir), Vec::<String>::new());
    // another file of it is not that one
    put(
        &dir,
        "docs/a.md",
        "row: specs/closed/features/001-old/b.md\n",
    );
    assert_eq!(found(&dir).len(), 1);
}

// Where the history brings this check in after the base, what was written before it is not asked for; a named base after it stands.
#[test]
fn what_was_written_before_the_check_stood_is_not_asked_for() {
    // Asserts FEATURE_NAMED_BY_NUMBER.left_as_written.
    let dir = started("spec-paths-began");
    put(&dir, "docs/b.md", "specs/002-before/spec.md\n");
    commit(&dir);
    assert_eq!(found(&dir).len(), 1);
    put(&dir, SELF, "// the check\n");
    commit(&dir);
    assert_eq!(found(&dir), Vec::<String>::new());
    put(&dir, "docs/c.md", "specs/003-after/spec.md\n");
    commit(&dir);
    assert_eq!(
        found(&dir),
        ["docs/c.md:1: `specs/003-after/spec.md` - write F003/spec.md"]
    );
    let named = l7r_gate_core::delta_base::with("HEAD", || run(&dir));
    assert_eq!(named.code, 0);
}

#[test]
fn a_tree_with_no_base_reads_its_uncommitted_work_and_another_flag_is_a_usage() {
    let dir = repo("spec-paths-none");
    put(&dir, "docs/a.md", "specs/001-old/spec.md\n");
    commit(&dir);
    assert_eq!(found(&dir), Vec::<String>::new());
    put(&dir, "docs/b.md", "specs/002-new/\n");
    assert_eq!(found(&dir), ["docs/b.md:1: `specs/002-new/` - write F002"]);
    assert_eq!(cli(&[]).code, 2);
}

// Each form a refusal gives for a file, a feature or a task is one the lookup reads back to the very path refused, the
// GM's words (`F498/request.md`) among them.
#[test]
fn the_lookup_reads_each_form_a_refusal_gives() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    use l7r_records::features::lookup::{path, At};
    let home = "specs/open/features/498-x";
    let dir = started("spec-paths-read-back");
    let asked = [
        (home.to_owned(), "F498"),
        (format!("{home}/request.md"), "F498/request.md"),
        (format!("{home}/plan/03-a.md"), "F498/plan/03-a.md"),
        (format!("{home}/tasks/F498.T06.md"), "F498.T06"),
        ("specs/closed/standalone-tasks/S123.md".to_owned(), "S123"),
    ];
    for (file, _) in &asked[1..] {
        put(&dir, file, "# T\n");
    }
    for (old, form) in &asked {
        assert_eq!(super::by_number(&dir, "docs/a.md", old), *form);
        assert_eq!(path(At::Tree(&dir), form).ok().as_ref(), Some(old));
    }
}
