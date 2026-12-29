// Which of the push's checks a change starts: a check is not run on a change that holds none of what it reads ([`needs`]). This is
// apart from the checks themselves so that the cohort can ask it without building on them.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use karo_project::listed;
use karo_records::features::splitlines;
use karo_text::py_text::strip;

pub use karo_gate_core::checks::*;

// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
// The most bytes a tracked document may have (`check md-size`); the decision quiz splits its parts to stay within it. The bar was set
// as something like 20 KB, and is read as 20,000 bytes, as the research record's bar for a page is.
pub const MD_SIZE_CAP: usize = 20_000;

// What a check answers, a text check and a process check alike.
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
    let done = karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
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
    Some(karo_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned())
}

// The files the tree's delta names: changed against the base its landing is judged from (a hand-in's named base, else the merge
// base with origin/main, else HEAD), and those not yet tracked (`check file-scale`'s, which the process idents' review reads too).
#[must_use]
pub fn delta_files(root: &Path) -> Vec<String> {
    let base = delta_base(root);
    let since = karo_base::untracked::since(root, &base);
    let sides: Vec<&str> = since.iter().map(String::as_str).collect();
    let diff = [&["diff", "-z", "--name-only"], &sides[..]].concat();
    let mut files = git_z(root, &diff).unwrap_or_default();
    // a diff against a tree read whole names the new files itself
    if sides.len() == 1 {
        files.extend(karo_base::untracked::under(root, &[]));
    }
    files
}

// An agent file's frontmatter `key: value` lines, split at the first colon, a later key overriding an earlier; None for a file with
// none (the documents checks' agent tiers and the decision quiz's agent types read it).
#[must_use]
pub fn frontmatter(text: &str) -> Option<BTreeMap<String, String>> {
    let caps = karo_text::regex::build(r"(?s)\A---\n(.*?)\n---")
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

// Does `check`, one of the four named here, read this path? Each set is taken from that check's source and what it imports. The checks
// `duplicate-defs` and `function-cap` read the project's Python, of which none is left, and nothing asks for them outside the tests. An
// unknown name reads everything, so it runs.
fn reads(check: &str, path: &str) -> bool {
    let python = has_ext(path, "py");
    let under = |trees: &[&str]| trees.iter().any(|t| path.starts_with(t));
    let own = |name: &str| path == format!("scripts/gates/check-{name}.py");
    match check {
        "duplicate-defs" => {
            own(check) || (python && under(&[karo_text::data_dir::path(""), "tests/", "pool/"]))
        }
        "function-cap" => {
            own(check)
                || path == "pyproject.toml"
                || (python
                    && under(&[karo_text::data_dir::path(""), "tests/", "scripts/", "pool/"])
                    && !under(&["pool/legacy/"]))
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
                    "rust/gate/crates/downloads/src/record/access_tags.rs",
                ]
                .contains(&path)
        }
        // a class's `Entry:` is parsed from its modal text, the registry's kinds from the Rust table and the sibling table
        "entry-headings" => under(&[
            "research/questions/",
            karo_text::data_dir::path("interactive/assets/"),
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

// The folder of the program that answers `check`, where the project of the tree at `root` lists it as its own; an edit there starts it.
fn its_program(check: &str, root: &Path) -> Result<Option<String>, String> {
    let all = listed::read(root, listed::CHECKS)?;
    let one = all.iter().find(|l| l.name == check);
    Ok(one.and_then(|l| Some(format!("{}/", l.folder()?))))
}

// Does this change hold a file `check` reads? Exit 0 to run it, and when there is no base to compare with. At a hand-in the base is
// the one it names (`karo_gate_core::delta_base`), so that only the work applied on it starts a check, not every batch staged before.
#[must_use]
pub fn needs(check: &str, root: &Path) -> i32 {
    let base = karo_gate_core::delta_base::of(root);
    if base.trim().is_empty() {
        return 0; // no base to compare with: cannot tell, so it runs
    }
    // a file moved to where the check reads nothing still starts it, by its old path
    let mut names = git_text(root, &["diff", "--no-renames", "--name-only", base.trim()]);
    names += &karo_base::untracked::lines(root);
    let Ok(own) = its_program(check, root) else {
        return 0; // the project's list cannot be read: cannot tell, so it runs, and says so
    };
    let own = |p: &str| own.as_deref().is_some_and(|f| p.starts_with(f));
    i32::from(!names.lines().any(|p| own(p) || reads(check, p)))
}

#[cfg(test)]
mod tests;
