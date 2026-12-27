// A setting's file under `.settings/`: TOML, a table a setting, holding only what differs from the code's defaults (F503 FR-023). The one
// place that knows the files' names, reads their text and writes an entry back.
//
// Until no tree stands on a base from before the files became TOML, a tree that holds the old file and not the new one is read, and
// written, in the old form, so a value set there is never taken for a default. Which form a text is in is told by its file's name.

use std::path::Path;

use serde_json::{Map, Value};

use crate::settings_dir;

// A settings file, from the tree's top: its name, and the one it had before it was TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File {
    pub toml: &'static str,
    pub before: &'static str,
}

// The switches and the tiers' knobs.
pub const SWITCHES: File = File {
    toml: ".settings/switches.toml",
    before: "docs/settings/switches.json",
};
// The hourly step-back's switch.
pub const STEP_BACK: File = File {
    toml: ".settings/step-back.toml",
    before: "docs/settings/step-back.json",
};
// The builders' scheduling policy.
pub const POLICY: File = File {
    toml: ".settings/builder-policy.toml",
    before: "docs/settings/builder-policy.txt",
};

impl File {
    // The file that `root` holds: the new one, unless only the old stands.
    #[must_use]
    pub fn at(self, root: &Path) -> &'static str {
        if !root.join(self.toml).exists() && root.join(self.before).exists() {
            self.before
        } else {
            self.toml
        }
    }

    // The entries of a commit's file, `show` giving a path's text in it; None where it holds none, or one that does not parse.
    pub fn committed(self, show: impl Fn(&str) -> Option<String>) -> Option<Map<String, Value>> {
        match show(self.toml) {
            Some(text) => entries(self.toml, &text).ok(),
            None => entries(self.before, &settings_dir::either(self.before, show)?).ok(),
        }
    }

    // Every name the file has had, for a search of the history.
    #[must_use]
    pub fn names(self) -> [String; 3] {
        let moved = settings_dir::other(self.before).unwrap_or_default();
        [self.toml.to_owned(), self.before.to_owned(), moved]
    }
}

fn is_toml(file: &str) -> bool {
    file.ends_with(".toml")
}

// The entries of `text`, the text of the settings file `file`. An empty TOML file has none, each setting at its default.
//
// # Errors
// Why it does not parse.
pub fn entries(file: &str, text: &str) -> Result<Map<String, Value>, String> {
    if is_toml(file) {
        return basic_toml::from_str(text).map_err(|e| e.to_string());
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(all)) => Ok(all),
        Ok(_) => Err("top level is not an object".to_owned()),
        Err(e) => Err(e.to_string()),
    }
}

// `key = value`, a line each. A value is a string; JSON's escapes are TOML's, but for the one control character JSON leaves bare.
fn lines(entry: &Map<String, Value>) -> String {
    let line =
        |(key, value): (&String, &Value)| format!("{key} = {value}\n").replace('\u{7f}', "\\u007f");
    entry.iter().map(line).collect()
}

// `text`, the settings file `file`, with the entry `name` made `entry`, or taken out where it is None. The rest of a TOML file, its
// comments among it, stands as it was: a table runs from its header to its last line that is neither blank nor a comment.
//
// # Errors
// Why `text` does not parse.
pub fn with(
    file: &str,
    text: &str,
    name: &str,
    entry: Option<&Map<String, Value>>,
) -> Result<String, String> {
    let mut all = entries(file, text)?;
    if !is_toml(file) {
        match entry {
            Some(entry) => all.insert(name.to_owned(), Value::Object(entry.clone())),
            None => all.shift_remove(name),
        };
        return Ok(format!("{:#}\n", Value::Object(all)));
    }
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
    Ok(format!(
        "{}{table}{}",
        old[..from].concat(),
        old[to..].concat()
    ))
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
pub fn alone(file: &str, text: &str, entry: Option<&Map<String, Value>>) -> String {
    let entry = entry.cloned().unwrap_or_default();
    if !is_toml(file) {
        return format!("{:#}\n", Value::Object(entry));
    }
    let head = text
        .split_inclusive('\n')
        .take_while(|l| l.starts_with('#') || l.trim().is_empty());
    format!("{}{}", ended(&head.collect::<String>()), lines(&entry))
}

#[cfg(test)]
mod tests;
