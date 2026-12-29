// Another writer in the clone. A session or a builder may write there while a landing's gate runs, and `scripts/sync-with-main.sh
// done` would then refuse the dirty clone after a green gate, without saying whose changes they are.
//
// So the changes in the clone that are not the landing's own are named, with any open builder handoff that names the clone, among
// the first pass's refusals and again just before the push, where a writer that arrived during the gate is met before anything is
// pushed.
//
// A builder's linked worktree bears on none of this: its files and its index are its own, never in the clone's `git status`, and a
// handoff naming the worktree (`<clone>-t235`) does not name the clone.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_text::py_text::strip;

use super::Land;

// How many of the foreign changes a refusal shows.
const SHOWN: usize = 6;
// The handoffs' directory under the common git directory (`context_cap_hooks.rs`'s `HANDOFFS`).
const HANDOFFS: &str = "karo-handoffs";
// A handoff older than this is no open builder's (a knob, a CONVENTION: a builder's handoff is read by the fresh builder dispatched
// after it, within an hour or so). Without it an old handoff would be taken for an open one, since task numbers repeat across
// features: of those measured (`docs/process/audits/landing-waits-and-reserves.md`), each that wrongly matched was at least two
// days old.
const HANDOFF_FRESH_S: u64 = 24 * 3600;

impl Land {
    // The changes in the clone that are not this landing's own, each `git status --porcelain` line, stripped. The landing's own
    // escape records are written to the run records' store, outside the tree, so what is here is another writer's.
    fn foreign(&self) -> Result<Vec<String>, String> {
        let out = self.run(&["git", "status", "--porcelain"], &[])?.1;
        Ok(out
            .lines()
            .map(strip)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect())
    }

    // The open builder handoffs that name this clone: `<common git dir>/karo-handoffs/T<n>-<agent>.md` written in the last day
    // ([`HANDOFF_FRESH_S`]) whose text names the clone's root as a whole path - not a worktree beside it, `<root>-t235` - and whose task
    // is not landed here and is open in some feature or standalone (a handoff's task ticked is a closed handoff, as the context-cap guard
    // reads a resume).
    pub(super) fn open_handoffs(&self, tasks: &[String]) -> Result<Vec<PathBuf>, String> {
        let common = strip(
            &self
                .run(
                    &[
                        "git",
                        "rev-parse",
                        "--path-format=absolute",
                        "--git-common-dir",
                    ],
                    &[],
                )?
                .1,
        )
        .to_owned();
        let dir = Path::new(&common).join(HANDOFFS);
        let root = self.root.to_string_lossy().into_owned();
        // the open tasks of every feature, open or closed, tasks.md's lines and the tasks that are files, and the standalone ones, which
        // have no list
        let open: Vec<String> = karo_gate_core::spec_dir::all(&self.root)
            .into_iter()
            .chain([karo_gate_core::spec_dir::dir(
                &self.root,
                karo_text::names::STANDALONE,
            )])
            .map(|d| karo_records::features::task_view::open_tasks(&d))
            .flat_map(|text| open_tasks(&text))
            .collect();
        let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                fresh(p)
                    && handoff_task(p).is_some_and(|t| !tasks.contains(&t) && open.contains(&t))
                    && std::fs::read_to_string(p).is_ok_and(|text| names_path(&text, &root))
            })
            .collect();
        found.sort();
        Ok(found)
    }

    // The refusal of another writer's changes in the clone, '' where there are none.
    pub(super) fn writer_refusal(&self, tasks: &[String]) -> Result<String, String> {
        let changes = self.foreign()?;
        if changes.is_empty() {
            return Ok(String::new());
        }
        let mut shown = changes
            .iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join("; ");
        if changes.len() > SHOWN {
            let _ = write!(shown, " and {} more", changes.len() - SHOWN);
        }
        let handoffs = self.open_handoffs(tasks)?;
        let writer = if handoffs.is_empty() {
            String::new()
        } else {
            let named: Vec<String> = handoffs.iter().map(|p| p.display().to_string()).collect();
            format!(
                "; an open builder handoff names the clone: {}",
                named.join(", ")
            )
        };
        Ok(format!("uncommitted changes in the clone, not this landing's: {shown}{writer} - commit them (or let their writer finish), then land"))
    }
}

// Was `p` written within [`HANDOFF_FRESH_S`]?
fn fresh(p: &Path) -> bool {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|age| age.as_secs() < HANDOFF_FRESH_S))
}

// A handoff's task: its file name's `T<n>` before the first `-`. A finished handoff is none: a build half's
// `<feature>-<task>-build.md`, a bundle's `<feature>-<a>-<b>-build.md` or a `<task>-build.md`, which its closing half reads. Its
// writer has stopped, so it names no writer in the clone. `done-pending-<task>.md`, which a brief names for a builder that stops
// early, opens with no `T<n>` and is none either. An open one is the context cap's own `T<n>-<agent id>.md`.
fn handoff_task(p: &Path) -> Option<String> {
    if p.extension().is_none_or(|e| e != "md") {
        return None;
    }
    let name = p.file_name()?.to_string_lossy().into_owned();
    if name.ends_with("-build.md") {
        return None;
    }
    let task = name.split('-').next()?;
    let digits = task.strip_prefix(['T', 'S'])?;
    let body = digits.trim_end_matches(|c: char| c.is_ascii_lowercase());
    (!body.is_empty() && body.chars().all(|c| c.is_ascii_digit()) && name.contains('-'))
        .then(|| task.to_owned())
}

// The open tasks of a tasks.md: each `- [ ] T<n>` line's id.
fn open_tasks(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|rest| rest.split_whitespace().next())
        .filter(|t| t.starts_with(['T', 'S']))
        .map(str::to_owned)
        .collect()
}

// Does `text` name `path` as a whole path: each place it stands followed by nothing, or by a character no path name goes on with
// (`/`, a space, a quote, a stop) - never `-`, `_`, `.` followed by a name, or a letter or digit, as `<root>-t235` goes on?
fn names_path(text: &str, path: &str) -> bool {
    text.match_indices(path).any(|(at, _)| {
        let mut rest = text[at + path.len()..].chars();
        match rest.next() {
            Some(c) if c.is_alphanumeric() || c == '-' || c == '_' => false,
            Some('.') => !rest
                .next()
                .is_some_and(|n| n.is_alphanumeric() || n == '_' || n == '-'),
            Some(_) | None => true,
        }
    })
}

#[cfg(test)]
pub mod tests;
