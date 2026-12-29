// A quoted string read in time. The pattern `(?s)(["'])(?:\\.|(?!\1).)*\1` takes a backslash and the character after it, or the
// backslash alone, so a quote no later quote closes, followed by n backslashes, costs its backtracking search 2^n tries; the scan
// must not. The text is stripped here in a process of its own - this test run again as that process - under a deadline.

use std::process::Command;
use std::time::{Duration, Instant};

use super::super::strip_quotes;

// The variable that makes a child run strip the text.
const CHILD: &str = "KARO_SHAPE_QUOTE_IN_TIME";

// A quote no later quote closes, then forty escapes: 2^40 tries for the backtracking search.
fn unclosed() -> String {
    format!("echo it's {}", "\\n".repeat(40))
}

#[test]
fn a_quote_no_later_quote_closes_is_read_in_time() {
    if std::env::var_os(CHILD).is_some() {
        println!("T103 stripped {}", strip_quotes(&unclosed()));
        return;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "shape::tests::quotes::a_quote_no_later_quote_closes_is_read_in_time",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let done = loop {
        let status = child.try_wait().unwrap();
        if status.is_some() || Instant::now() > deadline {
            break status;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        done.is_some_and(|s| s.success()),
        "the strip did not answer in 10 s: {said}"
    );
    assert!(
        said.contains(&format!("T103 stripped {}", unclosed())),
        "{said}"
    );
}

// The scan finds the spans that the pattern built here finds, on every text to 4 characters over a double and a single quote, a
// backslash, a letter, a newline and a character of two bytes, and on the empty text.
#[test]
fn the_scan_finds_the_quoted_strings_the_pattern_found() {
    let pattern = crate::regex::build(r#"(?s)(["'])(?:\\.|(?!\1).)*\1"#).unwrap();
    let texts = karo_os::testkit::texts_by(&["\"", "'", "\\", "a", "\n", "é"], 4);
    for text in &texts {
        let found: Vec<(usize, usize)> = pattern
            .find_iter(text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end() - 1))
            .collect();
        assert_eq!(super::super::quoted_spans(text), found, "{text:?}");
    }
}

// `shell_quoted_spans` finds the spans of the shell's pattern its doc names, read leftmost-first - an escape no span, an ANSI-C
// string from its quote - on every text to 4 pieces over a double and a single quote, a backslash, a dollar, a letter, a newline
// and a character of two bytes, and on the empty text.
#[test]
fn the_shell_scan_finds_the_spans_the_shells_pattern_found() {
    let pattern =
        crate::regex::build(r#"(?s)\\.|\$('(?:\\.|[^'\\])*')|('[^']*')|("(?:\\.|[^"\\])*")"#)
            .unwrap();
    let texts = karo_os::testkit::texts_by(&["\"", "'", "\\", "$", "a", "\n", "é"], 4);
    for text in &texts {
        let found: Vec<(usize, usize)> = pattern
            .captures_iter(text)
            .map_while(Result::ok)
            .filter_map(|c| (1..=3).find_map(|g| c.get(g)))
            .map(|m| (m.start(), m.end() - 1))
            .collect();
        assert_eq!(super::super::shell_quoted_spans(text), found, "{text:?}");
    }
}

// Catches a quote put into a single-quoted word, `'it'\''s'`, read as the shell does not, which lays the rest of the word bare as code
// or hides the code after it; and a run string whose own quotes stand escaped no longer blanked.
#[test]
fn a_quote_inside_a_quoted_word_leaves_the_rest_of_the_word_quoted() {
    for (cmd, stripped, blanked) in [
        (
            r"make x T='it'\''s -f a'",
            r"make x T=''\'''",
            r"make x T='xx'\''xxxxxx'",
        ),
        (r"a \' b 'c'", r"a \' b ''", r"a \' b 'x'"),
        (r"a 'b\' c", r"a '' c", r"a 'xx' c"),
        (
            r#"bash -c "a \"b\" c""#,
            r#"bash -c "a \"" c""#,
            "bash -c \na \\\"xx\" c\n",
        ),
    ] {
        assert_eq!(strip_quotes(cmd), stripped, "{cmd}");
        assert_eq!(super::super::blank_quotes(cmd), blanked, "{cmd}");
    }
}
