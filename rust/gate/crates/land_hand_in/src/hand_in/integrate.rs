// THE STAGED SETTING'S INTEGRATE REPAIRS HANDED IN (feature 464 T03; 461 plan D18, D21 step 5): the end of a builder briefed for a
// `why` `main` or `why` `revert` entry of the lane's repairs (`make builder-brief ... REPAIR=r<n>`; the entry read from its brief's
// line of the pool's log, never named by the builder), in a tree handed out at `staging`'s tip with the conflict kept (the task
// crate's `builder_tree` `keep=`, through `land --keep`, `keep.rs`):
//
// - `why` `main`, a TAKING'S CONFLICT (the entry's `Repair::main`, the tip of main the taking could not merge): the builder's
//   resolved tree committed as a MERGE commit, its parents the tree's HEAD (staging's tip) and that tip of main - the merge the taking
//   would have made, so `staging` holds main and the entry closes by the queue's own rule;
// - `why` `main`, a RED MERGE (no tip of main on the entry: the merge is already on `staging`), and `why` `revert` (a revert that
//   could not be made, made here by hand): the work committed as ONE ordinary commit on the tree's HEAD;
//
// then `staging` moved from that HEAD to the commit by the swap (`branches::advance`, the one function that moves it).
//
// THE BASE IS THE TREE'S HEAD, chosen from the REPAIR, not from the registry's recorded start (which says `origin` for these trees,
// job 2's decision 9) nor from the knob `hand-in-base`: the handout stood the tree at `staging`'s tip, and a HEAD no longer on
// `staging`'s chain is a commit made by hand, refused - but the tree's own lane-made base (its base ref or the registry's `base`:
// develop's tip with main merged in, where a repair was handed out before 468 T247), whose work is first committed there and carried
// onto `staging`'s tip ([`based`], 468 T249; by merging where the entry names a tip of main, 468 T259). Its steps:
//
// 1. the entry must still be OPEN as the queue reads it (`repairs::open`) - else refused, nothing done;
// 2. the operation the handout left in progress (`MERGE_HEAD` of `land --keep merge`, `REVERT_HEAD` of `land --keep revert`, a
//    `CHERRY_PICK_HEAD` a carry below stopped on) is QUIT (`git <op> --quit`: index and tree kept, an unmerged path still
//    unmerged), since the commit's parents come from the entry, never from git's marker - so a builder who aborted or finished
//    the merge by hand hands in the same merge;
// 3. the tree's own refusals (`Found::unfit`: an unmerged path, a conflict's markers, nothing to commit, a guard file with no
//    `GUARD=`) - NOT `Found::unready`'s last ask, a done commit of the tasks not yet carried: a `revert` entry is held under the
//    failing change's task, whose done ref stands uncarried (its own repair builds on it), and the tree never built on it;
// 4. no first pass ([`super::pass`] needs a spec directory a `main` entry has none of, and its review-again rule reads a revert's
//    record, put back unchanged, as a section owing its review): only the commit message's Decisions list (`decisions::refusal`)
//    and the rule a changed exit owes (`process_exits.rs`, 483 T19),
//    which the develop-to-main promotion's review reads (464 T28: the snapshot batch lists such a commit under `review_only`, so its
//    bundle shows it) - a decision, the record silent, the staged hand-in's own asks less the two that do not fit;
// 5. committed (`git commit-tree`, the parents named), `staging` moved by the swap; a LOST swap carries the commit onto the tip that
//    stands - a merge by merging it in uncommitted with the taking's rules first (`keep::merge`), parents that tip and the same tip of
//    main; a plain commit by the no-commit carry (`carry::apply`) - at most `HAND_IN_TRIES` times; a carry that stops is left in the
//    tree for the builder (one `hand-in-conflict` line), the commit kept at the scratch ref, and the next run commits the resolution
//    on the new tip; a carry refused or not verified puts the work back uncommitted on the old HEAD; a carried commit
//    whose code meets the tip's change is compiled there first, a red left to mend (501 T42, `crossed.rs`);
// 6. kept (`Found::integrated`): the `done` line naming the entry it answers, `base` `staged`, no done ref and no `handed_in` - the
//    commit already stands on `staging`, where the correctness tier reads it; the tree released.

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

// The operations a handout or a carry below leaves in progress, by marker, quit before the commit (step 2).
const OPS: [(&str, &str); 3] = [
    ("MERGE_HEAD", "merge"),
    ("REVERT_HEAD", "revert"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
];

// Whether `r` is an entry this hand-in serves: an integrate repair `why` `main`, `revert` or `on-top` (477 T587), or a red alone
// batch's (465 T03, held under `main` as a red merge's is, and handed in as ONE ordinary commit on `staging` as that one is).
// ... and a TASKLESS repair (468 T54, r121: a hand carry's change, no task named), which the queue holds under `main` too: its
// change and its fix ONE ordinary commit on `staging`, as a red merge's.
fn serves(r: &Repair) -> bool {
    (r.kind == repairs::INTEGRATE
        && (r.why == "main" || r.why == "revert" || r.why == WHY_ON_TOP || r.alone()))
        || r.key == MAIN_KEY
}

// Whether the tree's builder was briefed for an integrate repair this module hands in: held under [`MAIN_KEY`] (a `why` `main`
// entry's hold), or briefed for an open `revert` entry.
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

// The integrate repair handed in (the module's doc), each step its own Phase line (462 T610: `ready`, `settle`, then a `commit` and
// a `swap` each try, a lost swap's `carry` between them, and `keep`).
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
            // 468 T249: the tree's own lane-made base is the handout's, never a hand's - its work is carried onto the tip (step 0)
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
        // 483 T19: and which rule the repair's own work changes, a merge's what neither parent holds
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
// it, a lost swap carried and tried again (a fix-up's merge resolved by its builder too, `fixup/merge.rs`, 497 T48).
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
        // 501 T42: a carried work compiled on the tip it now stands on, where the two changes meet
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
            // a lock held past the wait (494 T53): the work back uncommitted on the HEAD it stood on, which the next run commits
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

// Whether `head` is the tree's own base as its handout made it (468 T249): the commit its base ref
// (`refs/l7r/base/<feature>-<tasks>`) names, or the registry's recorded `base` - develop's tip with main merged in, where a repair
// was handed out before 468 T247 stood it at `staging`'s tip.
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

// STEP 0 (468 T249; r266, 2026-12-05): the work of a tree standing on its lane-made `base`, off `staging`'s chain, committed on that
// base and carried onto `staging`'s tip `tip`, so the repair's commit holds the work alone. WHY: the refusal's `reset --soft` onto
// a `staging` commit read the base's difference from it as the work - r266's would have deleted staging's 32 spec lines. Carried
// plainly, the commit's diff against its base alone; but where `merge` (the entry names a tip of main, which [`made`] names the
// commit's second parent) carried by MERGING, so the base's main comes onto `staging` with the work (468 T259, tier finding f290:
// a plain carry recorded main merged with none of its changes). None where it carried clean, the tree at `tip` with the work
// uncommitted; else the reply ([`onto`]).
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

// The commit `sha`, made on `from`, carried onto `staging`'s tip `tip` (a merge by merging it in where `merge`, else the no-commit
// carry), `cause` why it is carried: None where it carried clean; a carry that stops left in the tree for the builder (one
// `hand-in-conflict` line); one refused or not verified put back uncommitted on `from`.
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

// The commit of the staged work on `parent`: a taking's conflict's a merge, its second parent the entry's tip of main.
fn made(tree: &Path, r: &Repair, parent: &str, message: &Path) -> Result<String, String> {
    let files = must(tree, &["write-tree"])?;
    let file = message.to_string_lossy();
    let mut args = vec!["commit-tree", files.as_str(), "-p", parent];
    if !r.main.is_empty() {
        args.extend(["-p", r.main.as_str()]);
    }
    args.extend(["-F", &file]);
    let sha = must(tree, &args)?;
    // the tree's HEAD at the commit, its index and working tree already its content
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
    // The `carry` line's code (462 T610): 0 clean, 2 stopped for the builder, 1 put back.
    fn code(&self) -> i32 {
        match self {
            Self::Clean => 0,
            Self::Stopped(_) => 2,
            Self::Back(_) => 1,
        }
    }
}

// `sha` carried onto `tip` uncommitted (step 5): a merge by merging it in, the taking's rules first; a plain commit by the no-commit
// carry.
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

// A plain commit's no-commit carry as what it came to: a refused apply's why, or what an end that did not verify fails, put back.
// Its own function so the end that does not verify is asked by its answer handed in: no `-n` pick in a scratch repository reaches it
// (the carry's own tests, `a_not_verified_apply_exits_1_and_says_what_failed`).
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
