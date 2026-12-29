// The reply a check returned, as `make apply-edits` and `record-checked --reply` read it: a saved reply, or a transcript's last assistant
// reply.

use std::path::Path;

use serde_json::Value;

use crate::record::repo::Fail;

// A reply with its markup restored where it was escaped, as a report saved inside a task notification has it: only where its EDIT markers
// are escaped too, since a reply may hold an escaped character of its own.
#[must_use]
pub fn unescaped(text: &str) -> String {
    if text.contains("&lt;&lt;&lt;") && !text.contains("\n<<<") {
        karo_os::html_text::unescape(text)
    } else {
        text.to_owned()
    }
}

// The reply's text: the file itself, or the last assistant reply in a transcript (`.jsonl` or `.output`), its text blocks joined.
//
// # Errors
// A file that cannot be read, or a transcript line that is JSON of the wrong shape (a record, message or block of the wrong kind).
pub fn reply_text(path: &Path) -> Result<String, Fail> {
    let raw =
        std::fs::read(path).map_err(|e| format!("FileNotFoundError: {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&raw)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let suffix = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let suffix = suffix
        .rfind('.')
        .filter(|&i| i > 0)
        .map_or("", |i| &suffix[i..]);
    if suffix != ".jsonl" && suffix != ".output" {
        return Ok(unescaped(&text));
    }
    let bad = |what: &str| format!("AttributeError: {what}");
    let mut last = String::new();
    for line in karo_text::py_text::py_lines(&text) {
        let Ok(rec) = karo_text::pyjson::loads(line) else {
            continue;
        };
        let Value::Object(rec) = rec else {
            return Err(bad("a transcript line is not an object"));
        };
        if rec.get("type").and_then(Value::as_str) != Some("assistant") {
            continue;
        }
        let msg = match rec.get("message").filter(|m| karo_text::pyjson::truthy(m)) {
            None => serde_json::Map::new(),
            Some(Value::Object(m)) => m.clone(),
            Some(_) => return Err(bad("a message is not an object")),
        };
        let Some(Value::Array(content)) = msg.get("content") else {
            continue;
        };
        let mut said = String::new();
        for c in content {
            let Value::Object(c) = c else {
                return Err(bad("a content block is not an object"));
            };
            if c.get("type").and_then(Value::as_str) == Some("text") {
                match c.get("text") {
                    None => {}
                    Some(Value::String(t)) => said.push_str(t),
                    Some(_) => {
                        return Err("TypeError: a text block's text is not a string".to_owned())
                    }
                }
            }
        }
        if !said.is_empty() {
            last = said;
        }
    }
    Ok(last)
}

// [`reply_text`] of `path`, relative to the working directory.
//
// # Errors
// As [`reply_text`].
pub fn reply_of(_root: &Path, path: &str) -> Result<String, Fail> {
    reply_text(Path::new(path))
}

#[cfg(test)]
mod tests;
