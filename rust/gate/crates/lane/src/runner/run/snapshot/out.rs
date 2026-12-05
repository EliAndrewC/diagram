//! A HOLD THAT HOLDS ITS CHANGES OUT (feature 468 T164; the GM 2026-12-05: a lane batch lands every change its stop does not touch):
//! where every change a first-pass hold names waits on an ORDERING row (`attribute::Refusal::Held`'s `out`: a tick refused while the
//! round arbiter's tooling fix is open), the batch is not cut at the first held change - which held back every change after it in
//! develop's chain - but formed again WITHOUT the held changes and those built on them, and the rest run in the same batch.
//!
//! The candidate is made again on `origin/main`: each first-parent commit of the batch's ref past main picked onto it in chain order
//! (`git cherry-pick`, which keeps the author's time and subject the carried rule reads, so `builder_done::held_by` reads each
//! landed change as main holding it, and the landing's own carry finds it held), but the held changes. A change whose pick stops
//! without them is BUILT ON THEM: its pick aborted, it is held out with them - the algorithmically easier reading of "built on" (a
//! later change resting on a held one's lines), measured by git rather than guessed. A merge of the chain (a taking of main, or the
//! candidate's own merge of main) is not picked: what it brings `origin/main` holds. Nothing is reverted, on the candidate or on
//! `staging`: the held changes stay on `staging` and `develop` with their done refs, and the taking of main after the push merges the
//! landed copies onto them, so the next snapshot's batch forms with the held changes alone.
//!
//! The `held-out` line of the batch names the held changes, those built on them and the candidate's new tip; the batch's end says the
//! changes it landed past, in place of the cut's line ([`said`]).
//!
//! THE PICKED COPIES ARE READ AS THEIR CHANGES (468 T170): the `held-out` line pairs each commit picked with its copy (`picked`), and
//! [`origin_of`] follows a copy back through every hold-out of the batch to the commit it was picked from, so a red after a hold-out is
//! bisected over the copies as over the changes they carry - each prefix landed by its hand-ins, the failing copy ejected as its change
//! - where the copies' shas, which no hand-in names, ended the batch on a commit the tier read as one it cannot eject.
//!
//! AN EJECTION WHOSE REVERT ON STAGING CANNOT BE MADE (468 T175, `red::eject_twice`; lane-170's r224 ended the batch with nothing
//! landed): its integrate repair filed, the change is held out the same way - a placed red's or a land refusal's alike - and the rest
//! runs again. A copy an earlier hold-out picked is held, and named built on, as the change it was picked from ([`origin_of`]).
//!
//! Left for 468 T176 (filed): a hold of a task or a filing still cuts the batch, and a revert made on `staging` but not on the
//! candidate still ends it.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{git, named, HandIn, Lane};
use super::red::ref_of;

/// The lane log's event of a hold-out.
pub const HELD_OUT: &str = "held-out";

/// The candidate of batch `id` in `tree` made again on `origin/main` without the `held` commits and those built on them, its ref moved
/// there and the `held-out` line written; returns the commits built on them (each whose pick stopped), in chain order.
///
/// # Errors
///
/// A line that could not be written.
pub(in crate::runner::run) fn hold_out(
    l: &Lane,
    id: &str,
    tree: &Path,
    held: &[String],
) -> Result<Vec<String>, String> {
    let name = ref_of(id);
    let tip = git(l.common, &["rev-parse", "--verify", "-q", &name]).1;
    let tip = tip.trim();
    let chain = git(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            &format!("origin/main..{tip}"),
        ],
    )
    .1;
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
    let mut built_on: Vec<String> = Vec::new();
    // each commit picked and its copy (468 T170, [`origin_of`])
    let mut picked: Vec<[String; 2]> = Vec::new();
    // a copy an earlier hold-out of the batch picked is read as its change (468 T175): held by its change's sha, built on as it
    let lines = crate::log::read(l.common);
    for c in chain.lines() {
        let merge = git(tree, &["rev-parse", "-q", "--verify", &format!("{c}^2")]).0 == Some(0);
        let from = origin_of(&lines, id, c);
        if merge || held.contains(&from) {
            continue;
        }
        let pick = git(
            tree,
            &[
                "cherry-pick",
                "--allow-empty",
                "--keep-redundant-commits",
                c,
            ],
        );
        if pick.0 == Some(0) {
            picked.push([
                c.to_owned(),
                git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned(),
            ]);
        } else {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard"]);
            built_on.push(from);
        }
    }
    let candidate = git(tree, &["rev-parse", "HEAD"]).1;
    let candidate = candidate.trim();
    git(l.common, &["update-ref", &name, candidate]);
    l.append(
        HELD_OUT,
        &json!({"batch": id, "held": held, "built_on": built_on, "picked": picked, "candidate": candidate, "at": (l.now)()}),
    )?;
    Ok(built_on)
}

/// The commit batch `id`'s copy `sha` was picked from by its hold-outs (`lines`, the lane's log), followed back through each, newest
/// first; `sha` itself where no hold-out picked it.
pub(in crate::runner::run) fn origin_of(lines: &[Value], id: &str, sha: &str) -> String {
    lines
        .iter()
        .rev()
        .filter(|x| x["event"] == HELD_OUT && x["batch"] == id)
        .flat_map(|x| x["picked"].as_array().into_iter().flatten())
        .fold(sha.to_owned(), |at, p| {
            match (p[0].as_str(), p[1].as_str()) {
                (Some(old), Some(new)) if new == at => old.to_owned(),
                _ => at,
            }
        })
}

/// The batch's line where a hold-out let it land past `held` (its rows and commands, and the attempt file that refused them).
pub(in crate::runner::run) fn said(
    id: &str,
    held: &[HandIn],
    rows: &[String],
    land: &str,
    attempt: &str,
) -> String {
    let set: Vec<&HandIn> = held.iter().collect();
    format!(
        "lane: batch {id} landed with {} held out ({}) - left on develop for the next snapshot's batch, which forms as the hold clears{land}: {attempt}",
        named(&set),
        rows.join("; ")
    )
}
