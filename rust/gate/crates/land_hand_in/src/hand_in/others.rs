// The files under `specs/` a hand-in changes that are not its own task's or feature's, each named beside its line (S1548): on 2026-12-25
// S1523's hand-in took in four other tasks' files that its builder had not edited, and said nothing. A notice, never a refusal, since a
// builder may mean such an edit. A file it adds is a filing of its own, and is not named.

use std::path::Path;

use karo_records::features::lookup::{self, Kind, Unit};

use super::super::unfinished::lines;
use super::must;

// The number a feature's key opens with.
fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// Whether `path` is of one of the hand-in's own tasks `ids`, or of one of its own `features`.
fn own(path: &str, features: &[&str], ids: &[&str]) -> bool {
    match lookup::read(path).map(|read| read.unit) {
        Some(Unit::Standalone(id)) => ids.contains(&id),
        Some(Unit::Feature(name)) => features.iter().any(|f| number(f) == number(name)),
        // the standalone tasks' shared records
        None => {
            features.contains(&"standalone") && path.starts_with(&lookup::home(Kind::Standalone))
        }
    }
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.others_files_said
// The line naming them for the commit `sha` on `base`, "" where there is none. `done`: the tasks its tick closed, each its feature and id.
pub(super) fn notice(
    (tree, base, sha): (&Path, &str, &str),
    (feature, tasks): (&str, &[String]),
    done: &[(String, String)],
) -> Result<String, String> {
    let features: Vec<&str> = done.iter().map(|d| &*d.0).chain([feature]).collect();
    let ids: Vec<&str> = done
        .iter()
        .map(|d| &d.1)
        .chain(tasks)
        .map(|t| &**t)
        .collect();
    let ask = [
        "diff",
        "--no-renames",
        "--diff-filter=a",
        "--name-only",
        base,
        sha,
        "--",
        "specs/",
    ];
    let mut paths = lines(&must(tree, &ask)?);
    paths.retain(|p| !own(p, &features, &ids));
    if paths.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("hand-in: NOTICE (a flag, not a refusal - the work is handed in): it changes {} file(s) under specs/ that are not its own task's or feature's: {} - read each (git show {sha} -- <file>); one you did not edit yourself is named in your report's FOR THE SESSION\n", paths.len(), paths.join(", ")))
}
