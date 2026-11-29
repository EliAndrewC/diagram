//! THE TIER REVIEW OF A BATCH (feature 464 T06; FR-012 as amended 2026-11-28, late evening): at the tier `review-tier` names
//! (develop-to-main to start) ONE plan-review dispatch reads the `Decisions:` lists and the code of every change the tier lands,
//! beside lint, coverage and the other standards checks. This module is the command the batch calls (`l7r-gate lane review`,
//! `make tier-review`); its findings log, the classes and the figures are the reviews crate's `tier_review`.
//!
//! - `bundle <batch> [<commit>...]` writes `l7r-lane/reviews/<batch>.md`: the rubric and the reply's form, then a section a change -
//!   its feature and tasks (the pool log's `done` line), its subject, its Decisions list and its diff against its first parent, cut at
//!   [`DIFF_CAP`] - and prints the dispatch (`spec-fidelity`, MODE 4's plan review, one agent over the whole batch). The commits are
//!   the batch's `changes` (the lane's log) where none are named.
//! - `record <batch> <reply> [<commit>...]` records the reviewer's reply: each finding with its class, dependent and occurred
//!   answers, refused whole where any finding is unclassified.
//! - `fixed <batch> <commit>`: the fix-up builder's commit answers every finding still open.
//! - `state <batch>`: `owed`, `red` with its units (`review <id> <class>`, each one a fix-up pass fixes, FR-004) or `green`, exit
//!   0 only on green - what the batch asks before it moves `main` ("`main` moves only on a green batch, the review included").
//!
//! WHY a bundle and a recorded reply, not an agent the binary runs: the gate starts no agent (a review is the session's dispatch,
//! `docs/reviews.md`), and a recorded, parsed reply is what keeps every finding classified ("never a bare count").

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::tier_review::{self, Change, Class, State, FINDING, VERDICT};

use crate::lane::git;
use crate::log;

/// The bundles' directory, in the lane's directory of the git common directory.
pub const DIR: &str = "reviews";
/// A change's diff is cut at this many bytes, the rest named by its `git show` (GUESS knob: a reading aid for one agent's context
/// over a whole batch; the median hand-in's diff is well under it).
pub const DIFF_CAP: usize = 40_000;
/// The agent the dispatch names: the plan review's.
pub const AGENT: &str = "spec-fidelity";

const USAGE: &str = "usage: l7r-gate lane review bundle|state <batch> [<commit>...] | record <batch> <reply-file> [<commit>...] | fixed <batch> <commit> (make tier-review DO=bundle|record|fixed|state BATCH= [REPLY=] [COMMIT=] [COMMITS=])\n";

/// A change as the bundle shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub change: Change,
    pub subject: String,
    /// The `Decisions:` list as the message writes it, from its line to the message's end or its next blank line after an item.
    pub decisions: Option<String>,
    pub diff: String,
}

/// The `Decisions:` list of a commit's `message` (the hand-in's form, `land`'s `hand_in::decisions`): its opening line and the
/// items under it.
#[must_use]
pub fn decisions(message: &str) -> Option<String> {
    let mut lines = message.lines();
    let first = lines
        .by_ref()
        .find(|l| l.trim_start().starts_with("Decisions:"))?;
    let mut out = vec![first.trim().to_owned()];
    // `Decisions: none` (or any words on its line) is the whole list
    if !first
        .trim()
        .trim_start_matches("Decisions:")
        .trim()
        .is_empty()
    {
        return Some(first.trim().to_owned());
    }
    let mut items = false;
    for l in lines {
        let t = l.trim();
        if t.is_empty() {
            if items {
                break;
            }
            continue;
        }
        let item = t.starts_with("- ") || t.starts_with("* ");
        // an item, or a line indented under one, carries the list on
        if !item && !(items && l.starts_with(char::is_whitespace)) {
            break;
        }
        items = true;
        out.push(l.trim_end().to_owned());
    }
    Some(out.join("\n"))
}

/// The batch's changes: `named`, else the `changes` of the lane log's `batch` line for `batch`.
fn commits(common: &Path, batch: &str, named: &[String]) -> Result<Vec<String>, String> {
    if !named.is_empty() {
        return Ok(named.to_vec());
    }
    log::batches(&log::read(common))
        .into_iter()
        .find(|b| b.id == batch)
        .map(|b| b.changes)
        .filter(|c| !c.is_empty())
        .ok_or_else(|| format!("tier review: the lane's log holds no batch {batch} with changes - name its commits\n"))
}

/// Each commit as the review reads it, its feature and tasks from the pool log's hand-ins (none where no `done` line names it).
///
/// # Errors
///
/// A commit `tree`'s objects do not hold.
pub fn shown(common: &Path, tree: &Path, commits: &[String]) -> Result<Vec<Shown>, String> {
    let hand_ins = log::hand_ins(&log::lines_of(&common.join(l7r_shared::builder_queue::LOG)));
    commits
        .iter()
        .map(|c| {
            let full = git(tree, &["rev-parse", "--verify", &format!("{c}^{{commit}}")])
                .map(|s| s.trim().to_owned())
                .ok_or_else(|| format!("tier review: {c} is no commit here\n"))?;
            let message = git(tree, &["log", "-1", "--format=%B", &full]).unwrap_or_default();
            let h = hand_ins.iter().rev().find(|h| log::names(&full, &h.commit));
            let mut diff = git(tree, &["show", "--format=", "--first-parent", "-p", &full])
                .unwrap_or_default();
            if diff.len() > DIFF_CAP {
                let cut = (0..=DIFF_CAP)
                    .rev()
                    .find(|&i| diff.is_char_boundary(i))
                    .unwrap_or(0);
                diff.truncate(cut);
                let _ = write!(
                    diff,
                    "\n[cut at {DIFF_CAP} bytes: the rest is `git show {full}`]\n"
                );
            }
            Ok(Shown {
                change: Change {
                    commit: full.clone(),
                    feature: h.map(|h| h.feature.clone()).unwrap_or_default(),
                    tasks: h.map(|h| h.tasks.clone()).unwrap_or_default(),
                },
                subject: message.lines().next().unwrap_or_default().to_owned(),
                decisions: decisions(&message),
                diff,
            })
        })
        .collect()
}

/// The bundle's text (the module's doc).
#[must_use]
pub fn text(batch: &str, shown: &[Shown]) -> String {
    let mut out = format!("# The tier review of batch {batch}\n\n");
    let _ = writeln!(out, "MODE 4 (plan review), batched (feature 464 T06; FR-012 as amended 2026-11-28): no builder of these {} change(s) wrote a plan section; each commit's `Decisions:` list stands in its place. Judge each list and the code against the task line it names (read the task's line in its feature's tasks.md, and the spec it cites). Find what is WRONG - a defect, a decision the task line or the GM's words do not allow - never a difference of taste.\n", shown.len());
    out.push_str("Classify every finding, one line each, exactly so:\n\n");
    let _ = writeln!(out, "    {FINDING}<commit, 7 or more hex> | <class> | dependent: yes|no | occurred: yes|no | <what is wrong and the fix>\n");
    out.push_str("The class, one of:\n");
    for c in Class::ALL {
        let _ = writeln!(out, "- `{}`: {}", c.word(), c.means());
    }
    out.push_str("\n`dependent`: yes where a change built on this one (here or since) had to change with the fix. `occurred`: yes where the wrong case has already happened in the record, not only could. End the reply with ONE line ");
    let _ = writeln!(
        out,
        "`{VERDICT} CLEAR` (no finding line) or `{VERDICT} FINDINGS`.\n"
    );
    for s in shown {
        let c = &s.change;
        let _ = writeln!(
            out,
            "## {} - {}\n",
            &c.commit[..c.commit.len().min(10)],
            s.subject
        );
        let tasks = if c.tasks.is_empty() {
            "(no hand-in names it)".to_owned()
        } else {
            c.tasks.join(", ")
        };
        let feature = if c.feature.is_empty() {
            "-"
        } else {
            &c.feature
        };
        let _ = writeln!(out, "Feature {feature}, tasks {tasks}.\n");
        match &s.decisions {
            Some(d) => {
                let _ = writeln!(out, "{d}\n");
            }
            None => out.push_str("(no Decisions: list in the message)\n\n"),
        }
        let _ = writeln!(out, "```diff\n{}\n```\n", s.diff.trim_end());
    }
    out
}

/// The bundle's file for `batch` under `common`.
#[must_use]
pub fn bundle_path(common: &Path, batch: &str) -> PathBuf {
    common.join(log::DIR).join(DIR).join(format!("{batch}.md"))
}

/// `l7r-gate lane review <args>` (the module's doc) in the clone `common`, the commits read in `tree`.
#[must_use]
pub fn cli(args: &[&str], common: &Path, tree: &Path, now: &str) -> Reply {
    let rest = |n: usize| {
        args.get(n..)
            .unwrap_or_default()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    };
    let said = match args {
        ["bundle", batch, ..] => bundle(common, tree, batch, &rest(2)),
        ["record", batch, reply, ..] => {
            record(common, tree, now, batch, Path::new(reply), &rest(3))
        }
        ["fixed", batch, commit] => tier_review::fixed(common, now, batch, commit).map(|ids| {
            (
                format!(
                    "tier review: {batch}'s findings {} answered by {commit}\n",
                    ids.join(", ")
                ),
                0,
            )
        }),
        ["state", batch] => Ok(state(common, batch)),
        _ => return out(String::new(), USAGE.to_owned(), 2),
    };
    match said {
        Ok((text, code)) => out(text, String::new(), code),
        Err(e) => out(String::new(), e, 1),
    }
}

/// The bundle of `batch` written (the module's doc): its file, its changes and those with a Decisions list - what the command and the
/// snapshot batch's ask (464 T09, `runner::run::snapshot::review`) both say.
///
/// # Errors
///
/// No commits to read, a commit the tree does not hold, or the file that cannot be written.
pub fn write_bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    named: &[String],
) -> Result<(PathBuf, usize, usize), String> {
    let shown = shown(common, tree, &commits(common, batch, named)?)?;
    let file = bundle_path(common, batch);
    std::fs::create_dir_all(file.parent().unwrap_or(common))
        .and_then(|()| std::fs::write(&file, text(batch, &shown)))
        .map_err(|e| format!("tier review: {}: {e}\n", file.display()))?;
    let listed = shown.iter().filter(|s| s.decisions.is_some()).count();
    Ok((file, shown.len(), listed))
}

fn bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    named: &[String],
) -> Result<(String, i32), String> {
    let (file, count, listed) = write_bundle(common, tree, batch, named)?;
    Ok((format!(
        "tier review: {count} change(s), {listed} with a Decisions list, bundled at {}\n  dispatch ONE `{AGENT}` agent (run_in_background), its prompt: `MODE 4, batched: read {} and reply as it says`; save its reply to a file, then\n  make tier-review DO=record BATCH={batch} REPLY=<the reply's file>\n",
        file.display(),
        file.display()
    ), 0))
}

fn record(
    common: &Path,
    tree: &Path,
    now: &str,
    batch: &str,
    reply: &Path,
    named: &[String],
) -> Result<(String, i32), String> {
    let text = std::fs::read_to_string(reply)
        .map_err(|e| format!("tier review: {}: {e}\n", reply.display()))?;
    let changes: Vec<Change> = shown(common, tree, &commits(common, batch, named)?)?
        .into_iter()
        .map(|s| s.change)
        .collect();
    let ids = tier_review::record(common, now, batch, &changes, &text)?;
    if ids.is_empty() {
        return Ok((format!("tier review: {batch} CLEAR - recorded\n"), 0));
    }
    Ok((format!(
        "tier review: {batch} has {} finding(s), {} - a red of the tier, the batch's fix-up builder's to fix (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>\n",
        ids.len(),
        ids.join(", ")
    ), 0))
}

/// `state`'s line and exit: 0 green, 1 red, 3 owed.
fn state(common: &Path, batch: &str) -> (String, i32) {
    match tier_review::state(&tier_review::read(common), batch) {
        State::Owed => (
            format!("tier review: {batch} owed - make tier-review DO=bundle BATCH={batch}\n"),
            3,
        ),
        s @ State::Red(_) => (
            format!("tier review: {batch} red - {}\n", s.units().join("; ")),
            1,
        ),
        State::Green => (format!("tier review: {batch} green\n"), 0),
    }
}

fn out(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
