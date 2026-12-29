// The tools' own commits that no filing has brought onto `staging` yet, filed alone. A tool that commits on the coordinator's tree
// keeps its commit by ref at once (`karo_gate_reviews::reviews::clone_kept`). A filing of the clone brings it along where nothing
// stops. Two cases are left, and neither may lose the commit (526 T37, two rulings of 2026-12-24):
// - the filing stopped on something else the clone holds, another commit's text or a check it fails;
// - the clone has since been checked out elsewhere, so its HEAD no longer holds the commit.
//
// In both the commit is picked alone onto `staging`'s tip in a scratch tree and filed by the filing's own steps, its checks and its
// swap. A commit that stops there too keeps its ref, is named with why, and is tried again by the next filing.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_reviews::reviews::clone_kept;

use super::super::branches::{self, short, STAGING};
use super::super::carry::pick::filing_held;
use super::super::scratch_tree;
use super::super::unfinished::git;
use super::{filed_aside, held::Held, must, replay, Door};

// The clone's filing ([`super::filing`]), then every commit still kept: let go where the filing took it, else filed alone.
// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept
pub(super) fn filing(tree: &Path, made: bool, between: Option<&dyn Fn()>) -> Result<Reply, String> {
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let mut reply = super::filing(tree, made, between, Door::Clone)?;
    for sha in clone_kept::every(tree) {
        if git(tree, &["merge-base", "--is-ancestor", &sha, &head])?.0 == 0 {
            if reply.code == 0 {
                clone_kept::let_go(tree, &sha);
                continue;
            }
            // the one commit the clone had to file is what stopped: alone it would stop again
            if replay::own(tree, &head, STAGING)? == [sha.as_str()] {
                continue;
            }
        }
        let subject = must(tree, &["log", "-1", "--format=%s", &sha])?;
        match alone(tree, &sha)? {
            Ok(at) => {
                clone_kept::let_go(tree, &sha);
                if let Some(at) = at {
                    let _ = writeln!(
                        reply.stdout,
                        "file-staged: a tool's commit {} ({subject}) filed alone onto {STAGING}, now {}",
                        short(&sha),
                        short(&at)
                    );
                }
            }
            Err(why) => {
                let _ = writeln!(
                    reply.stderr,
                    "file-staged: a tool's commit {} ({subject}) is NOT on {STAGING}: {why} - kept, and tried again by the next make file-staged; not wanted: git update-ref -d {}{sha}",
                    short(&sha),
                    clone_kept::PREFIX
                );
            }
        }
    }
    left(tree, &head, &mut reply)?;
    Ok(reply)
}

// PROCESS: GUESS - how many left commits one line names; the rest are counted. Unresearched.
const NAMED: usize = 3;

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept
// The commits a checkout took the tree off ([`clone_kept::LEFT`]), after the filing of `head`: one that `staging` now holds let go, the
// others named in one line of `reply` with the command that takes each back and the one that drops it. None is filed: a hand may have
// left it on purpose. One that `head` still holds is the filing's own to report.
fn left(tree: &Path, head: &str, reply: &mut Reply) -> Result<(), String> {
    let mut standing = Vec::new();
    for sha in clone_kept::under(tree, clone_kept::LEFT) {
        let on_head = git(tree, &["merge-base", "--is-ancestor", &sha, head])?.0 == 0;
        let held = !replay::own(tree, &sha, STAGING)?.contains(&sha);
        if held || (on_head && reply.code == 0) {
            clone_kept::drop_ref(tree, clone_kept::LEFT, &sha);
        } else if !on_head {
            let subject = must(tree, &["log", "-1", "--format=%s", &sha])?;
            standing.push(format!("{sha} ({subject})"));
        }
    }
    if standing.is_empty() {
        return Ok(());
    }
    let n = standing.len();
    standing.truncate(NAMED);
    let more = if n > NAMED {
        format!("; and {} more", n - NAMED)
    } else {
        String::new()
    };
    let at = clone_kept::LEFT;
    let _ = writeln!(
        reply.stderr,
        "file-staged: {n} commit(s) a checkout left that {STAGING} lacks, kept under {at} and NOT filed: {}{more} - wanted: git cherry-pick <id>, then make file-staged COMMITTED=1; not wanted: git update-ref -d {at}<id>",
        standing.join("; ")
    );
    Ok(())
}

// The commit `sha` alone brought onto `staging`: the new tip, none where `staging` holds its change already; or why it stops.
fn alone(tree: &Path, sha: &str) -> Result<Result<Option<String>, String>, String> {
    let tip = must(tree, &["rev-parse", STAGING])?;
    if filing_held(tree, sha, &tip)? {
        return Ok(Ok(None));
    }
    let aside = scratch_tree::standing(tree, &tip)?;
    let picked = replay::picked(aside.at(), sha, &tip)?;
    let at = must(aside.at(), &["rev-parse", "HEAD"])?;
    drop(aside);
    if let Err(stop) = picked {
        return Ok(Err(stop.said().join("; ")));
    }
    if at == tip {
        return Ok(Ok(None));
    }
    Ok(match filed_aside(tree, &at, None, Door::Clone)?.0 {
        Err(stop) => Err(stop.said().join("; ")),
        Ok(d) if d.held.is_empty() => Ok(branches::tip(tree, STAGING)?),
        Ok(d) => Err(format!("held back, {}", Held::said_all(&d.held))),
    })
}
