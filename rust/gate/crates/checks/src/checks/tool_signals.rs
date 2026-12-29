// No tool without its record. `make tool-yield` reads what each tool leaves behind, to show how often it is used and how often it makes
// a difference. A tool that leaves nothing would sit in its table as a blank row forever, so it is refused before it lands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::measure::tool_inventory::{check_paths, hook_guards, registry};
use karo_project::listed;

use super::Outcome;

// The name its runs are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-tool-signals";
// What a file that records its runs names: the guard log, the usage log by name (a Rust caller's `USAGE_LOG_TOOL`) or by its command
// (`karo-gate log usage`), or a stated record.
const RECORDS: [&str; 4] = ["guard_log", "usage_log", "log usage", "# TOOL_RECORD:"];
fn compiled(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A call that names the usage log itself, so it counts in whatever file it stands: no list of words says which files are worth reading,
// since a file that list passes over reads as one that records nothing.
static CALLS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    [
        compiled(r#"usage_log\.record\([^\n]*?,\s*"([\w-]+)""#),
        // a bare `--tool <name>` counts only on a usage-log line: the Makefile's callgrind help names valgrind's own flag, which records
        // nothing
        compiled(r#"(?:log usage|usage_log)[^\n]*?--tool[ =]"?([\w-]+)"#),
        compiled(r#"USAGE_LOG_TOOL: &str = "([\w-]+)""#),
    ]
});
// A call that another program's could be mistaken for: it counts only in a file that names the usage log.
static CALLS_BESIDE_THE_LOG: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        compiled(r#"\bexited\(\s*"([\w-]+)""#),
        compiled(r#""--tool",\s*"([\w-]+)""#),
    ]
});

fn read(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

// The hooks and checks that leave no record, each with its fix. They are listed by the inventory that `make tool-yield` reads too
// (`karo_gate_core::measure::tool_inventory`), so a settings file, Makefile or gate script it cannot read fails this check. With them, how
// many files were judged.
fn unrecorded(root: &Path) -> Result<(Vec<String>, usize), String> {
    let mut paths = check_paths(root)?;
    paths.extend(
        hook_guards(root)?
            .iter()
            .map(|n| root.join(format!("scripts/hooks/{n}-hooks.sh"))),
    );
    paths.retain(|p| p.is_file());
    let silent = paths
        .iter()
        .filter(|p| !RECORDS.iter().any(|m| read(p).contains(m)))
        .map(|p| {
            let rel = p.strip_prefix(root).unwrap_or(p).display();
            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
            format!("{rel}: records none of its runs. Record its exit with `karo-gate.sh log usage --tool {stem} --kind check --outcome <passed|refused>` (a check), call `guard_log` (a hook), or add `# TOOL_RECORD: <where its runs are seen>` near its top, and register a usage-log name in rust/gate/crates/checks/tool-registry.json")
        })
        .collect();
    Ok((silent, paths.len()))
}

// Every tool name a usage-log call names, with the first file that names it, and the name each check that the project lists as its own is
// recorded under, with the list.
fn called(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut files = Vec::new();
    walk(&root.join("scripts"), &mut files);
    files.retain(|p| {
        p.extension().is_some_and(|x| x == "py" || x == "sh")
            && !p.components().any(|c| c.as_os_str() == "__pycache__")
    });
    // all of `rust/` but the compiler's output: a list of its directories would pass over the next one added
    let mut rust = Vec::new();
    for entry in std::fs::read_dir(root.join("rust"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name() != "target")
    {
        walk(&entry.path(), &mut rust);
    }
    // a test module records nothing, though its fixtures and the logs it quotes name tools by the same `--tool` words; it is a `tests.rs`
    // or a file of a `tests/` directory
    files.extend(rust.into_iter().filter(|p| {
        let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy();
        rel.ends_with(".rs") && !rel.ends_with("tests.rs") && !rel.contains("/tests/")
    }));
    files.extend(
        karo_text::makefile::files(root)
            .iter()
            .map(|p| root.join(p)),
    );
    files.sort();
    let mut out = BTreeMap::new();
    for path in &files {
        let text = read(path);
        let beside: &[Regex] = if RECORDS[1..3].iter().any(|m| text.contains(m)) {
            &*CALLS_BESIDE_THE_LOG
        } else {
            &[]
        };
        for name in CALLS.iter().chain(beside).flat_map(|c| {
            c.captures_iter(&text)
                .map_while(Result::ok)
                .map(|m| m[1].to_owned())
                .collect::<Vec<_>>()
        }) {
            out.entry(name).or_insert_with(|| {
                path.strip_prefix(root)
                    .unwrap_or(path)
                    .display()
                    .to_string()
            });
        }
    }
    for own in listed::read(root, listed::CHECKS)? {
        out.entry(super::own_program::recorded_as(&own.name))
            .or_insert_with(|| listed::file(listed::CHECKS));
    }
    Ok(out)
}

// The names recorded and the names registered that are not the same, and how many recorded names were read.
fn mismatched(root: &Path) -> Result<(Vec<String>, usize), String> {
    let registry = registry(root)?;
    let calls = called(root)?;
    let lacks = calls.iter().filter(|(name, _)| !registry.contains_key(*name)).map(|(name, at)| format!("{at}: records `{name}`, which rust/gate/crates/checks/tool-registry.json lacks - add it with its kind and what it does"));
    let mut names: Vec<&String> = registry
        .keys()
        .filter(|n| !calls.contains_key(*n))
        .collect();
    names.sort();
    let extra = names.into_iter().map(|n| format!("rust/gate/crates/checks/tool-registry.json: `{n}` is registered but no code records it - remove the entry, or record its runs"));
    Ok((lacks.chain(extra).collect(), calls.len()))
}

// What is wrong under `root`, or where nothing is, how much was judged. A run that judged no file or read no recorded name is a finding: it
// has shown nothing.
// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
fn judged(root: &Path) -> Result<Result<String, Vec<String>>, String> {
    let (mut found, tools) = unrecorded(root)?;
    let (unlike, names) = mismatched(root)?;
    found.extend(unlike);
    if tools == 0 || names == 0 {
        found.push(format!("judged {tools} tool file(s) and {names} recorded name(s) under {}: a check of nothing shows nothing. Is that the repository's root?", root.display()));
    }
    Ok(if found.is_empty() {
        Ok(format!("check-tool-signals: {tools} tool file(s) each record their runs, and the {names} name(s) recorded are the registry's\n"))
    } else {
        Err(found)
    })
}

// `karo-gate check tool-signals [--root <repo>]`.
pub(super) fn cli(args: &[String], here: &Path) -> Outcome {
    let root = args
        .windows(2)
        .find(|w| w[0] == "--root")
        .map_or(here, |w| Path::new(&w[1]));
    match judged(root) {
        Err(why) => Outcome::refuse(format!("check-tool-signals: {why}\n")),
        Ok(Ok(said)) => Outcome::out(said),
        Ok(Err(found)) => Outcome::refuse(
            found
                .iter()
                .flat_map(|f| ["check-tool-signals: ", f.as_str(), "\n"])
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests;
