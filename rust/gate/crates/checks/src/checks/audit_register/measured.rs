//! A measurement must not sit without its decision (451 T320; the GM 2026-11-26: "the stuff that we have decided not to do ... is
//! getting captured somewhere that we are able to look it up later, right? ... I want to make sure it's actually happening" - that day
//! three declined options had a saved measurement and no entry until he asked). A MEASUREMENT is what a delta adds under
//! `docs/records/measurements/<date>/`: a directory there (`<date>/<name>/`, every file in it one measurement) or a loose file (`<date>/<file>`).
//! It is NAMED where `docs/process/process-decisions.md`, one of its parts (`process-decisions/part-N.md`, 484 T32) or a file under
//! `docs/process/audits/` at any depth (an entry's parts, 484 T45) holds its path - the directory, a file in it, or the loose
//! file - followed by no further path character, so `levers` is not named by `levers-two`. Only what the delta adds is judged: the
//! measurements saved before this check (counted by `--list`'s backfill line) are not refused at a push that adds no file to them.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::detect::Head;
use super::git;

/// Where measurements are saved.
pub(super) const DIR: &str = "docs/records/measurements";
/// The decisions record; the register's directory is the other place an entry goes.
pub(super) const DECISIONS: &str = "docs/process/process-decisions.md";
/// The decisions record's parts: split by its headings within the 20,000-byte bar (484 T32), the head lists them and an entry stands
/// in any of them.
pub(super) const PARTS: &str = "docs/process/process-decisions";

/// The measurement a path under [`DIR`] belongs to: its `<date>/<name>/` directory (with the slash) or the loose file itself.
pub(super) fn unit(path: &str) -> Option<String> {
    let rest = path.strip_prefix(DIR)?.strip_prefix('/')?;
    let (date, below) = rest.split_once('/')?;
    if below.is_empty() {
        return None;
    }
    Some(match below.split_once('/') {
        Some((name, _)) => format!("{DIR}/{date}/{name}/"),
        None => format!("{DIR}/{date}/{below}"),
    })
}

/// Does `text` name `unit` - its path, then the end, a `/` (a directory's file) or a character no path holds (a sentence's full stop
/// is one: `.` followed by no letter or digit)?
pub(super) fn names(text: &str, unit: &str) -> bool {
    let stem = unit.trim_end_matches('/');
    text.match_indices(stem).any(|(at, _)| {
        let mut after = text[at + stem.len()..].chars();
        match after.next() {
            None | Some('/') => true,
            Some('.') => !after.next().is_some_and(char::is_alphanumeric),
            Some(c) => !(c.is_alphanumeric() || c == '_' || c == '-'),
        }
    })
}

/// The measurements `head` adds a file to against `base` - a new one, or one the base already holds (a results file saved into it
/// later is judged too, 474 T15's tier review f128).
fn added(root: &Path, base: &str, head: &Head<'_>) -> BTreeSet<String> {
    let mut args = vec!["diff", "--no-renames", "--name-status", base];
    if let Head::Rev(rev) = head {
        args.push(rev);
    }
    args.extend(["--", DIR]);
    let mut paths: Vec<String> = git(root, &args)
        .lines()
        .filter_map(|l| l.strip_prefix("A\t"))
        .map(str::to_owned)
        .collect();
    if let Head::Tree = head {
        let others = git(
            root,
            &["ls-files", "--others", "--exclude-standard", "--", DIR],
        );
        paths.extend(others.lines().map(str::to_owned));
    }
    paths.iter().filter_map(|p| unit(p)).collect()
}

/// Every file under `dir`, at any depth, appended to `text` - as `ls-tree -r` reads a rev, so an entry split into parts
/// (`docs/process/audits/<stem>/part-N.md`, 484 T05) is read in the tree too (484 T45).
fn push_files(text: &mut String, dir: &Path) {
    let Ok(files) = std::fs::read_dir(dir) else {
        return;
    };
    for file in files.map_while(Result::ok) {
        let path = file.path();
        if path.is_dir() {
            push_files(text, &path);
        } else {
            text.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
        }
    }
}

/// The texts an entry may stand in: the decisions record, its parts and every file of the register, at `head`.
fn entries_text(root: &Path, head: &Head<'_>) -> String {
    match head {
        Head::Tree => {
            let mut text = std::fs::read_to_string(root.join(DECISIONS)).unwrap_or_default();
            for dir in [PARTS, super::DIR] {
                push_files(&mut text, &root.join(dir));
            }
            text
        }
        Head::Rev(rev) => {
            let mut text = git(root, &["show", &format!("{rev}:{DECISIONS}")]);
            for path in git(
                root,
                &["ls-tree", "-r", "--name-only", rev, "--", PARTS, super::DIR],
            )
            .lines()
            {
                text.push_str(&git(root, &["show", &format!("{rev}:{path}")]));
            }
            text
        }
    }
}

/// The measurements `head` adds against `base`, and of them those no entry names - every one where `register` is false (the replay
/// over an empty register, `--range ... --empty-register`).
pub(super) fn judge(
    root: &Path,
    base: &str,
    head: &Head<'_>,
    register: bool,
) -> (usize, Vec<String>) {
    let added = added(root, base, head);
    if added.is_empty() {
        return (0, Vec::new());
    }
    let text = if register {
        entries_text(root, head)
    } else {
        String::new()
    };
    let unnamed = added.iter().filter(|u| !names(&text, u)).cloned().collect();
    (added.len(), unnamed)
}

/// The refusal's lines for the measurements no entry names: each one, then the two places its entry goes.
pub(super) fn refusal(unnamed: &[String]) -> String {
    if unnamed.is_empty() {
        return String::new();
    }
    let mut err = String::new();
    for unit in unnamed {
        let _ = writeln!(err, "audit-register: REFUSED - this delta saves the measurement `{unit}` that no entry names (451 T320: a measurement does not sit without its decision)");
    }
    let _ = writeln!(err, "audit-register: write its decision - adopted, declined or left for more data - naming its path, in {DECISIONS} or one of its parts under {PARTS}/ (the question, the GM's words if he decided it, the measurement with its date and command, the alternatives weighed, the falsifier) or in {}/<slug>.md (`kind: adopted` or `declined`, the skeleton above)", super::DIR);
    err
}

#[cfg(test)]
mod tests {
    use super::{names, unit};

    #[test]
    fn a_measurement_is_its_dated_directory_or_a_loose_file_and_is_named_by_its_whole_path() {
        assert_eq!(
            unit("docs/records/measurements/2026-12-01/levers/a/b.txt").as_deref(),
            Some("docs/records/measurements/2026-12-01/levers/")
        );
        assert_eq!(
            unit("docs/records/measurements/2026-12-01/run.md").as_deref(),
            Some("docs/records/measurements/2026-12-01/run.md")
        );
        assert_eq!(unit("docs/records/measurements/top.md"), None);
        assert_eq!(unit("docs/records/measurements/2026-12-01/"), None);
        assert_eq!(unit("docs/records/measurementsx/2026-12-01/a.md"), None);
        assert_eq!(unit("docs/x.md"), None);
        let dir = "docs/records/measurements/d/levers/";
        assert!(names("see docs/records/measurements/d/levers", dir));
        assert!(names(
            "see docs/records/measurements/d/levers/results.md",
            dir
        ));
        assert!(names("(docs/records/measurements/d/levers).", dir));
        assert!(!names("docs/records/measurements/d/levers-two/", dir));
        assert!(!names("docs/records/measurements/d/levers_b", dir));
        assert!(!names("docs/records/measurements/d/levers.md", dir));
        assert!(names(
            "docs/records/measurements/d/run.md. Then",
            "docs/records/measurements/d/run.md"
        ));
        assert!(!names(
            "docs/records/measurements/d/run.md2",
            "docs/records/measurements/d/run.md"
        ));
    }
}
