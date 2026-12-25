// The fix-up merged into `staging` by the builder who wrote it: the batch as carried with its fix-up, merged by the fix-up's own
// hand-in while the batch is checked again. Left to the taking of main after the landing, a fix-up is what most often stops that
// taking in conflict, and `staging` lacks main until someone resolves it; the one who can do so soonest is the builder who wrote
// the fix.
//
// The batch never waits on it: the batch's ref is moved and the fix-up's `done` line written first, whatever the merge comes to,
// and main is still taken after the landing. It is asked only where the hand-in's base is `staging`.
//
// 1. Merged ([`first`]) by the taking's own rules (`take_main::merge_as`), a lost swap merged again, [`TAKE_TRIES`] merges at most:
//    exit 0, the tree freed.
// 2. Not merged for any reason but a conflict: said, exit 0, the tree freed, the merge left to the taking of main.
// 3. A conflict: left in the tree, held, exit [`OWED`], the files and the command named. The builder resolves it and runs the same
//    command ([`again`]), which the mark in the tree (`stopped_merge.rs`) sends here. The resolution is committed as the merge and
//    `staging` moved by the integrate repair's own steps (`integrate::swapped`), its `done` line marked `staged`, so that the next
//    snapshot's tier review reads a merge resolved by hand.
//
// A builder that ends with the merge stopped leaves it to the taking of main: its tree's release puts it back.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree::stopped_merge::{Owed, OWED};
use l7r_lane::repair_type::Repair;
use l7r_queue::builder_queue::repairs::FIXUP;

use super::super::super::branches::{self, short, Swap, STAGING};
use super::super::super::keep;
use super::super::super::take_main::{merge_as, Sides, TAKE_TRIES};
use super::super::super::unfinished::{git, git_dir};
use super::super::staged::between;
use super::super::{integrate, io, must, said, stepped};
use super::{settle, MESSAGE};

// What the merge came to.
enum End {
    // `staging` moved to this merge commit.
    Merged(String),
    // `staging` held the fix-up already.
    Held,
    // Not made, and why: left to the taking of main.
    Not(String),
    // Left in the tree, these files in conflict.
    Stopped(Vec<String>),
}

// Whether `staging` at `tip` holds the fix-up.
fn holds(tree: &Path, owed: &Owed, tip: &str) -> Result<bool, String> {
    Ok(git(tree, &["merge-base", "--is-ancestor", &owed.commit, tip])?.0 == 0)
}

fn subject(owed: &Owed, tip: &str) -> String {
    format!(
        "take fix-up: batch {}'s {} {} merged into staging {}",
        owed.batch,
        owed.repair,
        short(&owed.commit),
        short(tip)
    )
}

// The fix-up merged onto `staging`'s tip and `staging` moved there.
fn made(tree: &Path, owed: &Owed) -> Result<End, String> {
    for _ in 0..TAKE_TRIES {
        let Some(tip) = branches::tip(tree, STAGING)? else {
            return Ok(End::Not(format!("{STAGING} does not exist")));
        };
        if holds(tree, owed, &tip)? {
            return Ok(End::Held);
        }
        let sides = Sides {
            taken: "the fix-up",
            onto: "staging",
        };
        match merge_as(tree, &owed.commit, &tip, &subject(owed, &tip), sides)? {
            Ok((to, _)) => {
                between();
                if branches::advance(tree, STAGING, &to, &tip)? == Swap::Moved {
                    return Ok(End::Merged(to));
                }
            }
            // the tree is back at the tip: the same merge again, its conflict kept
            Err(stops) => {
                let (left, _) = keep::merge(tree, &owed.commit)?;
                let not = End::Not(stops.join("; "));
                let left = Some(left).filter(|l| !l.is_empty());
                return Ok(left.map_or(not, End::Stopped));
            }
        }
    }
    Ok(End::Not(format!(
        "staging moved under each of {TAKE_TRIES} merges"
    )))
}

// The fix-up `owed`, the batch's already, merged (the module's doc, 1 to 3): the hand-in's reply, the tree freed but on a conflict.
// PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.merged_at_hand_in, FIXUP_MERGED_BY_ITS_BUILDER.batch_never_waits, FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders, FIXUP_MERGED_BY_ITS_BUILDER.main_taken_as_backstop
pub fn first(f: &Found, owed: &Owed) -> Result<Reply, String> {
    let tree = f.tree();
    let began = SystemTime::now();
    let end = made(tree, owed).unwrap_or_else(End::Not);
    let code = match end {
        End::Merged(_) | End::Held => 0,
        End::Not(_) => 1,
        End::Stopped(_) => OWED,
    };
    stepped(f, "carry", began, code);
    let words = match end {
        End::Stopped(paths) => {
            f.conflicted(&paths);
            let at = tree.display();
            return Ok(said(format!("hand-in: HANDED IN - fix-up {} is batch {}'s, which goes on without you. ONE STEP IS LEFT: its merge into staging stops in conflict, left in {at}: {} - resolve each by hand and `git -C {at} add -- <path>`, then run the same command again: {}\n", owed.repair, owed.batch, paths.join(", "), f.command()), OWED));
        }
        End::Merged(to) => format!("merged into staging as {}", short(&to)),
        End::Held => "staging holds it already".to_owned(),
        End::Not(why) => format!("NOT merged into staging ({why}) - left to the taking of main once the batch lands, nothing owed"),
    };
    ended(f, owed, &words)
}

// The tree put back at the fix-up's commit and freed, `words` what became of the merge.
fn ended(f: &Found, owed: &Owed, words: &str) -> Result<Reply, String> {
    let tree = f.tree();
    must(tree, &["reset", "-q", "--hard"])?;
    must(tree, &["checkout", "-q", "--detach", &owed.commit])?;
    let at = format!("refs/l7r/batch/{}", owed.batch);
    let mut kept = f.fixed_end(&owed.commit, &at);
    kept.stdout = format!("hand-in: the fix-up {words}\n{}", kept.stdout);
    Ok(kept)
}

// The command run again in the tree the merge stopped in (the module's doc, 3).
pub fn again(f: &Found, owed: &Owed) -> Result<Reply, String> {
    let tree = f.tree();
    if holds(tree, owed, STAGING)? {
        return ended(f, owed, "staging holds it already");
    }
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let standing = git_dir(tree)?.join("MERGE_HEAD");
    let merging = std::fs::read(&standing).ok();
    let clean = must(tree, &["status", "--porcelain"])?.is_empty();
    // the merge undone by hand, or a run cut short: made from the start, never read as resolved with the fix left out
    if clean && merging.is_none() && (head == owed.commit || on_staging(tree, &head)?) {
        return first(f, owed);
    }
    if !on_staging(tree, &head)? {
        return Ok(said(format!("hand-in: refused - nothing done: fix-up {}'s merge is committed by this command on staging's chain, and {}'s HEAD {} is not on it - a commit made by hand stands there. Put its work back uncommitted on staging's commit it stands on (git -C {} reset -q --soft <that commit>), then run it again: {}\n", owed.repair, tree.display(), short(&head), tree.display(), f.command()), 2));
    }
    // the tree's own refusals ask for no merge in progress; a refusal leaves one standing, so that it can still be aborted and a
    // resolution to `staging`'s side whole, which changes no file, is still read as one
    if merging.is_some() {
        must(tree, &["merge", "--quit"])?;
    }
    if let Some(why) = (!clean).then(|| f.unfit()).flatten() {
        if let Some(kept) = &merging {
            io(std::fs::write(&standing, kept))?;
        }
        return Ok(said(why, 2));
    }
    settle(f)?;
    let message = git_dir(tree)?.join(MESSAGE);
    let text = format!(
        "{}, its conflict resolved\n\n{}",
        subject(owed, &head),
        f.message()
    );
    io(std::fs::write(&message, text))?;
    let repair = Repair {
        id: owed.repair.clone(),
        kind: FIXUP.to_owned(),
        why: FIXUP.to_owned(),
        main: owed.commit.clone(),
        ..Repair::default()
    };
    integrate::swapped(f, &repair, head, &message)
}

// Whether `head` stands on `staging`'s chain.
fn on_staging(tree: &Path, head: &str) -> Result<bool, String> {
    Ok(git(tree, &["merge-base", "--is-ancestor", head, STAGING])?.0 == 0)
}
