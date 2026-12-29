// Where a line of the factory's code takes it that there is one project alone (F532 FR-021): it writes out a path of this repository, its git
// directory, one of its branches, or a task's id with no project, or it reads such an id by a pattern. How to write an id with its project is not
// settled yet, so every id counts as bare. The folder comes from `words.json`, the branches
// from `branches.json`, those under `in full` having a bare name that says other things too. A tree without that file is told no branch.
//
// PROCESS: MAP_DECISIONS_MARKED_APART.one_project_counted
// Told by its form alone. What only runs into the trouble is not seen: a function handed an id, a branch asked for in parts, a folder outside the
// repository that two projects would share. A word that is a branch's name counts as a whole string, but not as a field's name.

use fancy_regex::Regex;
use karo_text::regex::build;
use serde_json::Value;

use super::paths;
use super::words::Words;

pub const FILE: &str = "branches.json";
pub const SORTS: &[&str] = &["path", "git directory", "branch", "task id", "id pattern"];

const ID: &str = r"(?<!\w)(?:F?\d{3,4}[ .-])?[TS](?:\d{1,4})[a-z]?(?!\w|:\d)";
// `T` and digits as a pattern writes them, or a test of an id's first letter; the `T` of a time follows a digit's pattern
const PATTERN: &str = r#"(?:\\b|(?<![\w\])}]))(?:\[(?:TS|ST)\]|[TS])[)(]*(?:\\+d|\[0-9)|(?:starts_with|strip_prefix)\(['"][TS]['"]\)"#;

pub struct Single {
    ids: Vec<Told>,
    branches: Vec<Told>,
    // every branch of the list: a line without one is asked no more of them
    names: Vec<String>,
}

// A sort, and the pattern that tells it.
type Told = (&'static str, Regex);

impl Single {
    // The reader of lines, by the list of branches `list`.
    //
    // # Errors
    // The list is no JSON, or a branch of it makes no pattern.
    pub fn of(list: &str) -> Result<Self, String> {
        let list: Value = serde_json::from_str(list).map_err(|e| e.to_string())?;
        let named = |under: &str| {
            let names = list[under].as_array().into_iter().flatten();
            let names = names.filter_map(Value::as_str).map(str::to_owned);
            names.collect::<Vec<_>>()
        };
        let bare = named("branches");
        let names = [bare.clone(), named("in full")].concat();
        let (any, all) = (either(&bare), either(&names));
        let told = |sort, pattern: &str| {
            let built = build(pattern).map_err(|e| e.to_string());
            built.map(|pattern| (sort, pattern))
        };
        let mut branches = Vec::new();
        if !names.is_empty() {
            // a ref, or the word after the remote's in a command's list of words
            let full = format!(
                r#"(?:\b(?:refs/(?:heads|remotes/[\w*]+)|origin)/|(?<=["'])origin["'], ["'])(?:{all})"#
            );
            branches.push(told("branch", &full)?);
        }
        if !bare.is_empty() {
            // the whole of a string, or the end of a range of commits or the start of a path in it; no key of a table
            let alone = format!(
                r#"(?<=["'])(?<!\w\[["'])(?:HEAD\.\.\.?|\^)?(?:{any})(?:(?:\.\.|[:^~])[^\s"']*)?(?=["'])(?!["']\s*:)"#
            );
            branches.push(told("branch", &alone)?);
        }
        Ok(Self {
            ids: vec![told("task id", ID)?, told("id pattern", PATTERN)?],
            branches,
            names,
        })
    }

    // Each such place of `line`: where it begins, and its sort with what is written there.
    #[must_use]
    pub fn found(&self, line: &str, words: &Words) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (from, to) in paths::tokens(line) {
            // `${X:-/bakery}` in a shell
            let name = line[from..to].trim_start_matches('-');
            if words.from_root(name) {
                let git = name.split('/').any(|part| part == ".git");
                let sort = if git { "git directory" } else { "path" };
                out.push((from, format!("{sort} {name}")));
            }
        }
        // these patterns are slow, and few lines hold what they look for
        let near = |w: &[u8]| {
            b"TS".contains(&w[0]) && (w[1].is_ascii_digit() || b"\\[]()'\"".contains(&w[1]))
        };
        let ids = line.as_bytes().windows(2).any(near);
        let named = self.names.iter().any(|n| line.contains(n.as_str()));
        let ids = self.ids.iter().filter(|_| ids);
        for (sort, pattern) in ids.chain(self.branches.iter().filter(|_| named)) {
            let all = pattern.find_iter(line).map_while(Result::ok);
            out.extend(all.map(|m| (m.start(), format!("{sort} {}", m.as_str()))));
        }
        out
    }
}

// A pattern of `branches`; one that ends in `/` begins the names of many.
fn either(branches: &[String]) -> String {
    let one = |b: &String| {
        let rest = if b.ends_with('/') {
            r"[^\s\x22']*"
        } else {
            r"(?![\w-])"
        };
        format!("{b}{rest}")
    };
    branches.iter().map(one).collect::<Vec<_>>().join("|")
}

#[cfg(test)]
mod tests;
