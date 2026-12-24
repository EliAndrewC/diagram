// What a returned check said: the reply itself, read off the hook's payload or the agent's transcript, and the EDIT blocks in it that the
// round's apply pass may write.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::py_text::py_lines;

static EDIT: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r"(?sm)^(?P<ind>[ \t]*)EDIT[ \t]+(?:\((?P<cat>[A-Za-z][A-Za-z -]*)\)[ \t]+)?`?(?P<path>[^\n`]+?)`?[ \t]*\n\k<ind><<<\n(?P<old>.*?)\n\k<ind>===\n(?P<new>.*?)\n?\k<ind>>>>[ \t]*$",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// A file read as text, its undecodable bytes replaced; none where it cannot be read.
#[must_use]
pub fn read_lossy(path: &Path) -> Option<String> {
    std::fs::read(path)
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned())
}

// The text of one transcript line when the line is the agent's own: an assistant's text block, or the `text` a wave agent hands back
// through its `StructuredOutput` call.
//
// A line of another kind, such as a request blob or a user turn, is never the reply: its text is a tool's output or the session's
// instructions. A wave's agent ends on a `StructuredOutput` call with no text block, so a scan from the end that took any text would
// return the request blob before that call as the reply.
fn last_text_of(line: &Value) -> Option<String> {
    if line
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "assistant")
    {
        return None;
    }
    let content = line.get("message")?.get("content")?.as_array()?;
    let nonempty = |v: Option<&Value>| {
        v.and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    content
        .iter()
        .find_map(|b| match b.get("type").and_then(Value::as_str) {
            Some("text") => nonempty(b.get("text")),
            Some("tool_use")
                if b.get("name").and_then(Value::as_str) == Some("StructuredOutput") =>
            {
                nonempty(b.get("input").and_then(|i| i.get("text")))
            }
            _ => None,
        })
}

// A returned agent's reply: `last`, else the last text of its own transcript.
#[must_use]
pub fn reply_of(transcript: &str, last: &str) -> String {
    if !last.is_empty() {
        return last.to_owned();
    }
    let Ok(mut file) = std::fs::File::open(transcript) else {
        return String::new();
    };
    let len = file.metadata().map_or(0, |m| m.len());
    let mut step = TAIL_STEP;
    loop {
        let from = len.saturating_sub(step);
        let Some(tail) = tail_of(&mut file, from) else {
            return String::new();
        };
        // The read may begin inside a line, so what stands before its first newline is dropped; the lines after it are the file's last
        // lines, each whole.
        let whole = from == 0;
        let lines = if whole {
            &tail[..]
        } else {
            tail.iter()
                .position(|b| *b == b'\n')
                .map_or(&tail[tail.len()..], |i| &tail[i + 1..])
        };
        let text = String::from_utf8_lossy(lines);
        let found = py_lines(&text)
            .into_iter()
            .rev()
            .filter_map(|raw| serde_json::from_str::<Value>(raw).ok())
            .find_map(|d| last_text_of(&d));
        if found.is_some() || whole {
            return found.unwrap_or_default();
        }
        step = step.saturating_mul(4);
    }
}

// The first read of a transcript's end for its reply, quadrupled until the reply is found or the file is read whole. One commit's notice
// asks for the replies of dozens of plan reviews, and reading each transcript whole was a large part of its work.
// PROCESS: GUESS (a reply line's size)
const TAIL_STEP: u64 = 64 * 1024;

// The bytes of `file` from `from` to its end; none where it cannot be read.
fn tail_of(file: &mut std::fs::File, from: u64) -> Option<Vec<u8>> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut out = Vec::new();
    file.seek(SeekFrom::Start(from)).ok()?;
    file.read_to_end(&mut out).ok()?;
    Some(out)
}

// `t`, each line losing the indent `ind` where it carries it.
fn undent(t: &str, ind: &str) -> String {
    t.split('\n')
        .map(|line| line.strip_prefix(ind).unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

// `(path, old, new)` of every EDIT block of `reply`.
#[must_use]
pub fn blocks(reply: &str) -> Vec<(String, String, String)> {
    categorized(reply)
        .into_iter()
        .map(|(p, o, n, _)| (p, o, n))
        .collect()
}

// `(path, old, new, category)` of every EDIT block of `reply`: the category the header names in brackets, `EDIT (LINKS) <path>`, else "".
#[must_use]
pub fn categorized(reply: &str) -> Vec<(String, String, String, String)> {
    EDIT.captures_iter(reply)
        .map_while(Result::ok)
        .map(|m| {
            let g = |k: &str| m.name(k).map_or("", |x| x.as_str());
            let ind = g("ind");
            (
                g("path").trim().to_owned(),
                undent(g("old"), ind),
                undent(g("new"), ind),
                g("cat").trim().to_uppercase(),
            )
        })
        .collect()
}

// The line a check's finding ends with when it carries no EDIT block. It is the one form a check agent's contract under `.claude/agents/`
// may give for it, and [`unread_edits`] takes it for no block. The test `every_check_agent_names_the_no_edit_line_the_parser_reads` holds
// the two sides to each other.
pub const NO_EDIT: &str = "EDIT: none - <why>";

// The form of an EDIT block, as a refusal of an unread one names it.
pub const EDIT_FORM: &str = "EDIT [(CATEGORY)] <path>, then the lines <<<, the old text, ===, the new text and >>>, each fence at the header's indent (plain text: no bullet or bold, the path alone or in one pair of backticks, the category before it)";

// Each line of `reply` that is shaped as an EDIT block's header or its `<<<` fence but stands in no block the parser reads, as `line N:
// <text>`. A header with its category after the path, a bulleted or bold header, or a fence at another indent matches nothing, and
// without this its edit would be dropped without a word; `make apply-edits` refuses a reply holding one, naming the line and
// [`EDIT_FORM`]. A header-shaped line is one whose first word, past any bullet, quote or bold, is `EDIT` (not `EDITS` or `EDITED`); prose
// that merely holds the word is no header.
#[must_use]
pub fn unread_edits(reply: &str) -> Vec<String> {
    let spans: Vec<(usize, usize)> = EDIT
        .find_iter(reply)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect();
    let mut out = Vec::new();
    let mut at = 0;
    for (i, line) in reply.split('\n').enumerate() {
        let start = at;
        at += line.len() + 1;
        let word = line.trim_start_matches(|c: char| {
            c.is_whitespace() || matches!(c, '-' | '*' | '>' | '#' | '+' | '\u{2022}')
        });
        // [`NO_EDIT`] is the checks' own contract line for a finding with no block. It opens no block, so it is not an unread one, and a
        // reply holding it must not be refused.
        let header = word.strip_prefix("EDIT").is_some_and(|rest| {
            !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                && !rest
                    .trim_start_matches([':', ' ', '*', '`'])
                    .to_lowercase()
                    .starts_with("none")
        });
        if (header || line.trim() == "<<<") && !spans.iter().any(|(s, e)| (*s..*e).contains(&start))
        {
            out.push(format!("line {}: {}", i + 1, line.trim()));
        }
    }
    out
}

// The checks whose every finding is one of form or wording, never of fact: modal-form's replacement only rewords, by its contract;
// record-format's VOCABULARY, SESSION NOTE and HISTORY are how a reader meets the words; record-style is presentation; intro-check is a
// question's opening.
pub const WORDING_CHECKS: [&str; 4] =
    ["modal-form", "record-format", "record-style", "intro-check"];
// (check, category) of the other checks' wording findings: modal-depiction's LINKS fixes a pointer to a drawing page and states no fact.
const WORDING_CATEGORIES: [(&str, &str); 1] = [("modal-depiction", "LINKS")];

// Whether an EDIT of `check`, of `category`, fixes a fact, and so may owe a round again with what depends on it, rather than wording,
// which is applied once and owes nothing. A category that no table names, or none given, is factual, so a mislabel never skips a review.
#[must_use]
pub fn factual(check: &str, category: &str) -> bool {
    let cat = category.trim().to_uppercase();
    !(WORDING_CHECKS.contains(&check)
        || WORDING_CATEGORIES
            .iter()
            .any(|(c, k)| *c == check && *k == cat))
}

// The reply `make apply-edits FROM=` reads: an agent's transcript (`.jsonl` / `.output`, its last text) or a saved reply.
#[must_use]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the transcript names Claude Code writes, as `str.endswith` read them"
)]
pub fn reply_file(path: &str) -> String {
    if path.ends_with(".jsonl") || path.ends_with(".output") {
        return reply_of(path, "");
    }
    read_lossy(Path::new(path)).unwrap_or_default()
}

// The text of an Agent tool's response: its `content` blocks, or a plain string.
#[must_use]
pub fn response_text(resp: &Value) -> String {
    match resp.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter(|b| b.is_object())
            .map(|b| b.get("text").and_then(Value::as_str).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        blocks, categorized, factual, reply_file, reply_of, response_text, unread_edits, NO_EDIT,
    };
    use l7r_base::testkit::dir;

    // An EDIT header or fence the parser does not read is named, never dropped: the category after the path, a bullet, bold, a fence at
    // another indent. A block that is read, prose naming EDIT and `EDITS:` are not named.
    #[test]
    fn an_edit_line_the_parser_cannot_read_is_named() {
        for (reply, line) in [
            ("EDIT `l7r/m.md` (TRUTH)\n<<<\na\n===\nb\n>>>\n", 1),
            ("note\n- EDIT l7r/m.md\n<<<\na\n===\nb\n>>>\n", 2),
            ("**EDIT** `l7r/m.md`\n<<<\na\n===\nb\n>>>\n", 1),
            ("EDIT l7r/m.md\n  <<<\na\n===\nb\n>>>\n", 1),
        ] {
            let (got, at) = (unread_edits(reply), format!("line {line}: "));
            assert!(!got.is_empty() && got[0].starts_with(&at), "{reply:?}");
            assert!(blocks(reply).is_empty(), "{reply:?}");
        }
        let fine = "Two EDIT blocks follow.\nEDITS:\nEDIT (LINKS) `l7r/m.md`\n<<<\na\n===\nb\n>>>\n  EDIT l7r/n.md\n  <<<\n  c\n  ===\n  >>>\n";
        assert_eq!(unread_edits(fine), Vec::<String>::new());
        assert_eq!(blocks(fine).len(), 2);
    }

    // `EDIT: none - <why>`, the contract line of a finding that carries no block, is no unread EDIT - plain, bulleted or bold - and
    // a real block beside it is still read; a bulleted header naming a path is still refused.
    #[test]
    fn the_contract_line_edit_none_is_not_an_unread_edit() {
        let reply = "FIX 1 needs a source.\nEDIT: none - a source to find\n- EDIT: none - a choice for the GM\n**EDIT: none** - research\nEDIT `l7r/m.md`\n<<<\na\n===\nb\n>>>\n";
        assert_eq!(unread_edits(reply), Vec::<String>::new());
        assert_eq!(blocks(reply).len(), 1);
        assert!(!unread_edits("- EDIT l7r/m.md\n<<<\na\n===\nb\n>>>\n").is_empty());
    }

    // A real modal-form reply, byte for byte, with three findings ending `EDIT: none - <why>` beside three real blocks: it reads whole,
    // its three blocks found.
    #[test]
    fn the_p7_modal_form_reply_is_read_whole() {
        let reply = include_str!("reply_p7_modal_form.txt");
        assert_eq!(unread_edits(reply), Vec::<String>::new());
        assert_eq!(blocks(reply).len(), 3);
        assert_eq!(reply.matches("\nEDIT: none - ").count(), 3);
    }

    // The parser and the agent files agree on how a check says it has no edit: every line of a check agent's contract that names a
    // no-edit line names [`NO_EDIT`] itself, the checks that write EDIT blocks name it, and the parser reads it - plain, bulleted,
    // indented or bold - as no block.
    #[test]
    fn every_check_agent_names_the_no_edit_line_the_parser_reads() {
        let named = l7r_base::regex::build(r"(?i)\bEDIT\W{0,4}(none|n/a|no edit)\b").unwrap();
        // the plain word first: the pattern over every line of every agent file was most of the test's time
        let says_edit = |l: &str| l.to_ascii_lowercase().contains("edit");
        let agents =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/agents");
        let mut naming = Vec::new();
        for entry in std::fs::read_dir(&agents).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text
                .lines()
                .filter(|l| says_edit(l) && named.is_match(l).unwrap())
            {
                let at = path.file_name().unwrap().to_string_lossy().into_owned();
                let held = line.contains(NO_EDIT);
                assert!(held, "{at}: no-edit line not `{NO_EDIT}`: {line}");
                naming.push(at);
            }
        }
        naming.sort();
        naming.dedup();
        for check in [
            "entry-drift.md",
            "intro-check.md",
            "modal-depiction.md",
            "modal-form.md",
            "modal-research.md",
            "quote-check.md",
            "record-format.md",
            "record-style.md",
            "source-applicability.md",
            "translation-check.md",
        ] {
            let kept = naming.iter().any(|n| n == check);
            assert!(kept, "{check} no longer names `{NO_EDIT}`");
        }
        let line = NO_EDIT.replace("<why>", "a source to find");
        for reply in [
            line.clone(),
            format!("- {line}"),
            format!("   {line}"),
            format!("**{}** - research", NO_EDIT.split(" - ").next().unwrap()),
        ] {
            let got = unread_edits(&format!("FIX 1 - x\n{reply}\n"));
            assert_eq!(got, Vec::<String>::new(), "{reply:?}");
        }
    }

    #[test]
    fn an_edit_block_is_read_with_its_indent_dropped() {
        let reply = "quote-check: 0105 - 1\n\nEDIT `research/questions/0105-x.html`\n<<<\nabout 10 ft\n===\nabout 10 feet\n>>>\n  EDIT a/b.md \n  <<<\n  one\n  two\n  ===\n  three\n  >>>\n";
        let got = blocks(reply);
        assert_eq!(got.len(), 2);
        assert_eq!(
            got[0],
            (
                "research/questions/0105-x.html".to_owned(),
                "about 10 ft".to_owned(),
                "about 10 feet".to_owned()
            )
        );
        assert_eq!(
            got[1],
            (
                "a/b.md".to_owned(),
                "one\ntwo".to_owned(),
                "three".to_owned()
            )
        );
        assert!(blocks("no edit here").is_empty());
    }

    #[test]
    fn a_reply_comes_from_the_message_or_the_transcript() {
        assert_eq!(reply_of("/nonexistent", "said"), "said");
        assert_eq!(reply_of("/nonexistent", ""), "");
        let d = dir("reply");
        let t = d.join("t.jsonl");
        std::fs::write(&t, "{\"message\": {\"content\": [{\"type\": \"text\", \"text\": \"first\"}]}}\nnot json\n{\"message\": {\"content\": [{\"type\": \"tool_use\"}, {\"type\": \"text\", \"text\": \"last\"}]}}\n").unwrap();
        assert_eq!(reply_of(&t.to_string_lossy(), ""), "last");
        assert_eq!(reply_file(&t.to_string_lossy()), "last");
        let saved = d.join("reply.md");
        std::fs::write(&saved, "plain").unwrap();
        assert_eq!(reply_file(&saved.to_string_lossy()), "plain");
        assert_eq!(reply_file("/nonexistent.md"), "");
        let no_text = d.join("n.jsonl");
        std::fs::write(
            &no_text,
            "{\"message\": {\"content\": [{\"type\": \"text\", \"text\": \"\"}]}}\n",
        )
        .unwrap();
        assert_eq!(reply_file(&no_text.to_string_lossy()), "");
    }

    // The reply is read from the transcript's end, the read grown until a reply is found or the file is read whole: a reply far before
    // the end, a last line longer than the first read with no newline in it, and an earlier reply line cut by the read.
    #[test]
    fn a_reply_read_from_the_end_is_the_whole_file_s_last() {
        let d = dir("reply-tail");
        let t = d.join("t.jsonl");
        let said = |s: &str| {
            json!({"type": "assistant", "message": {"content": [{"type": "text", "text": s}]}})
                .to_string()
        };
        let user = json!({"type": "user", "message": {"content": "x".repeat(1000)}}).to_string();
        let long = json!({"type": "user", "message": {"content": "y".repeat(70_000)}}).to_string();
        let body = [
            said(&"z".repeat(100_000)),
            said("the reply"),
            vec![user; 100].join("\n"),
            long,
        ]
        .join("\n");
        std::fs::write(&t, &body).unwrap();
        assert_eq!(reply_of(&t.to_string_lossy(), ""), "the reply");
        // no reply anywhere: the file is read whole, and says nothing
        std::fs::write(&t, &body[body.find("the reply").unwrap() + 20..]).unwrap();
        assert_eq!(reply_of(&t.to_string_lossy(), ""), "");
        // a directory opens but cannot be read
        assert_eq!(reply_of(&d.to_string_lossy(), ""), "");
    }

    #[test]
    fn a_wave_agent_s_reply_is_its_structured_output_never_a_request_blob() {
        // A wave agent's transcript: it ends on a StructuredOutput call, with a request blob before it.
        let d = dir("reply-wave");
        let t = d.join("agent.jsonl");
        std::fs::write(
            &t,
            [
                r#"{"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": "the brief"}]}}"#,
                r#"{"type": "assistant", "message": {"content": [{"type": "text", "text": "an early aside"}]}}"#,
                r#"{"type": "api-request-blob", "message": {"content": [{"type": "text", "text": "[Truncated: PARTIAL view - MANIFEST.md"}]}}"#,
                r#"{"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "StructuredOutput", "input": {"label": "x", "verdict": "COVERAGE 0", "text": "modal-depiction: x - COVERAGE 0"}}]}}"#,
                r#"{"type": "user", "message": {"content": [{"type": "tool_result", "content": "Structured output provided successfully"}]}}"#,
            ]
            .join("\n"),
        )
        .unwrap();
        assert_eq!(
            reply_of(&t.to_string_lossy(), ""),
            "modal-depiction: x - COVERAGE 0"
        );
        // another tool's call, or a StructuredOutput with no text, is not the reply: the scan goes on to the agent's last text
        let other = d.join("other.jsonl");
        std::fs::write(
            &other,
            [
                r#"{"type": "assistant", "message": {"content": [{"type": "text", "text": "said"}]}}"#,
                r#"{"type": "api-request-blob", "message": {"content": [{"type": "text", "text": "blob"}]}}"#,
                r#"{"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "StructuredOutput", "input": {"text": ""}}, {"type": "tool_use", "name": "Read", "input": {"text": "no"}}]}}"#,
            ]
            .join("\n"),
        )
        .unwrap();
        assert_eq!(reply_of(&other.to_string_lossy(), ""), "said");
    }

    // `py_lines` written char by char: the oracle its byte scan is held to.
    fn char_lines(text: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut it = text.char_indices().peekable();
        while let Some((i, c)) = it.next() {
            if matches!(
                c,
                '\n' | '\r'
                    | '\x0b'
                    | '\x0c'
                    | '\x1c'
                    | '\x1d'
                    | '\x1e'
                    | '\u{85}'
                    | '\u{2028}'
                    | '\u{2029}'
            ) {
                out.push(&text[start..i]);
                let crlf = c == '\r' && it.peek().is_some_and(|(_, n)| *n == '\n');
                if crlf {
                    it.next();
                }
                start = i + c.len_utf8() + usize::from(crlf);
            }
        }
        if start < text.len() {
            out.push(&text[start..]);
        }
        out
    }

    #[test]
    fn lines_split_as_python_splits_them() {
        assert_eq!(
            l7r_base::py_text::py_lines("a\r\nb\u{2028}c\rd\ne"),
            ["a", "b", "c", "d", "e"]
        );
        assert_eq!(l7r_base::py_text::py_lines("a\n"), ["a"]);
        assert!(l7r_base::py_text::py_lines("").is_empty());
        // The byte scan against the char scan: every boundary, a CR at the end, and the characters that share a boundary's lead byte (C2,
        // E2 80) or end in its last byte, which split nothing.
        for text in [
            "x\x0by\x0cz\x1cw\x1dv\x1eu\u{85}t\u{2029}s\r",
            "\r\r\n\n\u{a9}\u{2027}\u{202a}\u{80}\u{2018}é\u{2028}\u{2028}",
            "\u{c5}\u{e5}\u{20ac}\r\n",
            "no boundary",
            "plain\n\nlines\r\n\n",
            "a\r\r\nb\u{2028}\nc\x0b",
        ] {
            let got = l7r_base::py_text::py_lines(text);
            assert_eq!(got, char_lines(text), "{text:?}");
        }
    }

    #[test]
    fn a_response_reads_as_text() {
        assert_eq!(response_text(&json!({"content": "x"})), "x");
        assert_eq!(
            response_text(&json!({"content": [{"text": "a"}, {"text": "b"}, 3]})),
            "a\nb"
        );
        assert_eq!(response_text(&json!({"content": 1})), "");
    }

    #[test]
    fn an_edit_s_category_is_read_off_its_header_and_its_path_stays_whole() {
        let reply =
            "EDIT (LINKS) `l7r/m.md`\n<<<\na\n===\nb\n>>>\nEDIT l7r/n.md\n<<<\nc\n===\nd\n>>>\n";
        let got = categorized(reply);
        assert_eq!(got[0].0, "l7r/m.md");
        assert_eq!(got[0].3, "LINKS");
        assert_eq!(got[1].3, "");
        assert_eq!(blocks(reply)[0].0, "l7r/m.md");
    }

    #[test]
    fn only_a_wording_finding_is_not_factual_and_an_untold_one_is() {
        for check in ["modal-form", "record-format", "record-style", "intro-check"] {
            assert!(!factual(check, ""), "{check}");
        }
        assert!(!factual("modal-depiction", "LINKS"));
        assert!(!factual("modal-depiction", "links"));
        for (check, cat) in [
            ("modal-depiction", ""),
            ("modal-depiction", "TRUTH"),
            ("modal-depiction", "COVERAGE"),
            ("modal-accuracy", "LINKS"),
            ("quote-check", ""),
            ("source-reader", ""),
            ("translation-check", ""),
            ("", ""),
        ] {
            assert!(factual(check, cat), "{check} {cat}");
        }
    }
}
