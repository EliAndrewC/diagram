//! A UNIT ANSWERED ONLY AT `develop`'S CONTENT (477 T127): the record gate's units with no answer at the content being pushed whose
//! answer stands at `develop`'s tip, where the unit's text differs. WHY: lane-280 (2026-12-07) froze develop's snapshot holding the
//! 0359 originals page at 8911e1e6df; the session answered source-reader:0359#oishi-1966-tenpo13-bukka-kakiage-2 at 86d8ba3371
//! (the Oishi #5 comma fix), which develop then held; the gate refused attempts 3-5 on it, `make record-owed` in the coordinator's
//! tree showed 0 unanswered, and nothing said the answer stood at other content, so the runner stopped each time and the session
//! asked the round arbiter (`ask:lane-280-stale-originals`, route (a): end the batch, never record the answer against content its
//! reader did not read). The listing now says so on its second line - the one a refusal's row keeps (`cohort`'s `push::heads`, its
//! first three lines) - with the files that differ from `develop`, which the lane's runner reads to end the batch (`lane`'s
//! `runner/run/unowned.rs`), and marks each such unit.
//!
//! A DECISION: `develop` alone is asked (the tip a snapshot batch is frozen from and re-forms on) - an answer at a tree's uncommitted
//! content, or any other revision, is not looked for. A unit of no question page (a write-up's) is marked, its file not named.

use std::collections::HashMap;

use l7r_shared::py_text::split;

use super::super::delta::Delta;
use super::super::repo::{git, Fail};
use super::super::units::{question, Unit, AT_DEVELOP, QUESTIONS};
use super::answers::answered;
use super::{units_in, zfill4};

/// The branch a snapshot batch is frozen from.
pub const DEVELOP: &str = "refs/heads/develop";

/// Each of `rows` (units with no answer here) answered at `develop`'s content, which differs: its slug and the question pages of its
/// question that differ from `develop`'s; none where there is no `develop`.
///
/// # Errors
///
/// Where what it reads fails: the error says which and why.
pub fn units(delta: &mut Delta, rows: &[Unit]) -> Result<Vec<(String, Vec<String>)>, Fail> {
    let root = delta.root().to_path_buf();
    // asked only where a unit is unanswered: a clean gate reads no develop
    let dev = rows.first().map_or_else(String::new, |_| {
        git(&root, &["rev-parse", "--verify", "-q", DEVELOP])
            .trim()
            .to_owned()
    });
    if dev.is_empty() {
        return Ok(Vec::new());
    }
    let base = delta.merge_base();
    let theirs: HashMap<String, Unit> = units_in(
        &mut Delta::new(&root),
        Some(&base),
        Some(&dev),
        &["record"],
        "",
    )?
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

/// The listing `text` with a second line saying what `found` holds, every file named once.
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

/// Each unit of `rows` that `found` names, its occasion marked.
pub fn mark(rows: &mut [Unit], found: &[(String, Vec<String>)]) {
    for u in rows.iter_mut() {
        if found.iter().any(|(s, _)| *s == u.slug) {
            u.occasion = format!("{} - {AT_DEVELOP}", u.occasion);
        }
    }
}
