//! The landing's scripts, read (451 T269): every `scripts/<path>` the landing's recipes and the push's own scripts name, and (451
//! T290) what each of those names in its turn, to any depth - so a gate added to the push's `gates=(...)` array, a script called
//! by its caller's own directory (`"$(dirname "${BASH_SOURCE[0]}")/state-sync.sh"`) and a script a called script calls are each
//! read, where T269's reader saw none of the three.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{file_at, landing_recipes, LANDING_SCRIPTS};

/// The forms a shell script names its own directory by. The Makefile's recipes are read with no own directory: `$0` there is
/// the recipe's shell, no script's.
const OWN_DIR: [&str; 2] = ["$(dirname \"$0\")", "$(dirname \"${BASH_SOURCE[0]}\")"];

/// The extension of a landing script, and of a named script read in its turn: a shell script's (every script under `scripts/`
/// the landing runs is one since 449 T158 deleted the last Python). T269 counted any extension, but once the called scripts are
/// read in their turn that names data, not callees: `scripts/gates/l7r-gate.sh`'s `SOURCES=(... scripts/container/chromium.pin)`
/// read as two landing scripts (measured 2026-12-02, `make audits`' BACKFILL; a miss is cheaper than a false fire).
const SHELL: &str = "sh";

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A word that can stand in a path: a plain value, no variable, glob or option in it.
fn plain(word: &str) -> Option<&str> {
    let word = word.trim_matches(|c| c == '"' || c == '\'');
    (!word.is_empty()
        && !word.starts_with('-')
        && word.chars().all(|c| is_ident(c) || "-.".contains(c)))
    .then_some(word)
}

/// The values each loop variable of `text` takes: `for V in a "b"` binds its plain words, `for V in "${A[@]}"` every plain word
/// an array `A=(...)` or `A+=(...)` of the same text holds (the push's `gates=(entry-gate claims-gate)`, `gates+=(cohort-gate)`).
fn bindings(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let mut arrays: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in &lines {
        for (at, _) in line.match_indices("=(") {
            let before = line[..at].strip_suffix('+').unwrap_or(&line[..at]);
            let start = before
                .char_indices()
                .rev()
                .take_while(|(_, c)| is_ident(*c))
                .last()
                .map_or(before.len(), |(i, _)| i);
            let body = line[at + 2..].split(')').next().unwrap_or_default();
            arrays
                .entry(before[start..].to_owned())
                .or_default()
                .extend(body.split_whitespace().filter_map(plain).map(str::to_owned));
        }
    }
    let mut vars: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in &lines {
        for (at, _) in line.match_indices("for ") {
            if line[..at].ends_with(is_ident) {
                continue;
            }
            let Some((var, list)) = line[at + 4..].split_once(" in ") else {
                continue;
            };
            if var.is_empty() || !var.chars().all(is_ident) {
                continue;
            }
            let list = list.split(';').next().unwrap_or_default();
            let values = vars.entry(var.to_owned()).or_default();
            for word in list.split_whitespace() {
                let array = word
                    .trim_matches('"')
                    .strip_prefix("${")
                    .and_then(|w| w.strip_suffix("[@]}"));
                match array {
                    Some(name) => values.extend(arrays.get(name).into_iter().flatten().cloned()),
                    None => values.extend(plain(word).map(str::to_owned)),
                }
            }
        }
    }
    vars
}

/// `path` with its `.` and `..` parts resolved; the tree's root is `.`.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// `line` with each form of its script's own directory written as that directory, `dir` (`$(cd "<form>/.." && pwd)` resolved).
fn own_dir(line: &str, dir: &str) -> String {
    let mut line = line.to_owned();
    for form in OWN_DIR {
        let cd = format!("$(cd \"{form}");
        let mut from = 0;
        while let Some(at) = line[from..].find(&cd).map(|at| from + at) {
            let after = &line[at + cd.len()..];
            let Some((rel, rest)) = after
                .split_once("\" && pwd)")
                .filter(|(rel, _)| !rel.contains('"'))
            else {
                from = at + cd.len();
                continue;
            };
            let resolved = normalize(&format!("{dir}{rel}"));
            from = at + resolved.len();
            line = format!("{}{resolved}{rest}", &line[..at]);
        }
        line = line.replace(form, dir);
    }
    line
}

/// The paths `rest` (text opening `scripts/`) names: its path's characters, and where a bound variable (`$g`, `${g}`) follows
/// them, the path read once with each of its values; an unbound one ends the path there.
fn expand(rest: &str, vars: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || "_./-".contains(c)))
        .unwrap_or(rest.len());
    let (head, tail) = rest.split_at(end);
    let Some(after) = tail.strip_prefix('$') else {
        return vec![head.to_owned()];
    };
    let (name, after) = match after.strip_prefix('{') {
        Some(braced) => braced.split_once('}').unwrap_or((braced, "")),
        None => after.split_at(after.find(|c| !is_ident(c)).unwrap_or(after.len())),
    };
    match vars.get(name).filter(|v| !v.is_empty()) {
        Some(values) => values
            .iter()
            .flat_map(|v| expand(&format!("{v}{after}"), vars))
            .map(|p| format!("{head}{p}"))
            .collect(),
        None => vec![head.to_owned()],
    }
}

/// The scripts `text` names: each `scripts/<path>` that ends in a file's extension, a `#` line's not read (a glob, a directory
/// and a path with an unbound variable in it, `scripts/x/$1.sh`, name no one script); a loop variable's values read into its path
/// and, in a script at `own` (its directory), that directory's forms read as it.
fn script_names(text: &str, own: Option<&str>) -> BTreeSet<String> {
    let vars = bindings(text);
    let mut out = BTreeSet::new();
    for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
        let line = own.map_or_else(|| line.to_owned(), |dir| own_dir(line, dir));
        for (at, _) in line.match_indices("scripts/") {
            for path in expand(&line[at..], &vars) {
                let path = path.trim_end_matches('.');
                if !path.ends_with('/') && Path::new(path).extension().is_some() {
                    out.insert(path.to_owned());
                }
            }
        }
    }
    out
}

/// The scripts the landing's recipes and the push's scripts name at `rev` (None: the working tree), and what each named shell
/// script names in its turn, each file read once.
pub(super) fn landing_scripts(root: &Path, rev: Option<&str>) -> BTreeSet<String> {
    let mut out = script_names(&landing_recipes(&file_at(root, rev, "Makefile")), None);
    let mut todo: Vec<String> = LANDING_SCRIPTS.iter().map(|s| (*s).to_owned()).collect();
    todo.extend(out.iter().cloned());
    let mut read = BTreeSet::new();
    while let Some(path) = todo.pop() {
        if !is_shell(&path) || !read.insert(path.clone()) {
            continue;
        }
        let dir = Path::new(&path)
            .parent()
            .and_then(Path::to_str)
            .unwrap_or_default();
        let named = script_names(&file_at(root, rev, &path), Some(dir));
        todo.extend(named.iter().cloned());
        out.extend(named);
    }
    out.retain(|p| is_shell(p));
    out
}

fn is_shell(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == SHELL)
}

#[cfg(test)]
mod tests {
    use super::{bindings, own_dir};

    /// A `for` that is part of a longer word, one with no ` in `, and one whose variable is no identifier bind nothing.
    #[test]
    fn only_a_loop_of_a_plain_variable_binds() {
        let vars = bindings("xfor a in b\nfor done\nfor $x in c\nfor g in d e; do\n");
        assert_eq!(vars.len(), 1, "{vars:?}");
        assert_eq!(
            vars["g"].iter().map(String::as_str).collect::<Vec<_>>(),
            ["d", "e"]
        );
    }

    /// A `$(cd "<own dir>` with no closing `" && pwd)` is not resolved, only its own-directory form replaced.
    #[test]
    fn an_unclosed_cd_is_left_as_written() {
        assert_eq!(
            own_dir("x=$(cd \"$(dirname \"$0\")/.. ; ls", "scripts/a"),
            "x=$(cd \"scripts/a/.. ; ls"
        );
    }
}
