// `karo-gate patch <file>`: anchored edits to one file, each edit its own write. On stdin, a JSON list of `[anchor, replacement]`
// pairs or of `{"anchor": ..., "replacement": ...}` objects; `--selftest` runs its own cases.
//
// `Edit` stays the default (docs/process/efficiency-tooling.md). This is for a sweep that must be scripted, the same mechanical
// change over many files. A script written for the occasion tends to hold every edit in memory and write the file at the end, so
// that one anchor that no longer matches discards the good edits beside it and nothing says so. Two properties prevent that:
//
// 1. Each edit is its own write. An anchor that matches nowhere, or more than once, is reported and skipped, and every other edit
// still lands: the edits of a batch do not depend on one another.
// 2. Anchors match whatever the whitespace. The commonest miss is an anchor that spans a line wrap.
//
// An anchor that matches more than once is skipped rather than applied to the first match, because the tool cannot know which one
// was meant, and a guess would write in the wrong place silently.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::Reply;
use karo_text::py_text::{is_space, repr, split, SPACE_CLASS};
use karo_text::pyjson::py_str;
use serde_json::Value;

use crate::{raised, read_strict, reply};

static INDENT: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"^[ \t]*").unwrap_or_else(|e| unreachable!("{e}")));

// `anchor` as a pattern in which any run of whitespace matches any other run. A line wrap is whitespace, so an anchor copied from
// rendered prose matches the file's own wrapped copy of it; every other character is escaped, so `(`, `*` or `.` match literally.
fn anchor_regex(anchor: &str) -> Regex {
    let words: Vec<String> = split(anchor)
        .into_iter()
        .map(|w| fancy_regex::escape(w).into_owned())
        .collect();
    // every word is escaped, so the pattern always compiles
    karo_text::regex::build(&words.join(&format!("[{SPACE_CLASS}]+")))
        .unwrap_or_else(|e| unreachable!("{e}"))
}

// `replacement`'s continuation lines given the indent of the line the match stands on. Without it, a match that begins at a word
// inside an indented block, replaced by several lines, would leave all but the first flush against the left margin.
//
// The first line is not touched, since it continues what is already on that line. Nor is a continuation line with leading
// whitespace of its own, since the caller has then said what it wants.
fn reindent(replacement: &str, prefix: &str) -> String {
    if prefix.is_empty() || !replacement.contains('\n') {
        return replacement.to_owned();
    }
    let mut lines = replacement.split('\n');
    let mut out = lines.next().unwrap_or("").to_owned();
    for line in lines {
        out.push('\n');
        if !line.is_empty() && !line.starts_with(is_space) {
            out.push_str(prefix);
        }
        out.push_str(line);
    }
    out
}

// A JSON value as a message shows it: a string quoted, a list or an object with its strings quoted already.
fn py_repr(v: &Value) -> String {
    match v {
        Value::String(s) => repr(s),
        other => py_str(other),
    }
}

// One edit as the payload gave it: the anchor and the replacement, each whatever JSON value it was.
type Edit = (Value, Value);

// The error for an anchor or a replacement that is not text.
fn not_text(v: &Value, what: &str) -> String {
    format!("TypeError: the {what} {} is not text", py_repr(v))
}

// Each edit applied to `path` independently: the report's lines and how many were skipped, or an error. The edits before the
// error are already written.
fn apply_edits(path: &Path, edits: &[Edit], report: &mut Vec<String>) -> Result<usize, String> {
    let mut skipped = 0;
    for (anchor, replacement) in edits {
        // re-read per edit: an earlier edit may have moved this one
        let text = read_strict(path)?;
        let Value::String(anchor) = anchor else {
            return Err(not_text(anchor, "anchor"));
        };
        let hits: Vec<(usize, usize)> = anchor_regex(anchor)
            .find_iter(&text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end()))
            .collect();
        let label: String = split(anchor).join(" ").chars().take(60).collect();
        let [(start, end)] = hits[..] else {
            skipped += 1;
            report.push(format!("SKIPPED ({} matches): {label}", hits.len()));
            continue;
        };
        let Value::String(replacement) = replacement else {
            return Err(not_text(replacement, "replacement"));
        };
        let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
        // the line's own indent, even where other text stands between it and the match: an anchor starting at a word
        // inside `    - a point ...` must continue at the block's indent
        let before = &text[line_start..start];
        let indent = INDENT
            .find(before)
            .ok()
            .flatten()
            .map_or("", |m| m.as_str());
        let mut body = reindent(replacement, indent);
        // An anchor's leading whitespace is ignored, so the match begins after the line's indent. A caller that copied an
        // indented line into both the anchor and the replacement would have that indent applied twice, so the
        // replacement's own is dropped here.
        if !indent.is_empty() && before == indent {
            body = body.trim_start_matches([' ', '\t']).to_owned();
        }
        std::fs::write(path, format!("{}{body}{}", &text[..start], &text[end..]))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        report.push(format!("applied: {label}"));
    }
    Ok(skipped)
}

// The `(anchor, replacement)` pairs of the parsed payload: a list of pairs, the documented form, or objects keyed `anchor` and
// `replacement`, which a caller writes when it thinks in this tool's own names (one object alone is taken as a list of one).
// Anything else is refused with the item shown, since a payload read wrongly would only report every anchor as missed, just as a
// batch of stale anchors does.
fn read_edits(data: &Value) -> Result<Vec<Edit>, String> {
    let items = match data {
        Value::Array(items) => items.clone(),
        other => vec![other.clone()],
    };
    let mut out = Vec::new();
    for item in &items {
        match item {
            Value::Object(m) => {
                if m.len() != 2 || !m.contains_key("anchor") || !m.contains_key("replacement") {
                    return Err(format!("_patch: an edit object carries exactly `anchor` and `replacement`: {}", py_repr(item)));
                }
                out.push((m["anchor"].clone(), m["replacement"].clone()));
            }
            Value::Array(pair) if pair.len() == 2 && pair.iter().all(Value::is_string) => {
                out.push((pair[0].clone(), pair[1].clone()));
            }
            _ => {
                return Err(format!(
                    "_patch: an edit is [anchor, replacement] or {{\"anchor\": ..., \"replacement\": ...}}: {}",
                    py_repr(item)
                ))
            }
        }
    }
    Ok(out)
}

// One self-test case on the scratch file `f`: `text` written, `edits` applied, the file and the skipped count compared with `want` and
// `skips`; a case that fails names itself.
fn case(
    f: &Path,
    name: &str,
    text: &str,
    edits: &[(&str, &str)],
    want: (&str, usize),
) -> Result<(), String> {
    std::fs::write(f, text).map_err(|e| format!("{}: {e}", f.display()))?;
    let edits: Vec<Edit> = edits
        .iter()
        .map(|(a, r)| (Value::from(*a), Value::from(*r)))
        .collect();
    let mut report = Vec::new();
    let skipped = apply_edits(f, &edits, &mut report)?;
    let got = read_strict(f)?;
    if (got.as_str(), skipped) == want {
        Ok(())
    } else {
        Err(format!(
            "_patch selftest: {name}: {got:?} with {skipped} skipped ({report:?})"
        ))
    }
}

// A self-test case: its name, the file's text, the edits, and the text and skipped count it must come to.
type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], (&'a str, usize));

// The tool's own cases, on a scratch file in `dir`: a batch whose middle anchor is gone (the other two must still land), a
// wrapped anchor, a doubled one, a word-start match's continuation indent and an indent carried twice.
fn selftest(dir: &Path) -> Result<(), String> {
    let f = dir.join("x.md");
    let cases: [Case; 5] = [
        (
            "one stale anchor",
            "alpha one\nbeta two\ngamma three\n",
            &[
                ("alpha one", "ALPHA"),
                ("nowhere at all", "X"),
                ("gamma three", "GAMMA"),
            ],
            ("ALPHA\nbeta two\nGAMMA\n", 1),
        ),
        (
            "a wrapped anchor",
            "the sections and keys the new text\nwas written from stay put\n",
            &[("keys the new text was written from", "keys it came from")],
            ("the sections and keys it came from stay put\n", 0),
        ),
        (
            "a doubled anchor",
            "same line\nsame line\n",
            &[("same line", "different")],
            ("same line\nsame line\n", 1),
        ),
        (
            "a word-start match",
            "    - a point that needs more\n",
            &[("a point that needs more", "a point\nand another")],
            ("    - a point\n    and another\n", 0),
        ),
        (
            "an indent carried twice",
            "def x():\n    if a and b:\n        pass\n",
            &[("    if a and b:", "    if a and c:")],
            ("def x():\n    if a and c:\n        pass\n", 0),
        ),
    ];
    for (name, text, edits, want) in cases {
        case(&f, name, text, edits, want)?;
    }
    Ok(())
}

// `karo-gate patch <file>` with the edits on `stdin`, or `--selftest` in `scratch`.
#[must_use]
pub fn cli(args: &[String], stdin: &mut dyn std::io::Read, scratch: &Path) -> Reply {
    if args.iter().any(|a| a == "--selftest") {
        return match selftest(scratch) {
            Ok(()) => reply("_patch selftest ok\n".to_owned(), String::new(), 0),
            Err(why) => raised("patch", String::new(), "", &why),
        };
    }
    if args.len() != 1 {
        return reply(
            String::new(),
            "usage: karo-gate patch <file>   # on stdin, a JSON list of [anchor, replacement] pairs (or of {\"anchor\": ..., \"replacement\": ...} objects)\n".to_owned(),
            2,
        );
    }
    let mut input = String::new();
    let data = stdin
        .read_to_string(&mut input)
        .map_err(|_| "UnicodeDecodeError: stdin is not UTF-8".to_owned())
        .and_then(|_| {
            serde_json::from_str::<Value>(&input)
                .map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))
        });
    let edits = match data {
        Ok(d) => match read_edits(&d) {
            Ok(e) => e,
            Err(why) => return reply(String::new(), format!("{why}\n"), 1),
        },
        Err(why) => return raised("patch", String::new(), "", &why),
    };
    let mut report = Vec::new();
    match apply_edits(Path::new(&args[0]), &edits, &mut report) {
        Ok(skipped) => {
            let mut out = report.join("\n");
            let _ = writeln!(out);
            reply(out, String::new(), i32::from(skipped > 0))
        }
        Err(why) => raised("patch", String::new(), "", &why),
    }
}

#[cfg(test)]
mod tests;
