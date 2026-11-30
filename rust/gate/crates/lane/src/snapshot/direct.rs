//! THE BLOCKING CLASS'S DIRECT ROUTE (feature 461 T232, T228's part 3; the GM 2026-11-29: "if there are e.g. test failures, future
//! runs will catch them and this is blocking EVERYTHING"): where the correctness tier moves `develop` (a green snapshot, or a green
//! prefix of a bisection) over a hand-in of a `[blocking]` task, main is fast-forwarded to `develop`'s new tip at once, not left for
//! the develop-to-main batch. This is what the coordinating session did by hand on 2026-11-29/30 under those words.
//!
//! 1. THE BLOCKING HAND-INS of the move: each commit of the first-parent chain `from`..`to` that a hand-in of the pool's log names
//!    (its `done` line, `handed_in`), whose feature's tasks as `to` holds them tag one of its tasks `[blocking]`
//!    (`l7r_shared::builder_queue::policy::blocking`, T228's tag). None: nothing is done and nothing written.
//! 2. `origin/main` FETCHED (a failure is no stop: the last fetched is read) and asked: already holding `to`, nothing is done; not
//!    an ancestor of `to` (main moved since `staging` took it), NO PUSH - a `direct` line with `pushed` false and its `why`, the
//!    batch landing it as before. Never forced, never a merge: main takes `develop`'s tip or nothing.
//! 3. THE PUSH, `git push origin <to>:refs/heads/main` in the tier's tree (not forced, so origin itself refuses anything but a
//!    fast-forward - a push that loses a race to the lane's own is refused there and recorded, the batch's to land), then THE MIRROR
//!    REFRESHED (`Tier::mirror`; in production `scripts/sync-with-main.sh mirror`, its `mirror_refresh`, 464 T106), and ONE `direct`
//!    line: `tier`, `id`, `develop` (`to`), `main` (what it stood at), `tasks` (`<feature> <tasks>` a blocking hand-in), `pushed`,
//!    and `why` where it did not push, `mirror` (whether the refresh ended clean) where it did.
//!
//! WHAT MAIN TAKES where `develop` holds non-blocking work ahead of the blocking hand-in: `develop`'s whole tip. The tier ran that
//! tip green as one snapshot; a cut at the blocking commit would put on main a commit no check ran alone, and the GM's words accept
//! what a later run catches. The non-blocking changes it carries reach main ungated by the batch's `make done`, as the hand route did.

use std::path::Path;
use std::process::Command;

use l7r_gate_land::land::branches::{self, short, MAIN};
use serde_json::{json, Value};

use super::{chain, line, Tier};
use crate::log;

/// The lane log's event of a direct landing (data-model.md's row).
pub const EVENT: &str = "direct";

/// git in `tree`: its exit 0 and its stdout and stderr joined.
fn git(tree: &Path, args: &[&str]) -> (bool, String) {
    let done = Command::new("git").arg("-C").arg(tree).args(args).output();
    done.map_or((false, String::new()), |o| {
        let mut said = String::from_utf8_lossy(&o.stdout).into_owned();
        said.push_str(&String::from_utf8_lossy(&o.stderr));
        (o.status.success(), said)
    })
}

/// The title of task `id` in a feature's tasks text: the line after `- [ ] <id> ` (or `- [x] `), "" where none is.
fn title<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines()
        .filter_map(|l| {
            ["- [ ] ", "- [x] ", "- [X] "]
                .iter()
                .find_map(|b| l.strip_prefix(b))
        })
        .find_map(|rest| {
            let (head, after) = rest.split_once(' ').unwrap_or((rest, ""));
            (head == id).then_some(after)
        })
        .unwrap_or("")
}

/// Step 1: each hand-in of `chain` whose tasks, as `to` holds them, tag one `[blocking]` - `<feature> <tasks>` and its commit.
fn blocking(
    tree: &Path,
    to: &str,
    chain: &[String],
    hand_ins: &[log::HandIn],
) -> Vec<(String, String)> {
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut out = Vec::new();
    for c in chain {
        let Some(h) = hand_ins.iter().rev().find(|h| log::names(&h.commit, c)) else {
            continue;
        };
        if !texts.iter().any(|(f, _)| *f == h.feature) {
            let text = l7r_shared::speckit::tasks::all_text_at(tree, to, &h.feature);
            texts.push((h.feature.clone(), text));
        }
        let text = texts
            .iter()
            .find(|(f, _)| *f == h.feature)
            .map_or("", |(_, t)| t.as_str());
        if h.tasks
            .iter()
            .any(|t| l7r_shared::builder_queue::policy::blocking(title(text, t)))
        {
            out.push((format!("{} {}", h.feature, h.tasks.join(",")), c.clone()));
        }
    }
    out
}

/// The production push (step 3): `git push origin <to>:refs/heads/main` in `tree`, never forced; `Err` its last line.
///
/// # Errors
///
/// The push's refusal or failure, its last line.
pub fn push(tree: &Path, to: &str) -> Result<(), String> {
    let (ok, said) = git(
        tree,
        &["push", "-q", "origin", &format!("{to}:refs/heads/main")],
    );
    if ok {
        return Ok(());
    }
    let last = said
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("git push failed");
    Err(last.trim().to_owned())
}

/// The production mirror refresh (step 3): `scripts/sync-with-main.sh mirror` in `tree` (its `mirror_refresh`, 464 T106); `Err`
/// its last line.
///
/// # Errors
///
/// The refresh's failure, its last line.
pub fn mirror(tree: &Path) -> Result<(), String> {
    let done = Command::new(tree.join("scripts/sync-with-main.sh"))
        .arg("mirror")
        .current_dir(tree)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if done.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&done.stderr).into_owned();
    Err(err
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("the mirror refresh failed")
        .trim()
        .to_owned())
}

/// The direct route over `develop`'s move `from` -> `to` of snapshot `id` (the module's doc): true where main was pushed to `to`.
///
/// # Errors
///
/// A line that could not be written.
pub(super) fn after(t: &Tier, tree: &Path, id: &str, from: &str, to: &str) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::lines_of(
        &t.common.join(l7r_shared::builder_queue::LOG),
    ));
    let found = blocking(tree, to, &chain(tree, from, to), &hand_ins);
    if found.is_empty() {
        return Ok(false);
    }
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    let main = branches::tip(tree, MAIN)?.unwrap_or_default();
    let ancestor = |a: &str, b: &str| git(tree, &["merge-base", "--is-ancestor", a, b]).0;
    if !main.is_empty() && ancestor(to, &main) {
        return Ok(false);
    }
    let tasks: Vec<&str> = found.iter().map(|(t, _)| t.as_str()).collect();
    let mut fields = json!({"id": id, "develop": to, "main": main, "tasks": tasks});
    let why = if main.is_empty() {
        Some(format!(
            "{MAIN} names no commit - nothing to fast-forward; left to the batch"
        ))
    } else if !ancestor(&main, to) {
        Some(format!(
            "{MAIN} ({}) is not an ancestor of develop ({}) - main moved since staging took it, so no fast-forward; left to the batch",
            short(&main),
            short(to)
        ))
    } else {
        None
    };
    let pushed = match why {
        Some(why) => Err(why),
        None => (t.push)(tree, to)
            .map_err(|e| format!("the push was refused or failed: {e} - left to the batch")),
    };
    fields["pushed"] = Value::from(pushed.is_ok());
    match &pushed {
        Ok(()) => {
            let refreshed = (t.mirror)(tree);
            fields["mirror"] = Value::from(refreshed.is_ok());
            if let Err(e) = refreshed {
                fields["mirror_why"] = Value::from(e);
            }
        }
        Err(why) => fields["why"] = Value::from(why.as_str()),
    }
    line(t.common, EVENT, &fields)?;
    Ok(pushed.is_ok())
}
