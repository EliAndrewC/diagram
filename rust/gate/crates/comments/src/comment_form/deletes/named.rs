// WHAT STILL NAMES A FILE THAT IS GONE: one search of the tree for all of them, by git, then each file found read once.
//
// `git grep` tries its patterns one after another on every line, so its time grows with their number: 200 paths took 21.6 s and the
// two folders they lay in 3.5 s (2026-12-25, S1809), and S1627's 8,033 paths about 10 minutes. So past [`PATTERNS`] it is asked for the
// folders, and the paths are looked up in what it found.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use super::super::only::{document, recorded};
use super::code;

// The most patterns one search is given, about 2 s of it by the figures above. A GUESS.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
const PATTERNS: usize = 16;

// The code of the file at `path` of the tree at `root`, its comments taken out; "" for a document, research data or a file that is no text.
fn code_of(root: &Path, path: &str) -> String {
    let md = Path::new(path).extension().is_some_and(|e| e == "md");
    if md || document(path) || recorded(path) {
        return String::new();
    }
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    code(path, &text).unwrap_or(text)
}

// The files that may hold the `mod` line of the Rust file at `path`, and that line.
fn module(path: &str) -> Option<([String; 4], String)> {
    let file = path.strip_suffix(".rs")?;
    let file = file.strip_suffix("/mod").unwrap_or(file);
    let (dir, name) = file.rsplit_once('/')?;
    let holders = [
        format!("{dir}.rs"),
        format!("{dir}/mod.rs"),
        format!("{dir}/lib.rs"),
        format!("{dir}/main.rs"),
    ];
    Some((holders, format!("mod {name};")))
}

// What to search for: the paths themselves, or where they are many the folders they lie in, as far up as makes them few. Each path
// opens with one of them.
pub(super) fn patterns<'a>(gone: &[&'a str]) -> BTreeSet<&'a str> {
    let mut out: BTreeSet<&str> = gone.iter().copied().collect();
    let up = |path: &'a str| {
        let bare = path.strip_suffix('/').unwrap_or(path);
        bare.rfind('/').map_or(path, |at| &path[..=at])
    };
    while out.len() > PATTERNS {
        let folders: BTreeSet<&str> = out.iter().map(|p| up(p)).collect();
        if folders == out {
            break;
        }
        out = folders;
    }
    out
}

// The files of the tree that hold one of `patterns`, in git's order.
fn holding(root: &Path, patterns: &BTreeSet<&str>) -> Result<Vec<String>, String> {
    let mut grep = Command::new("git");
    grep.arg("-C").arg(root);
    grep.args(["grep", "--untracked", "-lzF", "-I"]);
    for pattern in patterns {
        grep.args(["-e", pattern]);
    }
    let out = karo_gate_core::spawn::output(&mut grep).map_err(|e| format!("git grep: {e}"))?;
    // 1 is git's word for no match
    if !matches!(out.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git grep: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let said = String::from_utf8_lossy(&out.stdout);
    Ok(said.split_terminator('\0').map(str::to_owned).collect())
}

// The paths of `gone` that `text` holds, `lengths` the lengths they have: looked up where a pattern stands, never each sought in turn.
fn held<'a>(
    text: &str,
    patterns: &BTreeSet<&str>,
    gone: &HashSet<&'a str>,
    lengths: &BTreeSet<usize>,
) -> Vec<&'a str> {
    let mut out = Vec::new();
    for pattern in patterns {
        let mut rest = text;
        while let Some(at) = rest.find(pattern) {
            let here = &rest[at..];
            let paths = lengths.iter().filter_map(|n| gone.get(here.get(..*n)?));
            out.extend(paths.copied());
            rest = here.get(1..).unwrap_or_default();
        }
    }
    out
}

// Each file of `gone` that the tree's code still names, by its path from the root or by its module's `mod` line, and where.
pub(super) fn named(root: &Path, gone: &[&str]) -> Result<Vec<(String, String)>, String> {
    if gone.is_empty() {
        return Ok(Vec::new());
    }
    let patterns = patterns(gone);
    let paths: HashSet<&str> = gone.iter().copied().collect();
    let lengths: BTreeSet<usize> = gone.iter().map(|p| p.len()).collect();
    let mut first: HashMap<&str, String> = HashMap::new();
    for file in holding(root, &patterns)? {
        for path in held(&code_of(root, &file), &patterns, &paths, &lengths) {
            first.entry(path).or_insert_with(|| file.clone());
        }
    }
    let by = |path: &str| {
        first.get(path).cloned().or_else(|| {
            let (holders, line) = module(path)?;
            holders
                .into_iter()
                .find(|h| code_of(root, h).contains(&line))
        })
    };
    let still = |path: &&str| Some(((*path).to_owned(), by(path)?));
    Ok(gone.iter().filter_map(still).collect())
}
