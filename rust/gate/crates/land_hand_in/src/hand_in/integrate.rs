// An integrate repair handed in: the end of a builder briefed for a repair of what stands on `staging` (`make builder-brief ...
// REPAIR=r<n>`; the entry is read from its brief's line of the pool's log, never named by the builder). Its tree was handed out at
// `staging`'s tip, with the conflict kept where there is one (`land --keep`, `keep.rs`). What it commits depends on the entry:
//
// - `why` `main` with a tip of main (`Repair::main`): main could not be merged into `staging` without a conflict. The builder's
//   resolved tree is committed as a merge, its parents `staging`'s tip and that tip of main, so `staging` holds main and the entry
//   closes by the queue's own rule.
// - Any other entry this module serves ([`serves`]), such as a merge of main that is on `staging` already and red, or a revert that
//   could not be made and is made here by hand: the work is one ordinary commit on the tree's HEAD.
//
// Then `staging` is moved to the commit by the swap (`branches::advance`, the one function that moves it).
//
// The base is the tree's HEAD, not what the knob `hand-in-base` or the registry's recorded start says, since the handout stood the
// tree at `staging`'s tip. A HEAD that is not on `staging`'s chain is a commit made by hand and is refused, unless it is the tree's
// own base as the lane made it; that work is first committed there and carried onto `staging`'s tip ([`based`]). The steps:
//
// 1. The entry must still be open as the queue reads it (`repairs::open`), else the hand-in is refused with nothing done.
// 2. The operation left in progress in the tree ([`OPS`]) is quit, which keeps the index, the files and any unmerged path. The
//    commit's parents come from the entry and never from git's marker, so a builder who aborted or finished the merge by hand hands
//    in the same merge.
// 3. The tree's own refusals are asked (`Found::unfit`: an unmerged path, a conflict's markers, nothing to commit, a guard file
//    with no `GUARD=`), but not `Found::unready`'s last ask, a done commit of the tasks not yet carried: a `revert` entry is held
//    under the failing change's task, whose done commit stands uncarried because its own repair builds on it.
// 4. No first pass is asked: [`super::pass`] needs a spec directory, which a `main` entry has none of, and its rule for a repair's
//    review would read a revert's record, put back unchanged, as a section owing its review. What is asked is the commit message's
//    Decisions list (`decisions::refusal`), which the promotion of develop to main reviews, and the rule a changed exit owes
//    (`process_exits.rs`).
// 5. The work is committed (`git commit-tree`, the parents named) and `staging` moved by the swap. A lost swap carries the commit
//    onto the tip that stands, at most `HAND_IN_TRIES` times: a merge by merging it in uncommitted (`keep::merge`), a plain commit
//    by the no-commit carry (`carry::apply`). A carry that stops is left in the tree for the builder, the commit kept at the
//    scratch ref, and the next run commits the resolution on the new tip; one refused or not verified puts the work back
//    uncommitted on the old HEAD. Where a carried commit's code meets the tip's change it is compiled there first, and a red is
//    left to mend (`crossed.rs`).
// 6. It is kept (`Found::integrated`): a `done` line naming the entry it answers, with no done ref and no `handed_in`, since the
//    commit already stands on `staging`, where the correctness tier reads it. The tree is released.

use std::path::Path;
use std::time::SystemTime;

use l7r_base::builder_pool;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_queue::builder_queue::repairs::{self, staged::MAIN_KEY, staged::WHY_ON_TOP, Repair};

use super::super::branches::{self, short, Swap, STAGING};
use super::super::carry::apply::{apply, Applied};
use super::super::keep;
use super::super::unfinished::{git, git_dir, lines};
use super::staged::{between, HAND_IN_TRIES};
use super::{
    crossed, decisions, io, lined, must, process_exits, said, scratch_ref, stepped, Asked,
};

// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "l7r-integrate-message";

// The operations a handout (`land --keep`) or a carry below leaves in progress, by marker, quit before the commit (step 2).
const OPS: [(&str, &str); 3] = [
    ("MERGE_HEAD", "merge"),
    ("REVERT_HEAD", "revert"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
];

// Whether `r` is an entry this hand-in serves: an integrate repair whose `why` is `main`, `revert` or `on-top`, or the repair of a
// batch red by itself, which is handed in as a red merge's is; and a repair that names no task, which the queue holds under `main`
// too, its change and its fix one ordinary commit on `staging`.
fn serves(r: &Repair) -> bool {
    (r.kind == repairs::INTEGRATE
        && (r.why == "main" || r.why == "revert" || r.why == WHY_ON_TOP || r.alone()))
        || r.key == MAIN_KEY
}

// Whether the tree's builder was briefed for an integrate repair this module hands in: held under [`MAIN_KEY`], or briefed for an
// open entry it serves.
pub(super) fn is(f: &Found) -> bool {
    f.feature() == MAIN_KEY || entry(f).is_some()
}

// The open entry the tree's brief names, where this module serves it.
fn entry(f: &Found) -> Option<Repair> {
    let id = f.repair()?;
    repairs::open(f.common())
        .into_iter()
        .find(|r| r.id == id && serves(r))
}

// The scratch ref a carried commit is kept at while its carry stands stopped.
fn scratch(f: &Found) -> String {
    scratch_ref(f.feature(), &f.tasks()[0])
}

// The integrate repair handed in by the steps at the top of this file, each with its own Phase line in the event log: `ready`,
// `settle`, then a `commit` and a `swap` for each try, a lost swap's `carry` between them, and `keep`.
pub fn handed(f: &Found) -> Result<Reply, String> {
    let (tree, again) = (f.tree(), f.command());
    let at = tree.display();
    let ready = lined(f, "ready", || {
        let Some(r) = entry(f) else {
            let id = f.repair().unwrap_or_default();
            return Ok(Err(said(format!("hand-in: refused - nothing done: {at} was briefed for an integrate repair ({id}), and that entry is no longer open: answered already, or (a taking's conflict) staging holds that tip of main now. The work is left in the tree uncommitted; make builder-tree-release T={} F={} frees it\n", f.tasks().join(","), f.feature()), 2)));
        };
        let dir = git_dir(tree)?;
        for (marker, op) in OPS {
            if dir.join(marker).exists() {
                must(tree, &[op, "--quit"])?;
            }
        }
        if let Some(why) = f.unfit() {
            return Ok(Err(said(why, 2)));
        }
        let head = must(tree, &["rev-parse", "HEAD"])?;
        let Some(tip) = branches::tip(tree, STAGING)? else {
            return Ok(Err(said(format!("hand-in: refused - nothing done: {STAGING} does not exist - an integrate repair's commit goes onto it\n"), 2)));
        };
        if git(tree, &["merge-base", "--is-ancestor", &head, &tip])?.0 != 0 {
            // the tree's own base as the lane made it, no hand's commit: its work is carried onto the tip
            if handout_base(f, &head)? {
                return Ok(Ok((r, dir, head, Some(tip))));
            }
            return Ok(Err(said(format!("hand-in: refused - nothing done: an integrate repair's commit is made by this command on {STAGING}'s chain, and {at}'s HEAD {} is not on it ({STAGING} at {}) - a commit made by hand stands there. Put its work back uncommitted on staging's commit it stands on (git -C {at} reset -q --soft <that commit>), then run it again: {again}\n", short(&head), short(&tip)), 2)));
        }
        Ok(Ok((r, dir, head, None)))
    })?;
    let (r, dir, head) = match ready {
        Ok((r, dir, head, None)) => (r, dir, head),
        Ok((r, dir, base, Some(tip))) => match based(f, !r.main.is_empty(), &base, &tip)? {
            None => (r, dir, tip),
            Some(refusal) => return Ok(refusal),
        },
        Err(refusal) => return Ok(refusal),
    };
    let message = dir.join(MESSAGE);
    let settled = lined(f, "settle", || {
        f.sweep();
        io(std::fs::write(&message, f.message()))?;
        must(tree, &["add", "-A"])?;
        let (text, kind) = (f.message(), f.kind().unwrap_or_default());
        let asked = Asked {
            tree,
            base: &head,
            feature: f.feature(),
            tasks: f.tasks(),
            note: text.lines().next().unwrap_or_default(),
            message: &text,
            kind: &kind,
            staged: true,
        };
        let mut whys: Vec<String> = decisions::refusal(&asked).into_iter().collect();
        // and which rule of a process decision the repair's own work changes; for a merge, what neither parent holds
        let main = Some(r.main.as_str()).filter(|m| !m.is_empty());
        whys.extend(process_exits::merged(&asked, main));
        if whys.is_empty() {
            return Ok(Ok(()));
        }
        let why = whys.join("\n  ");
        must(tree, &["reset", "-q"])?;
        Ok(Err(said(format!("hand-in: refused - nothing committed, the work left in {at} uncommitted; answer it, then run it again ({again}):\n  {why}\n"), 2)))
    })?;
    if let Err(refusal) = settled {
        return Ok(refusal);
    }
    swapped(f, &r, head, &message)
}

// The staged work committed on `head` with the message at `message`, `r.main` its second parent where named, and `staging` moved to
// it, a lost swap carried and tried again. A fix-up's merge that its builder resolved ends here too (`fixup/merge.rs`).
pub(super) fn swapped(
    f: &Found,
    r: &Repair,
    head: String,
    message: &Path,
) -> Result<Reply, String> {
    let (tree, again) = (f.tree(), f.command());
    let at = tree.display();
    let mut on = (head, 0);
    loop {
        // carried work is compiled on the tip it now stands on, where the two changes meet
        if let Some(refused) = crossed::owed(f, &on.0)? {
            return Ok(refused);
        }
        let began = SystemTime::now();
        let sha = made(tree, r, &on.0, message);
        stepped(f, "commit", began, i32::from(sha.is_err()));
        let sha = sha?;
        between();
        let began = SystemTime::now();
        let swap = branches::advance(tree, STAGING, &sha, &on.0);
        stepped(f, "swap", began, i32::from(swap != Ok(Swap::Moved)));
        let lost = match swap {
            // a lock held past the wait: the work goes back uncommitted on the HEAD it stood on, and the next run commits it
            Err(why) => {
                must(tree, &["update-ref", &scratch(f), &sha])?;
                must(tree, &["reset", "-q", &on.0])?;
                return Ok(said(format!("hand-in: STOPPED - nothing committed: {STAGING} could not be moved: {why}\nthe work is uncommitted in {at} on {}, its last commit kept at {}; run it again: {again}\n", short(&on.0), scratch(f)), 1));
            }
            Ok(Swap::Moved) => {
                let began = SystemTime::now();
                let reply = kept(f, r, &sha, on.1);
                stepped(f, "keep", began, reply.as_ref().map_or(1, |k| k.code));
                break reply;
            }
            Ok(Swap::Lost(stands)) => stands,
        };
        must(tree, &["update-ref", &scratch(f), &sha])?;
        if on.1 == HAND_IN_TRIES {
            must(tree, &["reset", "-q", &on.0])?;
            return Ok(said(format!("hand-in: STOPPED - nothing committed: the swap of {STAGING} was lost {} times running (it stands at {}) - the work is uncommitted in {at} on {}, its last commit kept at {}; run it again: {again}\n", HAND_IN_TRIES + 1, short(&lost), short(&on.0), scratch(f)), 1));
        }
        let cause = format!("{STAGING} moved meanwhile");
        if let Some(refusal) = onto(f, !r.main.is_empty(), (&sha, &on.0), &lost, &cause)? {
            return Ok(refusal);
        }
        on = (lost, on.1 + 1);
    }
}

// Whether `head` is the tree's own base as its handout made it: the commit its base ref (`refs/l7r/base/<feature>-<tasks>`) names,
// or the registry's recorded `base`.
fn handout_base(f: &Found, head: &str) -> Result<bool, String> {
    let named = builder_pool::base_ref(f.feature(), f.tasks());
    let kept = git(
        f.tree(),
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("{named}^{{commit}}"),
        ],
    )?
    .1;
    Ok(kept.trim() == head
        || builder_pool::started(f.common(), f.tree()).is_some_and(|s| s.base == head))
}

// The work of a tree that stands on `base`, a base the lane made off `staging`'s chain: committed there and carried onto
// `staging`'s tip `tip`, so the repair's commit holds the work alone. A `reset --soft` onto a commit of `staging` would read the
// base's difference from it as the work, and could delete what `staging` has gained.
//
// A plain carry takes the commit's diff against its base alone. Where `merge` (the entry names a tip of main, which [`made`] makes
// the commit's second parent) it is carried by merging, so that the base's main comes onto `staging` with the work: a plain carry
// would record main as merged with none of its changes. None where it carried clean, the tree at `tip` with the work uncommitted;
// else the reply ([`onto`]).
fn based(f: &Found, merge: bool, base: &str, tip: &str) -> Result<Option<Reply>, String> {
    let tree = f.tree();
    f.sweep();
    must(tree, &["add", "-A"])?;
    let files = must(tree, &["write-tree"])?;
    let sha = must(
        tree,
        &[
            "commit-tree",
            &files,
            "-p",
            base,
            "-m",
            "the repair's work on its handout base",
        ],
    )?;
    must(tree, &["update-ref", &scratch(f), &sha])?;
    let cause = format!(
        "{} stood on its handout base {} (the lane's, off {STAGING}'s chain)",
        tree.display(),
        short(base)
    );
    onto(f, merge, (&sha, base), tip, &cause)
}

// The commit `sha`, made on `from`, carried onto `staging`'s tip `tip`, by merging it in where `merge`, else by the no-commit
// carry; `cause` says why it is carried. None where it carried clean. A carry that stops is left in the tree for the builder (one
// `hand-in-conflict` line); one refused or not verified is put back uncommitted on `from`.
fn onto(
    f: &Found,
    merge: bool,
    (sha, from): (&str, &str),
    tip: &str,
    cause: &str,
) -> Result<Option<Reply>, String> {
    let (tree, again) = (f.tree(), f.command());
    let at = tree.display();
    let began = SystemTime::now();
    crossed::owe(f, from)?;
    let carry = carried(tree, merge, sha, tip);
    stepped(f, "carry", began, carry.as_ref().map_or(1, Carry::code));
    match carry? {
        Carry::Clean => Ok(None),
        Carry::Stopped(paths) => {
            f.conflicted(&paths);
            Ok(Some(said(format!("hand-in: STOPPED - nothing committed: {cause}, and the repair's commit carried onto {STAGING}'s tip {} stops in conflict: {} - resolve each by hand and `git -C {at} add -- <path>`, then run it again: {again} (the commit is kept at {})\n", short(tip), paths.join(", "), scratch(f)), 2)))
        }
        Carry::Back(why) => {
            must(tree, &["checkout", "-q", "-f", "--detach", sha])?;
            must(tree, &["reset", "-q", from])?;
            Ok(Some(said(format!("hand-in: refused - nothing committed: {cause}, and the repair's commit could not be carried onto {STAGING}'s tip {}: {why}; the work is back in {at} uncommitted on {}; run it again: {again}\n", short(tip), short(from)), 2)))
        }
    }
}

// The commit of the staged work on `parent`; for a conflict with main it is a merge, its second parent the entry's tip of main.
fn made(tree: &Path, r: &Repair, parent: &str, message: &Path) -> Result<String, String> {
    let files = must(tree, &["write-tree"])?;
    let file = message.to_string_lossy();
    let mut args = vec!["commit-tree", files.as_str(), "-p", parent];
    if !r.main.is_empty() {
        args.extend(["-p", r.main.as_str()]);
    }
    args.extend(["-F", &file]);
    let sha = must(tree, &args)?;
    // HEAD alone is moved, since the index and working tree already hold the commit's content
    must(tree, &["update-ref", "--no-deref", "HEAD", &sha])?;
    Ok(sha)
}

// What carrying a commit onto a moved tip came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Carry {
    // Applied, nothing left unmerged: commit again.
    Clean,
    // Stopped in conflict, the tree left with it: the paths.
    Stopped(Vec<String>),
    // Refused or not verified: why; the work goes back on the old HEAD.
    Back(String),
}

impl Carry {
    // The `carry` line's code: 0 clean, 2 stopped for the builder, 1 put back.
    fn code(&self) -> i32 {
        match self {
            Self::Clean => 0,
            Self::Stopped(_) => 2,
            Self::Back(_) => 1,
        }
    }
}

// `sha` carried onto `tip` uncommitted (step 5): a merge by merging it in with the rules a taking of main uses, a plain commit by
// the no-commit carry.
fn carried(tree: &Path, merge: bool, sha: &str, tip: &str) -> Result<Carry, String> {
    must(tree, &["checkout", "-q", "-f", "--detach", tip])?;
    if merge {
        return Ok(match keep::merge(tree, sha) {
            Ok((left, _)) if left.is_empty() => Carry::Clean,
            Ok((left, _)) => Carry::Stopped(left),
            Err(why) => Carry::Back(why),
        });
    }
    Ok(of(apply(tree, sha, false)?))
}

// What a plain commit's no-commit carry came to: a refused apply's reason, or what an end that did not verify fails, puts the work
// back. It is a function of its own so that a test can hand it an end that did not verify, which no pick in a scratch repository
// reaches (the carry's own tests, `a_not_verified_apply_exits_1_and_says_what_failed`).
pub fn of(applied: Applied) -> Carry {
    match applied {
        Applied::Verified { .. } => Carry::Clean,
        Applied::Conflict(stops) => Carry::Stopped(stops),
        Applied::Refused(why) => Carry::Back(why),
        Applied::NotVerified { fails, .. } => Carry::Back(fails.join("; ")),
    }
}

// The commit kept (step 6), the scratch ref gone.
fn kept(f: &Found, r: &Repair, sha: &str, tries: usize) -> Result<Reply, String> {
    git(f.tree(), &["update-ref", "-d", &scratch(f)])?;
    let _ = std::fs::remove_file(git_dir(f.tree())?.join(MESSAGE));
    let what = if r.main.is_empty() {
        "commit".to_owned()
    } else if r.kind == repairs::FIXUP {
        format!("merge of the batch's fix-up {}", short(&r.main))
    } else {
        format!("merge of main {}", short(&r.main))
    };
    let carried = match tries {
        0 => String::new(),
        n => format!(" (carried onto its new tip {n} time(s) after a lost swap)"),
    };
    let mut reply = f.integrated(sha, STAGING);
    let files = lines(&must(
        f.tree(),
        &[
            "show",
            "--name-only",
            "--format=",
            "-m",
            "--first-parent",
            sha,
        ],
    )?);
    reply.stdout = format!(
        "hand-in: repair {} ({}) committed as the {what} {}, {} file(s), {STAGING} moved to it{carried}\n{}",
        r.id,
        r.why,
        short(sha),
        files.len(),
        reply.stdout
    );
    Ok(reply)
}
