//! `l7r-gate builder-done` (feature 451 T394; the GM, 2026-11-27, on `make task-time`'s 123.3 blocking minutes for the second tier:
//! "if our tooling indicates that we have spent over 2 hours blocking on the second tier then that's a HUGE problem, either with
//! our measurements or with our process, and we should get to the botom of that ASAP"): A POOL TREE GOES TO ITS NEXT TASK THE
//! MOMENT ITS BUILDER'S WORK IS COMMITTED. Measured 2026-11-27 (`dev/measurements/2026-11-27/tree-idle/results.md`): the three warm
//! trees stood idle 336 of 1,440 tree-minutes (23%) of an eight-hour window with the queue never short, because the coordinating
//! session worked a builder's end in the order commit, carry, resolve, check, land - and only then briefed the next builder.
//! Nothing requires that order: a linked worktree's commit is in the clone's object store, and `make carry` takes `COMMIT=`.
//!
//! `make builder-done T=<task(s)> F=<n> MSG="<subject>" [GUARD="<guard-edit reason>"]`, in the pool tree the registry says the
//! tasks hold (never passed):
//!
//! 1. REFUSES WITH NOTHING DONE where the tree holds an operation git left unfinished (a cherry-pick, merge, revert, rebase), an
//!    unmerged path, a conflict's markers in a changed file (`conflict_marker_hooks::has_conflict`, its exemption kept), nothing
//!    to commit, a changed guard file with no `GUARD=` (the refusal prints the exact re-run), or a done commit of one of the tasks
//!    that is not yet carried and that the tree's handout did not build on (the ref is never written over while its commit waits;
//!    since 461 T09, plan D14, `make builder-tree` applies such a commit onto the task's next tree uncommitted, [`build_on`], logged
//!    `builds-on`, and that hold's commit supersedes the ref; with no apply program it refuses the handout, [`handout_waits`], 451
//!    T398 - so this is the backstop for a tree held some other way);
//! 2. removes the stray `default_*.profraw` files an instrumented binary dropped;
//! 3. stages everything not ignored and commits it through `git commit -F <file>`: `MSG` the subject, a `GUARD_EDIT_OK:` line when
//!    `GUARD=` is given, the co-author trailer;
//! 4. writes the commit under `refs/l7r/done/<feature>-<task>`, one ref a task, so it outlives the tree's next handout (the handout
//!    detaches the tree at the clone's HEAD, and an unreferenced commit is git's to prune), and appends a `done` line to the pool's
//!    log (the tree, the holder, the commit, the time);
//! 5. releases the tree, as `make builder-tree-release` does ([`builder_tree::release`]);
//! 6. prints, last, the two commands the session runs next, IN THIS ORDER: the next dispatch, then `make land` of these tasks, which
//!    carries their done commits itself (451 T397 part (c), the land crate's `carry_done.rs`), `make carry` named beside it for a
//!    carry by hand or one a landing stopped on (451 T450); after a hand-in (`l7r-gate land --hand-in`, 461 T08) the second is
//!    `handed in to the lane (make lane for its place)`. It never carries, lands or pushes. Since 461 T43 a fix or closing-half
//!    builder runs it itself at its stop point (`builder_brief.rs`'s HAND IN line), and since 461 T44 a build half and a
//!    measurement too, their hand-in putting off the plan section's asks ([`Found::kind`], the kind their brief logged), so it is
//!    the builder that reads these lines and its report relays the next dispatch; the session runs it for a builder stopped short.
//!
//! THE GUARD-FILE RULE IS ASKED HERE, IN PROCESS: the guards are hooks on a tool call, and a `git commit` this command runs is none,
//! so nothing else would hold the commit to its `GUARD_EDIT_OK:` line. [`guard_file`] is a COPY of the guard's list
//! (`rust/guard/src/guards/guard_file_hooks.rs`, `named`), which lives in the guard's binary crate where no gate crate may read it
//! (`check guard-deps`); moving it to `l7r_shared` is an edit of the guard's own sources and its suites, left to a task of its own.
//!
//! THE NEXT DISPATCH IS THE QUEUE'S (451 T313, T395): step 1 is `specs/<feature>/queue.txt`'s next READY entry (performance work first, FR-013) that overlaps no task
//! holding a tree, with its exact `make builder-brief` command ([`crate::builder_queue::dispatch`]); with none to hand out, or no
//! queue to read, it says why and the command still ends 0 - the tree is committed. A placeholder stood here while the queue was
//! prose (`queue.md`: numbered items naming several tasks, "after T316", "LANDED"), which no code could read without guessing.
//!
//! WHAT IS CARRIED ([`uncarried`], which `make builder-trees` lists after the trees): a done commit waits while its ref stands
//! and the clone's HEAD holds no commit of its AUTHOR'S TIME and SUBJECT. `make carry` in the clone (one in a linked worktree keeps it,
//! 451 T404) deletes the ref at its verified end -
//! carried, or an empty pick skipped because HEAD holds the changes already (451 T397) - so the ref alone would do for a commit
//! carried by that command; the second test covers a commit that reached HEAD another way (a carry stopped on a conflict and
//! finished by hand): a carry is a cherry-pick, so the carried commit has another id and `git branch --contains` never names it,
//! while a cherry-pick keeps the author's time and the subject. A carry that kept both sides of a conflict is still found, where a
//! patch-id comparison (`git cherry`) would miss it. From phase 2's base (the clone's `hand-in-base` not `clone`, 461 T22, T130, plan D8)
//! `make builder-trees` asks it of `origin/main` instead ([`listed`]): the lane lands there and deletes the ref after its push, so
//! what it lists waits on the lane; the hand-in's and the handout's own asks stay on the clone's HEAD, which D13 keeps at
//! `origin/main` from then on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::closing::landing;
use l7r_shared::builder_pool;
use l7r_shared::guards::conflict_marker_hooks::has_conflict;
use serde_json::{json, Value};

use crate::builder_tree::{self, feature_key, refused, task_list, text, Env, Pool};
use crate::reply;

const USAGE: &str = "usage: make builder-done T=<task(s)> F=<n> MSG=\"<the commit's subject>\" [GUARD=\"<guard-edit reason>\"]\n";
pub(crate) const TRAILER: &str = "Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>";
/// Where a done commit is kept: `refs/l7r/done/<feature>-<task>`. The carry deletes the ref at its verified end (the land crate's
/// `carry.rs`, `spent`).
pub const REFS: &str = l7r_shared::builder_queue::DONE_REFS;
/// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "builder-done-message";
/// The pool log's event for a done commit a handout applied onto its tree uncommitted (461 T09).
const BUILDS_ON: &str = "builds-on";
/// What git leaves in a tree's git directory while an operation stands unfinished, and its name.
const OPS: [(&str, &str); 6] = [
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("MERGE_HEAD", "merge"),
    ("REVERT_HEAD", "revert"),
    ("sequencer/todo", "pick of several commits"),
    ("rebase-merge", "rebase"),
    ("rebase-apply", "rebase or mailbox apply"),
];

/// `git -C dir args`: whether it succeeded, what it printed, and what it said on stderr.
fn git(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let done = Command::new("git").arg("-C").arg(dir).args(args).output();
    done.map_or((false, String::new(), String::new()), |o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    })
}

/// A guard file by its path in the tree: the guard's own list (`guard_file_hooks::named`), copied (the module's doc says why).
pub(crate) fn guard_file(rel: &str) -> bool {
    let file = format!("/{rel}");
    let hook_script = file.contains("/scripts/") && file.ends_with("-hooks.sh");
    let suite = file.contains("/tests/hooks/test-") && file.ends_with("-hooks.sh");
    let named = file.ends_with("/Makefile")
        || hook_script
        || [
            "/.claude/settings.json",
            "/tests/rolls.py",
            "/dev/switches.json",
            "/dev/work-budget.json",
        ]
        .iter()
        .any(|n| file.ends_with(n));
    let guard_crate = ["/rust/guard/", "/rust/guard/shared/"]
        .iter()
        .any(|c| file == format!("{c}Cargo.toml") || file.starts_with(&format!("{c}src/")));
    let source =
        guard_crate || file == "/scripts/hooks/l7r-guard.sh" || file == "/scripts/hooks/l7r-hook";
    let test = file.ends_with("/tests.rs") || file.contains("/tests/");
    (named && !suite) || (source && !test)
}

/// `s` as one word of a shell command.
pub(crate) fn quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// A done commit kept under a ref: the ref's name after [`REFS`], the commit, and what a carry keeps of it - its author's time and
/// its subject.
struct Done {
    name: String,
    sha: String,
    key: String,
}

impl Done {
    fn subject(&self) -> &str {
        self.key.split_once('\t').map_or("", |(_, s)| s)
    }
}

/// Every done commit the clone keeps a ref for, by the ref's name.
fn dones(clone: &Path) -> Vec<Done> {
    let format = "--format=%(refname:lstrip=3)%09%(objectname)%09%(authordate:unix)%09%(subject)";
    let (_, out, _) = git(clone, &["for-each-ref", format, REFS]);
    out.lines()
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\t');
            Some(Done {
                name: parts.next()?.to_owned(),
                sha: parts.next()?.to_owned(),
                key: parts.next()?.to_owned(),
            })
        })
        .collect()
}

/// Those of `dones` the clone's HEAD does not hold (the module's doc: by the author's time and the subject, which a cherry-pick
/// keeps): one read of the clone's history since the oldest of them.
fn uncarried<'a>(clone: &Path, dones: &'a [Done]) -> Vec<&'a Done> {
    uncarried_by(clone, "HEAD", dones)
}

/// Those of `dones` that `rev`'s history does not hold, [`uncarried`]'s rule asked of any revision.
fn uncarried_by<'a>(clone: &Path, rev: &str, dones: &'a [Done]) -> Vec<&'a Done> {
    let time = |d: &Done| d.key.split('\t').next().and_then(|t| t.parse::<u64>().ok());
    let Some(oldest) = dones.iter().filter_map(time).min() else {
        return Vec::new();
    };
    let held = keys_since(clone, rev, oldest);
    // EJECTED BEFORE LANDED (461 T136, plan D21's table): a done commit reverted on a shared branch is held by its history and
    // still waits - `lane_log::held_and_not_ejected` over the lane's log of the clone's git common directory
    let lane = l7r_shared::lane_log::write::path(Path::new(&crate::common_text(clone)));
    let lane = l7r_shared::lane_log::lines_of(&lane);
    dones
        .iter()
        .filter(|d| {
            let on = held.contains(d.key.as_str());
            !l7r_shared::lane_log::held_and_not_ejected(&d.sha, on, &lane)
        })
        .collect()
}

/// The author's-time-and-subject keys of `rev`'s history since `oldest` (a unix time): what a carry keeps of a commit.
fn keys_since(clone: &Path, rev: &str, oldest: u64) -> BTreeSet<String> {
    let since = format!("--since=@{}", oldest.saturating_sub(1));
    let (_, held, _) = git(clone, &["log", "--format=%at%x09%s", &since, rev]);
    held.lines().map(str::to_owned).collect()
}

/// THE ONE RULE OF "CARRIED" (the module's doc) asked of any `rev`: of `commits`, those whose author's time and subject `rev`'s
/// history holds. The lane asks it of `origin/main` for a hand-in's `landed` (461 T11, plan D8); a commit the object store no
/// longer holds is in none.
#[must_use]
pub fn held_by(clone: &Path, rev: &str, commits: &[String]) -> BTreeSet<String> {
    let mut args = vec![
        "log",
        "--no-walk",
        "--ignore-missing",
        "--format=%H%x09%at%x09%s",
    ];
    args.extend(commits.iter().map(String::as_str));
    let (_, out, _) = git(clone, &args);
    let keyed: Vec<(&str, u64, &str)> = out
        .lines()
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\t');
            Some((parts.next()?, parts.next()?.parse().ok()?, parts.next()?))
        })
        .collect();
    let Some(oldest) = keyed.iter().map(|k| k.1).min() else {
        return BTreeSet::new();
    };
    let held = keys_since(clone, rev, oldest);
    keyed
        .iter()
        .filter(|(_, at, subject)| held.contains(&format!("{at}\t{subject}")))
        .filter_map(|(sha, ..)| {
            commits
                .iter()
                .find(|c| sha.starts_with(c.as_str()))
                .cloned()
        })
        .collect()
}

/// Does `tree`'s HEAD hold `commit` by that rule ([`held_by`])? What a landing asks of the commit a hand-in's pending arbiter fix
/// names (461 T151, `reviews::closing::landing`'s `Held`).
#[must_use]
pub fn holds(tree: &Path, commit: &str) -> bool {
    !held_by(tree, "HEAD", &[commit.to_owned()]).is_empty()
}

/// The tree the pool's log says a done commit was made in; the clone where it names none (every worktree shares its objects, so
/// the carry finds the commit from any of them).
fn tree_of(p: &Pool, sha: &str) -> PathBuf {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["event"] == "done" && e["commit"] == sha)
        .filter_map(|e| e["tree"].as_str().map(PathBuf::from))
        .next_back()
        .unwrap_or_else(|| p.clone.clone())
}

/// The `event` lines the pool's log holds for `tree` and `holder` since the tree was last taken, made or adopted, oldest first.
fn since_held(p: &Pool, tree: &Path, holder: &str, event: &str) -> Vec<Value> {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    let ours: Vec<Value> = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["tree"].as_str() == Some(&*tree.to_string_lossy()))
        .collect();
    let held = |e: &&Value| matches!(e["event"].as_str(), Some("take" | "make" | "adopt"));
    let from = ours.iter().rposition(|e| held(&e)).unwrap_or(0);
    ours[from..]
        .iter()
        .filter(|e| e["event"] == event && e["detail"] == holder)
        .cloned()
        .collect()
}

/// The `brief` lines of `tree`'s hold by `holder` ([`since_held`]).
fn briefs(p: &Pool, tree: &Path, holder: &str) -> Vec<Value> {
    since_held(p, tree, holder, "brief")
}

/// The done commits `tree`'s handout to `holder` applied onto its base uncommitted (461 T09, a `builds-on` line each): the work
/// this hold's commit holds, so its done supersedes their refs.
fn built_on(p: &Pool, tree: &Path, holder: &str) -> Vec<String> {
    since_held(p, tree, holder, BUILDS_ON)
        .iter()
        .filter_map(|e| e["commit"].as_str().map(str::to_owned))
        .collect()
}

/// THE QUEUE ENTRY THE TREE'S BUILDER SERVED (451 T313's review, round 1): the last [`briefs`] line naming an entry. A successor
/// briefed on the tree it already held writes a `brief` line and no take, so it inherits the entry its tree was briefed for; a tree
/// briefed for none names none, and the queue counts its done line as before.
fn entry_of(p: &Pool, tree: &Path, holder: &str) -> Option<u64> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["entry"].as_u64())
        .next_back()
}

/// THE KIND THE TREE'S BUILDER WAS BRIEFED AS (461 T44): the last [`briefs`] line's `kind` - `make builder-brief` writes it, the
/// builder never names it, so no builder can choose the hand-in's milder mode for itself. None for a tree briefed by no command.
fn kind_of(p: &Pool, tree: &Path, holder: &str) -> Option<String> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["kind"].as_str().map(str::to_owned))
        .next_back()
}

fn carry_command(p: &Pool, sha: &str) -> String {
    format!("make carry FROM={} COMMIT={sha}", tree_of(p, sha).display())
}

/// What a caller asks: the tasks, the feature's key, the commit's subject, MSG's body (the Decisions list, "" where none) and the
/// guard-edit reason.
struct Ask<'a> {
    tasks: &'a [String],
    feature: &'a str,
    subject: &'a str,
    body: &'a str,
    guard: &'a str,
}

impl Ask<'_> {
    /// The command as it was run, `GUARD=` left for the caller to add.
    fn command(&self) -> String {
        format!(
            "make builder-done T={} F={} MSG={}",
            self.tasks.join(","),
            self.feature,
            quoted(&self.msg())
        )
    }

    /// MSG whole, as a re-run gives it: the subject, then a blank line and the body where there is one (461 T176). WHY: a re-run
    /// that carried the subject alone, run verbatim past review-tier builder, lost the Decisions list and was refused for it.
    fn msg(&self) -> String {
        if self.body.is_empty() {
            self.subject.to_owned()
        } else {
            format!("{}\n\n{}", self.subject, self.body)
        }
    }

    fn ref_of(&self, task: &str) -> String {
        format!("{}-{task}", self.feature)
    }
}

/// The paths `git add -A` would stage in `tree`, each with its two status letters.
fn changed(tree: &Path) -> Vec<(String, String)> {
    let (_, out, _) = git(
        tree,
        &["status", "--porcelain", "--no-renames", "-uall", "-z"],
    );
    out.split('\0')
        .filter_map(|e| Some((e.get(..2)?.to_owned(), e.get(3..)?.to_owned())))
        .collect()
}

/// Why `tree` is not committed, nothing done; none where it is ready. `on`: the done commits its handout built on, which wait on no
/// carry - this commit holds their work and supersedes their refs (461 T09, D14).
fn unready(p: &Pool, tree: &Path, a: &Ask, dones: &[Done], on: &[String]) -> Option<String> {
    unfit(tree, a).or_else(|| {
        waits(p, dones, a.tasks, a.feature, on)
            .map(|w| format!("builder-done: refused - nothing done: {w}\n"))
    })
}

/// What of `tree` itself refuses its commit ([`unready`]'s asks but the last, the tasks' done commits not yet carried - which a
/// batch's fix-up never asks, 461 T155: its tasks' done commits are the batch's own, waiting on the lane).
fn unfit(tree: &Path, a: &Ask) -> Option<String> {
    let at = tree.display();
    let git_dir = builder_tree::tree_git_dir(tree);
    if let Some((marker, name)) = OPS.iter().find(|(m, _)| git_dir.join(m).exists()) {
        return Some(format!("builder-done: refused - nothing done: {at} holds an unfinished {name} ({marker}); finish or abort it there, then run this again\n"));
    }
    let paths = changed(tree);
    let unmerged = |xy: &str| xy.contains('U') || xy == "AA" || xy == "DD";
    if let Some((_, path)) = paths.iter().find(|(xy, _)| unmerged(xy)) {
        return Some(format!("builder-done: refused - nothing done: in {at} an unmerged path stands: {path}; resolve it and git add it, then run this again\n"));
    }
    if paths.is_empty() {
        return Some(format!("builder-done: refused - nothing to commit in {at}: the builder's work is not there (committed already, or in another tree); make builder-tree-release T={} F={} frees the tree\n", a.tasks.join(","), a.feature));
    }
    let marked =
        |path: &String| std::fs::read_to_string(tree.join(path)).is_ok_and(|t| has_conflict(&t));
    if let Some((_, path)) = paths.iter().find(|(_, path)| marked(path)) {
        return Some(format!("builder-done: refused - nothing done: a conflict's markers stand in {path} of {at}; resolve them, then run this again\n"));
    }
    let guards: Vec<&str> = paths
        .iter()
        .map(|(_, path)| path.as_str())
        .filter(|path| guard_file(path))
        .collect();
    if a.guard.is_empty() && !guards.is_empty() {
        return Some(format!("builder-done: refused - nothing done: the commit changes a guard file ({}), and its message owes a GUARD_EDIT_OK: line with the reason. Run it again with GUARD=:\n  {} GUARD=\"<what the guard-file edit does, and why it is legitimate>\"\n", guards.join(", "), a.command()));
    }
    None
}

/// The done commit of one of `tasks` that is not yet carried, in a refusal's words: its ref, its commit and the carry to run first.
fn waits(
    p: &Pool,
    dones: &[Done],
    tasks: &[String],
    feature: &str,
    on: &[String],
) -> Option<String> {
    let names: Vec<String> = tasks.iter().map(|t| format!("{feature}-{t}")).collect();
    let waiting = uncarried(&p.clone, dones);
    let waits = waiting
        .iter()
        .find(|d| names.contains(&d.name) && !on.contains(&d.sha))?;
    Some(format!(
        "{REFS}{} ({}, \"{}\") is done and not yet carried - carry it first: {}",
        waits.name,
        waits.sha.get(..10).unwrap_or(&waits.sha),
        waits.subject(),
        carry_command(p, &waits.sha)
    ))
}

/// The done commits of `feature`'s `tasks` that `tree`'s HEAD does not hold ([`uncarried`]'s test), each ONCE - two tasks built in
/// one bundle share a commit - and OLDEST FIRST by its author's time, the sha breaking a tie: what `make land` carries before anything
/// else (451 T397 part (c)). Each is the commit's sha with the refs it is kept under.
#[must_use]
pub fn to_carry(tree: &Path, feature: &str, tasks: &[String]) -> Vec<(String, Vec<String>)> {
    let key = feature_key(feature);
    let names: Vec<String> = tasks.iter().map(|t| format!("{key}-{t}")).collect();
    let dones = dones(tree);
    let mut open: BTreeMap<(u64, String), Vec<String>> = BTreeMap::new();
    for d in uncarried(tree, &dones) {
        let at = d.key.split('\t').next().and_then(|t| t.parse().ok());
        if names.contains(&d.name) {
            open.entry((at.unwrap_or_default(), d.sha.clone()))
                .or_default()
                .push(format!("{REFS}{}", d.name));
        }
    }
    open.into_iter()
        .map(|((_, sha), refs)| (sha, refs))
        .collect()
}

/// Why `tasks` are handed no tree yet (`make builder-tree`, 451 T398): one of them has a done commit the clone's HEAD does not hold,
/// and a handout brings its tree to that HEAD - so the task's next builder (a closing half) would start without the work it closes.
/// None where nothing of theirs waits, or where an apply program is known (`env.apply`), with which the handout builds on it. The carry it names always ends the wait: it deletes the ref at its verified end, also where
/// the pick came out empty (451 T397).
pub(crate) fn handout_waits(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<String> {
    if !env.apply.is_empty() {
        // the handout builds on it instead ([`build_on`], 461 T09)
        return None;
    }
    let w = waits(p, &dones(&p.clone), tasks, feature, &[])?;
    Some(format!("builder-tree: refused - no tree handed out: {w}\n  a handout starts at the clone's HEAD, so this task's next builder would start without that commit's work\n"))
}

/// A HANDOUT BUILDS ON ITS TASKS' OWN DONE COMMITS NOT YET CARRIED (461 T09, plan D14): each of [`to_carry`]'s commits, oldest first,
/// applied onto `tree` - just brought to the clone's HEAD and held for `holder` - uncommitted, by the no-commit carry's door
/// (`env.apply`, T05's `l7r-gate land --carry --no-commit "" <sha>` run in the tree), and a `builds-on` line logged for each, which
/// [`Found::unready`] reads so the hold's done supersedes those refs. What to say of it; or, where an apply does not end verified,
/// the refusal: the tree is put back clean at its HEAD for the caller to release, and the carry named as the way on (the record is
/// silent on a handout's conflict; the easier route, today's wait, is taken).
///
/// SEVERAL COMMITS STACK (461 T96): each after the first is applied `--stacked`, over the staged paths the earlier left - a repair
/// ejecting several changes (`make builder-brief REPAIR=r3`, six, 2026-11-28) and a bundle whose tasks each have a done commit (`T="T550
/// T301"`, the same day) were refused at the second for them. The builder hands them in as ONE commit: its `make builder-done T=<every
/// task>` commits the tree once, and each `builds-on` line's ref is superseded by it.
///
/// AN INTEGRATE REPAIR'S CONFLICT IS KEPT (`kept`, 461 T95): where a commit's apply stops with paths unmerged, they are left in the
/// tree for its builder, whose job is that conflict, and the `builds-on` line is logged as for a clean apply; for any other
/// handout the refusal stands. A commit before the last stops the stack there (461 T102: git picks nothing over unmerged paths, so
/// only the last's conflict was kept and an earlier one refused): the rest are logged `builds-on` too, so the one done supersedes
/// every ref, and named for the builder to apply stacked once it is resolved ([`rest`]).
pub(crate) fn build_on(
    p: &Pool,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    holder: &str,
    kept: bool,
    env: &Env,
) -> Result<String, String> {
    let mut said = String::new();
    rest::clear(tree);
    let all = to_carry(&p.clone, feature, tasks);
    let logged = |sha: &str| {
        builder_tree::log_line(
            p,
            &json!({"utc": env.now, "event": BUILDS_ON, "tree": tree, "detail": holder, "commit": sha}),
        );
        // 461 T151: an arbiter fix pending on that commit is read in this tree too, whose hand-in commits the work again
        let _ = landing::built_on(&p.clone, tree, sha);
    };
    for (i, (sha, refs)) in all.iter().enumerate() {
        let subject = text(
            git(&p.clone, &["log", "-1", "--format=%s", sha])
                .1
                .as_bytes(),
        );
        let named = format!(
            "{} ({}, \"{subject}\"), not yet carried",
            refs.join(", "),
            sha.get(..10).unwrap_or(sha)
        );
        // (an empty `apply` never reaches here with a commit: [`handout_waits`] refused the handout first)
        let (program, args) = env
            .apply
            .split_first()
            .map_or(("", &[][..]), |(p, a)| (p.as_str(), a));
        let stacked: &[&str] = if i == 0 { &[] } else { &["--stacked"] };
        let applied = Command::new(program)
            .args(args)
            .args(stacked)
            .args(["", sha.as_str()])
            .current_dir(tree)
            // the tree's own gate, as the pre-warm runs it: an inherited gate tree would read another tree's scripts
            .env_remove("L7R_GATE_TREE")
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| format!("it did not start ({program}: {e})"));
        let failed = match applied {
            Ok(o) if o.status.success() => None,
            Ok(o) => Some(format!(
                "it exited {}:\n{}{}",
                o.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            )),
            Err(why) => Some(why),
        };
        let unmerged = || {
            text(
                git(tree, &["diff", "--name-only", "--diff-filter=U"])
                    .1
                    .as_bytes(),
            )
        };
        let left = if kept && failed.is_some() {
            Some(unmerged()).filter(|u| !u.is_empty())
        } else {
            None
        };
        if let (Some(why), None) = (&failed, &left) {
            git(tree, &["reset", "-q", "--hard"]);
            git(tree, &["clean", "-fdq"]);
            return Err(format!("builder-tree: refused - no tree handed out: the handout could not build on {named}: its no-commit apply onto the clone's HEAD did not end verified - {}\n  the tree is put back at the clone's HEAD and free; carry it first: {}\n", why.trim_end(), carry_command(p, sha)));
        }
        logged(sha);
        match left {
            Some(paths) => {
                let paths = paths.replace('\n', " ");
                let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: {paths} (resolve each, `git add` it; the builder's done supersedes it)");
                let later: Vec<String> = all[i + 1..].iter().map(|(s, _)| s.clone()).collect();
                if !later.is_empty() {
                    for (s, refs) in &all[i + 1..] {
                        logged(s);
                        let _ = writeln!(
                            said,
                            "builder-tree: it builds on {} ({}), not yet carried: not applied yet",
                            refs.join(", "),
                            s.get(..10).unwrap_or(s)
                        );
                    }
                    said.push_str(&rest::write(tree, &env.apply, &later));
                    break;
                }
            }
            None => {
                let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the clone's HEAD uncommitted - the builder's done supersedes it");
            }
        }
    }
    Ok(said)
}

/// The stray profile files of `tree` (`default_*.profraw`, ignored), removed.
fn sweep(tree: &Path) {
    let (_, out, _) = git(
        tree,
        &["ls-files", "-o", "-z", "--", ":(glob)**/default_*.profraw"],
    );
    for stray in out.split('\0').filter(|f| !f.is_empty()) {
        let _ = std::fs::remove_file(tree.join(stray));
    }
}

/// The tree committed, kept and released (the module's doc, steps 2 to 6).
fn commit(f: &Found, env: &Env) -> Reply {
    let tree = &f.tree;
    f.sweep();
    let file = builder_tree::tree_git_dir(tree).join(MESSAGE);
    let _ = std::fs::write(&file, f.message());
    git(tree, &["add", "-A"]);
    let (ok, _, why) = git(tree, &["commit", "-q", "-F", &file.to_string_lossy()]);
    if !ok {
        git(tree, &["reset", "-q"]);
        return reply(String::new(), format!("builder-done: git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{why}", tree.display()), 1);
    }
    let sha = text(git(tree, &["rev-parse", "HEAD"]).1.as_bytes());
    f.kept_in(&sha, None, env)
}

/// A BUILDER'S TREE FOUND FOR ITS END (feature 461 T07): the arguments checked and the pool tree the tasks hold found, as
/// `make builder-done` finds it, with what its refusals, its commit and its keeping need - so the land crate's hand-in
/// (`land/hand_in.rs`, plan D3), which commits the tree on a base other than the HEAD it was handed out at, asks today's refusals
/// ([`Found::unready`]) and keeps its commit ([`Found::kept`]) as this command does, in process (`land` builds on `task`).
pub struct Found {
    p: Pool,
    tree: PathBuf,
    tasks: Vec<String>,
    feature: String,
    subject: String,
    /// MSG's body after its subject's blank line: the Decisions list (461 T171), "" where none.
    body: String,
    guard: String,
    dones: Vec<Done>,
}

impl Found {
    fn ask(&self) -> Ask<'_> {
        Ask {
            tasks: &self.tasks,
            feature: &self.feature,
            subject: &self.subject,
            body: &self.body,
            guard: &self.guard,
        }
    }

    /// The pool tree the tasks hold.
    #[must_use]
    pub fn tree(&self) -> &Path {
        &self.tree
    }

    /// The clone's HEAD when the tree was found: where a hand-in applies the work in phase 1 (`hand-in-base` = `clone`).
    #[must_use]
    pub fn clone_head(&self) -> &str {
        &self.p.head
    }

    /// The tasks, in the hold's order: the first names a hand-in's own files.
    #[must_use]
    pub fn tasks(&self) -> &[String] {
        &self.tasks
    }

    /// The feature's key.
    #[must_use]
    pub fn feature(&self) -> &str {
        &self.feature
    }

    /// The kind of builder the tree was last briefed for (`fix`, `measurement`, `build-half`, `closing-half`), from the pool's log
    /// ([`kind_of`], 461 T44); none where no brief names one.
    #[must_use]
    pub fn kind(&self) -> Option<String> {
        kind_of(&self.p, &self.tree, &self.holder())
    }

    /// The hold as the pool's log names it: the feature, then the tasks.
    fn holder(&self) -> String {
        format!("{} {}", self.feature, self.tasks.join(","))
    }

    /// The command as it was run, to print as a re-run.
    #[must_use]
    pub fn command(&self) -> String {
        self.ask().command()
    }

    /// The re-run as the gate script's own form, no make (461 T164): what a tree whose Makefile make cannot parse - a conflict's
    /// markers in it - runs in place of [`Found::command`], as the `builder-done` recipe would run it: in the tree, `MSG` and
    /// `GUARD` in the environment, `script` the launcher the recipe picks and `L7R_GATE_STALE_OK=1` where it sets it (`stale`).
    #[must_use]
    pub fn script_command(&self, script: &Path, stale: bool) -> String {
        // GUARD= always: the Makefile is a guard file, so a hand-in that changes it is refused without one (`unready`)
        format!(
            "cd {} && MSG={} GUARD={}{} {} land --hand-in {} {}",
            self.tree.display(),
            quoted(&self.ask().msg()),
            quoted(&self.guard),
            if stale { " L7R_GATE_STALE_OK=1" } else { "" },
            script.display(),
            self.tasks.join(","),
            self.feature
        )
    }

    /// Why the tree is not committed, nothing done (the module's doc, step 1); none where it is ready.
    #[must_use]
    pub fn unready(&self) -> Option<String> {
        let on = built_on(&self.p, &self.tree, &self.holder());
        unready(&self.p, &self.tree, &self.ask(), &self.dones, &on)
    }

    /// The commit's message: the subject, the `GUARD_EDIT_OK:` line where `GUARD=` was given, the co-author trailer.
    #[must_use]
    pub fn message(&self) -> String {
        let guard = if self.guard.is_empty() {
            String::new()
        } else {
            format!("GUARD_EDIT_OK: {}\n", self.guard)
        };
        let body = if self.body.is_empty() {
            String::new()
        } else {
            format!("\n{}\n", self.body)
        };
        format!("{}\n{body}{guard}\n{TRAILER}\n", self.subject)
    }

    /// The stray profile files removed (step 2).
    pub fn sweep(&self) {
        sweep(&self.tree);
    }

    /// The clone's git common directory: where the lane's files and the batch's ref are.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.p.common
    }

    /// The lane's repair entry the tree's builder was briefed for (`make builder-brief REPAIR=`, the last brief line naming one).
    #[must_use]
    pub fn repair(&self) -> Option<String> {
        briefs(&self.p, &self.tree, &self.holder())
            .iter()
            .filter_map(|e| e["repair"].as_str().map(str::to_owned))
            .next_back()
    }

    /// Why the tree itself is not committed ([`Found::unready`] without its last ask, the tasks' done commits not yet carried): a
    /// batch's fix-up's refusals (461 T155).
    #[must_use]
    pub fn unfit(&self) -> Option<String> {
        unfit(&self.tree, &self.ask())
    }

    /// A BATCH'S FIX-UP KEPT (461 T155; the land crate's `hand_in/fixup.rs`, which has moved the batch's ref onto `sha`): its `done`
    /// line with the entry it answers (`repair_of`) and NO `handed_in` - it is the batch's next attempt, never a hand-in the lane
    /// would batch - NO done ref (the tasks' refs are the batch's own changes, which this would write over), the tree released
    /// and the tasks' starts in it ended.
    #[must_use]
    pub fn fixed(&self, sha: &str, at: &str) -> Reply {
        self.fixed_in(sha, at, &Env::live())
    }

    pub(crate) fn fixed_in(&self, sha: &str, at: &str, env: &Env) -> Reply {
        let said = format!("the batch's ONE fix-up: {at} moved onto it, the batch's next attempt (make lane for its place) - no done ref, no hand-in of its own");
        self.answered_in(sha, None, &said, env)
    }

    /// A STAGED SETTING'S INTEGRATE REPAIR KEPT (464 T03; the land crate's `hand_in/integrate.rs`, which has moved `at`, `staging`,
    /// onto `sha`): as a fix-up's ([`Found::fixed`]) - its `done` line with the entry it answers (`repair_of`) and `"base":
    /// "staged"`, NO done ref and NO `handed_in` - since the commit already stands on `staging`, no lane batches it, a `why` `main`
    /// entry has no task to key a ref under, and a `why` `revert` entry's task is the failing change's, whose done ref the change's own
    /// repair builds on and this commit would write over. The tree released and the tasks' starts in it ended.
    #[must_use]
    pub fn integrated(&self, sha: &str, at: &str) -> Reply {
        self.integrated_in(sha, at, &Env::live())
    }

    pub(crate) fn integrated_in(&self, sha: &str, at: &str, env: &Env) -> Reply {
        let said = format!("the integrate repair's commit: {at} moved onto it - no done ref, no hand-in for the lane to batch");
        self.answered_in(sha, Some("staged"), &said, env)
    }

    /// The `done` line of a commit that answers a repair entry outside the lane's hand-ins ([`Found::fixed`],
    /// [`Found::integrated`]), the tree released and its starts ended, `said` the reply's words for it.
    fn answered_in(&self, sha: &str, base: Option<&str>, said: &str, env: &Env) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let holder = self.holder();
        let mut line =
            json!({"utc": env.now, "event": "done", "tree": tree, "detail": holder, "commit": sha});
        if let Some(r) = self.repair() {
            line["repair_of"] = json!(r);
        }
        if let Some(base) = base {
            line["base"] = json!(base);
        }
        builder_tree::log_line(p, &line);
        let mut freed = builder_tree::release(p, a.tasks, a.feature, env);
        let _ = l7r_shared::speckit::marks::end_in(&p.common, tree, a.feature, a.tasks);
        freed.stdout = format!(
            "builder-done: {} committed as {} (\"{}\"), {said}\n{}",
            tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            freed.stdout
        );
        freed
    }

    /// `sha`, the tree's commit, kept under the tasks' done refs, its `done` line logged (for a hand-in with `"handed_in": true` and
    /// `"base"`, the word of the base its commit stands on - `handed_in`, 461 T133: `clone`, `origin`, `staged`, or `start` for a
    /// build half kept off `staging`), the tree released and the next two commands printed (steps 4 to 6).
    #[must_use]
    pub fn kept(&self, sha: &str, handed_in: Option<&str>) -> Reply {
        self.kept_in(sha, handed_in, &Env::live())
    }

    /// A HAND-IN STOPPED ON A CONFLICT THE BUILDER MUST RESOLVE (461 T133, plan D17 step 2 and D23; data-model.md, "The pool's
    /// log"): one `hand-in-conflict` line on the pool's log - `tree`, `tasks`, `paths` - written under every setting of the
    /// hand-in base, so the conflicts met at hand-in can be counted against those returned later (`make tier-counts`, T141).
    pub fn conflicted(&self, paths: &[String]) {
        let line = json!({"utc": Env::live().now, "event": "hand-in-conflict", "tree": self.tree, "detail": self.holder(), "tasks": self.tasks, "paths": paths});
        builder_tree::log_line(&self.p, &line);
    }

    fn kept_in(&self, sha: &str, handed_in: Option<&str>, env: &Env) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        // a carried commit's ref has done its job; the refs left are the commits that wait
        let waiting: Vec<&str> = uncarried(&p.clone, &self.dones)
            .iter()
            .map(|d| d.name.as_str())
            .collect();
        for d in self
            .dones
            .iter()
            .filter(|d| !waiting.contains(&d.name.as_str()))
        {
            git(
                &p.clone,
                &["update-ref", "-d", &format!("{REFS}{}", d.name)],
            );
        }
        let mut kept = Vec::new();
        for task in a.tasks {
            let name = format!("{REFS}{}", a.ref_of(task));
            git(&p.clone, &["update-ref", &name, sha]);
            kept.push(name);
        }
        let holder = self.holder();
        let mut line =
            json!({"utc": env.now, "event": "done", "tree": tree, "detail": holder, "commit": sha});
        if let Some(k) = entry_of(p, tree, &holder) {
            line["entry"] = json!(k);
        }
        // 461 T16: the lane's repair entry the brief named, which this done answers (the queue's and the lane's `repair_of`)
        if let Some(r) = self.repair() {
            line["repair_of"] = json!(r);
        }
        if let Some(base) = handed_in {
            line["handed_in"] = json!(true);
            line["base"] = json!(base);
        }
        builder_tree::log_line(p, &line);
        // 461 T151: the round arbiter's fix this tree's hand-in kept pending (`ARBITER_FIX=`) is this commit's from here - BEFORE
        // the release, which drops an entry whose hand-in never ended; and an unended one of these tasks from another tree goes
        let key = builder_tree::feature_key(a.feature);
        let same = |f: &str, t: &str| {
            builder_tree::feature_key(f) == key && a.tasks.iter().any(|x| x == t)
        };
        let (Ok(superseded) | Err(superseded)) = landing::kept(&p.clone, tree, sha, &same);
        let mut freed = builder_tree::release(p, a.tasks, a.feature, env);
        freed.stdout.insert_str(0, &superseded);
        // 461 T110: the tasks' starts in this tree end with the hand-in - the work is the lane's (or the landing's) now, not the tree's
        if l7r_shared::speckit::marks::end_in(&p.common, tree, a.feature, a.tasks) > 0 {
            let _ = writeln!(freed.stdout, "builder-done: the start of {} {} in {} is ended - its mark there removed, so it holds no landing (461 T110); the start log keeps the start", a.feature, a.tasks.join(","), tree.display());
        }
        let next = crate::builder_queue::dispatch(p, a.feature);
        // a hand-in's commit stands on where work lands, its first pass answered: the lane's to land, not `make land`'s (461 T08, D3
        // step 6, `contracts/lane-cli.md`)
        let out = if handed_in.is_some() {
            format!(
                "builder-done: {} committed as {} (\"{}\"), kept at {}\n{}builder-done: NEXT - the next dispatch (the tree is free now; these tasks' own next builder, a closing half, too: its handout builds on this commit, 461 T09):\n  1. {next}handed in to the lane (make lane for its place)\n",
                tree.display(),
                sha.get(..10).unwrap_or(sha),
                a.subject,
                kept.join(", "),
                freed.stdout,
            )
        } else {
            format!(
            "builder-done: {} committed as {} (\"{}\"), kept at {}\n{}builder-done: NEXT, in this order - the next dispatch FIRST, the landing after it (the tree is free now; the landing carries this commit and can run while the next builder works; these tasks' own next builder, a closing half, needs no carry first: its handout builds on this commit, 461 T09):\n  1. {next}  2. make land F={} T=\"{}\" NOTE=\"<what was verified>\" - it carries this commit first (by hand, or where a carry stopped: {})\n",
            tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            kept.join(", "),
            freed.stdout,
            a.feature,
            a.tasks.join(" "),
            carry_command(p, sha)
            )
        };
        reply(out, freed.stderr, freed.code)
    }
}

/// `l7r-gate builder-done <tasks> <feature>` from `cwd`, `MSG` and `GUARD` read from the environment.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    cli_with(args, cwd, &var("MSG"), &var("GUARD"))
}

/// [`cli`] with the subject and the guard-edit reason handed in, as the land crate's test of the whole sequence asks it
/// (`land/carry/tests.rs`: a test never sets `MSG` in its own process, where every other test's commands would inherit it).
#[must_use]
pub fn cli_with(args: &[String], cwd: &Path, msg: &str, guard: &str) -> Reply {
    run(args, cwd, &Env::live(), msg, guard)
}

pub(crate) fn run(args: &[String], cwd: &Path, env: &Env, msg: &str, guard: &str) -> Reply {
    let f = match found(args, cwd, msg, guard) {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    if let Some(why) = f.unready() {
        return refused(why);
    }
    commit(&f, env)
}

/// `make builder-done`'s arguments checked and the pool tree its tasks hold found ([`Found`]); the refusal where either fails.
///
/// # Errors
/// The command's refusal, nothing done: no tasks, feature or subject, a guard reason too short, no repository, no tree held by
/// exactly these tasks, or that tree gone from disk.
pub fn found(args: &[String], cwd: &Path, msg: &str, guard: &str) -> Result<Found, Reply> {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let tasks = task_list(arg(0));
    let feature = feature_key(arg(1));
    if tasks.is_empty() {
        return Err(refused(USAGE.to_owned()));
    }
    if feature.is_empty() {
        return Err(refused(format!(
            "builder-done: refused - F=<feature> (or SPECIFY_FEATURE) names the feature whose tasks hold the tree\n{USAGE}"
        )));
    }
    // MSG's first line is the subject; a body after a blank line is kept - the Decisions list a review tier past the builder's asks
    // for (461 T171, `land/hand_in/decisions.rs`)
    let (subject, body) = match msg.trim().split_once('\n') {
        Some((subject, rest)) => (subject.trim(), Some(rest)),
        None => (msg.trim(), None),
    };
    let body = match body.map(|b| b.strip_prefix('\n').or_else(|| b.strip_prefix("\r\n"))) {
        None => "",
        Some(Some(body)) => body.trim(),
        Some(None) => "\n",
    };
    if subject.is_empty() || body == "\n" {
        return Err(refused(format!(
            "builder-done: refused - MSG is the commit's subject, one line, then (a body, the Decisions list) a blank line and the body\n{USAGE}"
        )));
    }
    let guard = guard.trim();
    if !guard.is_empty() && !l7r_shared::escape::enough(guard) {
        return Err(refused("builder-done: refused - GUARD needs a reason of two words or more: it is the commit's GUARD_EDIT_OK: line\n".to_owned()));
    }
    let Some(p) = builder_tree::pool(cwd) else {
        return Err(refused(
            "builder-done: not in a git repository\n".to_owned(),
        ));
    };
    let trees = builder_pool::read(&p.common);
    let Some(held) = trees
        .iter()
        .find(|t| builder_tree::holds(t, &tasks, &feature))
    else {
        return Err(refused(format!(
            "builder-done: refused - {feature} {} holds no pool tree (make builder-trees lists them)\n",
            tasks.join(",")
        )));
    };
    let all = |a: &[String]| a.iter().cloned().collect::<BTreeSet<String>>();
    if all(&held.tasks) != all(&tasks) {
        return Err(refused(format!(
            "builder-done: refused - {} is held by {}: make builder-done T={} F={feature} MSG=...\n",
            held.tree.display(),
            held.holder(),
            held.tasks.join(",")
        )));
    }
    if !held.tree.is_dir() {
        return Err(refused(format!(
            "builder-done: refused - {} is gone from disk: make builder-tree-release T={} F={feature}, then make builder-tree-drop\n",
            held.tree.display(),
            held.tasks.join(",")
        )));
    }
    let dones = dones(&p.clone);
    Ok(Found {
        tree: held.tree.clone(),
        tasks: held.tasks.clone(),
        feature,
        subject: subject.to_owned(),
        body: body.to_owned(),
        guard: guard.to_owned(),
        dones,
        p,
    })
}

mod listing;
pub(crate) mod rest;
pub(crate) use listing::listed;

#[cfg(test)]
mod tests;
