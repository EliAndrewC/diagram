//! A PULL OF MAIN KEEPS NO CLOSED TASK'S STALE STUB (468 T74): `l7r-gate land --pull-stubs <before>`, run by
//! `scripts/sync-with-main.sh` after each pull of main (sync-in's, take-tip's and the push's locked pull), `<before>` the clone's HEAD
//! before it. Where that pull made a merge commit - HEAD's first parent `<before>`, a second beside it - each `specs/*/plan.md` either
//! parent changed loses the unfilled stub of each task a parent holds closed in its tasks.md (and archive) and holds no section of
//! ([`super::taken::stale_stubs`]), the file committed on its own; a plan.md with uncommitted edits is left. Nothing merged, a
//! fast-forward, or nothing stale: nothing done, nothing said.
//!
//! WHY: 468 T72 kept a withdrawn box withdrawn in the pulls' tasks driver, but a side that filed the task open still brought its
//! stub, which plan.md's text merge kept - T70's 470 T35 case, whose 29-line stub of 468 T67 was put back by hand on a hand-in, where
//! `unstubbed` now drops it. A merge DRIVER cannot do it: git runs one only where both sides changed the file, and measured on
//! 2026-12-02 (a real `git merge` with a `plan` driver defined, the clone's side filing T67's stub, main's withdrawing T67 and leaving
//! plan.md alone) git took the clone's plan.md whole, stub and all, and never ran it. So the rule reads the merge as made, from its
//! commit's parents. Label: the algorithmically easier route (the record is silent); a commit of its own, never an amended merge (no
//! history is rewritten). A pull that stops in conflict makes no merge commit and is left to its resolver, as before.

use std::path::Path;

use l7r_gate_core::Reply;

use super::super::unfinished::lines;
use super::{git, plan_file, taken};

/// `land --pull-stubs <before>` in `root` (the module's doc): exit 0 whatever it found - a step after a pull never fails it - with
/// one line naming what it committed, or a reason on stderr where git failed.
pub(in crate::land) fn cli(root: &Path, before: &str) -> Reply {
    match run(root, before) {
        Ok(said) => Reply {
            stdout: said.map_or_else(String::new, |s| format!("{s}\n")),
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("land --pull-stubs: nothing dropped - {why}\n"),
            code: 0,
        },
    }
}

fn run(root: &Path, before: &str) -> Result<Option<String>, String> {
    let rev = |r: &str| -> Result<Option<String>, String> {
        let (rc, out) = git(
            root,
            &["rev-parse", "-q", "--verify", &format!("{r}^{{commit}}")],
        )?;
        Ok((rc == 0).then(|| out.trim().to_owned()))
    };
    let (Some(ours), Some(theirs)) = (rev("HEAD^1")?, rev("HEAD^2")?) else {
        return Ok(None);
    };
    if rev(before)?.as_deref() != Some(ours.as_str()) {
        return Ok(None);
    }
    let changed = |p: &str| -> Result<Vec<String>, String> {
        Ok(lines(
            &git(root, &["diff", "--no-renames", "--name-only", p, "HEAD"])?.1,
        ))
    };
    let mut paths: Vec<String> = changed(&ours)?;
    paths.extend(changed(&theirs)?);
    // plan.md, or a rolled-over part of it (477 T329), each read by itself on each side
    paths.retain(|p| plan_file(p));
    paths.sort();
    paths.dedup();
    let show = |r: &str, p: &str| -> Result<String, String> {
        let (rc, out) = git(root, &["show", &format!("{r}:{p}")])?;
        Ok(if rc == 0 { out } else { String::new() })
    };
    let (mut done, mut said) = (Vec::new(), Vec::new());
    for path in &paths {
        // the clone's own uncommitted edit of it (take-tip's kept work) is never touched
        if git(root, &["diff", "--quiet", "HEAD", "--", path])?.0 != 0 {
            continue;
        }
        // the feature's directory, `specs/<feature>/`, the file's own or its part's
        let dir: String = path.split_inclusive('/').take(2).collect();
        let dir = dir.as_str();
        let side = |r: &str| -> Result<(String, String), String> {
            Ok((show(r, path)?, taken::held_at(root, r, dir)?))
        };
        let ((op, ot), (tp, tt)) = (side(&ours)?, side(&theirs)?);
        let (kept, ids) = taken::stale_stubs(&show("HEAD", path)?, [(&op, &ot), (&tp, &tt)]);
        if ids.is_empty() {
            continue;
        }
        std::fs::write(root.join(path), kept).map_err(super::super::io)?;
        said.push(format!("{path} ({})", ids.join(", ")));
        done.push(path.as_str());
    }
    if done.is_empty() {
        return Ok(None);
    }
    let msg = format!(
        "468 T74: the pull's stale stubs of closed tasks dropped - {}",
        said.join("; ")
    );
    let mut args = vec!["commit", "-q", "--no-verify", "-m", &msg, "--"];
    args.extend(&done);
    let (rc, out) = git(root, &args)?;
    if rc != 0 {
        return Err(format!("the commit failed: {}", lines(&out).join(" | ")));
    }
    Ok(Some(format!("sync-with-main: {msg}")))
}

#[cfg(test)]
mod tests;
