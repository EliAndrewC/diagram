//! THE LANE'S LINT HEAD START (feature 468 T73; proposed in 464 T145, the escalation-check of 2026-12-02 against the GM's 462
//! request.md lines 93 and 108: builders do not lint). Every develop-to-main batch from lane-84 to lane-93 went red on lint at attempt
//! 1, and each cost a fix-up builder 30 to 75 minutes, most of it clippy's own mechanical suggestions. So once the attempt has ended
//! and the batch's one fix-up is asked ([`super::owed`]), the lane runs `make lint-fix CRATE=<dir>` (the rustc crate's
//! `lint/fix.rs`: every lint pass with clippy's `--fix`, then the format) over each crate of the attempt's red `lint` and `format`
//! lines, ONE CRATE A CALL, in the batch's own tree - the lane's, never a pool tree - at the base the fix-up's ref holds. What they
//! changed is kept as ONE commit on that base at `l7r_shared::builder_queue::repairs::linted::KEPT<batch>`, one [`EVENT`] line
//! names it, the tree is put back at the base, and the `owed` line and the brief (`make builder-brief KIND=fixup`, 468 T60's head
//! start line) name `git cherry-pick -n <sha>` as the builder's first step: the builder is asked only for what is still red.
//!
//! A DECISION: the commit is a head start, never the fix-up's commit at the batch's ref - the lane cannot tell, short of another
//! gate, that the machine fixes left nothing red, and a commit at the ref is taken as the batch's next attempt. The cost: a batch
//! whose lint clippy fixes whole still waits for a builder, who picks the commit, sees the crates green and hands in.
//!
//! Nothing is made where no crate is red in lint or format, where the tree holds uncommitted tracked changes (the gate's own, never
//! mixed into the head start), or where the fixes changed nothing; each call's output is kept beside the attempt's file
//! (`<attempt>.lint-fix`). A failing call is named on the [`EVENT`] line and the rest still run.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::json;

use l7r_shared::builder_queue::repairs::linted::{EVENT, KEPT};

use crate::attribute::Red;
use crate::runner::run::{git, in_tree, short, Lane};

/// THE CAP ON CRATES A RUN (a GUESS knob, 468 T73): the red crates past it are left to the builder whole. Each crate is two or three
/// clippy passes and a format in the small lane (0.08-0.66 GiB a pass alone, `dev/measurements/2026-11-27/lint-memory/`), run one
/// after another, so the cap bounds the lane's minutes, not its memory; lane-84 to lane-93 were red in 1 to 6 crates. What would
/// move it: a batch red in more crates than this, or a run whose minutes hold the lane up.
pub(in crate::runner::run) const CAP: usize = 8;
/// The environment's word for [`CAP`], a count; unset or unread, [`CAP`].
pub(in crate::runner::run) const CAP_KNOB: &str = "L7R_LANE_LINT_CAP";

/// Each crate of `reds`' red `lint` and `format` lines, once, in order.
pub(in crate::runner::run) fn crates(reds: &[Red]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in reds.iter().flat_map(Red::lint_crates) {
        if !out.contains(c) {
            out.push(c.clone());
        }
    }
    out
}

/// `git` in `tree` with its index at `index`: true where it exited 0, with its stdout.
fn indexed(tree: &Path, index: &Path, args: &[&str]) -> (bool, String) {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(tree)
        .env("GIT_INDEX_FILE", index)
        .args(args);
    l7r_gate_core::spawn::output(&mut c).map_or((false, String::new()), |o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).trim().to_owned(),
        )
    })
}

/// What `tree`'s tracked files hold beyond `base`, as one commit on it (a scratch index, so the tree's own is untouched); none where
/// nothing changed or a step failed.
fn committed(tree: &Path, base: &str, message: &str) -> Option<String> {
    if git(tree, &["diff", "--quiet", "HEAD"]).0 == Some(0) {
        return None;
    }
    let at = git(tree, &["rev-parse", "--git-path", "l7r-lint-fix.index"]).1;
    let index = tree.join(at.trim());
    let made =
        indexed(tree, &index, &["read-tree", base]).0 && indexed(tree, &index, &["add", "-u"]).0;
    let written = made
        .then(|| indexed(tree, &index, &["write-tree"]))
        .filter(|w| w.0);
    let _ = std::fs::remove_file(&index);
    let ident = [
        "-c",
        "user.name=l7r lane",
        "-c",
        "user.email=lane@l7r.invalid",
    ];
    let tree_id = written?.1;
    let args = [
        &ident[..],
        &["commit-tree", &tree_id, "-p", base, "-m", message],
    ]
    .concat();
    let (code, sha, _) = git(tree, &args);
    (code == Some(0)).then(|| sha.trim().to_owned())
}

/// THE HEAD START (the module's doc) for fix-up `r` of batch `id`, over `red` crates of its attempt `attempt` in the lane's `tree`:
/// the words its `owed` line adds, "" where none was made.
///
/// # Errors
///
/// The [`EVENT`] line that could not be written.
pub(in crate::runner::run) fn start(
    l: &Lane,
    (id, r): (&str, &str),
    tree: &Path,
    red: &[String],
    attempt: &str,
) -> Result<String, String> {
    let dirty = !git(tree, &["status", "--porcelain", "--untracked-files=no"])
        .1
        .trim()
        .is_empty();
    if red.is_empty() || dirty {
        return Ok(String::new());
    }
    let base = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    let cap = (l.env)(CAP_KNOB)
        .and_then(|v| v.parse().ok())
        .unwrap_or(CAP);
    let (now, left) = red.split_at(red.len().min(cap));
    let (mut said, mut failed) = (String::new(), Vec::new());
    for c in now {
        let crate_arg = format!("CRATE={c}");
        let out = in_tree(tree, &["--no-print-directory", "lint-fix", &crate_arg], &[])
            .output()
            .ok();
        let code = out.as_ref().and_then(|o| o.status.code()).unwrap_or(-1);
        let both = out
            .map(|o| [o.stdout, o.stderr].concat())
            .unwrap_or_default();
        let text = String::from_utf8_lossy(&both);
        let _ = writeln!(said, "== make lint-fix {crate_arg}: exit {code}\n{text}");
        if code != 0 {
            failed.push(c.clone());
        }
    }
    let _ = std::fs::write(format!("{attempt}.lint-fix"), said);
    let message = format!(
        "lane: clippy --fix and format of {} - the head start of fix-up {r} (batch {id}, 468 T73)",
        now.join(" ")
    );
    let made = committed(tree, &base, &message);
    let _ = git(tree, &["reset", "-q", "--hard", &base]);
    let Some(sha) = made else {
        return Ok(String::new());
    };
    let name = format!("{KEPT}{id}");
    let _ = git(l.common, &["update-ref", &name, &sha]);
    l.append(
        EVENT,
        &json!({"repair": r, "batch": id, "commit": sha, "base": base, "crates": now, "failed": failed, "left": left}),
    )?;
    let rest = if left.is_empty() {
        String::new()
    } else {
        format!(", {} crate(s) past its cap left whole", left.len())
    };
    Ok(format!(
        "; the lane's clippy --fix and format of {} crate(s) committed at {} ({name}{rest}): its builder takes it first - git cherry-pick -n {sha} - and mends only what is still red",
        now.len(),
        short(&sha)
    ))
}
