// `l7r-gate builder-done` (feature 451 T394; the GM, 2026-11-27, on `make task-time`'s 123.3 blocking minutes for the second tier:
// "if our tooling indicates that we have spent over 2 hours blocking on the second tier then that's a HUGE problem, either with
// our measurements or with our process, and we should get to the botom of that ASAP"): A POOL TREE GOES TO ITS NEXT TASK THE
// MOMENT ITS BUILDER'S WORK IS COMMITTED. Measured 2026-11-27 (`docs/records/measurements/2026-11-27/tree-idle/results.md`): the three warm
// trees stood idle 336 of 1,440 tree-minutes (23%) of an eight-hour window with the queue never short, because the coordinating
// session worked a builder's end in the order commit, carry, resolve, check, land - and only then briefed the next builder.
// Nothing requires that order: a linked worktree's commit is in the clone's object store, and `make carry` takes `COMMIT=`.
//
// `make builder-done T=<task(s)> F=<n> MSG="<subject>" [GUARD="<guard-edit reason>"]`, in the pool tree the registry says the
// tasks hold (never passed):
//
// 1. REFUSES WITH NOTHING DONE where the tree holds an operation git left unfinished (a cherry-pick, merge, revert, rebase), an
//    unmerged path, a conflict's markers in a changed file (`conflict_marker_hooks::has_conflict`, its exemption kept), nothing
//    to commit, a scratch file in the tree (at its root, or under a root `scratchpad/`, `scratch/` or `tmp/`, 477 T457) or an item
//    inserted under another's doc comment ([`delta`], 468 T151),
//    a changed guard file with no `GUARD=` (the refusal prints the exact re-run), or a done commit of one of the tasks
//    that is not yet carried and that the tree's handout did not build on (the ref is never written over while its commit waits;
//    since 461 T09, plan D14, `make builder-tree` applies such a commit onto the task's next tree uncommitted, [`build_on`], logged
//    `builds-on`, and that hold's commit supersedes the ref; with no apply program it refuses the handout, [`handout_waits`], 451
//    T398 - so this is the backstop for a tree held some other way);
// 2. removes the stray `default_*.profraw` files an instrumented binary dropped;
// 3. stages everything not ignored and commits it through `git commit -F <file>`: `MSG` the subject, a `GUARD_EDIT_OK:` line when
//    `GUARD=` is given, the co-author trailer;
// 4. keeps the commit under a ref, so it outlives the tree's next handout (an unreferenced commit is git's to prune): at the setting
//    `hand-in-ref` `branch`, in force since 2026-12-05, the handout's task branch, and for an `ALSO=` task, which no handout named,
//    `refs/l7r/done/<feature>-<task>`; at the other setting that done ref for every task ([`Found::keep_refs`]). It appends a
//    `done` line to the pool's log (the tree, the holder, the commit, the time);
// 5. releases the tree, as `make builder-tree-release` does ([`builder_tree::release`]) - but a tree briefed for a repair whose
//    builder hands in a subset of its hold (468 T202: one commit a task, each `done` line naming its own tasks) stays held for the
//    rest ([`Found::stays`]), the last of them releasing it;
// 6. prints, last, the two commands the session runs next, IN THIS ORDER: the next dispatch, then `make land` of these tasks, which
//    carries their done commits itself (451 T397 part (c), the land crate's `carry_done.rs`), `make carry` named beside it for a
//    carry by hand or one a landing stopped on (451 T450); after a hand-in (`l7r-gate land --hand-in`, 461 T08) the second is
//    `handed in to the lane (make lane for its place)`. It never carries, lands or pushes. Since 461 T43 a fix or closing-half
//    builder runs it itself at its stop point (`builder_brief.rs`'s HAND IN line), and since 461 T44 a build half and a
//    measurement too, their hand-in putting off the plan section's asks ([`Found::kind`], the kind their brief logged), so it is
//    the builder that reads these lines and its report relays the next dispatch; the session runs it for a builder stopped short.
//
// THE GUARD-FILE RULE IS ASKED HERE, IN PROCESS: the guards are hooks on a tool call, and a `git commit` this command runs is none,
// so nothing else would hold the commit to its `GUARD_EDIT_OK:` line. [`guard_file`] asks the guard's own list by name,
// `l7r_base::guard_files::named`, which `guard_file_hooks` reads too (467 T23: the copy held here until then had drifted from it).
//
// THE NEXT DISPATCH IS THE QUEUE'S (451 T313, T395): step 1 is `specs/<feature>/queue.txt`'s next READY entry (performance work first, FR-013) that overlaps no task
// holding a tree, with its exact `make builder-brief` command ([`crate::builder_queue::dispatch`]); with none to hand out, or no
// queue to read, it says why and the command still ends 0 - the tree is committed. A placeholder stood here while the queue was
// prose (`queue.md`: numbered items naming several tasks, "after T316", "LANDED"), which no code could read without guessing.
//
// WHAT IS CARRIED ([`uncarried`], which `make builder-trees` lists after the trees): a done commit waits while its ref stands
// and the clone's HEAD holds no commit of its AUTHOR'S TIME and SUBJECT. `make carry` in the clone (one in a linked worktree keeps it,
// 451 T404) deletes the ref at its verified end -
// carried, or an empty pick skipped because HEAD holds the changes already (451 T397) - so the ref alone would do for a commit
// carried by that command; the second test covers a commit that reached HEAD another way (a carry stopped on a conflict and
// finished by hand): a carry is a cherry-pick, so the carried commit has another id and `git branch --contains` never names it,
// while a cherry-pick keeps the author's time and the subject. A carry that kept both sides of a conflict is still found, where a
// patch-id comparison (`git cherry`) would miss it. From phase 2's base (the clone's `hand-in-base` not `clone`, 461 T22, T130, plan D8)
// `make builder-trees` asks it of `origin/main` instead ([`listed`]): the lane lands there and deletes the ref after its push, so
// what it lists waits on the lane; the hand-in's and the handout's own asks stay on the clone's HEAD, which D13 keeps at
// `origin/main` from then on.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;
use serde_json::json;

use crate::builder_tree::{self, refused, text, Env, Pool};
use crate::reply;
use l7r_gate_task_base::held::{git, REFS};
use l7r_gate_task_tree::dones::{
    briefs, build_on, built_on, carry_command, dones, entry_of, kind_of, off_staging, pool_log,
    rest, uncarried, whole, Done,
};

const USAGE: &str = "usage: make builder-done T=<task(s)> F=<n> MSG=\"<the commit's subject>\" [GUARD=\"<guard-edit reason>\"]\n";
// The co-author trailer for the model the session runs (468 T197, `trailer.rs`), read from the process's environment.
#[must_use]
pub(crate) fn trailer() -> String {
    trailer::of(&|k| std::env::var(k).ok())
}
// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "builder-done-message";
// What git leaves in a tree's git directory while an operation stands unfinished, and its name.
const OPS: [(&str, &str); 6] = [
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("MERGE_HEAD", "merge"),
    ("REVERT_HEAD", "revert"),
    ("sequencer/todo", "pick of several commits"),
    ("rebase-merge", "rebase"),
    ("rebase-apply", "rebase or mailbox apply"),
];

// A guard file by its path in the tree: the guard's own list, `l7r_base::guard_files::named` (467 T23), asked of `/<rel>`.
pub(crate) fn guard_file(rel: &str) -> bool {
    l7r_base::guard_files::named(&format!("/{rel}"))
}

// `s` as one word of a shell command.
pub(crate) fn quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// What a caller asks: the tasks, the feature's key, the commit's subject, MSG's body (the Decisions list, "" where none) and the
// guard-edit reason.
struct Ask<'a> {
    tasks: &'a [String],
    feature: &'a str,
    subject: &'a str,
    body: &'a str,
    guard: &'a str,
}

impl Ask<'_> {
    // The command as it was run, `GUARD=` left for the caller to add.
    fn command(&self) -> String {
        format!(
            "make builder-done T={} F={} MSG={}",
            self.tasks.join(","),
            self.feature,
            quoted(&self.msg())
        )
    }

    // MSG whole, as a re-run gives it: the subject, then a blank line and the body where there is one (461 T176). WHY: a re-run
    // that carried the subject alone, run verbatim past review-tier builder, lost the Decisions list and was refused for it.
    fn msg(&self) -> String {
        if self.body.is_empty() {
            self.subject.to_owned()
        } else {
            format!("{}\n\n{}", self.subject, self.body)
        }
    }

    // The task's done ref after [`REFS`]: `<feature>-<task>`, another feature's task (`464:T82`, a repair spanning features) under
    // its own feature (464 T129: `462-464:T82` is no valid ref name, so git kept none).
    fn ref_of(&self, task: &str) -> String {
        l7r_lane::lane_log::ref_name(self.feature, task)
    }
}

// The paths a `git status --porcelain --no-renames -uall -z` names, each with its two status letters.
fn changed(status: &str) -> Vec<(String, String)> {
    status
        .split('\0')
        .filter_map(|e| Some((e.get(..2)?.to_owned(), e.get(3..)?.to_owned())))
        .collect()
}

// What a tree's refusals are read from ([`stands`], judged by [`unfit_of`]).
#[derive(Default)]
struct Stands {
    // The operation git left unfinished there: its marker and its name.
    op: Option<(&'static str, &'static str)>,
    // The paths `git add -A` would stage, each with its two status letters.
    paths: Vec<(String, String)>,
    // The first of them holding a conflict's markers.
    marked: Option<String>,
    // The Rust files' diff against HEAD, one line of context.
    diff: String,
    // Why an integrate repair's rest is not all in the tree.
    unapplied: Option<String>,
}

// `tree` as its refusals read it; or why git could not name its git directory, nothing more asked of it.
fn stands(tree: &Path, doors: &Doors) -> Result<Stands, String> {
    let git_dir = (doors.git_dir)(tree)?;
    let op = OPS.iter().find(|(m, _)| git_dir.join(m).exists()).copied();
    let status = ["status", "--porcelain", "--no-renames", "-uall", "-z"];
    let paths = changed(&(doors.git)(tree, &status).1);
    // PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tool_commits
    let marked =
        |path: &String| std::fs::read_to_string(tree.join(path)).is_ok_and(|t| has_conflict(&t));
    let marked = paths.iter().map(|(_, p)| p).find(|p| marked(p)).cloned();
    let diff = [
        "diff",
        "HEAD",
        "--no-color",
        "--no-ext-diff",
        "-U1",
        "--",
        "*.rs",
    ];
    Ok(Stands {
        op,
        marked,
        diff: (doors.git)(tree, &diff).1,
        unapplied: (doors.unapplied)(tree, &paths),
        paths,
    })
}

// What of `tree` itself refuses its commit ([`Found::unready`]'s asks but the last, the tasks' done commits not yet carried - which
// a batch's fix-up never asks, 461 T155: its tasks' done commits are the batch's own, waiting on the lane).
fn unfit(tree: &Path, a: &Ask, doors: &Doors) -> Option<String> {
    match stands(tree, doors) {
        Ok(s) => unfit_of(tree, &s, a),
        Err(e) => Some(format!(
            "builder-done: refused - nothing done: {e}; run this again\n"
        )),
    }
}

// [`unfit`], judged from what was read of `tree`.
fn unfit_of(tree: &Path, s: &Stands, a: &Ask) -> Option<String> {
    let at = tree.display();
    if let Some((marker, name)) = s.op {
        return Some(format!("builder-done: refused - nothing done: {at} holds an unfinished {name} ({marker}); finish or abort it there, then run this again\n"));
    }
    let unmerged = |xy: &str| xy.contains('U') || xy == "AA" || xy == "DD";
    if let Some((_, path)) = s.paths.iter().find(|(xy, _)| unmerged(xy)) {
        return Some(format!("builder-done: refused - nothing done: in {at} an unmerged path stands: {path}; resolve it and git add it, then run this again\n"));
    }
    if s.paths.is_empty() {
        return Some(format!("builder-done: refused - nothing to commit in {at}: the builder's work is not there (committed already, or in another tree); make builder-tree-release T={} F={} frees the tree\n", a.tasks.join(","), a.feature));
    }
    if let Some(path) = &s.marked {
        return Some(format!("builder-done: refused - nothing done: a conflict's markers stand in {path} of {at}; resolve them, then run this again\n"));
    }
    let strays = delta::stray(&s.paths);
    if !strays.is_empty() {
        let each: Vec<String> = strays
            .iter()
            .map(|s| format!("{s} (rm {})", tree.join(s).display()))
            .collect();
        return Some(format!("builder-done: refused - nothing done: a scratch file in the tree: {} - a builder's scratch goes in its session's scratchpad outside the tree, never the tree (468 T151, 477 T457); remove each, then run this again\n", each.join("; ")));
    }
    let docs = delta::displaced(&s.diff);
    if !docs.is_empty() {
        return Some(format!("builder-done: refused - nothing done: an item inserted between another item's doc comment and that item takes its doc (468 T151): {} - move the inserted item above that doc comment, then run this again\n", docs.join("; ")));
    }
    if s.unapplied.is_some() {
        return s.unapplied.clone();
    }
    let guards: Vec<&str> = s
        .paths
        .iter()
        .map(|(_, path)| path.as_str())
        .filter(|path| guard_file(path))
        .collect();
    if a.guard.is_empty() && !guards.is_empty() {
        return Some(format!("builder-done: refused - nothing done: the commit changes a guard file ({}), and its message owes a GUARD_EDIT_OK: line with the reason. Run it again with GUARD=:\n  {} GUARD=\"<what the guard-file edit does, and why it is legitimate>\"\n", guards.join(", "), a.command()));
    }
    None
}

// The tree committed, kept and released (the module's doc, steps 2 to 6).
fn commit(f: &Found) -> Reply {
    let tree = &f.tree;
    let git = &f.doors.git;
    f.sweep();
    let file = match (f.doors.git_dir)(tree) {
        Ok(dir) => dir.join(MESSAGE),
        Err(e) => {
            return reply(
                String::new(),
                format!(
                    "builder-done: nothing committed in {}, the tree still held: {e}\n",
                    tree.display()
                ),
                1,
            )
        }
    };
    let _ = std::fs::write(&file, f.message());
    git(tree, &["add", "-A"]);
    let (ok, _, why) = git(tree, &["commit", "-q", "-F", &file.to_string_lossy()]);
    if !ok {
        git(tree, &["reset", "-q"]);
        return reply(String::new(), format!("builder-done: git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{why}", tree.display()), 1);
    }
    match made(tree, git(tree, &["rev-parse", "HEAD"]), git) {
        Ok(sha) => f.kept(&sha, None),
        Err(why) => reply(String::new(), why, 1),
    }
}

// The commit just made in `tree`, by its `git rev-parse HEAD` answer (`read`, `sha`, `why`); one unread - git not started, or its
// HEAD unreadable - undone by a soft reset, nothing left staged, and the refusal. 462 T647: an unread HEAD was kept as "" - the
// carried done refs deleted, an empty ref asked, a `done` line with no commit and the tree released.
fn made(
    tree: &Path,
    (read, sha, why): Ran,
    git: &dyn Fn(&Path, &[&str]) -> Ran,
) -> Result<String, String> {
    let sha = text(sha.as_bytes());
    if read && !sha.is_empty() {
        return Ok(sha);
    }
    let (undone, _, how) = git(tree, &["reset", "-q", "--soft", "HEAD~1"]);
    git(tree, &["reset", "-q"]);
    let at = tree.display();
    let why = why.trim();
    Err(if undone {
        format!("builder-done: the commit in {at} was made but its HEAD could not be read ({why}) - undone: nothing committed, nothing left staged, the tree still held; run this again\n")
    } else {
        format!("builder-done: the commit in {at} was made but its HEAD could not be read ({why}) nor the commit undone ({}) - the tree still held; run `git -C {at} reset -q --soft HEAD~1`, then this again\n", how.trim())
    })
}

// A BUILDER'S TREE FOUND FOR ITS END (feature 461 T07): the arguments checked and the pool tree the tasks hold found, as
// `make builder-done` finds it, with what its refusals, its commit and its keeping need - so the land crate's hand-in
// (`land/hand_in.rs`, plan D3), which commits the tree on a base other than the HEAD it was handed out at, asks today's refusals
// ([`Found::unready`]) and keeps its commit ([`Found::kept`]) as this command does, in process (`land` builds on `task`).
pub struct Found {
    pub p: Pool,
    pub tree: PathBuf,
    // The tasks this hand-in answers: the hold's, or a subset of a repair's hold (468 T202).
    pub tasks: Vec<String>,
    // The tree's whole hold, as the registry names it: what its brief lines' detail names.
    pub held: Vec<String>,
    // The hold's tasks neither this hand-in nor an earlier one from the tree answers: the tree stays held for them (468 T202).
    pub rest: Vec<String>,
    pub feature: String,
    pub subject: String,
    // MSG's body after its subject's blank line: the Decisions list (461 T171), "" where none.
    pub body: String,
    pub guard: String,
    // The tasks MSG names built in full by this hand-in beside the held ones (`ALSO=`, 468 T161, `also.rs`).
    also: Vec<String>,
    dones: Vec<Done>,
    // The co-author trailer, read once at [`found`] (468 T197).
    trailer: String,
    // The parts of a step timed since its line was last written (`parts.rs`, 462 T604).
    spans: RefCell<Vec<Part>>,
    // What it asks of git and of the pool's trees (`doors.rs`, 491 T35).
    doors: Doors,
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

    // The pool tree the tasks hold.
    #[must_use]
    pub fn tree(&self) -> &Path {
        &self.tree
    }

    // The clone's HEAD when the tree was found: where a hand-in applies the work in phase 1 (`hand-in-base` = `clone`).
    #[must_use]
    pub fn clone_head(&self) -> &str {
        &self.p.head
    }

    // The tasks, in the hold's order: the first names a hand-in's own files.
    #[must_use]
    pub fn tasks(&self) -> &[String] {
        &self.tasks
    }

    // The feature's key.
    #[must_use]
    pub fn feature(&self) -> &str {
        &self.feature
    }

    // The kind of builder the tree was last briefed for (`fix`, `measurement`, `build-half`, `closing-half`), from the pool's log
    // ([`kind_of`], 461 T44); none where no brief names one.
    #[must_use]
    pub fn kind(&self) -> Option<String> {
        whole::kind(kind_of(&self.p, &self.tree, &self.holder()), &self.body)
    }

    // The hold as the pool's log names it: the feature, then the tasks.
    fn holder(&self) -> String {
        format!("{} {}", self.feature, self.held.join(","))
    }

    // The tasks this hand-in answers as its `done` line names them: the feature, then the tasks (the hold's but where a repair's
    // builder hands in a subset, 468 T202, which the queue's reader answers task by task, `repairs::unanswered`).
    fn detail(&self) -> String {
        format!("{} {}", self.feature, self.tasks.join(","))
    }

    // The command as it was run, to print as a re-run.
    #[must_use]
    pub fn command(&self) -> String {
        self.ask().command()
    }

    // The re-run as the gate script's own form, no make (461 T164): what a tree whose Makefile make cannot parse - a conflict's
    // markers in it - runs in place of [`Found::command`], as the `builder-done` recipe would run it: in the tree, `MSG` and
    // `GUARD` in the environment, `script` the launcher the recipe picks and `L7R_GATE_STALE_OK=1` where it sets it (`stale`).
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

    // Why the tree is not committed, nothing done (the module's doc, step 1); none where it is ready.
    #[must_use]
    pub fn unready(&self) -> Option<String> {
        let mut on = built_on(&self.p, &self.tree, &self.holder());
        // 477 T469: the briefed repair's own ejected changes are this commit's work too
        on.extend(build_on::ejected_by(&self.p, self.repair().as_deref()));
        // `on`: the done commits its handout built on, which wait on no carry - this commit holds their work and supersedes their
        // refs (461 T09, D14)
        self.unfit().or_else(|| {
            let waiting = self.waiting();
            build_on::waits_in(&self.p, &waiting, &self.tasks, &self.feature, &on)
                .map(|w| format!("builder-done: refused - nothing done: {w}\n"))
        })
    }

    // The done commits the clone's HEAD does not hold.
    fn waiting(&self) -> Vec<&Done> {
        let shas = (self.doors.uncarried)(&self.p.clone, &self.dones);
        let held = |d: &&Done| shas.contains(&d.sha);
        self.dones.iter().filter(held).collect()
    }

    // The commit's message: the subject, the `GUARD_EDIT_OK:` line where `GUARD=` was given, the co-author trailer.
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
        format!("{}\n{body}{guard}\n{}\n", self.subject, self.trailer)
    }

    // The stray profile files removed (step 2).
    pub fn sweep(&self) {
        let strays = ["ls-files", "-o", "-z", "--", ":(glob)**/default_*.profraw"];
        let (_, out, _) = (self.doors.git)(&self.tree, &strays);
        for stray in out.split('\0').filter(|f| !f.is_empty()) {
            let _ = std::fs::remove_file(self.tree.join(stray));
        }
    }

    // The clone's git common directory: where the lane's files and the batch's ref are.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.p.common
    }

    // The lane's repair entry the tree's builder was briefed for (`make builder-brief REPAIR=`, the last brief line naming one).
    #[must_use]
    pub fn repair(&self) -> Option<String> {
        briefs(&self.p, &self.tree, &self.holder())
            .iter()
            .filter_map(|e| e["repair"].as_str().map(str::to_owned))
            .next_back()
    }

    // When the tree's builder was last briefed: the last brief line's `utc` (468 T28: a batch's fix-up shows its builder each red
    // appended to its repair after that line).
    #[must_use]
    pub fn briefed(&self) -> Option<String> {
        briefs(&self.p, &self.tree, &self.holder())
            .iter()
            .filter_map(|e| e["utc"].as_str().map(str::to_owned))
            .next_back()
    }

    // Why the tree itself is not committed ([`Found::unready`] without its last ask, the tasks' done commits not yet carried): a
    // batch's fix-up's refusals (461 T155).
    #[must_use]
    pub fn unfit(&self) -> Option<String> {
        unfit(&self.tree, &self.ask(), &self.doors)
    }

    // `sha`, the tree's commit, kept under the tasks' done refs, its `done` line logged (for a hand-in with `"handed_in": true` and
    // `"base"`, the word of the base its commit stands on - `handed_in`, 461 T133: `clone`, `origin`, `staged`, or `start` for a
    // build half kept off `staging`), the tree released and the next two commands printed (steps 4 to 6).
    #[must_use]
    pub fn kept(&self, sha: &str, handed_in: Option<&str>) -> Reply {
        self.kept_in(sha, handed_in, &(self.doors.env)())
    }

    // The tree turned back to the Rust builders (497 T09, `builder_tree/back.rs`): its work since commit `since` kept, the `code`
    // paths named, the tree freed; or why it was not, the tree still held.
    pub fn turned_back(&self, since: &str, code: &[String]) -> Result<Reply, String> {
        let held = l7r_base::builder_pool::Tree {
            tree: self.tree.clone(),
            feature: self.feature.clone(),
            tasks: self.held.clone(),
            since: String::new(),
        };
        (self.doors.turn_back)(&self.p, (&held, since, code), &(self.doors.env)())
    }

    // A HAND-IN STOPPED ON A CONFLICT THE BUILDER MUST RESOLVE (461 T133, plan D17 step 2 and D23; data-model.md, "The pool's
    // log"): one `hand-in-conflict` line on the pool's log - `tree`, `tasks`, `paths` - written under every setting of the
    // hand-in base, so the conflicts met at hand-in can be counted against those returned later (`make tier-counts`, T141).
    pub fn conflicted(&self, paths: &[String]) {
        let line = json!({"utc": (self.doors.env)().now, "event": "hand-in-conflict", "tree": self.tree, "detail": self.holder(), "tasks": self.tasks, "paths": paths});
        builder_tree::log_line(&self.p, &line);
    }

    fn kept_in(&self, sha: &str, handed_in: Option<&str>, env: &Env) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let began = SystemTime::now();
        self.spend();
        let kept = self.keep_refs(sha);
        self.part("refs", began);
        let began = SystemTime::now();
        builder_tree::log_line(p, &self.done_line(sha, handed_in, env));
        self.part("log", began);
        if !self.rest.is_empty() {
            return self.stays(sha, &kept, handed_in);
        }
        let mut freed = self.timed("release", || {
            (self.doors.release)(p, (a.tasks, a.feature), env)
        });
        // 461 T110: the tasks' starts in this tree end with the hand-in - the work is the lane's (or the landing's) now, not the tree's
        let ended = || l7r_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks);
        if self.timed("marks", ended) > 0 {
            let _ = writeln!(freed.stdout, "builder-done: the start of {} {} in {} is ended - its mark there removed, so it holds no landing (461 T110); the start log keeps the start", a.feature, a.tasks.join(","), tree.display());
        }
        let next = self.timed("next", || (self.doors.next)(p, a.feature));
        let out = self.said(sha, &kept, handed_in, &freed.stdout, &next);
        // 483 T21: an agent type the commit adds is not dispatchable by type in the running session
        let out = out + &agents::notice(&(self.doors.git)(&p.clone, &agents::ask(sha)).1);
        reply(out, freed.stderr, freed.code)
    }

    // The refs of carried commits deleted: a carried commit's ref has done its job; the refs left are the commits that wait - a task
    // branch deleted where its done ref would be (463 T151), once though it stands for several tasks.
    fn spend(&self) {
        let waiting: BTreeSet<&str> = self.waiting().iter().map(|d| d.refname.as_str()).collect();
        // deleted only where it still stands at the commit read: the refs were read when this hand-in began, minutes ago (494 T81:
        // 495 T23's read `task/494-T49` at its start while T49's own hand-in had its tree detached, and deleted it by name alone 29 s
        // after that hand-in had put fcf29caeea there, so the build half's commit had no ref left)
        let spent: BTreeSet<(&str, &str)> = self
            .dones
            .iter()
            .map(|d| (d.refname.as_str(), d.sha.as_str()))
            .filter(|(r, _)| !waiting.contains(r))
            .collect();
        // nor under a tree that stands on it, or holds its tasks, at the delete (497 T25: read while that tree stood detached)
        for (refname, sha) in spent {
            (self.doors.delete)(&self.p.clone, refname, sha);
        }
    }

    // `sha` kept under the hand-in's refs, each named: 463 T158 - at `hand-in-ref` `branch` the held tasks' commit is kept on their
    // handout's task branch in place of their done refs; an `ALSO=` task, which no handout named, keeps its done ref (every reader
    // reads both).
    fn keep_refs(&self, sha: &str) -> Vec<String> {
        let a = self.ask();
        let done = |t: &String| format!("{REFS}{}", a.ref_of(t));
        let mut kept: Vec<String> = if l7r_lane::tiers::hand_in_branch(&self.p.common) {
            let names: Vec<&str> = a.tasks.iter().map(String::as_str).collect();
            let branch = l7r_base::names::branch_of(a.feature, &names);
            vec![format!("refs/heads/{branch}")]
        } else {
            a.tasks.iter().map(done).collect()
        };
        kept.extend(self.also.iter().map(done));
        for name in &kept {
            (self.doors.git)(&self.p.clone, &["update-ref", name, sha]);
        }
        kept
    }

    // The hand-in's `done` line on the pool's log.
    fn done_line(&self, sha: &str, handed_in: Option<&str>, env: &Env) -> serde_json::Value {
        let (p, tree) = (&self.p, &self.tree);
        let mut line = json!({"utc": env.now, "event": "done", "tree": tree, "detail": self.detail(), "commit": sha});
        if let Some(k) = entry_of(p, tree, &self.holder()) {
            line["entry"] = json!(k);
        }
        // 461 T16: the lane's repair entry the brief named, which this done answers (the queue's and the lane's `repair_of`)
        if let Some(r) = self.repair() {
            line["repair_of"] = json!(r);
        }
        // 468 T161: the tasks built in full here beside the held ones, each kept under its own done ref above
        if !self.also.is_empty() {
            line["also"] = json!(self.also);
        }
        if let Some(base) = handed_in {
            line["handed_in"] = json!(true);
            line["base"] = json!(base);
            // 470 T36: the commits its base held that main lacks, so the correctness tier can hold it for an ejected one's repair
            let on = (self.doors.base_held)(p, tree);
            if !on.is_empty() {
                line["built_on"] = json!(on);
            }
        }
        line
    }

    // What the hand-in of `sha`, kept at `kept`, prints: the release's words (`freed`) and the two commands the session runs next.
    fn said(
        &self,
        sha: &str,
        kept: &[String],
        handed_in: Option<&str>,
        freed: &str,
        next: &str,
    ) -> String {
        let a = self.ask();
        let head = format!(
            "builder-done: {} committed as {} (\"{}\"), kept at {}\n{freed}",
            self.tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            kept.join(", "),
        );
        // a hand-in's commit stands on where work lands, its first pass answered: the lane's to land, not `make land`'s (461 T08, D3
        // step 6, `contracts/lane-cli.md`)
        if handed_in.is_some() {
            format!(
                "{head}builder-done: NEXT - the next dispatch (the tree is free now; these tasks' own next builder, a closing half, too: its handout builds on this commit, 461 T09):\n  1. {next}{}{}",
                whole::lane_line(handed_in, a.feature, a.tasks, &self.also),
                (self.doors.off_staging)(&self.p.clone),
            )
        } else {
            format!(
                "{head}builder-done: NEXT, in this order - the next dispatch FIRST, the landing after it (the tree is free now; the landing carries this commit and can run while the next builder works; these tasks' own next builder, a closing half, needs no carry first: its handout builds on this commit, 461 T09):\n  1. {next}  2. make land F={} T=\"{}\" NOTE=\"<what was verified>\" - it carries this commit first (by hand, or where a carry stopped: {})\n",
                a.feature,
                a.tasks.join(" "),
                carry_command(&self.p, sha)
            )
        }
    }

    // A SUBSET OF A REPAIR'S HOLD HANDED IN (468 T202): the commit kept and logged, the tree NOT released - it stays held for
    // [`Found::rest`], whose own hand-in releases it - so no next dispatch is printed. WHY: a later ejection joins the open repair
    // (468 T200), and its running builder hands in each task as its own commit, each done line answering its task of the entry.
    fn stays(&self, sha: &str, kept: &[String], handed_in: Option<&str>) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let ended = || l7r_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks);
        self.timed("marks", ended);
        let rest = self.rest.join(",");
        let lane = handed_in.map_or(String::new(), |_| {
            whole::lane_line(handed_in, a.feature, a.tasks, &self.also)
        });
        let out = format!(
            "builder-done: {} committed as {} (\"{}\"), kept at {}\nbuilder-done: {} stays held by {} for {rest} (repair {}): build it there, then make builder-done T={rest} F={} MSG=\"<subject>\" - no next dispatch, the tree is not free\n{lane}",
            tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            kept.join(", "),
            tree.display(),
            self.holder(),
            self.repair().unwrap_or_default(),
            a.feature,
        );
        reply(out, String::new(), 0)
    }
}

// `l7r-gate builder-done <tasks> <feature>` from `cwd`, `MSG` and `GUARD` read from the environment.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    cli_with(args, cwd, &var("MSG"), &var("GUARD"))
}

// [`cli`] with the subject and the guard-edit reason handed in, as the land crate's test of the whole sequence asks it
// (`land/carry/tests.rs`: a test never sets `MSG` in its own process, where every other test's commands would inherit it).
#[must_use]
pub fn cli_with(args: &[String], cwd: &Path, msg: &str, guard: &str) -> Reply {
    run_by(args, cwd, (msg, guard), Doors::live())
}

#[must_use]
pub fn run(args: &[String], cwd: &Path, env: &Env, msg: &str, guard: &str) -> Reply {
    let env = env.clone();
    let doors = Doors {
        env: Box::new(move || env.clone()),
        ..Doors::live()
    };
    run_by(args, cwd, (msg, guard), doors)
}

// [`run`], what it asks of git and the pool's trees through `doors`.
fn run_by(args: &[String], cwd: &Path, msg_guard: (&str, &str), doors: Doors) -> Reply {
    let f = match found::found_by(args, cwd, msg_guard, doors) {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    if let Some(why) = f.unready() {
        return refused(why);
    }
    commit(&f)
}

mod agents;
mod also;
mod answered;
mod delta;
mod doors;
mod found;
mod parts;
mod repair_held;
mod trailer;
mod withdrawn;
pub use also::into_msg as also;
pub use found::found;
pub use parts::Part;

use doors::{Doors, Ran};

#[cfg(test)]
mod tests;
