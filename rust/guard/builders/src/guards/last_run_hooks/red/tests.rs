// What of a red's output is handed over, on values.

use serde_json::json;

use super::{handed, of, printed, MOST};
use karo_os::tempdir::TempDir;

// `text` kept as the output of a red `make decide`, and what is handed of it to a call that printed `had`.
fn given(text: &str, had: &str) -> Option<String> {
    let dir = TempDir::new("last-run-red");
    let file = dir.path().join("k.log");
    std::fs::write(&file, text).unwrap();
    let line = format!("red\tdecide\t2\t2026-01-02T03:04:05Z\t{}", file.display());
    handed(&of(&line), had)
}

// Catches the finding cut off by a `tail` left unsaid, and an output the builder has whole given twice.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
#[test]
fn a_red_is_handed_over_where_the_call_printed_a_part() {
    let text = "the finding\n\n  its fix\nmake: *** [decide] Error 1\n";
    for part in ["", "make: *** [decide] Error 1", "the finding\nits"] {
        let told = given(text, part).unwrap();
        assert!(told.contains("`make decide` was red (exit 2)"), "{told}");
        assert!(told.ends_with(text.trim_end()), "{told}");
    }
    assert_eq!(given(text, text), None);
    // both streams, as the harness joins them for a call that failed
    let failed = format!("Exit code 2\n{text}");
    assert_eq!(given(text, &failed), None);
    // an output that is gone
    assert!(handed(&of("red\tdecide\t2\tt\t/nowhere/k.log"), "").is_none());
}

// Catches an output past what the harness shows given whole, and so cut by the harness, or its middle left out unsaid.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
#[test]
fn a_long_red_gives_its_two_ends_and_the_command_for_the_rest() {
    let text = (1..=2_000).fold(String::new(), |t, n| t + &format!("line {n}\n"));
    let told = given(&text, "line 7").unwrap();
    assert!(told.len() < MOST + 500, "{}", told.len());
    assert!(told.contains(":\nline 1\nline 2\n") && told.ends_with("\nline 1999\nline 2000"));
    let gap = told.lines().find(|l| l.starts_with("... ")).unwrap();
    let n: Vec<usize> = gap
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|w| w.parse().ok())
        .collect();
    assert_eq!(n[0], n[2] + 1 - n[1]);
    assert!(told.contains(&format!("line {}\n... ", n[1] - 1)));
    assert!(told.contains(&format!("k.log`\nline {}\n", n[2] + 1)));
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
#[test]
fn what_a_call_printed_is_read_from_either_form_of_its_end() {
    let ran = json!({"tool_response": {"stdout": "a", "stderr": "b"}});
    assert_eq!(printed(&ran), "a\nb");
    assert_eq!(
        printed(&json!({"error": "Exit code 2\na"})),
        "Exit code 2\na"
    );
    assert_eq!(printed(&json!({"tool_response": "a"})), "a");
    assert_eq!(printed(&json!({})), "");
}
