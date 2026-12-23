// Which retained check a change starts (`ask:449-T065-scope`, from `checks.rs`, split out by T92 so the cohort asks it without the
// checks): a check gated on its delta never starts on a change that holds none of what it reads ([`needs`]).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use l7r_base::py_text::strip;
use l7r_records::features::splitlines;

pub use l7r_gate_core::checks::*;

// PROCESS: GUESS
// The GM's bar (484 request.md, "The size bar": "Something like 20 KB?"), read as 20,000 bytes as the research record's page bar is.
// `check md-size`'s bar, which the decision quiz splits its parts within (moved here from `md_size.rs` by 499 T91, so both crates read it).
pub const MD_SIZE_CAP: usize = 20_000;

// What a check answered (moved here from `l7r_gate_checks`'s `checks.rs` by 499 T91: the text checks and the process checks both answer one).
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Outcome {
    // A self-test's verdict.
    #[must_use]
    pub fn selftest(passed: bool, ok: &str, failed: String) -> Self {
        if passed {
            Self::out(ok.to_owned())
        } else {
            Self::refuse(failed)
        }
    }

    #[must_use]
    pub fn out(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }

    #[must_use]
    pub fn usage(stderr: &str) -> Self {
        Self {
            stdout: String::new(),
            stderr: stderr.to_owned(),
            code: 2,
        }
    }

    #[must_use]
    pub fn refuse(stderr: String) -> Self {
        Self {
            stdout: String::new(),
            stderr,
            code: 1,
        }
    }
}

// `git <args>`'s NUL-separated output, or None where git cannot answer (not a repository).
#[must_use]
pub fn git_z(root: &Path, args: &[&str]) -> Option<Vec<String>> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&done.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

// The commit [`delta_files`] reads the delta from.
#[must_use]
pub fn delta_base(root: &Path) -> String {
    let merge = || git_z(root, &["merge-base", "HEAD", "origin/main"]).map(|v| v.concat());
    l7r_gate_core::delta_base::named(root)
        .or_else(merge)
        .map_or_else(|| "HEAD".to_owned(), |b| b.trim().to_owned())
}

// The files the tree's delta names: changed against the base its landing is judged from (a hand-in's named base, else the merge
// base with origin/main, else HEAD), and those not yet tracked (`check file-scale`'s, which the process idents' review reads too).
#[must_use]
pub fn delta_files(root: &Path) -> Vec<String> {
    let base = delta_base(root);
    let mut files = git_z(root, &["diff", "-z", "--name-only", &base]).unwrap_or_default();
    files.extend(
        git_z(root, &["ls-files", "-z", "--others", "--exclude-standard"]).unwrap_or_default(),
    );
    files
}

// An agent file's frontmatter `key: value` lines, split at the first colon, a later key overriding an earlier; None for a file with
// none (the documents checks' agent tiers and the decision quiz's agent types read it).
#[must_use]
pub fn frontmatter(text: &str) -> Option<BTreeMap<String, String>> {
    let caps = l7r_base::regex::build(r"(?s)\A---\n(.*?)\n---")
        .ok()?
        .captures(text)
        .ok()??;
    Some(
        splitlines(&caps[1])
            .into_iter()
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (strip(k).to_owned(), strip(v).to_owned()))
            .collect(),
    )
}

// Does `check`, one of the four named here, read this path? `partial-citations` (T80) and `entry-headings` (T149) are Rust; the other
// two, `duplicate-defs` and `function-cap`, read Python, of which none is left. Each set is that check's own, from its source and what it
// imports. An unknown name reads everything: it runs.
fn reads(check: &str, path: &str) -> bool {
    let python = has_ext(path, "py");
    let under = |trees: &[&str]| trees.iter().any(|t| path.starts_with(t));
    let own = |name: &str| path == format!("scripts/gates/check-{name}.py");
    match check {
        "duplicate-defs" => {
            own(check)
                || (python && under(&["l7r/", "tests/", "pool/", "legacy-hand-authored-pool/"]))
        }
        "function-cap" => {
            own(check)
                || path == "pyproject.toml"
                || (python && under(&["l7r/", "tests/", "scripts/", "pool/"]))
        }
        "partial-citations" => {
            under(&[
                "research/sources/010-works-cited/",
                "research/archive/",
                "rust/gate/crates/downloads/src/record/downloads",
                "research/to-download/",
            ]) || (path.starts_with("research/questions/") && path.ends_with(".notes.html"))
                || [
                    "research/partial-confirmations.jsonl",
                    "research/source-access.json",
                    "research/to-download.md",
                    "rust/gate/crates/checks/src/checks/partial_citations.rs",
                    "rust/gate/crates/downloads/src/record/access_tags.rs",
                ]
                .contains(&path)
        }
        // a class's `Entry:` is parsed from its modal text, the registry's kinds from the Rust table and the sibling table (feature 449
        // T149 ported it from `check-entry-headings.py`, which read the Python registry and so any Python module under `interactive/`)
        "entry-headings" => under(&[
            "research/questions/",
            "l7r/diagram/interactive/assets/",
            "rust/gate/crates/registry/",
        ]),
        _ => true,
    }
}

// Does the change hold a file this check reads?
#[must_use]
pub fn needs_run(check: &str, root: &Path) -> bool {
    needs(check, root) == 0
}

// Does this change hold a file `check` reads? Exit 0 to run it, and when there is no base to compare with. At a hand-in the base is
// the one it names (`l7r_gate_core::delta_base`, 461 T37), so the work applied on it starts a row, not every staged batch.
#[must_use]
pub fn needs(check: &str, root: &Path) -> i32 {
    let base = l7r_gate_core::delta_base::named(root)
        .unwrap_or_else(|| git_text(root, &["merge-base", "HEAD", "origin/main"]));
    if base.trim().is_empty() {
        return 0; // no base to compare with: cannot tell, so it runs
    }
    let mut names = git_text(root, &["diff", "--name-only", base.trim()]);
    names += &git_text(root, &["ls-files", "--others", "--exclude-standard"]);
    i32::from(!names.lines().any(|p| reads(check, p)))
}

#[cfg(test)]
mod tests;
