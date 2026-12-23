// What each workspace crate's manifest asks for, read for the dead builds' rule (`dead.rs`, its (d)): the crates its `[dependencies]`
// name as cargo writes them in a build's fingerprint, and when any of the tree's manifests was last written.
//
// It is read by line, since the guard takes in no TOML crate: sections, keys and values whole, a value over several lines joined. A
// manifest with a form this does not read (a `"""` string, a bracket left open) asks for nothing, so none of its crate's builds is
// judged by it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::super::children;
use super::crate_name;

// A line `key = value` of a manifest and the section it stands in.
struct Entry {
    section: String,
    key: String,
    value: String,
}

// A dependency as its manifest gives it.
#[derive(Default)]
struct Dependency {
    package: Option<String>,
    optional: bool,
}

// `line` without its comment, and how many brackets it leaves open; a quoted string's characters are neither.
fn bare(line: &str) -> (&str, i32) {
    let (mut quote, mut escaped, mut open) = (None, false, 0);
    for (at, ch) in line.char_indices() {
        match quote {
            Some(_) if escaped => escaped = false,
            Some('"') if ch == '\\' => escaped = true,
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '[' | '{' => open += 1,
                ']' | '}' => open -= 1,
                '#' => return (line[..at].trim(), open),
                _ => {}
            },
        }
    }
    (line.trim(), open)
}

// A manifest's entries; None for a form not read.
fn entries(text: &str) -> Option<Vec<Entry>> {
    let mut out: Vec<Entry> = Vec::new();
    let (mut section, mut open) = (String::new(), 0);
    for line in text.lines() {
        let (line, opened) = bare(line);
        if line.contains("\"\"\"") || line.contains("'''") {
            return None;
        }
        if open > 0 {
            if let Some(last) = out.last_mut() {
                last.value.push(' ');
                last.value.push_str(line);
            }
            open += opened;
        } else if line.starts_with('[') {
            section = line.replace(['[', ']', '"', '\''], "");
        } else if let Some((key, value)) = line.split_once('=') {
            open = opened;
            out.push(Entry {
                section: section.trim().to_owned(),
                key: key.replace(['"', '\''], "").trim().to_owned(),
                value: value.trim().to_owned(),
            });
        }
    }
    (open == 0).then_some(out)
}

fn unquoted(value: &str) -> String {
    value.trim().trim_matches(['"', '\'']).to_owned()
}

impl Dependency {
    fn set(&mut self, field: &str, value: &str) {
        match field.trim() {
            "optional" => self.optional = value.trim() == "true",
            "package" => self.package = Some(unquoted(value)),
            _ => {}
        }
    }
}

// The `[dependencies]` of a manifest by their keys, in the three ways it writes one: `x = { .. }`, `x.optional = ..` and a section
// `[dependencies.x]`. A target's own (`[target.<cfg>.dependencies]`) are another section, left out: this machine may not build them.
fn dependencies(entries: &[Entry]) -> BTreeMap<String, Dependency> {
    let mut out: BTreeMap<String, Dependency> = BTreeMap::new();
    for e in entries {
        if let Some(name) = e.section.strip_prefix("dependencies.") {
            out.entry(name.to_owned())
                .or_default()
                .set(&e.key, &e.value);
        } else if e.section == "dependencies" {
            let (name, field) = e.key.split_once('.').unwrap_or((&e.key, ""));
            let one = out.entry(name.trim().to_owned()).or_default();
            one.set(field, &e.value);
            let table = e.value.trim_start_matches('{').trim_end_matches('}');
            for (field, value) in table.split(',').filter_map(|f| f.split_once('=')) {
                one.set(field, value);
            }
        }
    }
    out
}

// The manifests of the workspace at `rust`: its own and each member's, a member `<dir>/*` every directory there.
fn files(rust: &Path) -> Vec<PathBuf> {
    let own = rust.join("Cargo.toml");
    let read = entries(&std::fs::read_to_string(&own).unwrap_or_default()).unwrap_or_default();
    let members = read
        .iter()
        .filter(|e| e.section == "workspace" && e.key == "members")
        .flat_map(|e| e.value.split('"').skip(1).step_by(2));
    let mut out = vec![own.clone()];
    for member in members {
        match member.strip_suffix("/*") {
            Some(dir) => out.extend(
                children(&rust.join(dir))
                    .into_iter()
                    .map(|(at, _, _)| at.join("Cargo.toml")),
            ),
            None => out.push(rust.join(member).join("Cargo.toml")),
        }
    }
    out
}

// When the tree's Cargo.lock or a manifest of it was last written, in nanoseconds, and how many of them stand: a stamp that moves
// with a dependency added or gone; empty where there is no Cargo.lock.
pub(super) fn written(lock: &Path) -> String {
    let at = |p: &Path| {
        let time = std::fs::metadata(p).and_then(|m| m.modified()).ok()?;
        time.duration_since(UNIX_EPOCH).ok().map(|d| d.as_nanos())
    };
    let Some(own) = at(lock) else {
        return String::new();
    };
    let rust = lock.parent().unwrap_or(lock);
    let times: Vec<u128> = files(rust).iter().filter_map(|f| at(f)).collect();
    let newest = times.iter().copied().fold(own, u128::max);
    format!("{newest} {}", times.len())
}

// Each member package and the crate names every build of it is given: its `[dependencies]`, the optional ones left out. A name is the
// key, or, where the key is a member's own package, that member's library's name.
pub(super) fn asked(rust: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let (mut libraries, mut found) = (BTreeMap::new(), Vec::new());
    for file in files(rust) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let Some(read) = entries(&text) else {
            continue;
        };
        let named = |section: &str| {
            read.iter()
                .find(|e| e.section == section && e.key == "name")
                .map(|e| unquoted(&e.value))
        };
        let Some(package) = named("package") else {
            continue;
        };
        let library = named("lib").unwrap_or_else(|| crate_name(&package));
        libraries.insert(package.clone(), library);
        found.push((package, dependencies(&read)));
    }
    let name = |(key, d): (String, Dependency)| {
        let library = libraries.get(&key).filter(|_| d.package.is_none());
        (!d.optional).then(|| library.cloned().unwrap_or_else(|| crate_name(&key)))
    };
    found
        .into_iter()
        .map(|(package, deps)| (package, deps.into_iter().filter_map(name).collect()))
        .collect()
}

#[cfg(test)]
mod tests;
