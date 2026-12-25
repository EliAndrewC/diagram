// A defect in a snapshot's spec or archive files that has since been fixed on `staging`. A resumed batch runs the snapshot it
// froze, so a first pass that refuses it on such a file would refuse it forever, though `staging` already holds the fix. The other
// road, ending the batch once `develop` carries the fix, waits for the correctness tier to run again and needs a new review.
// Taking the file keeps the batch, its review and its fix-up.
//
// So where the refusal names no change of a snapshot batch, and every row names a feature's `tasks.md`, a part that it rolled over
// into or a file under its `archive/`, those files are read against `staging`'s tip. Where `staging` holds the batch's frozen tip
// and has some of them otherwise than the candidate, these are taken from it in one commit on the candidate: each path that
// `staging` holds is checked out and each that it dropped is removed. The batch's ref is moved there, a [`TOOK`] line is written,
// and the attempt runs again ([`super::Attempt::Again`]). Where some row names no such file, where `staging` has fixed none of
// them, or in an `origin` batch, nothing is taken and the caller answers the refusal.
//
// What is taken is only what a row names: its path, and for an archive part also the counterpart in the same directory that its
// parenthesis names (`... is taken (031-T168-T168.md:3)`), since a duplicate can be fixed by removing either part. A part that
// `staging` added is never taken: the archive's new parts record tasks that the snapshot leaves open. For the same reason
// `staging`'s own `archive/index.json` is not taken; a dropped part is struck from the candidate's, so that the index names what
// the tree holds. A `plan.md` or a `spec.md` is never taken, because those files carry decisions that a review judged: the
// algorithmically easier route.
//
// A bisection's prefix, whose tree does not stand at the batch's ref, is read against the batch's own candidate instead
// ([`fixed_later`]). Where the candidate holds some part of every row otherwise, or settles the questions of a gm-questions row, a
// later commit of the chain fixed them, and the refusal is no red of the prefix. The prefix is then gated alone and never pushed,
// and nothing is committed onto it.

use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_gate_land_base::branches::{self, short, STAGING};
use serde_json::{json, Value};

use super::{git, Lane};
use crate::log;

mod state;

use state::{Desc, Part, Taking};

// The lane log's event of a taking.
pub const TOOK: &str = "spec-taken";

// Whether `p` is a spec file that the lane takes: `specs/open/features/<feature>/tasks.md`, a part that it rolled over into, or a file under
// `specs/open/features/<feature>/archive/`.
fn spec_file(p: &str) -> bool {
    // the path within the feature's directory, in either layout of `specs/`
    let Some((_, r)) = spec_dir::feature_of(p) else {
        return false;
    };
    if l7r_records::features::archive::tasks_parts::is_part(p) && r.split('/').count() == 2 {
        return true;
    }
    r == "tasks.md"
        || r.strip_prefix("archive/")
            .is_some_and(|a| !a.is_empty() && !a.ends_with('/'))
}

// The spec files that row `row` names, each once: from `specs/` on, so that an absolute path loses its opening, and up to the
// `:<line>`. An archive part is followed by its counterpart, whose bare name the row gives in parentheses.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a counterpart's name is matched as the row writes it: the archive's parts are lower-case `.md`, and a name ending `.MD` names no part"
)]
fn named(row: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = row;
    while let Some(i) = rest.find("specs/") {
        let tail = &rest[i..];
        let end = tail
            .find(|c: char| c == ':' || c == '(' || c == ')' || c == ';' || c.is_whitespace())
            .unwrap_or(tail.len());
        let p = &tail[..end];
        rest = &tail[end..];
        if !spec_file(p) {
            continue;
        }
        let mut found = vec![p.to_owned()];
        // an archive part's counterpart: a bare part name in the row's parenthesis before the next path, in the same directory
        if let Some((dir, _)) = p.rsplit_once('/').filter(|_| {
            !p.ends_with("/tasks.md") && !l7r_records::features::archive::tasks_parts::is_part(p)
        }) {
            let upto = rest.find("specs/").unwrap_or(rest.len());
            if let Some(i) = rest[..upto].find('(') {
                let inner = &rest[i + 1..upto];
                let name = &inner[..inner.find([':', ')']).unwrap_or(inner.len())];
                if name.ends_with(".md") && !name.contains(['/', ' ']) {
                    found.push(format!("{dir}/{name}"));
                }
            }
        }
        for f in found {
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

// Whether `rev` holds `p`.
fn has(tree: &Path, rev: &str, p: &str) -> bool {
    git(tree, &["cat-file", "-e", &format!("{rev}:{p}")]).0 == Some(0)
}

// Whether `a` and `b` hold `p` alike (both lacking it counts as alike).
fn alike(tree: &Path, a: &str, b: &str, p: &str) -> bool {
    git(tree, &["diff", "--quiet", a, b, "--", p]).0 == Some(0)
}

// Whether the refusal's `rows` are no red of a bisection's prefix, because a later commit of the chain fixed each: batch `id` is a
// snapshot's, `tree` stands off its ref, and for every row the candidate at the ref holds some part it names otherwise than `tree`
// does, or settles every question that the gm-questions row refused on ([`super::gm_later`]).
#[must_use]
pub fn fixed_later(l: &Lane, id: &str, tree: &Path, rows: &[String]) -> bool {
    if frozen(&log::read(l.common), id).is_none() {
        return false;
    }
    let at = git(
        l.common,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &super::snapshot_base::ref_of(id),
        ],
    )
    .1;
    let at = at.trim();
    if at.is_empty() || git(tree, &["rev-parse", "HEAD"]).1.trim() == at {
        return false;
    }
    let differs = |p: &str| !alike(tree, "HEAD", at, p);
    every_later(rows, &differs, &|| super::gm_later::settled_later(tree, at))
}

// Whether `rows` holds a row and the candidate fixed every one: a part it names `differs` there, or it is the gm-questions row and
// its questions are `settled` there.
fn every_later(
    rows: &[String],
    differs: &dyn Fn(&str) -> bool,
    settled: &dyn Fn() -> bool,
) -> bool {
    let fixed = |r: &String| {
        named(r).iter().any(|p| differs(p)) || (super::gm_later::is_row(r) && settled())
    };
    !rows.is_empty() && rows.iter().all(fixed)
}

// Strikes the parts that `staging` `dropped` from their features' `archive/index.json` in `tree`, out of every list that names
// them: the path of each index that changed.
fn struck(tree: &Path, dropped: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // the feature's directory as the path has it, in either layout of `specs/`
    let archived = dropped.iter().filter_map(|p| {
        let read = spec_dir::read(p)?;
        Some((read.home, read.file.strip_prefix("archive/")?))
    });
    for (home, part) in archived {
        let rel = format!("{home}/archive/index.json");
        let at = tree.join(&rel);
        let Some(mut index) = std::fs::read_to_string(&at)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        else {
            continue;
        };
        let mut changed = false;
        strike(&mut index, part, &mut changed);
        if changed {
            let pretty = serde_json::to_string_pretty(&index).unwrap_or_default() + "\n";
            if std::fs::write(&at, pretty).is_ok() && !out.contains(&rel) {
                out.push(rel);
            }
        }
    }
    out
}

// Takes `part` out of every list under `v`, and drops a list that it alone filled (a task's parts).
fn strike(v: &mut Value, part: &str, changed: &mut bool) {
    let Value::Object(m) = v else {
        return;
    };
    let mut emptied: Vec<String> = Vec::new();
    for (k, x) in m.iter_mut() {
        if let Value::Array(a) = x {
            let before = a.len();
            a.retain(|y| y != part);
            *changed |= a.len() != before;
            if before > 0 && a.is_empty() {
                emptied.push(k.clone());
            }
        } else {
            strike(x, part, changed);
        }
    }
    for k in emptied {
        m.remove(&k);
    }
}

// The tip that snapshot batch `id` last froze, its `batch` line's or its last cut's; none where the batch is no snapshot's.
fn frozen(lines: &[Value], id: &str) -> Option<String> {
    let own: Vec<&Value> = lines.iter().filter(|x| x["batch"] == id).collect();
    let first = own.iter().find(|x| x["event"] == "batch")?;
    if first["mode"] != crate::lines::MODE {
        return None;
    }
    own.iter()
        .rev()
        .find(|x| x["event"] == "snapshot" || x["event"] == "batch")
        .and_then(|x| x["snapshot"].as_str())
        .map(str::to_owned)
}

// Takes the spec files that `rows` name from `staging`'s tip onto batch `id`'s candidate in the lane's `tree`, its ref moved: true
// where it did, and false where nothing is taken. What is taken is decided by [`state::taking`].
//
// # Errors
//
// `staging` unreadable, or the line that could not be written.
pub fn took(l: &Lane, id: &str, tree: &Path, rows: &[String]) -> Result<bool, String> {
    let wanted = frozen(&log::read(l.common), id).zip(state::parts(rows));
    let Some((d, parts)) = wanted else {
        return Ok(false);
    };
    let desc = read(l, id, tree, (&d, &parts))?;
    state::taking(&desc).map_or(Ok(false), |t| taken(l, id, tree, &t))
}

// The reader: `staging`'s tip, whether it holds the frozen tip `d`, whether `tree` stands at batch `id`'s ref, and each part.
fn read(l: &Lane, id: &str, tree: &Path, (d, parts): (&str, &[String])) -> Result<Desc, String> {
    let name = super::snapshot_base::ref_of(id);
    let at = git(l.common, &["rev-parse", "-q", "--verify", &name]).1;
    let head = git(tree, &["rev-parse", "HEAD"]).1;
    let staging = branches::tip(tree, STAGING)?.unwrap_or_default();
    let holds = git(tree, &["merge-base", "--is-ancestor", d, &staging]).0 == Some(0);
    let part = |p: &String| Part {
        name: p.clone(),
        here: has(tree, "HEAD", p),
        there: has(tree, &staging, p),
        alike: alike(tree, "HEAD", &staging, p),
    };
    Ok(Desc {
        at: at.trim().to_owned(),
        head: head.trim().to_owned(),
        holds,
        parts: parts.iter().map(part).collect(),
        staging,
    })
}

// The actor. Resets the tree and, where the taking `t` has a path, commits it on the candidate in `tree` and finishes with
// [`ended`].
fn taken(l: &Lane, id: &str, tree: &Path, t: &Taking) -> Result<bool, String> {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    if t.paths.is_empty() {
        return Ok(false);
    }
    for p in &t.out {
        let _ = git(tree, &["checkout", "-q", &t.staging, "--", p]);
    }
    for p in &t.gone {
        let _ = git(tree, &["rm", "-q", "--", p]);
    }
    let index = struck(tree, &t.gone);
    for i in &index {
        let _ = git(tree, &["add", "--", i]);
    }
    let paths: Vec<String> = t.paths.iter().cloned().chain(index).collect();
    let msg = format!(
        "lane: batch {id} takes {} spec file(s) from staging {} (465 T11): {}",
        paths.len(),
        short(&t.staging),
        paths.join(", ")
    );
    let made = git(tree, &["commit", "-qm", &msg]).0 == Some(0);
    ended(l, id, tree, made.then_some((&t.staging, &paths)))
}

// The taking's end: the batch's ref moved to the commit made and its [`TOOK`] line written. Where the commit could not be made, as
// when a hook refuses it, the tree is put back and nothing is taken.
fn ended(
    l: &Lane,
    id: &str,
    tree: &Path,
    made: Option<(&String, &Vec<String>)>,
) -> Result<bool, String> {
    let Some((s, paths)) = made else {
        let _ = git(tree, &["reset", "-q", "--hard"]);
        return Ok(false);
    };
    let head = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    let name = super::snapshot_base::ref_of(id);
    let _ = git(l.common, &["update-ref", &name, &head]);
    l.append(
        TOOK,
        &json!({"batch": id, "staging": s, "paths": paths, "commit": head}),
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests;
