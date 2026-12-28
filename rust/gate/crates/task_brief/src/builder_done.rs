// `l7r-gate builder-done`: a pool tree goes to its next task the moment its builder's work is committed. A linked worktree's commit is
// in the clone's object store, so nothing about carrying, resolving, checking or landing it needs the tree; a tree kept through all of
// that stands idle while tasks wait in the queue.
//
// `make builder-done T=<task(s)> F=<n> MSG="<subject>" [GUARD="<guard-edit reason>"]` works on the pool tree the registry says the
// tasks hold, which is never passed:
//
// 1. It refuses, with nothing done, where the tree holds an operation git left unfinished (a cherry-pick, merge, revert or rebase), an
//    unmerged path, a conflict's markers in a changed file, nothing to commit, a scratch file, an item inserted under another's doc
//    comment ([`delta`]), only a part of what an integrate repair owes, or a changed guard file with no `GUARD=` (the refusal prints
//    the exact re-run). It refuses too where a done commit of one of the tasks is not yet carried and the tree's handout did not build
//    on it, because the new commit would be written over that one's ref. A handout normally builds on such a commit ([`build_on`]), so
//    this is the backstop for a tree held some other way.
// 2. It removes the stray `default_*.profraw` files an instrumented binary dropped.
// 3. It stages everything not ignored and commits it through `git commit -F <file>`: `MSG` the subject, a `GUARD_EDIT_OK:` line when
//    `GUARD=` is given, the co-author trailer.
// 4. It keeps the commit under a ref, so that it outlives the tree's next handout (git may prune a commit no ref names), and appends a
//    `done` line to the pool's log. The ref is the handout's task branch ([`Found::keep_refs`]). Where git refuses the ref, the commit
//    is undone and the tree stays held; a hand-in's, which `staging` holds by then, is said instead.
// 5. It releases the tree, as `make builder-tree-release` does ([`builder_tree::release`]). A tree briefed for a repair whose builder
//    hands in only some of its tasks stays held for the rest ([`Found::stays`]), and the last of them releases it.
// 6. It prints, last, the two commands to run next, in this order: the next dispatch, then `make land` of these tasks, with `make
//    carry` beside it for a carry by hand or one that stopped. After a hand-in the lane does the landing, so the second is the lane's
//    line instead. This command never carries, lands or pushes.
//
// The guard-file rule is asked here, in process, because the guards are hooks on a tool call and a `git commit` this command runs is
// none: nothing else would hold the commit to its `GUARD_EDIT_OK:` line. [`guard_file`] asks the guard's own list, since a copy here
// would drift from it.
//
// The next dispatch is the scheduling policy's pick over every queue, lane repair and unlisted task, with its exact `make
// builder-brief` command ([`crate::builder_queue::dispatch`]). With none to hand out it says why, and the command still ends 0, since
// the tree is committed. A builder the lane's runner started is named none ([`RUNNERS_NEXT`]): the runner makes the same pick itself for
// the freed tree, and ranking every open task held the builder up for 8 to 26 seconds, for a line that it could not act on.
//
// What is carried ([`uncarried`], which `make builder-trees` lists after the trees): a done commit waits while its ref stands and the
// clone's HEAD holds no commit of its author's time and subject. A commit the lane ejected still waits, though the history holds it. `make
// builder-trees` asks the same of `origin/main`, since the lane lands there. `make carry` in the clone
// deletes the ref at its verified end, so the ref alone would do for a commit carried by that command. The second test is for a commit
// that reached HEAD another way, such as a carry stopped on a conflict and finished by hand. A carry is a cherry-pick, so the carried
// commit has another id and `git branch --contains` never names it, but a cherry-pick keeps the author's time and the subject. A patch-id
// comparison (`git cherry`) would miss a carry that kept both sides of a conflict.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;
use serde_json::json;

use crate::builder_tree::{self, every_path, refused, text, Env, Pool};
use crate::reply;
use l7r_gate_task_base::held::{git, REFS};
use l7r_gate_task_tree::dones::{
    briefs, build_on, built_on, carry_command, dones, kind_of, name_now, off_staging, pool_log,
    rest, uncarried, whole, Done,
};

const USAGE: &str = "usage: make builder-done T=<task(s)> F=<n> MSG=\"<the commit's subject>\" [GUARD=\"<guard-edit reason>\"]\n";
// The next dispatch as a builder that the lane's runner started is told it, where the runner hands out every freed tree.
// PROCESS: POOL_TREES_KEPT_BUSY.next_named
const RUNNERS_NEXT: &str =
    "the lane's runner briefs this tree's next task itself: nothing to dispatch by hand\n";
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

// A guard file by its path in the tree: the guard's own list, asked of `/<rel>`.
pub(crate) fn guard_file(rel: &str) -> bool {
    l7r_paths::guard_files::named(&format!("/{rel}"))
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

    // MSG whole, as a re-run gives it: the subject, then a blank line and the body where there is one. A re-run that carried the
    // subject alone would lose the Decisions list and be refused for it.
    fn msg(&self) -> String {
        if self.body.is_empty() {
            self.subject.to_owned()
        } else {
            format!("{}\n\n{}", self.subject, self.body)
        }
    }

    // The task's done ref after [`REFS`]: `<feature>-<task>`. Another feature's task (`464:T82`, in a repair spanning features) goes
    // under its own feature, because a colon makes no valid ref name and git would keep nothing.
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
    let ask = |new: &str| {
        let status = ["status", "--porcelain", "--no-renames", new, "-z"];
        (doors.git)(tree, &status)
    };
    let paths = changed(&every_path(ask, |said| said.1.as_bytes()).1);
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

// What of `tree` itself refuses its commit: every ask of [`Found::unready`] but the last, the tasks' done commits not yet carried. A
// batch's fix-up never asks that one, because its tasks' done commits are the batch's own, waiting on the lane.
fn unfit(tree: &Path, a: &Ask, doors: &Doors) -> Option<String> {
    match stands(tree, doors) {
        Ok(s) => unfit_of(tree, &s, a),
        Err(e) => Some(format!(
            "builder-done: refused - nothing done: {e}; run this again\n"
        )),
    }
}

// The refusal of a hand-in from `tree`, which holds nothing to commit. A light builder's names the report's step too: that alone gives
// its task to a Rust builder, where a release by hand records nothing and the task goes to a light tree again.
fn uncommitted(tree: &Path, a: &Ask) -> String {
    let (at, tasks) = (tree.display(), a.tasks.join(","));
    let head = format!("builder-done: refused - nothing to commit in {at}: the builder's work is not there (committed already, or in another tree)");
    let free = format!(
        "make builder-tree-release T={tasks} F={} frees the tree",
        a.feature
    );
    if l7r_text::builder_pool::is_light(tree) {
        return format!("{head}. A task that needs code: run no hand-in and no release, and write `RUNNER: a Rust builder takes it` under FOR THE SESSION in the report, which frees this light tree and gives the task to a Rust builder. Otherwise {free}\n");
    }
    format!("{head}; {free}\n")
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
        return Some(uncommitted(tree, a));
    }
    if let Some(path) = &s.marked {
        return Some(format!("builder-done: refused - nothing done: a conflict's markers stand in {path} of {at}; resolve them, then run this again\n"));
    }
    // PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused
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

// A ref git would not write, and its words.
type Unkept = (String, String);

// Where a commit is kept, for its line.
fn kept_words(kept: &[String]) -> String {
    if kept.is_empty() {
        return "kept at no ref of its own".to_owned();
    }
    format!("kept at {}", kept.join(", "))
}

// The tree committed, kept and released: steps 2 to 6 of this file's opening.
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

// The commit just made in `tree`, by its `git rev-parse HEAD` answer (`read`, `sha`, `why`). Where the answer cannot be read, the
// commit is undone by a soft reset, nothing left staged, and the refusal is returned: kept as an empty id, it would delete the carried
// done refs, log a `done` line with no commit and release the tree.
fn made(
    tree: &Path,
    (read, sha, why): Ran,
    git: &dyn Fn(&Path, &[&str]) -> Ran,
) -> Result<String, String> {
    let sha = text(sha.as_bytes());
    if read && !sha.is_empty() {
        return Ok(sha);
    }
    let what = format!("its HEAD could not be read ({})", why.trim());
    Err(undone(tree, &what, git))
}

// The commit at `tree`'s HEAD undone by a soft reset, nothing left staged, since `what` went wrong after it: the refusal's words.
fn undone(tree: &Path, what: &str, git: &dyn Fn(&Path, &[&str]) -> Ran) -> String {
    let (undone, _, how) = git(tree, &["reset", "-q", "--soft", "HEAD~1"]);
    git(tree, &["reset", "-q"]);
    let at = tree.display();
    if undone {
        format!("builder-done: the commit in {at} was made but {what} - undone: nothing committed, nothing left staged, the tree still held; run this again\n")
    } else {
        format!("builder-done: the commit in {at} was made but {what} nor the commit undone ({}) - the tree still held; run `git -C {at} reset -q --soft HEAD~1`, then this again\n", how.trim())
    }
}

// A builder's tree found for its end: the arguments checked and the pool tree the tasks hold found, with what the refusals, the commit
// and its keeping need. The hand-in (`rust/gate/crates/land_hand_in/src/hand_in.rs`) commits the tree on a base other than the HEAD it
// was handed out at, so it takes these steps one by one: it asks the same refusals ([`Found::unready`]) and keeps its commit the same
// way ([`Found::kept`]).
pub struct Found {
    pub p: Pool,
    pub tree: PathBuf,
    // The tasks this hand-in answers: the hold's, or a subset of a repair's hold.
    pub tasks: Vec<String>,
    // The tree's whole hold, as the registry names it: what its brief lines' detail names.
    pub held: Vec<String>,
    // The hold's tasks neither this hand-in nor an earlier one from the tree answers: the tree stays held for them.
    pub rest: Vec<String>,
    pub feature: String,
    pub subject: String,
    // MSG's body after its subject's blank line, the Decisions list; "" where none.
    pub body: String,
    pub guard: String,
    // The tasks MSG names built in full by this hand-in beside the held ones (`ALSO=`).
    also: Vec<String>,
    dones: Vec<Done>,
    // The co-author trailer, read once at [`found`].
    trailer: String,
    // The parts of a step timed since its line was last written.
    spans: RefCell<Vec<Part>>,
    // What it asks of git and of the pool's trees.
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

    // The kind of builder the tree was last briefed for (`fix`, `measurement`, `build-half`, `closing-half`), from the pool's log; none
    // where no brief names one. A build half whose message says it completes its task is read as a `fix`.
    #[must_use]
    pub fn kind(&self) -> Option<String> {
        whole::kind(kind_of(&self.p, &self.tree, &self.holder()), &self.body)
    }

    // What the hand-in is told of its commit's place ([`whole::lane_line`]).
    fn lane_line(&self) -> String {
        let half = self.kind().as_deref() == Some(whole::BUILD_HALF);
        whole::lane_line(half, &self.feature, &self.tasks, &self.also)
    }

    // The hold as the pool's log names it: the feature, then the tasks.
    fn holder(&self) -> String {
        format!("{} {}", self.feature, self.held.join(","))
    }

    // The tasks this hand-in answers as its `done` line names them: the feature, then the tasks. They are the hold's, except where a
    // repair's builder hands in a subset, which the queue's reader answers task by task.
    fn detail(&self) -> String {
        format!("{} {}", self.feature, self.tasks.join(","))
    }

    // The command as it was run, to print as a re-run.
    #[must_use]
    pub fn command(&self) -> String {
        self.ask().command()
    }

    // The re-run in the gate script's own form, with no make: a tree whose Makefile holds a conflict's markers cannot run
    // [`Found::command`], since make cannot parse it. It is what the `builder-done` recipe would run: in the tree, `MSG` and `GUARD` in
    // the environment, `script` the launcher the recipe picks and `L7R_GATE_STALE_OK=1` where it sets it (`stale`).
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

    // Why the tree is not committed, nothing done (step 1 of this file's opening); none where it is ready.
    #[must_use]
    pub fn unready(&self) -> Option<String> {
        let mut on = built_on(&self.p, &self.tree, &self.holder());
        // the briefed repair's own ejected changes are this commit's work too
        on.extend(build_on::ejected_by(&self.p, self.repair().as_deref()));
        // `on`: the done commits its handout built on, which wait on no carry, since this commit holds their work and supersedes their
        // refs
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

    // The commit's message: the subject, the body, the `GUARD_EDIT_OK:` line where `GUARD=` was given, the co-author trailer.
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

    // The stray profile files an instrumented binary dropped, removed: at the root and under `rust/`, where a test program runs. Git
    // ignores them, so one left elsewhere is in no commit, and to look for it would open every directory of the tree.
    pub fn sweep(&self) {
        let strays = [
            "ls-files",
            "-o",
            "-z",
            "--",
            ":(glob)default_*.profraw",
            ":(glob)rust/**/default_*.profraw",
        ];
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

    // When the tree's builder was last briefed: the last brief line's `utc`. A batch's fix-up shows its builder each red appended to
    // its repair after that time.
    #[must_use]
    pub fn briefed(&self) -> Option<String> {
        briefs(&self.p, &self.tree, &self.holder())
            .iter()
            .filter_map(|e| e["utc"].as_str().map(str::to_owned))
            .next_back()
    }

    // Why the tree itself is not committed: [`Found::unready`] without its last ask, the tasks' done commits not yet carried. These are
    // the refusals of a batch's fix-up.
    #[must_use]
    pub fn unfit(&self) -> Option<String> {
        unfit(&self.tree, &self.ask(), &self.doors)
    }

    // `sha`, the tree's commit, kept under the tasks' refs, its `done` line logged, the tree released and the next two commands printed
    // (steps 4 to 6 of this file's opening). A hand-in's line says `"handed_in": true` and, as `"base"`, the word of the base its
    // commit stands on (`handed_in`): `clone`, `origin` or `staged`.
    #[must_use]
    pub fn kept(&self, sha: &str, handed_in: Option<&str>) -> Reply {
        self.kept_in(sha, handed_in, &(self.doors.env)())
    }

    // The tree turned back to the Rust builders, its work turning out to need code, which a light tree neither compiles nor
    // tests: the work since commit `since` kept, the `code` paths named, the tree freed; or why it was not, the tree still held.
    pub fn turned_back(&self, since: &str, code: &[String]) -> Result<Reply, String> {
        let held = self.hold();
        (self.doors.turn_back)(&self.p, (&held, since, code), &(self.doors.env)())
    }

    // The tree and its hold, as the registry names them.
    fn hold(&self) -> l7r_text::builder_pool::Tree {
        l7r_text::builder_pool::Tree {
            tree: self.tree.clone(),
            feature: self.feature.clone(),
            tasks: self.held.clone(),
            since: String::new(),
        }
    }

    // A hand-in stopped on a conflict the builder must resolve: one `hand-in-conflict` line on the pool's log. It is written
    // so that `make tier-counts` can compare the conflicts met at hand-in with those returned later.
    pub fn conflicted(&self, paths: &[String]) {
        let line = json!({"utc": (self.doors.env)().now, "event": "hand-in-conflict", "tree": self.tree, "detail": self.holder(), "tasks": self.tasks, "paths": paths});
        builder_tree::log_line(&self.p, &line);
    }

    fn kept_in(&self, sha: &str, handed_in: Option<&str>, env: &Env) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let began = SystemTime::now();
        self.spend();
        let (kept, unkept) = self.keep_refs(sha);
        if handed_in.is_none() && !unkept.is_empty() {
            return self.refused_unkept(sha, &kept, &unkept);
        }
        self.supersede(&kept);
        self.part("refs", began);
        let began = SystemTime::now();
        builder_tree::log_line(p, &self.done_line(sha, handed_in, env));
        self.part("log", began);
        if !self.rest.is_empty() {
            let mut stays = self.stays(sha, &kept, handed_in);
            stays.stdout.insert_str(0, &self.unkept_said(sha, &unkept));
            return stays;
        }
        let mut freed = self.timed("release", || {
            (self.doors.release)(p, (a.tasks, a.feature), env)
        });
        // the tasks' starts in this tree end with the hand-in: the work is the lane's (or the landing's) now, not the tree's
        let ended = || l7r_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks);
        if self.timed("marks", ended) > 0 {
            let _ = writeln!(freed.stdout, "builder-done: the start of {} {} in {} is ended - its mark there removed, so it holds no landing (461 T110); the start log keeps the start", a.feature, a.tasks.join(","), tree.display());
        }
        let next = self.timed("next", || {
            if env.lane_agent && l7r_lane::tiers::run_dispatches(&p.common) {
                RUNNERS_NEXT.to_owned()
            } else {
                (self.doors.next)(p, a.feature)
            }
        });
        let out = self.timed("list", || {
            self.said(sha, &kept, handed_in, &freed.stdout, &next)
        });
        // an agent type the commit adds is not dispatchable by type in the running session
        let out = self.unkept_said(sha, &unkept)
            + &out
            + &agents::notice(&(self.doors.git)(&p.clone, &agents::ask(sha)).1);
        reply(out, freed.stderr, freed.code)
    }

    // The refs of carried commits deleted: a carried commit's ref has done its job, and the refs left are the commits that wait. A task
    // branch is deleted once, though it stands for several tasks.
    fn spend(&self) {
        let waiting: BTreeSet<&str> = self.waiting().iter().map(|d| d.refname.as_str()).collect();
        // deleted only where it still stands at the commit read: the refs were read when this hand-in began, which can be minutes ago,
        // and another hand-in may since have put its own commit on one, whose only ref a delete by name would take
        let spent: BTreeSet<(&str, &str)> = self
            .dones
            .iter()
            .map(|d| (d.refname.as_str(), d.sha.as_str()))
            .filter(|(r, _)| !waiting.contains(r))
            .collect();
        // nor under a tree that stands on it, or holds its tasks, at the delete: a tree that was detached at the read may be back on it
        for (refname, sha) in spent {
            (self.doors.delete)(&self.p.clone, refname, sha);
        }
    }

    // The refs of the commits this tree's handout built on, deleted where `kept`, the refs just written, leaves them standing: a moved
    // task's old name, a task branch beside a done ref. The new commit holds their work, which the task's next handout would else
    // apply again. A ref that also stands for a task not handed in here is kept.
    fn supersede(&self, kept: &[String]) {
        let on = built_on(&self.p, &self.tree, &self.holder());
        let ours = self.tasks.iter().chain(&self.also);
        let ours: BTreeSet<String> = ours
            .map(|t| name_now(&self.p.clone, &self.feature, t))
            .collect();
        let others: BTreeSet<&str> = self
            .dones
            .iter()
            .filter(|d| !ours.contains(&d.name))
            .map(|d| d.refname.as_str())
            .collect();
        let old: BTreeSet<(&str, &str)> = self
            .dones
            .iter()
            .filter(|d| on.contains(&d.sha) && !kept.contains(&d.refname))
            .map(|d| (d.refname.as_str(), d.sha.as_str()))
            .filter(|(r, _)| !others.contains(r))
            .collect();
        for (refname, sha) in old {
            (self.doors.delete)(&self.p.clone, refname, sha);
        }
    }

    // `sha` kept under the hand-in's refs, each named as [`Found::write_refs`] says: the held tasks' commit on their handout's task branch. An `ALSO=` task, which no handout named, always has a done ref; every reader
    // reads both.
    fn keep_refs(&self, sha: &str) -> (Vec<String>, Vec<Unkept>) {
        let a = self.ask();
        let done = |t: &String| format!("{REFS}{}", a.ref_of(t));
        let names: Vec<&str> = a.tasks.iter().map(String::as_str).collect();
        let branch = l7r_text::names::branch_of(a.feature, &names);
        let mut kept = vec![format!("refs/heads/{branch}")];
        kept.extend(self.also.iter().map(done));
        self.write_refs(kept, sha)
    }

    // Each of `names` written at `sha`: those written, and those git refused (a lock left standing, a name in another's way), each
    // with its words. A commit that no ref names is lost at the next prune, so no caller frees the tree on a refusal unsaid.
    fn write_refs(&self, names: Vec<String>, sha: &str) -> (Vec<String>, Vec<Unkept>) {
        let (mut kept, mut unkept) = (Vec::new(), Vec::new());
        for name in names {
            match (self.doors.git)(&self.p.clone, &["update-ref", &name, sha]) {
                (true, ..) => kept.push(name),
                (_, _, why) => unkept.push((name, why.trim().to_owned())),
            }
        }
        (kept, unkept)
    }

    // The refusal of a commit at the tree's HEAD that a ref in `unkept` would not take, before anything is logged or freed: the refs
    // written for it (`written`) put back to the commit that waits there, or deleted, or the next run would refuse them as another's
    // work; and the commit undone.
    fn refused_unkept(&self, sha: &str, written: &[String], unkept: &[Unkept]) -> Reply {
        let waiting = self.waiting();
        for name in written {
            match waiting.iter().find(|d| d.refname == *name) {
                Some(d) => {
                    (self.doors.git)(&self.p.clone, &["update-ref", name, &d.sha, sha]);
                }
                None => (self.doors.delete)(&self.p.clone, name, sha),
            }
        }
        let refs: Vec<String> = unkept
            .iter()
            .map(|(n, why)| format!("{n}: {why}"))
            .collect();
        let what = format!("could not be kept at its ref ({})", refs.join("; "));
        let why = undone(&self.tree, &what, &*self.doors.git);
        reply(String::new(), why, 1)
    }

    // The lines of a hand-in whose commit a ref would not take. `staging` was moved onto it before the keep, so it is not lost and
    // the hand-in stands.
    fn unkept_said(&self, sha: &str, unkept: &[Unkept]) -> String {
        let clone = self.p.clone.display();
        let line = |(name, why): &Unkept| {
            format!("builder-done: NOT kept at {name}, staging alone holds it: {why} - to keep it there too: git -C {clone} update-ref {name} {sha}\n")
        };
        unkept.iter().map(line).collect()
    }

    // The hand-in's `done` line on the pool's log.
    fn done_line(&self, sha: &str, handed_in: Option<&str>, env: &Env) -> serde_json::Value {
        let (p, tree) = (&self.p, &self.tree);
        let mut line = json!({"utc": env.now, "event": "done", "tree": tree, "detail": self.detail(), "commit": sha});
        // the lane's repair entry the brief named, which this done answers
        if let Some(r) = self.repair() {
            line["repair_of"] = json!(r);
        }
        // the tasks built in full here beside the held ones, each kept under its own done ref
        if !self.also.is_empty() {
            line["also"] = json!(self.also);
        }
        // a light tree's deletion of code, taken with nothing built: the reason it is safe, by which such hand-ins are counted
        let message = self.message();
        let deletion = l7r_gate_comments::comment_form::deletes::reason(&message);
        if let Some(said) = deletion.filter(|_| l7r_text::builder_pool::is_light(tree)) {
            line["deletion"] = json!(said);
        }
        if let Some(base) = handed_in {
            line["handed_in"] = json!(true);
            line["base"] = json!(base);
            // the commit its base stood at, so the correctness tier can hold this commit back for the repair of an ejected one the base held
            if let Some(at) = (self.doors.base_at)(p, tree) {
                line[l7r_lane::lane_log::built::bases::BASE_AT] = json!(at);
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
            "builder-done: {} committed as {} (\"{}\"), {}\n{freed}",
            self.tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            kept_words(kept),
        );
        // a hand-in's commit stands on where work lands, its first pass answered: it is the lane's to land, not `make land`'s
        if handed_in.is_some() {
            format!(
                "{head}builder-done: NEXT - the next dispatch (the tree is free now; these tasks' own next builder, a closing half, too: its handout builds on this commit, 461 T09):\n  1. {next}{}{}",
                self.lane_line(),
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

    // A subset of a repair's hold handed in: a later ejection can join the open repair, and its builder hands in each task as its own
    // commit, each done line answering its own task. The commit is kept and logged, but the tree stays held for [`Found::rest`], whose
    // own hand-in releases it, so no next dispatch is printed.
    fn stays(&self, sha: &str, kept: &[String], handed_in: Option<&str>) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let ended = || l7r_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks);
        self.timed("marks", ended);
        let rest = self.rest.join(",");
        let lane = handed_in.map_or(String::new(), |_| self.lane_line());
        let out = format!(
            "builder-done: {} committed as {} (\"{}\"), {}\nbuilder-done: {} stays held by {} for {rest} (repair {}): build it there, then make builder-done T={rest} F={} MSG=\"<subject>\" - no next dispatch, the tree is not free\n{lane}",
            tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            kept_words(kept),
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
    let (msg, guard, model) = (var("MSG"), var("GUARD"), session_model(&var));
    let words = Words {
        msg: &msg,
        guard: &guard,
        model: &model,
    };
    run_by(args, cwd, words, Doors::live())
}

// [`cli`] with the subject and the guard-edit reason handed in and no model, for the tests: a test never sets `MSG` in its
// own process, where every other test's commands would inherit it.
#[must_use]
pub fn cli_with(args: &[String], cwd: &Path, msg: &str, guard: &str) -> Reply {
    run_by(args, cwd, Words::plain(msg, guard), Doors::live())
}

#[must_use]
pub fn run(args: &[String], cwd: &Path, env: &Env, msg: &str, guard: &str) -> Reply {
    let env = env.clone();
    let doors = Doors {
        env: Box::new(move || env.clone()),
        ..Doors::live()
    };
    run_by(args, cwd, Words::plain(msg, guard), doors)
}

// [`run`], what it asks of git and the pool's trees through `doors`.
fn run_by(args: &[String], cwd: &Path, words: Words, doors: Doors) -> Reply {
    let f = match found::found_by(args, cwd, words, doors) {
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
mod waiting;
mod withdrawn;
pub use also::into_msg as also;
pub use found::{found, Words};
pub use parts::Part;
pub use trailer::model as session_model;

use doors::{Doors, Ran};

#[cfg(test)]
mod tests;
