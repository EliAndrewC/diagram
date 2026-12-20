// A SNAPSHOT'S SPEC OR ARCHIVE DEFECT THE SESSION FIXED ON `staging` (feature 465 T11): a first-pass row naming no change of a
// snapshot batch, and naming only a feature's `tasks.md` or a file under its `archive/`, is read against `staging`'s tip before it
// stops the runner. Where `staging` holds the batch's frozen tip and its files at those paths differ from the candidate's, they are
// taken from it - each path `staging` holds checked out, each it dropped removed - in ONE commit on the candidate, the batch's ref
// moved there and a [`TOOK`] line written; the attempt then runs again ([`super::Attempt::Again`]). A row `staging` has not
// fixed, a row naming any other path, or an `origin` batch, stops the runner as before.
//
// A BISECTION'S PREFIX (its tree not at the batch's ref; 465 T16, lane-53's finding f88) is read against the batch's own candidate
// instead ([`fixed_later`]): where the candidate's tree already holds every row's parts otherwise - a later commit of the chain
// fixed them - the row is no red of the prefix, which is gated alone and never pushed, as a prefix's first-pass hold or refusal is
// (464 T12; the algorithmically easier of the finding's two roads: nothing is committed onto a prefix). WHY: lane-50's attempt 5
// ran the prefix [96a8fa5480], whose first pass refused the duplicate part 039-T168-T168.md; its removal bfc151cb1a lay later in the
// same snapshot, so the candidate never held the part, but the row named no change and the runner stopped.
//
// WHAT IS TAKEN (465 T16, lane-53's finding f89): the parts the row names - its path, and for an archive part the counterpart its
// parenthesis names in the same directory (`... is taken (031-T168-T168.md:3)`) - that the candidate holds and `staging` dropped or
// rewrote; never a part `staging` added (at `staging` 12af4f846e, `archive/tasks-done/` held 036-T71-T71.md and 037-T130-T130.md,
// tick records of tasks the snapshot left open, which the whole directory's scope took). A dropped part is struck from the
// feature's `archive/index.json` in the candidate, so the index names what the tree holds - `staging`'s own index is not taken, as
// it names the parts `staging` added.
//
// WHY: batch lane-50 froze develop at 3b5b56ba21 (2026-12-01, 05:14Z); about 05:15Z the session removed a duplicate archive part
// from `staging`, and attempt 5's first pass refused `push-checks: .../archive/tasks-done/039-T168-T168.md:3: task id T168 is taken`,
// a row naming no change, which stopped the runner; and every resume runs the snapshot the batch froze (`snapshot`'s doc, 464
// T78), so it could never pass. The other road the task line names, ending the batch as superseded once `develop` carries its
// changes clean, waits a whole tier's turn and a new review for a fix that is a spec file's; taking the file keeps the batch, its
// review and its fix-up. The scope is what a row names: an archive part and its counterpart (a duplicate is fixed by removing either
// part) or the one `tasks.md`; a `plan.md` or `spec.md` row is a review's matter and is never taken (the algorithmically easier
// route: those files carry decisions a review judged).

use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_gate_land::land::branches::{self, short, STAGING};
use serde_json::{json, Value};

use super::{git, Lane};
use crate::log;

mod state;

use state::{Desc, Part, Taking};

// The lane log's event of a taking.
pub const TOOK: &str = "spec-taken";

// Whether `p` is a spec file the lane takes: `specs/<feature>/tasks.md` or a part it rolled over into (477 T330), or a file under
// `specs/<feature>/archive/`.
fn spec_file(p: &str) -> bool {
    // the feature's own file, either layout (498 T03)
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

// The spec files row `row` names (the module's doc), as its text writes them: an absolute path's leading `/` dropped, a `:<line>`
// cut, each once; an archive part followed by its counterpart's bare name in parentheses (465 T16).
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

// A BISECTION'S PREFIX (the module's doc, 465 T16): true where batch `id` is a snapshot's, `tree` stands off its ref, and for every
// row of `rows` the candidate at the ref holds some part the row names otherwise than `tree` does, or settles every question the
// gm-questions row refused on (468 T118, [`super::gm_later`]) - a later commit of the chain fixed it, so the row is no red of the
// prefix.
pub(super) fn fixed_later(l: &Lane, id: &str, tree: &Path, rows: &[String]) -> bool {
    if frozen(&log::read(l.common), id).is_none() {
        return false;
    }
    let at = git(
        l.common,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &super::snapshot::red::ref_of(id),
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

// Whether `rows` holds a row and the candidate fixed every one: a part it names `differs` there, or it is the gm-questions row and the
// questions it refused on are `settled` there (468 T118, `gm_later`).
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

// A part `staging` dropped struck from its feature's `archive/index.json` in `tree` (every list naming it): the index's path where
// it changed.
fn struck(tree: &Path, dropped: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // the feature's directory where the path has it, either layout (498 T03)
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

// `part` taken out of every list under `v`; a list it alone filled (a task's parts) dropped with it.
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

// The tip snapshot batch `id` last froze (its `batch` line's, or its last cut's), where its `batch` line is a snapshot's.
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

// THE TAKING (the module's doc): true where the spec files `rows` name were taken from `staging`'s tip onto batch `id`'s candidate
// in the lane's `tree`, its ref moved; false where nothing is taken - the runner stops as before. What is taken is
// [`state::taking`]'s (491 T05).
//
// # Errors
//
// `staging` unreadable, or the line that could not be written.
pub(super) fn took(l: &Lane, id: &str, tree: &Path, rows: &[String]) -> Result<bool, String> {
    let wanted = frozen(&log::read(l.common), id).zip(state::parts(rows));
    let Some((d, parts)) = wanted else {
        return Ok(false);
    };
    let desc = read(l, id, tree, (&d, &parts))?;
    state::taking(&desc).map_or(Ok(false), |t| taken(l, id, tree, &t))
}

// THE READER: `staging`'s tip, whether it holds the frozen tip `d`, whether `tree` stands at batch `id`'s ref, and each part.
fn read(l: &Lane, id: &str, tree: &Path, (d, parts): (&str, &[String])) -> Result<Desc, String> {
    let name = super::snapshot::red::ref_of(id);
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

// THE ACTOR: the tree reset, then the taking `t`, where it has a path, made in ONE commit on the candidate in `tree`, then [`ended`].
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

// The taking's end: the batch's ref moved to the commit made and its [`TOOK`] line written, or the tree put back where the commit
// could not be made (a hook refusing it) and nothing taken.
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
    let name = super::snapshot::red::ref_of(id);
    let _ = git(l.common, &["update-ref", &name, &head]);
    l.append(
        TOOK,
        &json!({"batch": id, "staging": s, "paths": paths, "commit": head}),
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests;
