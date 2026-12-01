//! A SNAPSHOT'S SPEC OR ARCHIVE DEFECT THE SESSION FIXED ON `staging` (feature 465 T11): a first-pass row naming no change of a
//! snapshot batch, and naming only a feature's `tasks.md` or a file under its `archive/`, is read against `staging`'s tip before it
//! stops the runner. Where `staging` holds the batch's frozen tip and its files at those paths differ from the candidate's, they are
//! taken from it - each path `staging` holds checked out, each it dropped removed - in ONE commit on the candidate, the batch's ref
//! moved there and a [`TOOK`] line written; the attempt then runs again ([`super::Attempt::Again`]). A row `staging` has not
//! fixed, a row naming any other path, a bisection's prefix (its tree not at the batch's ref) or an `origin` batch, stops the
//! runner as before.
//!
//! WHY: batch lane-50 froze develop at 3b5b56ba21 (2026-12-01, 05:14Z); about 05:15Z the session removed a duplicate archive part
//! from `staging`, and attempt 5's first pass refused `push-checks: .../archive/tasks-done/039-T168-T168.md:3: task id T168 is taken`
//! - a row naming no change, which stopped the runner - and every resume runs the snapshot the batch froze (`snapshot`'s doc, 464
//! T78), so it could never pass. The other road the task line names, ending the batch as superseded once `develop` carries its
//! changes clean, waits a whole tier's turn and a new review for a fix that is a spec file's; taking the file keeps the batch, its
//! review and its fix-up. The scope is what a row names: an archive part's whole directory (a duplicate is fixed by removing either
//! part) or the one `tasks.md`; a `plan.md` or `spec.md` row is a review's matter and is never taken (the algorithmically easier
//! route: those files carry decisions a review judged).

use std::path::Path;

use l7r_gate_land::land::branches::{self, short, STAGING};
use serde_json::{json, Value};

use super::{git, Lane};
use crate::log;

/// The lane log's event of a taking.
pub const TOOK: &str = "spec-taken";

/// Whether `p` is a spec file the lane takes: `specs/<feature>/tasks.md`, or a file under `specs/<feature>/archive/`.
fn spec_file(p: &str) -> bool {
    let mut parts = p.splitn(3, '/');
    parts.next() == Some("specs")
        && parts.next().is_some_and(|f| !f.is_empty())
        && parts.next().is_some_and(|r| {
            r == "tasks.md"
                || r.strip_prefix("archive/")
                    .is_some_and(|a| !a.is_empty() && !a.ends_with('/'))
        })
}

/// The spec files row `row` names (the module's doc), as its text writes them: an absolute path's leading `/` dropped, a `:<line>`
/// cut, each once.
pub(super) fn named(row: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = row;
    while let Some(i) = rest.find("specs/") {
        let tail = &rest[i..];
        let end = tail
            .find(|c: char| c == ':' || c == '(' || c == ')' || c == ';' || c.is_whitespace())
            .unwrap_or(tail.len());
        let p = &tail[..end];
        if spec_file(p) && !out.iter().any(|o| o == p) {
            out.push(p.to_owned());
        }
        rest = &tail[end..];
    }
    out
}

/// What a named path takes: an archive part's directory, or the `tasks.md` itself.
fn scope(p: &str) -> String {
    if p.ends_with("/tasks.md") {
        return p.to_owned();
    }
    p.rsplit_once('/').map_or(p, |(d, _)| d).to_owned()
}

/// The tip snapshot batch `id` last froze (its `batch` line's, or its last cut's), where its `batch` line is a snapshot's.
fn frozen(lines: &[Value], id: &str) -> Option<String> {
    let own: Vec<&Value> = lines.iter().filter(|x| x["batch"] == id).collect();
    let first = own.iter().find(|x| x["event"] == "batch")?;
    if first["mode"] != super::snapshot::MODE {
        return None;
    }
    own.iter()
        .rev()
        .find(|x| x["event"] == "snapshot" || x["event"] == "batch")
        .and_then(|x| x["snapshot"].as_str())
        .map(str::to_owned)
}

/// THE TAKING (the module's doc): true where the spec files `rows` name were taken from `staging`'s tip onto batch `id`'s candidate
/// in the lane's `tree`, its ref moved; false where nothing is taken - the runner stops as before.
///
/// # Errors
///
/// `staging` unreadable, or the line that could not be written.
pub(super) fn took(l: &Lane, id: &str, tree: &Path, rows: &[String]) -> Result<bool, String> {
    let Some(d) = frozen(&log::read(l.common), id) else {
        return Ok(false);
    };
    let mut scopes: Vec<String> = Vec::new();
    for r in rows {
        let n = named(r);
        if n.is_empty() {
            return Ok(false);
        }
        scopes.extend(n.iter().map(|p| scope(p)));
    }
    // the candidate alone, never a bisection's prefix (its tree stands at a cut of the chain, not at the batch's ref)
    let name = super::snapshot::red::ref_of(id);
    let at = git(l.common, &["rev-parse", "-q", "--verify", &name]).1;
    if at.trim().is_empty() || git(tree, &["rev-parse", "HEAD"]).1.trim() != at.trim() {
        return Ok(false);
    }
    let Some(s) = branches::tip(tree, STAGING)? else {
        return Ok(false);
    };
    if git(tree, &["merge-base", "--is-ancestor", &d, &s]).0 != Some(0) {
        return Ok(false);
    }
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let mut diff = vec!["diff", "--name-only", "HEAD", s.as_str(), "--"];
    diff.extend(scopes.iter().map(String::as_str));
    let paths: Vec<String> = git(tree, &diff).1.lines().map(str::to_owned).collect();
    if paths.is_empty() {
        return Ok(false);
    }
    for p in &paths {
        let there = git(tree, &["cat-file", "-e", &format!("{s}:{p}")]).0 == Some(0);
        let _ = if there {
            git(tree, &["checkout", "-q", &s, "--", p])
        } else {
            git(tree, &["rm", "-q", "--", p])
        };
    }
    let msg = format!(
        "lane: batch {id} takes {} spec file(s) from staging {} (465 T11): {}",
        paths.len(),
        short(&s),
        paths.join(", ")
    );
    if git(tree, &["commit", "-qm", &msg]).0 != Some(0) {
        let _ = git(tree, &["reset", "-q", "--hard"]);
        return Ok(false);
    }
    let head = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    let _ = git(l.common, &["update-ref", &name, &head]);
    l.append(
        TOOK,
        &json!({"batch": id, "staging": s, "paths": paths, "commit": head}),
    )?;
    Ok(true)
}
