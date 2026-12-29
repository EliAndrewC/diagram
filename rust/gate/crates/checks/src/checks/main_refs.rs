// PROCESS: WORK_COMPARED_WITH_DEVELOP.main_name_refused
// `karo-gate check tree-scans`' `main-refs`: a source of the gate, the guard or the scripts that names main to git and does not say
// why.
//
// Work is based on, compared with and checked against `develop`, or `staging`, where a hand-in goes. Main moves only when a validation
// lands `develop` on it, so a check that reads its change from main judges everyone's work since the last landing with its own, and one
// that asks main whether work is done is told no for as long as main stands still. The branch is asked of one helper,
// `karo_os::work_base`, or in a gate's check of `karo_gate_core::delta_base`, which knows a landing.
//
// Code may name main itself only under a mark that gives its reason, `// NAMES MAIN: <why>`: it validates, it lands on main, it reports on
// main itself, or it reads main beside the other branches. The mark stands above the statement or the item that names main, or in the
// comment that opens the file for all of it (`marks.rs`); in the one that opens a crate's `src/lib.rs`, it covers the crate. A mark under
// which nothing names main is refused too. Prose is not judged: a message that says `origin/main` asks git nothing.

use std::path::Path;

use super::marks::{marks, sign, Mark};

// The names main goes by, as git is asked for it.
// NAMES MAIN: the words this scan looks for
const NAMES: [&str; 2] = ["origin/main", "refs/heads/main"];

// Where the sources judged stand, the folders of the project's own tools beside them (`tools` of its names).
const JUDGED: [&str; 3] = ["rust/gate", "rust/guard", "scripts"];

// What a mark opens with.
const MARK: &str = "NAMES MAIN";

// Whether `path` is a source this judges: Rust, or a script by its suffix or by having none; no test and nothing a test alone builds.
fn judged(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    let test = |part: &str| {
        let part = part.trim_end_matches(".rs");
        ["tests", "testkit", "fixture", "fixtures", "case_tables"].contains(&part)
            || part.ends_with("_tests")
    };
    let kind = name.rsplit_once('.').map(|(_, k)| k);
    matches!(kind, None | Some("rs" | "sh" | "py")) && !path.split('/').any(test)
}

// Whether a line of code names main to git: in Rust as a word of its own string, since prose has spaces; in a script anywhere.
fn names_main(rust: bool, line: &str) -> bool {
    let code = line.trim_start();
    if !NAMES.iter().any(|n| code.contains(n)) || code.starts_with(sign(rust)) {
        return false;
    }
    !rust
        || code
            .split('"')
            .skip(1)
            .step_by(2)
            .any(|s| !s.contains(' ') && NAMES.iter().any(|n| s.contains(n)))
}

// The lines of `text` but a Rust file's own unit tests, which end it.
fn own(rust: bool, text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().collect();
    let tests = lines.windows(2).position(|w| {
        w[0].trim() == "#[cfg(test)]" && w[1].contains("mod ") && w[1].ends_with('{')
    });
    if rust {
        lines.truncate(tests.unwrap_or(lines.len()));
    }
    lines
}

// The numbers, from 0, of the `lines` that name main to git.
fn naming(rust: bool, lines: &[&str]) -> Vec<usize> {
    let numbered = lines.iter().enumerate();
    numbered
        .filter(|(_, l)| names_main(rust, l))
        .map(|(n, _)| n)
        .collect()
}

// The crate whose every file the mark `m` of `path` covers, by its directory: one in the comment that opens its `src/lib.rs`.
fn of_crate<'a>(path: &'a str, m: &Mark) -> Option<&'a str> {
    path.strip_suffix("src/lib.rs")
        .filter(|_| m.covers.contains(&(m.line - 1)))
}

// Each line under `root` that names main to git with no mark over it, and each mark with no reason or over nothing that names main; a root
// with no source to judge is told too, so that a scan that read nothing is not green.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let names = karo_project::Names::at(root);
    let places = [&JUDGED[..], &names.list("tools")].concat();
    let mut sources = karo_base::untracked::with_tracked(root, &places).unwrap_or_default();
    sources.retain(|p| judged(p));
    // PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
    if sources.is_empty() {
        return vec![format!("no source found under {}, so nothing was judged - run it at the root of a repository; if the sources moved, name where in JUDGED (rust/gate/crates/checks/src/checks/main_refs.rs)", places.join(", "))];
    }
    // each crate a mark covers whole, by its directory: where the mark stands, and whether a line of the crate names main
    let mut crates: Vec<(String, String, bool)> = Vec::new();
    let (mut bare, mut bad) = (Vec::new(), Vec::new());
    for path in &sources {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let rust = path.ends_with(".rs");
        let lines = own(rust, &text);
        let named = naming(rust, &lines);
        let mut said = Vec::new();
        for m in marks(rust, &lines, MARK) {
            let at = format!("{path}:{}", m.line);
            if m.says.is_empty() {
                bad.push(format!(
                    "{at}: its `{MARK}:` gives no reason - say after it why this code names main"
                ));
            }
            if let Some(dir) = of_crate(path, &m) {
                crates.push((dir.to_owned(), at, false));
                continue;
            }
            if !named.iter().any(|n| m.covers.contains(n)) {
                bad.push(format!("{at}: its `{MARK}:` stands over nothing that names main - delete it, or set it directly above the statement or item that does"));
            }
            said.push(m.covers);
        }
        let silent = named.iter().filter(|n| !said.iter().any(|c| c.contains(n)));
        bare.extend(silent.map(|n| (path, n + 1)));
    }
    for (path, n) in bare {
        if let Some(whole) = crates.iter_mut().find(|c| path.starts_with(&c.0)) {
            whole.2 = true;
            continue;
        }
        bad.push(format!("{path}:{n}: names main - work is compared with develop: ask karo_os::work_base (`of`, `merge_base`), in a gate's check karo_gate_core::delta_base (`of`, `range`), in a script scripts/gates/work-range.sh; code that lands on main or reports on it says so in a comment line directly above it, `{MARK}: <why>`"));
    }
    let idle = crates.into_iter().filter(|c| !c.2);
    bad.extend(idle.map(|(dir, at, _)| {
        format!("{at}: its `{MARK}:` covers {dir}, where nothing names main - delete it")
    }));
    bad
}

#[cfg(test)]
mod tests;
