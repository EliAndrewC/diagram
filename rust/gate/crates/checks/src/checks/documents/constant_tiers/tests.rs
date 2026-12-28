use super::{of_source, scan};

fn lines_of(source: &str) -> Vec<String> {
    of_source("a.rs", source)
        .iter()
        .map(|said| {
            said.split(" is a model")
                .next()
                .unwrap_or_default()
                .replacen(": ", " ", 1)
        })
        .collect()
}

// Catches a written form the scan reads past: each shape a model or an effort has stood in the code as.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_model_or_an_effort_written_as_a_constant_or_an_argument_is_refused() {
    for (source, said) in [
        ("const M: &str = \"haiku\";\n", "a.rs:1 \"haiku\""),
        (
            "pub const M: &str = \"claude-sonnet-5-5\";\n",
            "a.rs:1 \"claude-sonnet-5-5\"",
        ),
        (
            "    pub(crate) static E: &str = \"xhigh\";\n",
            "a.rs:1 \"xhigh\"",
        ),
        (
            "const R: [&str; 2] = [\"sonnet\", \"haiku\"];\n",
            "a.rs:1 \"sonnet\"",
        ),
        (
            "const E: &[&str] = &[\n    // the low one\n    \"low\",\n    \"max\",\n];\n",
            "a.rs:3 \"low\"",
        ),
        (
            "let a = [\n    \"--model\",\n    \"opus\",\n];\n",
            "a.rs:3 \"opus\"",
        ),
        (
            "cmd.extend([\"--effort\".to_owned(), \"medium\".to_owned()]);\n",
            "a.rs:1 \"medium\"",
        ),
        (
            "c.arg(\"--fallback-model\").arg(\"fable\");\n",
            "a.rs:1 \"fable\"",
        ),
        ("c.arg(\"--model=sonnet\");\n", "a.rs:1 \"--model=sonnet\""),
    ] {
        assert_eq!(lines_of(source), [said], "{source}");
    }
}

// Catches a refusal of what is no written choice: a reason said, a test's own words, a setting's value passed on, a price table.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_reason_a_test_and_what_is_no_choice_stand() {
    for source in [
        "// no setting: the price table's base\nconst M: &str = \"opus\";\n",
        "// no setting: the measured one\n// and more of why\n#[allow(dead_code)]\nconst M: &str = \"opus\";\n",
        "const M: &str = \"opus\"; // no setting: a name the harness spells\n",
        "let a = [\n    \"--effort\",\n    // no setting: every reading's\n    \"medium\",\n];\n",
        "// no setting: said above the flag\nlet a = [\"--model\", \"opus\"];\n",
        "let a = [\"--model\", model];\n",
        "const W: &str = \"the max of it\";\nfn f() -> &'static str {\n    \"max\"\n}\n",
        "const C: char = '\\'';\nstatic N: u8 = 1; // \"opus\"\nlet e = \"opus\";\n",
        "// const M: &str = \"opus\";\n",
        "#[cfg(test)]\nmod tests {\n    const M: &str = \"opus\";\n}\n",
        "    #[cfg(test)]\n    #[allow(dead_code)]\n    mod t {\n        const M: &str = \"opus\";\n    }\n",
    ] {
        assert_eq!(lines_of(source), Vec::<String>::new(), "{source}");
    }
}

// Catches an empty reason taken as one, and a test block that swallows the code after it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_mark_with_no_reason_and_the_code_after_a_test_block_are_refused() {
    let bare = "// no setting:\nconst M: &str = \"opus\";\n";
    assert_eq!(lines_of(bare), ["a.rs:2 \"opus\""]);
    let after = "#[cfg(test)]\nmod t {\n}\nconst M: &str = \"opus\";\n";
    assert_eq!(lines_of(after), ["a.rs:4 \"opus\""]);
    let apart = "// no setting: of another\n\nconst M: &str = \"opus\";\n";
    assert_eq!(lines_of(apart), ["a.rs:3 \"opus\""]);
}

// Catches a walk that reads tests or what is built, or one that passes a tree it found nothing in.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn the_scan_reads_the_sources_under_rust_and_no_test() {
    let dir = crate::checks::scratch("constant-tiers");
    assert!(scan(&dir)[0].starts_with("no Rust source found"));
    let written = "const M: &str = \"opus\";\n";
    for file in [
        "rust/a/src/x.rs",
        "rust/a/src/x/tests.rs",
        "rust/a/tests/y.rs",
        "rust/a/src/x_tests.rs",
        "rust/target/z.rs",
        "rust/parked/p.rs",
    ] {
        crate::checks::tests::put(&dir, file, written);
    }
    let said = scan(&dir);
    assert_eq!(said.len(), 1);
    let begins = said[0].starts_with("rust/a/src/x.rs:1: \"opus\" is a model or an effort");
    assert!(begins);
}
