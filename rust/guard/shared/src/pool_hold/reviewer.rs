//! THE PROCESS REVIEWER'S HOLDS (477 T283): a task a reviewer note in [`DIR`] says is held (part-14.md: "477 T31 (land a batch past
//! a red main already carries) is held for this", the GM 2026-12-07) is read as a pool hold, so the scheduling policy passes it over
//! (`builder_queue::policy::passed::held_over`) as it does `make pool-hold`'s. WHY: on 2026-12-09 `make builder-next` and the
//! pool-idle Stop offered 477 T31 READY, it was briefed, and its builder stopped on reading the hold (~100k tokens spent).
//!
//! THE NOTE'S OWN LINE IS THE HOLD, no copy written: edited to lift it, it lifts it, and a task's tick lifts it as a `make
//! pool-hold` hold's does. A note's clause - its text between `;` and sentence ends - saying `held for` holds every `<feature>
//! T<n>` named before those words in it; one saying `no longer held for` or `not held for` holds nothing. A feature is a number of
//! [`FEATURE_DIGITS`] digits, so a count beside a task ("3 changes held") is never read as one.
//!
//! READ WHERE THE QUEUE READS A FEATURE'S TASKS (`builder_queue::facts::spec_text`): at `hand-in-base` `staged`, as `staging` holds
//! the notes (one `git grep`), else the clone's own files.
// GUARD_EDIT_OK: feature 477 T283 - adding an operation, the process reviewer's notes' held tasks read as a pool hold

use std::path::Path;

use super::Held;

/// The reviewer notes' directory, under the clone.
pub const DIR: &str = "docs/process/reviewer-notes";

/// The digits of a feature's number in a note (a CONVENTION: every feature since 100 is numbered by three).
/// PROCESS: NONE - the spec kit's feature numbering, no process decision lies behind it.
// GUARD_EDIT_OK: 477 T285 - FEATURE_DIGITS's process citation, check-process-idents green
pub const FEATURE_DIGITS: usize = 3;

/// The words a clause holds its tasks by.
const HELD: &str = "held for";

/// The tasks the reviewer notes under `clone` hold, each with its reason naming its note; none where no note reads.
#[must_use]
pub fn read(clone: &Path) -> Vec<Held> {
    let staged =
        crate::tiers::value(clone, crate::tiers::HAND_IN_BASE).is_ok_and(|v| v == "staged");
    let mut out = Vec::new();
    if staged {
        let staging = crate::builder_queue::policy::on_main::STAGING;
        let o = crate::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(clone)
                .args(["grep", "-I", "-F", HELD, staging, "--", DIR]),
        );
        let text = o
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        // each line `<ref>:<path>:<text>`
        for line in text.lines() {
            let rest = line.strip_prefix(staging).and_then(|r| r.strip_prefix(':'));
            if let Some((file, said)) = rest.and_then(|r| r.split_once(':')) {
                out.extend(held(said, file));
            }
        }
        return out;
    }
    let mut files: Vec<_> = std::fs::read_dir(clone.join(DIR))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let file = format!(
            "{DIR}/{}",
            f.file_name().unwrap_or_default().to_string_lossy()
        );
        out.extend(held(&text, &file));
    }
    out
}

/// The tasks `text`, the note `file`, holds (the module's doc), each with its reason.
#[must_use]
pub fn held(text: &str, file: &str) -> Vec<Held> {
    let mut out: Vec<Held> = Vec::new();
    for clause in text.split(['\n', ';']).flat_map(|l| l.split(". ")) {
        let Some(at) = clause.find(HELD) else {
            continue;
        };
        let before = &clause[..at];
        let trimmed = before.trim_end();
        if trimmed.ends_with("no longer") || trimmed.ends_with("not") {
            continue;
        }
        let mut feature: Option<&str> = None;
        // whole words, their punctuation trimmed: `lane-253:` is no feature, `T31,` a task
        for word in before
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        {
            if word.len() == FEATURE_DIGITS && word.chars().all(|c| c.is_ascii_digit()) {
                feature = Some(word);
            } else if let (Some(f), true) = (feature, super::is_task(word)) {
                let name = format!("{f} {word}");
                if !out.iter().any(|h| h.name == name) {
                    out.push(Held {
                        name,
                        reason: format!(
                            "held for the process reviewer in {file} (the note's line holds it; edit it there to lift)"
                        ),
                        utc: String::new(),
                    });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
