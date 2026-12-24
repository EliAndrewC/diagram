// The units answered only at `develop`'s content: those with no answer at the content being pushed whose answer stands at `develop`'s tip,
// where the unit's text differs. A lane batch frozen before `develop` took the answered text is refused for such a unit on every attempt,
// though the check has been done. Its answer must not be recorded against content the check did not read. The batch has to end and form
// again on a later snapshot, so the listing says where the answer stands. It says so on its second line, with the question pages that
// differ from `develop`: a refusal keeps only a listing's first three lines and its last (`heads`, `rust/gate/crates/cohort/src/push.rs`),
// and the lane's runner reads that line to end the batch (`rust/gate/crates/lane_batch/src/run/unowned.rs`). Each such unit is marked as
// well.
//
// Only the record family's units are looked for, never a pop-up's, a translation's or the entry-drift report's, and only at `develop`, the
// branch a batch is frozen from and forms again on: an answer at any other revision, or at a tree's uncommitted content, is not looked for.
// A unit of a write-up is marked, but its file is not named.

use std::collections::HashMap;

use l7r_base::py_text::split;

use super::super::delta::Delta;
use super::super::repo::{git, Fail};
use super::super::units::{question, Unit, AT_DEVELOP, QUESTIONS};
use super::answers::answered;
use super::{units_in, zfill4};

// The branch a snapshot batch is frozen from.
pub const DEVELOP: &str = "refs/heads/develop";

// The units of `rows`, which have no answer here, that are answered at `develop`'s content where it differs: each one's slug, and the files
// of its question that differ from `develop`'s. None where there is no `develop`.
//
// # Errors
//
// Where what it reads fails: the error says which and why.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answered_elsewhere_named
pub fn units(delta: &mut Delta, rows: &[Unit]) -> Result<Vec<(String, Vec<String>)>, Fail> {
    let root = delta.root().to_path_buf();
    // `develop` is asked for only where a unit is unanswered: a clean gate reads nothing of it.
    let dev = rows.first().map_or_else(String::new, |_| {
        git(&root, &["rev-parse", "--verify", "-q", DEVELOP])
            .trim()
            .to_owned()
    });
    if dev.is_empty() {
        return Ok(Vec::new());
    }
    let base = delta.merge_base();
    let theirs: HashMap<String, Unit> = units_in(delta, Some(&base), Some(&dev), &["record"], "")?
        .into_iter()
        .map(|u| (u.slug.clone(), u))
        .collect();
    let store = delta.store();
    let differ: Vec<String> = split(&delta.changed(&dev, None, &[QUESTIONS])?)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let answered_there = |u: &Unit| {
        theirs.get(&u.slug).is_some_and(|t| {
            t.fingerprint != u.fingerprint && answered(&store, &t.slug, &t.fingerprint, &t.reading)
        })
    };
    Ok(rows
        .iter()
        .filter(|u| answered_there(u))
        .map(|u| {
            let q = zfill4(&question(u.subject()));
            let files = differ
                .iter()
                .filter(|n| {
                    let name = n.rsplit_once('/').map_or(n.as_str(), |p| p.1);
                    name.strip_prefix(q.as_str())
                        .is_some_and(|r| r.starts_with(['-', '.']))
                })
                .cloned()
                .collect();
            (u.slug.clone(), files)
        })
        .collect())
}

// The listing `text` with a second line that says what `found` holds, every file named once.
#[must_use]
pub fn said(found: &[(String, Vec<String>)], text: String) -> String {
    if found.is_empty() {
        return text;
    }
    let mut files: Vec<&str> = Vec::new();
    for f in found.iter().flat_map(|(_, f)| f) {
        if !files.contains(&f.as_str()) {
            files.push(f);
        }
    }
    let line = format!(
        "{AT_DEVELOP}: {} ({} unit(s)) - the answer stands for content this tree does not hold, so a lane batch frozen before it ends and re-forms on develop's next snapshot, which carries it; never record the answer against content its check did not read (477 T127)",
        files.join(" "),
        found.len()
    );
    let (head, rest) = text.split_once('\n').unwrap_or((&text, ""));
    format!("{head}\n{line}\n{rest}")
}

// Each unit of `rows` that `found` names, its occasion marked.
pub fn mark(rows: &mut [Unit], found: &[(String, Vec<String>)]) {
    for u in rows.iter_mut() {
        if found.iter().any(|(s, _)| *s == u.slug) {
            u.occasion = format!("{} - {AT_DEVELOP}", u.occasion);
        }
    }
}
