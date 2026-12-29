// PROCESS: CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion
// THE CRATES A CHANGE CAN BREAK WITHOUT TOUCHING THEM: of those built on a changed crate, the ones whose text names a public item the
// change altered. A promotion (`--own`, a test's alone) tests them whole beside the changed crates, so that a caller which no longer
// compiles, or whose test fails, is met with the change that did it. Left to a later change that happens to touch the caller, the
// fault stands on `develop`, turns that change's promotion red and holds every other one while its cause is looked for.
//
// An altered item is a public `fn`, type, constant, static or trait of a changed crate, outside its test modules, which stood at the
// base and is gone or reads otherwise now, comments apart. A new one is none, since no unchanged crate can name it. It is named where a
// path's segment before it (`closing::closes`), or a word of the `use` that brings it in, is its crate, its module or its type. A method
// called on a value (`x.closes(`) is counted where its signature moved and the file names its type.
//
// Label: the algorithmically easier route - words read by lines, with nothing resolved. It misses a crate that meets the change only
// through a third crate's unchanged function, a method whose body alone moved, a re-export under another name and an exported macro.
// Those are met at validation, which runs every crate.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::record::repo::cat_blobs;
use karo_gate_rustc_base::blanked;

use super::super::cover::package_name;
use super::super::kept::{depended, fn_end, rel_dir};
use super::super::{re, rust_sources};

// A public item's opening line: its kind and its name.
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^\s*pub\s+(?:(?:const|unsafe|async)\s+)*(fn|struct|enum|union|trait|type|const|static)\s+(\w+)",
    )
});

// An `impl` block's opening, the type it is for.
static IMPL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^impl\b(?:<.*?>)?\s+(?:.*\sfor\s+)?(?:\w+::)*(\w+)"));

// A word, or the marks between words that say how it is named.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| re(r"\w+|::|[.;(]"));

// One public item: its signature (a type's or a constant's whole text) and its body.
#[derive(PartialEq, Eq)]
struct Item {
    head: String,
    body: String,
}

// Where an item stands: its name, and the type whose block holds it, where one does.
type At = (String, Option<String>);

// The public items of a source file.
fn items(text: &str) -> BTreeMap<At, Item> {
    let lines: Vec<&str> = text.lines().collect();
    let code: Vec<String> = blanked(text).lines().map(str::to_owned).collect();
    let mut found = BTreeMap::new();
    let (mut holder, mut i) = (None, 0);
    while i < code.len() {
        if let Some(caps) = IMPL.captures(&code[i]).ok().flatten() {
            holder = Some(caps[1].to_owned());
        } else if code[i].starts_with('}') {
            holder = None;
        }
        let Some(caps) = ITEM.captures(&code[i]).ok().flatten() else {
            i += 1;
            continue;
        };
        let end = fn_end(&code, i, caps[0].len());
        // a function's signature ends at the line its body opens on
        let split = (i..=end)
            .find(|j| &caps[1] == "fn" && code[*j].contains('{'))
            .unwrap_or(end);
        let said = |from: usize, to: usize| {
            lines[from..=to]
                .iter()
                .filter(|l| !l.trim_start().starts_with("//"))
                .flat_map(|l| l.split_whitespace())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let item = Item {
            head: said(i, split),
            body: said(split, end),
        };
        found.insert((caps[2].to_owned(), holder.clone()), item);
        i = end + 1;
    }
    found
}

// How an altered item is named from another crate.
struct Altered {
    // The words a path or a `use` names it through: its crate, its module, its type.
    by: BTreeSet<String>,
    // The type whose method it is, where its signature moved.
    method_of: Option<String>,
}

// The altered items of one crate, by name: one name can be several items'.
type Names = BTreeMap<String, Vec<Altered>>;

// The module a file is: its own name, its folder's for a `mod.rs`, none for a crate's root.
fn module_of(path: &str) -> Option<&str> {
    let within = path.split_once("/src/")?.1.strip_suffix(".rs")?;
    within
        .rsplit('/')
        .find(|s| !matches!(*s, "lib" | "main" | "mod"))
}

// Is `path` a source file whose items another crate can name: Rust under `src/`, and no test module's?
fn nameable(path: &str) -> bool {
    path.ends_with(".rs")
        && path
            .split_once("/src/")
            .is_some_and(|(_, w)| !w.split(['/', '.']).any(|s| s == "tests"))
}

// What `files` of the crate named `package` altered since `base`.
fn altered(root: &Path, base: &str, package: &str, files: &[&String]) -> Names {
    let objects: Vec<String> = files.iter().map(|p| format!("{base}:{p}")).collect();
    let mut names = Names::new();
    for (path, old) in files.iter().zip(cat_blobs(root, &objects)) {
        let new = items(&std::fs::read_to_string(root.join(path)).unwrap_or_default());
        for (at, was) in items(&old) {
            let now = new.get(&at);
            if now == Some(&was) {
                continue;
            }
            let (name, holder) = at;
            let by = [Some(package), module_of(path), holder.as_deref()];
            names.entry(name).or_default().push(Altered {
                by: by.into_iter().flatten().map(str::to_owned).collect(),
                method_of: holder.filter(|_| now.is_none_or(|n| n.head != was.head)),
            });
        }
    }
    names
}

// Does a source file name one of `names`?
fn says(text: &str, names: &Names) -> bool {
    let code = blanked(text);
    let tokens: Vec<&str> = TOKEN
        .find_iter(&code)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect();
    let mut used: Option<BTreeSet<&str>> = None;
    for (i, token) in tokens.iter().enumerate() {
        match *token {
            "use" => {
                let words = tokens[i..].iter().take_while(|t| **t != ";");
                used = Some(words.copied().collect());
            }
            ";" => used = None,
            _ => {}
        }
        let before = |n: usize| i.checked_sub(n).map_or("", |at| tokens[at]);
        let met = |item: &Altered| {
            let through = |word: &str| item.by.contains(word);
            (before(1) == "::" && through(before(2)))
                || used
                    .as_ref()
                    .is_some_and(|words| words.iter().any(|w| through(w)))
                || (before(1) == "."
                    && tokens.get(i + 1) == Some(&"(")
                    && item
                        .method_of
                        .as_deref()
                        .is_some_and(|t| tokens.contains(&t)))
        };
        if names.get(*token).is_some_and(|items| items.iter().any(met)) {
            return true;
        }
    }
    false
}

// The crates of `left`, none of them changed, that name an item altered by `files` since `base` in a crate of `all` they build on.
pub(super) fn of(
    root: &Path,
    base: &str,
    all: &[PathBuf],
    files: &BTreeSet<String>,
    left: &[PathBuf],
) -> BTreeSet<PathBuf> {
    let mut held: BTreeMap<&PathBuf, Vec<&String>> = BTreeMap::new();
    for path in files.iter().filter(|p| nameable(p)) {
        // a path is the crate's whose directory holds it most nearly
        let of = all
            .iter()
            .filter(|m| path.starts_with(&rel_dir(m, root)))
            .max_by_key(|m| rel_dir(m, root).len());
        if let Some(manifest) = of {
            held.entry(manifest).or_default().push(path);
        }
    }
    let altered: BTreeMap<&PathBuf, Names> = held
        .into_iter()
        .map(|(m, files)| {
            let package = package_name(m).unwrap_or_default().replace('-', "_");
            (m, altered(root, base, &package, &files))
        })
        .filter(|(_, names)| !names.is_empty())
        .collect();
    if altered.is_empty() {
        return BTreeSet::new();
    }
    left.iter()
        .filter(|m| {
            let on: Vec<&Names> = depended(root, m, all)
                .into_iter()
                .filter_map(|up| altered.get(up))
                .collect();
            let mut sources = Vec::new();
            if !on.is_empty() {
                rust_sources(&m.with_file_name("src"), &mut sources);
            }
            sources.iter().any(|file| {
                let text = std::fs::read_to_string(file).unwrap_or_default();
                on.iter().any(|names| says(&text, names))
            })
        })
        .cloned()
        .collect()
}
