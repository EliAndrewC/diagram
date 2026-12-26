// Ends a snapshot batch whose whole set is red on content no change of it wrote. `make done` stopped at its preflight, before any unit
// was read, on refusals whose content the snapshot itself holds, so no part of the batch can pass and a bisection would run part after
// part and find nothing. Where `develop` is past the snapshot, the batch ends before any bisection, to form again on the tip
// ([`super::past`]). Where it is not, its [`STALE`] line is marked `red`, and one repair on the whole candidate ends the batch, since a red
// that names no unit is never split (`lane_snapshot`'s `red/step.rs`). [`halved`] reads that mark for a bisection of such a red.
//
// What a refusal is red on is read line by line from the failing check ([`preflight::refusals`]); the batch's fix-up and review-only
// commits count with its changes:
//
// - `<holder> names <file>, no file` is red on that one row. A change wrote it where it removed or moved `<file>`, or added a line
//   naming it to `<holder>`; a change to another row of a file that every task writes did not ([`Wrote::Row`]).
// - Any other line that names a file is red on that file, and a change wrote it where it holds any path the line names
//   ([`Wrote::File`]). This is less sure, since a change may turn a file red that it never wrote (a generated page its source has
//   outrun). So a batch that was formed again already is not ended on such a red: it gets the one repair, an easier route
//   than running the check on `develop`'s tip.
// - A line that names no file cannot be read so, and gets the one repair too. A red with a unit is bisected, since a change may turn
//   another crate red.

use std::path::Path;

use serde_json::Value;

use super::super::snapshot_base::HELD_OUT;
use super::super::{fixup, git, Lane, Redden};
use super::past::{self, Stop, STALE};
use super::{by_files, develop, of_batch, paths};
use crate::attribute::{preflight, Change};
use crate::log;

// How md-size says a row of its baseline whose file is gone (`checks`' `md_size.rs`): `<holder> names <file>, no file - ...`.
const NAMES: &str = " names ";
const NO_FILE: &str = ", no file";

// How surely no change wrote what a red is on: `Row` where every refusal is of one row, `File` where any is of a whole file.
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

// Whether a red read as `sure` is bisected as any other: it is not surely foreign, or it names a file and the batch is formed again
// (`rebuilt`) after such an end already.
fn bisected(sure: Option<Wrote>, rebuilt: &dyn Fn() -> bool) -> bool {
    sure.is_none_or(|w| w == Wrote::File && rebuilt())
}

// Reads batch `id`'s red `r` before its bisection. It gives the batch's end line where its whole set is red on content no change wrote
// and `develop` is past its snapshot `d`; none where the lane takes it as any other red.
//
// # Errors
//
// `develop` unreadable, or a line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms
pub fn ended(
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
    if bisected(sure, &|| develop::rebuilt(&lines, id)) {
        return Ok(None);
    }
    let rows = [preflight::red_in(&[], &output)];
    let tip = past::past(l, d)?;
    past::ended(l, (id, d, r.n), &Stop::red(&rows, &r.attempt), &lines, tip)
}

// Whether batch `id` is being bisected on such a red: it has a [`STALE`] line marked `red`, and no change was held out of its candidate
// since.
#[must_use]
pub fn halved(lines: &[Value], id: &str) -> bool {
    let marked = |x: &Value| x["event"] == STALE && x["red"] == true;
    let of = |x: &&Value| x["batch"] == id && (marked(x) || x["event"] == HELD_OUT);
    lines.iter().rfind(of).is_some_and(marked)
}

#[cfg(test)]
mod tests;
