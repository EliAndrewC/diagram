// A setting's file under `.settings/`: TOML, a table a setting, holding only what differs from the code's defaults (F503 FR-023). The one
// place that knows the files' names, from the tree's top, reads their text and writes an entry back.

use serde_json::{Map, Value};

// The switches and the tiers' knobs.
pub const SWITCHES: &str = ".settings/switches.toml";
// The hourly step-back's switch.
pub const STEP_BACK: &str = ".settings/step-back.toml";
// The builders' scheduling policy.
pub const POLICY: &str = ".settings/builder-policy.toml";
// What the tools ask of the project they work on, and by which of its commands.
pub const PROJECT: &str = ".settings/project.toml";

// The entries of `text`, a settings file's text. An empty one has none, each setting at its default.
//
// # Errors
// Why it does not parse.
pub fn entries(text: &str) -> Result<Map<String, Value>, String> {
    basic_toml::from_str(text).map_err(|e| e.to_string())
}

// The entries of a commit's `file`, `show` giving a path's text in it; None where it holds none, or one that does not parse.
pub fn committed(file: &str, show: impl Fn(&str) -> Option<String>) -> Option<Map<String, Value>> {
    entries(&show(file)?).ok()
}

// `key = value`, a line each. A value is a string; JSON's escapes are TOML's, but for the one control character JSON leaves bare.
fn lines(entry: &Map<String, Value>) -> String {
    let line =
        |(key, value): (&String, &Value)| format!("{key} = {value}\n").replace('\u{7f}', "\\u007f");
    entry.iter().map(line).collect()
}

// `text`, a settings file's, with the entry `name` made `entry`, or taken out where it is None. The rest of it, its
// comments among it, stands as it was: a table runs from its header to its last line that is neither blank nor a comment.
//
// # Errors
// Why `text` does not parse.
pub fn with(text: &str, name: &str, entry: Option<&Map<String, Value>>) -> Result<String, String> {
    entries(text)?;
    let table = entry.map_or_else(String::new, |e| format!("[{name}]\n{}", lines(e)));
    let old: Vec<&str> = text.split_inclusive('\n').collect();
    let header = format!("[{name}]");
    let Some(from) = old.iter().position(|l| l.trim() == header) else {
        let gap = if table.is_empty() || text.is_empty() {
            ""
        } else {
            "\n"
        };
        return Ok(format!("{}{gap}{table}", ended(text)));
    };
    let next = old[from + 1..].iter().position(|l| l.starts_with('['));
    let next = next.map_or(old.len(), |n| from + 1 + n);
    let holds = |l: &&str| !l.trim().is_empty() && !l.starts_with('#');
    let last = old[..next].iter().rposition(holds);
    let mut to = last.map_or(next, |n| n + 1);
    if table.is_empty() && old.get(to).is_some_and(|l| l.trim().is_empty()) {
        to += 1;
    }
    let (head, rest) = (old[..from].concat(), old[to..].concat());
    // the blank line set before the file's last table goes with it
    if table.is_empty() && rest.trim().is_empty() {
        return Ok(ended(head.trim_end()));
    }
    Ok(format!("{head}{table}{rest}"))
}

// `text` ended by a newline, where it holds anything.
fn ended(text: &str) -> String {
    let end = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{text}{end}")
}

// `text`, a file that is one entry alone, with that entry made `entry`, or emptied where it is None; the comments it opens with stay.
#[must_use]
pub fn alone(text: &str, entry: Option<&Map<String, Value>>) -> String {
    let entry = entry.cloned().unwrap_or_default();
    let head = text
        .split_inclusive('\n')
        .take_while(|l| l.starts_with('#') || l.trim().is_empty());
    format!("{}{}", ended(&head.collect::<String>()), lines(&entry))
}

#[cfg(test)]
mod tests;
