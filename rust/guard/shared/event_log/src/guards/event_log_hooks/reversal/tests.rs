// The full read against a parse of every line: what the search as text keeps, what it never parses, and the paths that JSON spells
// in several ways; and the read a chunk at a time, at every chunk size, with a read that fails and with a line that is not UTF-8.

use serde_json::{json, Value};

use super::{candidate, needle, replaced, reversal, CHUNK};

// One log line as the hook's writer writes it (`write_line`: serde's compact text).
pub(super) fn row(ev: &str, tool: &str, path: &Value, old: &str) -> String {
    json!({"t": "T", "sid": "s", "ev": ev, "tool": tool, "id": "i", "path": path, "old": old, "new": "n"})
        .to_string()
}

// The `old` digests that a parse of every line keeps for `path`: what the faster reads must equal.
pub(super) fn parse_all(text: &str, path: &Value) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .filter(|e| {
            e.get("ev") == Some(&Value::from("PreToolUse"))
                && e.get("tool") == Some(&Value::from("Edit"))
                && e.get("path") == Some(path)
        })
        .map(|e| e.get("old").cloned().unwrap_or(Value::Null))
        .collect()
}

// The paths that a search as text could get wrong: plain, a quote, a backslash, non-ASCII, a control character, DEL, empty, and no
// string at all.
pub(super) fn odd_paths() -> Vec<Value> {
    vec![
        json!("/c/docs/guidance/maps/usage.md"),
        json!("/c/a \"quoted\" name.md"),
        json!("C:\\clone\\a.md"),
        json!("/c/caf\u{e9}/\u{5c71}.md"),
        json!("/c/tab\there.md"),
        json!("/c/del\u{7f}.md"),
        json!(""),
        Value::Null,
        json!(7),
    ]
}

#[test]
fn only_the_lines_that_could_be_an_edit_of_the_path_are_parsed() {
    let p = json!("/c/docs/guidance/maps/usage.md");
    let other = json!("/c/docs/other.md");
    let mut text = String::new();
    for i in 0..40 {
        text.push_str(&row("PreToolUse", "Bash", &p, &format!("b{i}")));
        text.push('\n');
        text.push_str(&row("PreToolUse", "Edit", &other, &format!("o{i}")));
        text.push('\n');
    }
    text.push_str(&row("PreToolUse", "Edit", &p, "A"));
    text.push('\n');
    text.push_str(&row("PostToolUse", "Edit", &p, "post"));
    text.push_str("\nnot json \"Edit\" \"/c/docs/guidance/maps/usage.md\"\n");
    text.push_str(&row("PreToolUse", "Write", &p, "w"));
    text.push_str("\n  ");
    text.push_str(&row("PreToolUse", "Edit", &p, "B"));
    text.push_str("  \n");
    let (olds, parsed) = replaced(text.as_bytes(), &p, CHUNK);
    assert_eq!(olds, [json!("A"), json!("B")]);
    assert_eq!(olds, parse_all(&text, &p));
    // the two Edits, the PostToolUse of one and the line that is no JSON; not the 80 lines of another tool or another path, nor the Write
    assert_eq!((parsed, text.lines().count()), (4, 85));
}

#[test]
fn a_path_json_spells_several_ways_is_screened_by_the_tool_alone_and_misses_no_line() {
    let mut text = String::new();
    for p in odd_paths() {
        for (ev, tool) in [
            ("PreToolUse", "Edit"),
            ("PreToolUse", "Bash"),
            ("PostToolUse", "Edit"),
        ] {
            text.push_str(&row(ev, tool, &p, &format!("{p}")));
            text.push('\n');
        }
    }
    // lines as another writer could have written them: non-ASCII and quotes as `\u` escapes, and spaces at the colons
    text.push_str("{\"ev\": \"PreToolUse\", \"tool\": \"Edit\", \"path\": \"/c/caf\\u00e9/\\u5c71.md\", \"old\": \"py\"}\n");
    text.push_str("{\"ev\":\"PreToolUse\",\"tool\":\"Edit\",\"path\":\"/c/a \\u0022quoted\\u0022 name.md\",\"old\":\"u22\"}\n");
    text.push_str("{\"ev\": \"PreToolUse\", \"tool\": \"Edit\", \"path\": \"/c/docs/guidance/maps/usage.md\", \"old\": \"spaced\"}\n");
    for p in odd_paths() {
        let (olds, parsed) = replaced(text.as_bytes(), &p, CHUNK);
        assert_eq!(olds, parse_all(&text, &p), "{p}");
        assert!(!olds.is_empty(), "{p}");
        assert!(parsed < text.lines().count(), "{p}: {parsed}");
    }
    let twice = |p: &str| parse_all(&text, &json!(p)).len() == 2;
    assert!(
        twice("/c/caf\u{e9}/\u{5c71}.md")
            && twice("/c/a \"quoted\" name.md")
            && twice("/c/docs/guidance/maps/usage.md")
    );
}

#[test]
fn the_needle_is_the_path_only_where_it_has_one_spelling() {
    let needles: Vec<Option<String>> = odd_paths().iter().map(needle).collect();
    let plain = |s: &str| Some(format!("\"{s}\""));
    assert_eq!(
        needles,
        [
            plain("/c/docs/guidance/maps/usage.md"),
            None,
            None,
            None,
            None,
            None,
            plain(""),
            None,
            None
        ]
    );
    let line = row(
        "PreToolUse",
        "Edit",
        &json!("/c/docs/guidance/maps/usage.md"),
        "A",
    );
    assert!(candidate(&line, Some("\"/c/docs/guidance/maps/usage.md\"")));
    assert!(candidate(&line, None));
    assert!(!candidate(&line, Some("\"/c/docs/other.md\"")));
    assert!(!candidate(&line.replace("Edit", "Write"), None));
}

#[test]
fn a_put_back_is_a_reversal_whatever_the_path() {
    for (i, p) in odd_paths().into_iter().enumerate() {
        let d = l7r_base::tempdir::TempDir::new(&format!("guard-events-screen-{i}"));
        let log = d.join("log.jsonl");
        let text = [
            row("PreToolUse", "Edit", &p, "A"),
            row("PreToolUse", "Edit", &json!("/elsewhere"), "Z"),
        ]
        .join("\n");
        std::fs::write(&log, text).unwrap();
        assert!(reversal(&log, &p, &json!("B"), &json!("A")), "{p}");
        assert!(!reversal(&log, &p, &json!("A"), &json!("A")), "{p}");
        assert!(!reversal(&log, &p, &json!("B"), &json!("Z")), "{p}");
        assert!(!reversal(&log, &p, &json!("B"), &json!("")), "{p}");
        let none = d.join("none.jsonl");
        assert!(!reversal(&none, &p, &json!("B"), &json!("A")), "{p}");
    }
}

// A reader that hands out its text a few bytes at a time, says `Interrupted` before every other read, and fails once `fail_at`
// bytes are out where that is set.
struct Halting {
    text: Vec<u8>,
    at: usize,
    calls: usize,
    fail_at: Option<usize>,
}

impl std::io::Read for Halting {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        self.calls += 1;
        if self.calls % 2 == 1 {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        if self.fail_at.is_some_and(|f| self.at >= f) {
            return Err(std::io::Error::other("the disk went away"));
        }
        let n = out.len().min(7).min(self.text.len() - self.at);
        out[..n].copy_from_slice(&self.text[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

// A log whose lines a chunk's edge can cut anywhere: a line longer than most chunks, a `\r\n` ending, spaces round a line, a blank
// line, and a last Edit with no newline after it.
pub(super) fn edged(p: &Value) -> String {
    let long = "x".repeat(150);
    [
        row("PreToolUse", "Edit", p, "A"),
        row("PreToolUse", "Bash", p, &long),
        format!("{}\r", row("PreToolUse", "Edit", p, "B")),
        String::new(),
        format!("   {}  ", row("PreToolUse", "Edit", p, &long)),
        row("PreToolUse", "Edit", &json!("/c/other.md"), "Z"),
        row("PreToolUse", "Edit", p, "C"),
    ]
    .join("\n")
}

#[test]
fn the_chunked_read_keeps_the_full_parses_lines_at_every_chunk_size() {
    for p in odd_paths() {
        let text = edged(&p);
        let want = parse_all(&text, &p);
        assert_eq!(want.len(), 4, "{p}");
        // steps far shorter than a line, so that a seam falls on each byte of one; then about a line's length; then the whole text's
        let all = text.len();
        // every one of the short steps for a plain path and for one of wide characters; the rest differ in how JSON spells the path
        let each = p
            .as_str()
            .is_some_and(|s| s.ends_with("usage.md") || !s.is_ascii());
        let short = (1..=40).step_by(if each { 1 } else { 13 });
        for chunk in short.chain((41..300).step_by(37)).chain(all - 1..=all + 1) {
            assert_eq!(replaced(text.as_bytes(), &p, chunk).0, want, "{p} {chunk}");
        }
    }
}

#[test]
fn an_interrupted_read_is_retried_and_a_failed_one_keeps_the_whole_lines_before_it() {
    let p = json!("/c/docs/guidance/maps/usage.md");
    let text = edged(&p);
    let read = |fail_at| {
        let log = Halting {
            text: text.clone().into_bytes(),
            at: 0,
            calls: 0,
            fail_at,
        };
        replaced(log, &p, 64).0
    };
    assert_eq!(read(None), parse_all(&text, &p));
    // failed inside the third line: the first line's Edit is kept, the line the failure cut is not
    let third = text.find("\"B\"").unwrap();
    assert_eq!(read(Some(third)), [json!("A")]);
}

#[test]
fn a_line_that_is_not_utf8_costs_only_itself() {
    let p = json!("/c/docs/guidance/maps/usage.md");
    let d = l7r_base::tempdir::TempDir::new("guard-events-not-utf8");
    let log = d.join("log.jsonl");
    let mut bytes = row("PreToolUse", "Edit", &p, "A").into_bytes();
    bytes.extend_from_slice(b"\n{\"ev\":\"PreToolUse\",\"tool\":\"Edit\",\"path\":\"/c/docs/guidance/maps/usage.md\",\"old\":\"\xff\"}\n");
    std::fs::write(&log, bytes).unwrap();
    // one bad byte must not hide the rest of the log: the earlier Edit is still found
    assert!(reversal(&log, &p, &json!("B"), &json!("A")));
    let (olds, parsed) = replaced(std::fs::File::open(&log).unwrap(), &p, CHUNK);
    assert_eq!((olds, parsed), (vec![json!("A")], 1));
}

#[test]
fn a_line_holding_the_search_text_twice_is_handed_over_once() {
    let key = memchr::memmem::Finder::new(b"Edit").into_owned();
    let mut seen = Vec::new();
    super::lines(&key, b"Edit Edit\nnone\nEdit\n", true, &mut |l, _| {
        seen.push(l.to_vec());
    });
    assert_eq!(seen, [b"Edit Edit".to_vec(), b"Edit".to_vec()]);
}
