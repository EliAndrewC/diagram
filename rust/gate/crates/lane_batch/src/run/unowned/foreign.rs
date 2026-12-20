// A WHOLE SET'S RED ON CONTENT NO CHANGE OF THE BATCH WROTE (497 T84, the round arbiter's ruling `ask:dead-size-rows-batch`): a
// snapshot batch's `make done` stopped at its preflight, no unit read, on refusals each of whose content the snapshot itself holds and
// no change wrote - so no part of the batch can pass and a bisection of it finds nothing. Where `develop` is past the snapshot the batch
// ends before any bisection, to re-form on its tip ([`super::past`]); where it is not, the bisection runs as before, its [`STALE`] line
// marked `red`, and a part of it refused on a row naming no change asks `develop` again ([`halved`], read by `unowned.rs`), as does a
// restart. WHY: lane-625 (2026-12-20) was red at md-size on two rows of `docs/settings/md-size-baseline.jsonl` naming files a filing had
// removed; its part was then refused on a row of another check, each stop restarted the whole set, and 6 runs took 61.3 minutes and
// landed nothing, the cure on `develop`.
//
// WHAT A REFUSAL IS RED ON, line by line of the failing check ([`preflight::refusals`]), the batch's fix-up and review-only commits
// counted with its changes:
// - `<holder> names <file>, no file`: that one row. A change wrote it where its delta holds `<file>` (removed or moved) or adds a line
//   naming it to `<holder>` - a change to another row of a file every task writes is none ([`Wrote::Row`]);
// - any other line naming a file: that file, written by a change whose delta holds any path the line names ([`Wrote::File`]). A change may
//   turn a file it never wrote red (a generated page its source outran), so a batch re-formed already is bisected on such a red as
//   before, and that change found: the algorithmically easier route, against running the check on `develop`'s tip;
// - a line naming no file is not read, and the red is bisected. Nor is a red with a unit: a crate's red may be a change's to another crate.

use std::path::Path;

use serde_json::Value;

use super::super::snapshot::HELD_OUT;
use super::super::{fixup, git, Lane, Redden};
use super::past::{self, Stop, STALE};
use super::{by_files, develop, of_batch, paths};
use crate::attribute::{preflight, Change};
use crate::log;

// How md-size says a row of its baseline whose file is gone (`checks`' `md_size.rs`): `<holder> names <file>, no file - ...`.
const NAMES: &str = " names ";
const NO_FILE: &str = ", no file";

// How surely no change wrote what a red is on (the module's doc): every refusal one row's, or a whole file's among them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrote {
    Row,
    File,
}

// The holder and the missing file a refusal `line` names, where it is a dangling row's.
fn dangling(line: &str) -> Option<(&str, &str)> {
    let (holder, rest) = line.split_once(NAMES)?;
    let (file, _) = rest.split_once(NO_FILE)?;
    Some((holder.rsplit(' ').next()?, file))
}

// Whether every refusal of `said` is on content none of `each` (a commit, its delta) wrote, and how surely; none where one is a change's
// or is not read. `adds`: the lines a commit adds to a file.
fn foreign(
    tree: &Path,
    said: &[String],
    each: &[(String, Change)],
    adds: &dyn Fn(&str, &str) -> String,
) -> Option<Wrote> {
    let mut sure = (!said.is_empty()).then_some(Wrote::Row)?;
    for line in said {
        let theirs = if let Some((holder, file)) = dangling(line) {
            let holds = |c: &Change, p: &str| c.files.iter().any(|f| f == p);
            each.iter().any(|(sha, c)| {
                holds(c, file) || (holds(c, holder) && adds(sha, holder).contains(file))
            })
        } else {
            sure = Wrote::File;
            let named = |c: &Change| c.files.iter().any(|f| line.contains(f.as_str()));
            paths(tree, line).is_empty() || each.iter().any(|(_, c)| named(c))
        };
        if theirs {
            return None;
        }
    }
    Some(sure)
}

// The lines commit `sha` adds to `file` in `tree`.
fn added(tree: &Path, sha: &str, file: &str) -> String {
    let shown = git(tree, &["show", "--format=", "-U0", sha, "--", file]).1;
    let lines: Vec<&str> = shown.lines().filter(|x| x.starts_with('+')).collect();
    lines.join("\n")
}

// THE RED READ before its bisection (the module's doc): the end line of batch `id`, frozen at `d`, its candidate in `tree`, where its
// whole set's red `r` is on content no change wrote and `develop` is past `d`; none where it is bisected.
//
// # Errors
//
// `develop` unreadable, or a line that could not be written.
pub(in crate::run) fn ended(
    l: &Lane,
    (id, d): (&str, &str),
    tree: &Path,
    r: &Redden,
) -> Result<Option<String>, String> {
    if !r.units.is_empty() {
        return Ok(None);
    }
    let output = std::fs::read_to_string(&r.attempt).unwrap_or_default();
    let lines = log::read(l.common);
    let mut commits = of_batch(&lines, id);
    commits.extend(fixup::Fix::read(l, id).commit);
    let each = by_files(tree, &commits);
    let said = preflight::refusals(&output);
    let sure = foreign(tree, &said, &each, &|sha, f| added(tree, sha, f));
    if sure.is_none() || (sure == Some(Wrote::File) && develop::rebuilt(&lines, id)) {
        return Ok(None);
    }
    let rows = [preflight::red_in(&[], &output)];
    let tip = past::past(l, d)?;
    past::ended(l, (id, d, r.n), &Stop::red(&rows, &r.attempt), &lines, tip)
}

// Whether the bisection batch `id` is in is of such a red: its `red` [`STALE`] line, no change held out of its candidate since.
pub(super) fn halved(lines: &[Value], id: &str) -> bool {
    let marked = |x: &Value| x["event"] == STALE && x["red"] == true;
    let of = |x: &&Value| x["batch"] == id && (marked(x) || x["event"] == HELD_OUT);
    lines.iter().rfind(of).is_some_and(marked)
}

#[cfg(test)]
mod tests;
