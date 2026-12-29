// PROCESS: DECISION_RECORDED_WHERE_MADE.measurement_named
// A measurement must not sit without its decision: an option that was measured and declined leaves no code behind, so unless its decision
// is written down the next session measures it again. What a measurement is, and the places one stands, `karo_text::measurements` says. It is
// NAMED where an entry holds its path - the directory, a file in it, or the loose file - followed by no further path character, so `levers`
// is not named by `levers-two`. An entry stands in `docs/process/process-decisions.md`, one of its parts (`process-decisions/part-N.md`), a
// file under `docs/process/audits/` at any depth, or a process decision's own files; in those of the decision it was made for, its path from
// there (`measurements/<date>/<name>/`) names it too. A feature's is named by the feature's number (`F451/measurements/...`).
//
// Only what the delta adds is judged: a measurement that already stands is not refused at a push that adds no file to it, nor is one whose
// folder moved, as a feature's does when it closes. A file added to the folder all of them once stood in is refused whatever names it, so
// that a task line or a habit from before does not bring the folder back.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_text::measurements::{self, Unit};

use super::detect::Head;
use super::git;

// The decisions record; the register's directory and a process decision's own files are the other places an entry goes.
const DECISIONS: &str = "docs/process/process-decisions.md";

// Where an entry may stand, as git's pathspecs.
const ENTRIES: [&str; 9] = [
    DECISIONS,
    // the decisions record's parts: it is split to stay within the size bar on a `.md` file, and an entry may stand in any
    "docs/process/process-decisions",
    super::DIR,
    ":(glob)docs/process/*/CLAUDE.md",
    ":(glob)docs/process/*/history.md",
    ":(glob)docs/process/*/history/**",
    ":(glob)docs/process/*/why.md",
    ":(glob)docs/process/*/ident.json",
    ":(glob)docs/process/*/measurements.jsonl",
];

// Does `text` name `path` - it, then the end, a `/` (a directory's file) or a character no path holds (a sentence's full stop is one: `.`
// followed by no letter or digit)? With `alone`, only where no `/` stands before it, which would make it the end of a longer path.
fn names(text: &str, path: &str, alone: bool) -> bool {
    let stem = path.trim_end_matches('/');
    text.match_indices(stem).any(|(at, _)| {
        let mut after = text[at + stem.len()..].chars();
        let ended = match after.next() {
            None | Some('/') => true,
            Some('.') => !after.next().is_some_and(char::is_alphanumeric),
            Some(c) => !(c.is_alphanumeric() || c == '_' || c == '-'),
        };
        ended && !(alone && text[..at].ends_with('/'))
    })
}

// A file's place under its `measurements/`, which it keeps when its folder moves.
fn below(path: &str) -> &str {
    path.split_once("/measurements/").map_or(path, |(_, b)| b)
}

// What `head` adds against `base`: the measurements it adds a file to - a new one, or one the base already holds, since a results file saved
// into it later is a measurement too - and the files it adds to the old folder.
fn added(root: &Path, base: &str, head: &Head<'_>) -> (BTreeSet<Unit>, Vec<String>) {
    let mut args = vec!["diff", "--no-renames", "--name-status", base];
    if let Head::Rev(rev) = head {
        args.push(rev);
    }
    args.push("--");
    args.extend(measurements::ROOTS);
    let diff = git(root, &args);
    let of = |status: &'static str| diff.lines().filter_map(move |l| l.strip_prefix(status));
    let gone: BTreeSet<&str> = of("D\t").map(below).collect();
    let mut paths: Vec<String> = of("A\t").map(str::to_owned).collect();
    if let Head::Tree = head {
        paths.extend(karo_base::untracked::under(root, &measurements::ROOTS));
    }
    let units = paths
        .iter()
        .filter(|p| !gone.contains(below(p)))
        .filter_map(|p| measurements::unit(p))
        .collect();
    paths.retain(|p| p.starts_with(measurements::OLD));
    (units, paths)
}

// The lines of the entries at `head` that hold one of `units`' own places, by the file each stands in.
fn entries(root: &Path, units: &BTreeSet<Unit>, head: &Head<'_>) -> BTreeMap<String, String> {
    let wanted: Vec<String> = units
        .iter()
        .map(|u| format!("measurements/{}", u.dated.trim_end_matches('/')))
        .collect();
    let mut args = vec!["grep", "-z", "-I", "-F"];
    args.extend(wanted.iter().flat_map(|w| ["-e", w.as_str()]));
    let mut opens = String::new();
    match head {
        Head::Tree => args.push("--untracked"),
        Head::Rev(rev) => {
            args.push(rev);
            opens = format!("{rev}:");
        }
    }
    args.push("--");
    args.extend(ENTRIES);
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    for (file, line) in git(root, &args).lines().filter_map(|l| l.split_once('\0')) {
        let file = file.strip_prefix(&opens).unwrap_or(file);
        let text = found.entry(file.to_owned()).or_default();
        text.push_str(line);
        text.push('\n');
    }
    found
}

// Does an entry of `entries` name `unit`?
fn is_named(unit: &Unit, entries: &BTreeMap<String, String>) -> bool {
    let own = unit.decision().map(|d| format!("docs/process/{d}/"));
    let from_there = format!("measurements/{}", unit.dated);
    entries.iter().any(|(file, text)| {
        names(text, &unit.named(), false)
            || names(text, &unit.path(), false)
            || own.as_ref().is_some_and(|dir| file.starts_with(dir))
                && names(text, &from_there, true)
    })
}

// The measurements `head` adds against `base`, and of them those no entry names - every one where `register` is false (the replay
// over an empty register, `--range ... --empty-register`) - with the files it adds to the old folder.
pub(super) fn judge(
    root: &Path,
    base: &str,
    head: &Head<'_>,
    register: bool,
) -> (usize, Vec<String>) {
    let (units, mut refused) = added(root, base, head);
    if !units.is_empty() {
        let entries = if register {
            entries(root, &units, head)
        } else {
            BTreeMap::new()
        };
        let unnamed = units.iter().filter(|u| !is_named(u, &entries));
        refused.extend(unnamed.map(Unit::named));
    }
    (units.len(), refused)
}

// The refusal's line for a measurement no entry names, or a file in the old folder.
pub(super) fn finding(unit: &str) -> String {
    if unit.starts_with(measurements::OLD) {
        return format!("audit-register: REFUSED - this delta saves `{unit}` where measurements no longer go: move it to {} (docs/process/measurement.md)", measurements::PLACES);
    }
    format!("audit-register: REFUSED - this delta saves the measurement `{unit}` that no entry names (451 T320: a measurement does not sit without its decision)")
}

// The places such a measurement's entry goes.
pub(super) fn advice() -> String {
    format!("audit-register: write the measurement's decision - adopted, declined or left for more data - naming its path, in the history.md of the process decision it was made for (the question, the GM's words if he decided it, the measurement with its date and command, the alternatives weighed, the falsifier), in {DECISIONS} or one of its parts, or in {}/<slug>.md (`kind: adopted` or `declined`, the skeleton above)", super::DIR)
}

#[cfg(test)]
mod tests {
    use super::names;

    // Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
    #[test]
    fn a_measurement_is_named_by_its_whole_path() {
        let dir = "docs/process/X/measurements/d/levers/";
        let said = |text: &str| names(text, dir, false);
        assert!(said("see docs/process/X/measurements/d/levers"));
        assert!(said("see docs/process/X/measurements/d/levers/results.md"));
        assert!(said("(docs/process/X/measurements/d/levers)."));
        assert!(!said("docs/process/X/measurements/d/levers-two/"));
        assert!(!said("docs/process/X/measurements/d/levers_b"));
        assert!(!said("docs/process/X/measurements/d/levers.md"));
        assert!(names(
            "F4/measurements/d/run.md. Then",
            "F4/measurements/d/run.md",
            false
        ));
        assert!(!names(
            "F4/measurements/d/run.md2",
            "F4/measurements/d/run.md",
            false
        ));
        // its place from its decision's folder is no other's longer path
        assert!(names(
            "(measurements/d/levers/)",
            "measurements/d/levers/",
            true
        ));
        assert!(!names(
            "F4/measurements/d/levers/",
            "measurements/d/levers/",
            true
        ));
    }
}
