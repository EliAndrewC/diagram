//! `l7r-gate builder-tree` (feature 451 T285): THE BUILDER POOL. A builder's worktree comes from a clone's standing pool and nothing
//! else (the GM, 2026-11-26: "we should make it so that whatever tooling we use to create worktrees automatically enforces and
//! performs the correct behavior without the opportunity for this kind of mistake in the future"), so its build cache is warm: a cold
//! tree's first closing checks took 14-30 minutes on 2026-11-26 against about a minute warm (`docs/process/process-decisions.md`, "Two code
//! builders at once"). The registry and why membership is not a name: `l7r_shared::builder_pool`.
//!
//! - `take <tasks> [feature]` (`make builder-tree`): the tree the tasks already hold, else the first free tree brought to the
//!   clone's HEAD (detached) and marked held, its path on stdout; with none free, ONE more made (`<checkout>/.worktrees/b<N>`) up to
//!   the cap (`L7R_BUILDER_POOL`, `builder_pool::CAP`), said to be cold, its guard binary built before it is handed out (451 T286:
//!   a fresh tree's first closing checks died on the hook wrapper's 45 s build limit under load); at the cap, who holds each. From phase
//!   2's base (the clone's `hand-in-base` not `clone`, `l7r_shared::tiers`, 461 T22, T130) a handout is refused while the clone's HEAD
//!   holds commits `origin/main` lacks, naming `scripts/sync-with-main.sh done` (plan D13, `settled.rs`).
//!   A BATCH'S FIX-UP IS HANDED OUT AT THE BATCH (`take <tasks> <feature> at=<ref>`, 461 T155; `make builder-brief KIND=fixup`
//!   alone asks it): the tree is brought to the commit `<ref>` names - `refs/l7r/batch/<id>`, the batch as the lane carried it -
//!   instead of the clone's HEAD, and builds on NO done commit: the batch's changes stand committed under that ref already, and
//!   their done refs, which wait on the lane, would be applied over them a second time. A ref naming no commit hands nothing out.
//! - THE PRE-WARM (451 T316; the GM, 2026-11-26: "would it make sense to begin compiling immediately within a work tree builder?"):
//!   a warm handout starts, detached, the tree's own `scripts/gates/l7r-gate.sh rust prewarm --since <commit>` - the test builds of
//!   the crates the commits since the tree's cache was LAST WARM moved, built while the builder reads (`rustc/prewarm.rs`: it
//!   starts a crate only while a build slot is spare, and ends when a real run starts in the tree, the crate in flight finished
//!   first, 451 T336). The commit is kept in the tree's own git directory (`prewarm-built`) and advances only as far as a
//!   pre-warm built (470 T08): to the handout's commit where nothing a build reads moved, and to the pre-warm's own commit where
//!   it built everything it was asked - one a real run ended early leaves it, so the next handout counts the crates it left. A
//!   release brings the tree to HEAD too, so its HEAD at the next handout is no measure of what its cache last built. The
//!   handout's commit is kept beside it (`prewarm-base`, where the tree's own work starts). Its output is `prewarm.log` there
//!   (a fix-up's `prewarm-<repair id>.log`, its pool-log line saying `--cover`, 468 T255; its command naming the gate's red crates after
//!   `--cover`, their coverage builds asked first, 468 T254); a pre-warm that cannot start is said
//!   and the handout stands; `L7R_PREWARM=0` starts none.
//!   A RELEASE PRE-WARMS THE FREED TREE TOO, while it is idle (468 T240, `prewarm.rs`): under the memory line less a compile's room,
//!   its log `prewarm-idle.log`, yielding to the next builder - a handout that moves its HEAD, or the builder's run - once the build
//!   in flight is done; `L7R_PREWARM_IDLE=0` starts none at a release.
//! - THE SAMPLER (451 T274): every handout asks `l7r-gate measure sampler start` for this repository's memory and load sampler, which
//!   starts one where none is running, so the samples the builder count is certified from never wait on a session remembering
//!   to start them (the three- and four-at-once batches of 2026-11-26 ran unsampled). What it says is said; nothing it does
//!   fails the handout; `L7R_SAMPLER=0` asks for none.
//! - WHAT HOLDS A FREE TREE: an uncommitted path - modified, deleted or untracked - whose content is not the clone's HEAD's. A
//!   builder never commits and its work is carried to the clone, so a released tree still holds the landed edits; those are in
//!   HEAD and are no work to lose, so the tree is brought to HEAD over them. Anything else - a parked task's work - is pinned to
//!   `refs/l7r/keep/<holder>-parked` and the tree taken over it (470 T28, `pin.rs`); a pin that fails refuses, each path named.
//!   `DISCARD="<reason>"` brings it over them unpinned (`git checkout -f`, `git clean -fd`: ignored files stay), the reason on the
//!   pool's log.
//!   A free tree so held is never passed over for a new cold one: the cold tree is the mistake this tool exists to end.
//! - `release <tasks> [feature]` (`make builder-tree-release`) and `landed <feature> <tasks>` (`make land`, after a landing): the
//!   tree freed, it and its build cache left in place, brought to HEAD where nothing holds it - parked at the shared tools' good
//!   build's commit instead where the tools are on for the clone, so its next make runs that build (461 T216, `park.rs`); a task
//!   holding no tree is a quiet exit 0, and `landed` exits 0 whatever happens, saying so - a release never fails a landing. A tree
//!   whose every holding task is ticked in its feature's `tasks.md` (or archived in `tasks-done.md`) is named with its release at
//!   each handout and left held, never freed under a working builder (468 T172).
//! - `list` (`make builder-trees`): each tree, who holds it, since when, its cache's size, and `LANDED` beside a held tree whose
//!   work `origin/main` holds (461 T174).
//! - `pushed` (`scripts/sync-with-main.sh done`, after its push; 461 T174, `pushed.rs`): each builder's tree whose work the push
//!   landed on `origin/main` named with its release and left held - a held tree is freed only by its builder's `make builder-done` or
//!   `make builder-tree-release` (468 T168); exit 0 whatever happens.
//! - `pause` and `unpause` (`make layout-pause`, `make layout-unpause`; 463 T117, plan D7): the cutover's handout pause, under
//!   which a take for tasks holding no tree is refused naming the cutover (`pause.rs`).
//! - `drop <tree>` with `REASON` (`make builder-tree-drop`): the ONE way a pool tree and its cache are removed.
//! - `adopt <tree> [tasks] [feature]` (`make builder-tree-adopt`): a worktree of this clone made before the pool joins it under its
//!   own name, its cache as warm as it was.
//! - THE LANE'S TREE (feature 461 T13, plan D1): `.worktrees/land`, the worktree the retired `land-alone.sh` landed in
//!   (`L7R_LANE_TREE` names another: a path, or a name beside the lane's tree), is adopted by the same command, with no task,
//!   under the reserved holder `lane` (`builder_pool::LANE`): never free, so no handout takes it; holding no feature, so no landing frees it; and outside the cap,
//!   which counts builders' trees. The word is reserved: a take, release, landing or adoption naming it is refused. `lane` (the
//!   runner's call at each batch's start, through [`cli`]) brings it to `origin/main` by the retired `land-alone.sh` step 4's rule - `reset
//!   --hard`, `clean -fd`, `checkout --detach`, after a fetch: the tree is the tool's, nobody's work lives there, so whatever it
//!   holds (a stopped carry's conflict among it) goes. With none adopted it is refused with the adoption to run, never made: a new
//!   tree is cold, the price D1 declined.
//!
//! The pool's log is `<git common dir>/builder-pool.log`, a JSON line an event. Two commands at once take turns on
//! `builder-pool-turn.lock` (`flock`, waited for while its holder lives: 477 T195), held only while the registry is read and written -
//! never over the guard's build.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Tree};
use l7r_shared::layout::Layout;
use l7r_shared::speckit::marks;
use serde_json::json;

use l7r_gate_reviews::reviews::closing::landing;

use crate::{git, reply};

const USAGE: &str = "usage: l7r-gate builder-tree take <tasks> <feature> [conflict-kept | at=<ref> [keep=merge|revert:<sha> | keep=pick:<sha>[,<sha>...]]] | release <tasks> [feature] | landed <feature> <tasks...> | list | pushed | drop <tree> | adopt <tree> [<tasks> <feature>] | lane | check [<commit>] | layout check [trees|cutover|park] | pause | unpause\n";
const RESERVED: &str = "builder-tree: refused - `lane`, `check` and `coordinator` are the landing lane's, the correctness tier's and the coordinator's reserved holders (feature 461 D1, D20; 463 D3): no task takes, frees or adopts a tree by them; the lane's tree joins by make builder-tree-adopt TREE=<its path> with no T=, the correctness tier's is made by its runner (builder-tree check)\n";
const NO_FEATURE: &str = "builder-tree: refused - a hold names its feature (F=<feature>, or SPECIFY_FEATURE): a tree is freed when that feature's tasks.md shows its tasks ticked, and a hold naming none would never be\n";
const LOG: &str = l7r_shared::builder_queue::LOG;
/// The registry's turn (477 T195): a new name, so a gate built before it, which deletes `builder-pool.lock` at its turn's end, never
/// deletes the file a newer one holds; a `.lock` still, which the cutover's inventory leaves with the clone by form.
const LOCK: &str = "builder-pool-turn.lock";
/// The lane's tree's role, the resolver's word for it (`l7r_shared::layout::Layout::role_tree`).
pub(crate) const LAND: &str = "land";
/// `take`'s last word for an integrate repair's handout (461 T95): an apply of its last change that stops in conflict is left in the
/// tree, its paths unmerged, for the builder whose job is that conflict - any other handout's is refused, the tree put back.
pub(crate) const CONFLICT_KEPT: &str = "conflict-kept";
/// `take`'s last word for a batch's fix-up handout (461 T155), the ref after it: the tree is handed out at that ref's commit and
/// builds on no done commit (the module's doc).
pub(crate) const AT: &str = "at=";
/// `take`'s word after `at=` for a staged integrate repair's handout (464 T03): `keep=merge:<main>` or `keep=revert:<change>`, done
/// in the tree at that ref by the land crate's `land --keep` door, its conflict left for the builder (`keep.rs` there).
pub(crate) const KEEP: &str = "keep=";
/// `take`'s last word for a measurement's handout (470 T47, `make builder-brief KIND=measurement`): a warm tree a small share past
/// the memory line, unwarmed (`memuse.rs`).
pub(crate) const MEASUREMENT: &str = "measurement";

/// The clone a command runs in: its git common directory, its layout (`l7r_shared::layout`, 463 T063: where each tree of a role is
/// made), the coordinator's tree - `.worktrees/coordinator`, the registry's - and that tree's HEAD.
pub(crate) struct Pool {
    pub(crate) common: PathBuf,
    pub(crate) layout: Layout,
    pub(crate) clone: PathBuf,
    pub(crate) head: String,
    /// The top of the tree the command ran in, as [`places`] read it.
    pub(crate) top: PathBuf,
}

pub(crate) fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).trim().to_owned()
}

/// Why [`pool`] found none: `cwd` is in no git repository, or git did not start (462 T640: under a shim failing every 300th start,
/// 18 refusals of 8 lane runs read a start that failed as "not in a git repository", observed 2026-12-01).
#[derive(Debug)]
pub(crate) enum NoPool {
    NotARepo,
    NoStart(String),
}

impl NoPool {
    /// A command's refusal for a git that did not start; none for no repository, where the command has nothing to refuse.
    pub(crate) fn refusal(&self, verb: &str) -> Option<Reply> {
        matches!(self, NoPool::NoStart(_)).then(|| refused(format!("{verb}: {self}\n")))
    }
}

impl std::fmt::Display for NoPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoPool::NotARepo => f.write_str("not in a git repository"),
            NoPool::NoStart(e) => write!(f, "git did not start ({e}) - run it again"),
        }
    }
}

/// A start's error as [`NoPool`]'s.
impl From<std::io::Error> for NoPool {
    fn from(e: std::io::Error) -> Self {
        NoPool::NoStart(e.to_string())
    }
}

/// `marks::places` started through the retried start (`l7r_shared::spawn`): the common directory and the top, or why there are none.
pub(crate) fn places(cwd: &Path) -> Result<(PathBuf, PathBuf), NoPool> {
    let at = l7r_gate_core::spawn::output(&mut marks::places_ask(cwd))?;
    marks::places_of(&at).ok_or(NoPool::NotARepo)
}

/// The pool `cwd` is in: its common directory ([`places`]), its layout, the coordinator's tree and its HEAD.
pub(crate) fn pool(cwd: &Path) -> Result<Pool, NoPool> {
    let (common, top) = places(cwd)?;
    let layout = Layout::from_common(&common);
    let clone = layout.coordinator();
    let head = text(&crate::git_out(&clone, &["rev-parse", "HEAD"])?.stdout);
    Ok(Pool {
        common,
        layout,
        clone,
        head,
        top,
    })
}

/// The registry's turn, given back when dropped: the open lock file `flock(1)` took, none where this thread already held the turn
/// (a turn asked inside another is the outer one's) or the file could not be opened (then the registry cannot be written either).
pub(crate) struct Lock(Option<(PathBuf, std::fs::File)>);

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some((path, file)) = self.0.take() {
            HELD.with(|h| h.borrow_mut().remove(&path));
            // let go by `flock -u`, not by the close alone: a child another thread forked before its exec holds a copy a moment
            let _ = l7r_shared::tool::flock(&file, "-u");
        }
    }
}

std::thread_local! {
    /// The lock files this thread holds the turn on, so a turn asked inside one is never a wait on itself.
    static HELD: std::cell::RefCell<std::collections::HashSet<PathBuf>> = std::cell::RefCell::default();
}

/// This command's turn on the registry, waited for while its holder lives (477 T195): `flock` on the lock file, which the kernel
/// gives back when its holder ends, so no turn is ever taken from a live one. After `tries` tenths of a second the wait is said on
/// stderr and goes on. WHY: the turn was a file made with `create_new` and, after 10 s, taken whatever held it; on 2026-12-08 a
/// take whose turn outlasted that (git calls on each free tree) wrote its earlier read over four releases made meanwhile, and the
/// registry kept their trees held for 1-2.7 hours.
pub(crate) fn lock(common: &Path, tries: u32) -> Lock {
    let path = common.join(LOCK);
    if HELD.with(|h| h.borrow().contains(&path)) {
        return Lock(None);
    }
    let mut got = l7r_shared::tool::flock_within(&path, f64::from(tries) / 10.0);
    if matches!(got, Ok(None)) {
        eprintln!(
            "builder-tree: waiting for the registry's turn ({}): another pool command holds it",
            path.display()
        );
        got = l7r_shared::tool::flock_within(&path, f64::INFINITY);
    }
    let Ok(Some(file)) = got else {
        return Lock(None);
    };
    HELD.with(|h| h.borrow_mut().insert(path.clone()));
    Lock(Some((path, file)))
}

/// A line of the pool's log, with the builder count the pool runs at (461 T189: `make task-time`'s cross-blocking row read the knob
/// at report time, so the 2026-11-27 stretch at three builders read 81.6 min at the new default 4 against 16.9 at 3).
fn note(p: &Pool, env: &Env, event: &str, tree: &Path, detail: &str) {
    log_line(
        p,
        &json!({"utc": env.now, "event": event, "tree": tree, "detail": detail, "builders": env.builders}),
    );
}

/// `line` appended to the pool's log.
pub(crate) fn log_line(p: &Pool, line: &serde_json::Value) {
    log_in(&p.common, line);
}

/// `line` appended to the pool's log under the git common directory `common`.
pub(crate) fn log_in(common: &Path, line: &serde_json::Value) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(common.join(LOG))
    {
        let _ = writeln!(f, "{line}");
    }
}

/// The registry written; what went wrong as a line, empty when nothing did.
fn save(p: &Pool, trees: &[Tree]) -> String {
    let done = builder_pool::write(&p.common, trees);
    done.err()
        .map(|e| format!("builder-tree: {e}\n"))
        .unwrap_or_default()
}

/// A feature as the registry keys it: its number (`451` of `451`, `451-slug` or `specs/451-slug/`), else the word given.
#[must_use]
pub fn feature_key(f: &str) -> String {
    let name = f
        .trim()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        name.to_owned()
    } else {
        digits
    }
}

/// The tasks of a `T=` value: commas or spaces between them.
#[must_use]
pub fn task_list(t: &str) -> Vec<String> {
    t.split([',', ' '])
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `tree` is held by one of `tasks` (of `feature`, where both name one); a reserved tree (the lane's, the correctness tier's) by none.
#[must_use]
pub fn holds(tree: &Tree, tasks: &[String], feature: &str) -> bool {
    !tree.reserved()
        && tree.tasks.iter().any(|t| tasks.contains(t))
        && (feature.is_empty() || tree.feature.is_empty() || tree.feature == feature)
}

/// `tree` brought to `target`, detached, unless a path holds it (those returned); `discard` brings it over them.
fn bring(tree: &Path, target: &str, discard: bool) -> Vec<String> {
    let lost = held(tree, target);
    if !lost.is_empty() && !discard {
        return lost;
    }
    git(tree, &["checkout", "-q", "-f", "--detach", target]);
    if discard {
        git(tree, &["clean", "-fdq"]);
    }
    Vec::new()
}

/// The first few of `paths`, and how many more.
fn some(paths: &[String]) -> String {
    let more = paths.len().saturating_sub(5);
    let shown = paths.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if more == 0 {
        shown
    } else {
        format!("{shown} and {more} more")
    }
}

/// The new tree's guard binary, built by the tree's own hook wrapper with a limit a cold build fits (451 T286). A print-fresh call
/// waits for another call's build within that limit, then builds (451 T449), so it sets no `L7R_GUARD_COLD_SECS`: that seam would
/// add a second wait of its own before the print-fresh one (two 5 s bounds against a lock held 12 s waited 10.0 s, measured
/// 2026-11-27 with the wrapper's stub cargo; 451 T448).
fn build_guard(tree: &Path, secs: &str) -> bool {
    Command::new(tree.join("scripts/hooks/l7r-guard.sh"))
        .env("L7R_GUARD_PRINT_FRESH", "1")
        .env("L7R_GUARD_BUILD_SECS", secs)
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Every task holding `tree` has landed in the clone - ticked in its feature's `tasks.md` or archived in `tasks-done.md` - by
/// whatever route (`make land`, `make land-batch`, a tick by hand): a tree so held is named with its release at each handout and
/// left held (468 T172: its builder may still be working, and its hand-in needs the tree). A hold naming no feature is
/// read by nothing here and waits for its release.
fn landed(p: &Pool, tree: &Tree) -> bool {
    let prefix = format!("{}-", tree.feature);
    let dirs: Vec<PathBuf> = std::fs::read_dir(p.clone.join("specs"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    let text: String = dirs
        .iter()
        .filter(|d| {
            d.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
        })
        .flat_map(|d| {
            [
                std::fs::read_to_string(d.join("tasks.md")).unwrap_or_default(),
                l7r_shared::speckit::tasks::done_text(d).unwrap_or_default(),
            ]
        })
        .collect::<Vec<_>>()
        .join("\n");
    let ticked = |task: &String| {
        text.lines().map(str::trim_start).any(|l| {
            let rest = l
                .strip_prefix("- [x] ")
                .or_else(|| l.strip_prefix("- [X] "));
            rest.and_then(|r| r.split_whitespace().next()) == Some(task.as_str())
        })
    };
    !tree.free() && !tree.feature.is_empty() && tree.tasks.iter().all(ticked)
}

/// Where a tree keeps the commit it was last handed out at, and its pre-warm's log: its own git directory, as git names it (its
/// start retried, `l7r_shared::spawn`). A git that did not start, failed or named no absolute path is the error said, never an empty
/// path (463 T95: the empty path put `prewarm-base`, `prewarm.log` and the message-store wipe in the process's working directory).
///
/// # Errors
///
/// What git said, or why it did not start, with the tree named.
pub(crate) fn tree_git_dir(tree: &Path) -> Result<PathBuf, String> {
    let asked = crate::unstarted(
        crate::git_out(tree, &["rev-parse", "--absolute-git-dir"]),
        &format!(
            "git did not start to name {}'s git directory: ",
            tree.display()
        ),
    )?;
    let named = PathBuf::from(text(&asked.stdout));
    // 476 T49: a pool tree stands inside the main checkout (`<checkout>/.worktrees/<role>`), so one whose `.git` file went is
    // read by git as the checkout - never the tree's own, which a hand-in would stage, commit and reset in
    if asked.status.success() && named.is_absolute() && !tree.join(".git").exists() {
        return Err(format!(
            "{} has no .git of its own - git names {}, the repository above it",
            tree.display(),
            named.display()
        ));
    }
    if asked.status.success() && named.is_absolute() {
        return Ok(named);
    }
    Err(format!(
        "git could not name {}'s git directory ({}): {}",
        tree.display(),
        asked.status,
        text(&asked.stderr)
    ))
}

pub(super) const BASE: &str = "prewarm-base";
/// The commit the tree's build cache is warm for (470 T08), under its own git directory. The pre-warm writes the same name
/// (`rustc/prewarm.rs`'s `BUILT`), the two crates sharing no module; each one's tests pin it.
const BUILT: &str = "prewarm-built";
/// The tree's store of rendered guard messages, under its own git directory (the guard's `suite_tools::messages::store`).
const MESSAGES: &str = "hooks-test/messages";
/// The pre-warm's word for the coverage builds too (`rustc/prewarm.rs`'s `COVER`; each crate's tests pin it), a fix-up's (468 T229).
const PREWARM_COVER: &str = "--cover";
/// The pre-warm's word naming a fix-up's repair entry after `--cover` (`rustc/prewarm.rs`'s `REPAIR`, 468 T276).
const PREWARM_REPAIR: &str = "--repair";
/// What a crate's build reads: the crates and the workspace's manifests, cargo's configuration and the toolchain's pin.
const BUILT_FROM: [&str; 4] = ["rust", ".cargo", "rust-toolchain", "rust-toolchain.toml"];

/// The commit `tree`'s build cache was last warm for, and this handout's commit, `head`, kept as the tree's last handout's (`BASE`,
/// the start of the tree's own work, which `pushed` reads). The warm commit (`BUILT`) advances only as far as a pre-warm built (470
/// T08): `prewarm` moves it to `head` where nothing moved, the pre-warm itself (`rustc/prewarm.rs`) where it built everything it
/// was asked, and nothing else does - a pre-warm a real run ended early once advanced it at the handout, so the next handout no
/// longer counted the crates it left unbuilt. A tree with no warm commit kept is measured, as before T08, from its last handout,
/// else `was`, its HEAD before this handout brought it on; that commit is kept as its warm one from here.
fn last_handout(tree: &Path, was: &str, head: &str) -> String {
    // no git directory named: nothing kept or read, the tree's HEAD before this handout its base
    let Ok(dir) = tree_git_dir(tree) else {
        return was.to_owned();
    };
    let read = |name: &str| {
        Some(
            std::fs::read_to_string(dir.join(name))
                .unwrap_or_default()
                .trim()
                .to_owned(),
        )
        .filter(|k| !k.is_empty())
    };
    let warm = read(BUILT)
        .or_else(|| read(BASE))
        .unwrap_or_else(|| was.to_owned());
    let _ = std::fs::write(dir.join(BASE), format!("{head}\n"));
    let _ = std::fs::write(dir.join(BUILT), format!("{warm}\n"));
    warm
}

/// THE SAMPLER, ASKED FOR (451 T274): this repository's memory and load sampler started where none is running, by the gate's own
/// `measure sampler start` run at this repository's root. What it said, or that it could not be asked; never a failed handout.
fn sampler(p: &Pool, env: &Env) -> String {
    let Some((program, args)) = env.sampler.split_first() else {
        return String::new();
    };
    let asked = Command::new(program)
        .args(args)
        .current_dir(&p.clone)
        .stdin(Stdio::null())
        .output();
    match asked {
        Ok(said) => format!("{}\n", text(&said.stderr)),
        Err(e) => format!("builder-tree: the memory sampler was not asked for ({program}: {e}) - the handout stands; make sampler-start starts it\n"),
    }
}

pub(crate) fn refused(why: String) -> Reply {
    reply(String::new(), why, 2)
}

/// The builders' trees of `trees`, the reserved ones not counted: what the cap holds to.
fn builders(trees: &[Tree]) -> usize {
    trees.iter().filter(|t| !t.reserved()).count()
}

/// `tasks` names a reserved holder: a word that, alone, makes a tree [`Tree::reserved`] - the lane's, the correctness tier's or the
/// coordinator's (461 T135, 463 T40). Asked of `Tree` itself so a holder added there is refused here with no second list to drift.
fn reserved(tasks: &[String]) -> bool {
    tasks.iter().any(|t| {
        Tree {
            tree: PathBuf::new(),
            feature: String::new(),
            tasks: vec![t.clone()],
            since: String::new(),
        }
        .reserved()
    })
}

/// Where the lane's tree is: `L7R_LANE_TREE` - a path, or a name beside the lane's own tree - else the resolver's tree of the role
/// `land` (`.worktrees/land`, 463 T063).
fn lane_path(p: &Pool, env: &Env) -> PathBuf {
    let land = p.layout.role_tree(LAND);
    if env.lane_tree.is_empty() {
        return land;
    }
    land.parent().unwrap_or(&land).join(&env.lane_tree)
}

/// Whether a new tree would pass the builders' cap. 468 T219: the lane's runners' own builders stand outside the cap as outside the
/// count - their trees are not counted, and the runner's brief (`env.lane_agent`) takes a new tree past a full pool.
fn over_cap(p: &Pool, trees: &[Tree], env: &Env) -> bool {
    let outside = l7r_shared::builder_queue::repairs::runner_held(&p.common, trees).len();
    !env.lane_agent && builders(trees).saturating_sub(outside) >= env.cap
}

/// The refusal when every builder's tree is held and the pool is at its cap: each holder and since when, and how to free one.
fn at_cap(trees: &[Tree], cap: usize, mut notes: String) -> Reply {
    let _ = writeln!(notes, "builder-tree: refused - the pool is at its cap of {cap} (the recorded builder count - make builders-set N= REASON= in the clone raises it - with L7R_BUILDER_POOL over it) and none is free:");
    for t in trees.iter().filter(|t| !t.reserved()) {
        let _ = writeln!(
            notes,
            "  {}  held by {} since {}",
            t.tree.display(),
            t.holder(),
            t.since
        );
    }
    notes.push_str("builder-tree: free one with make builder-tree-release T=<task> (a hand-in frees its own), or raise the cap\n");
    refused(notes)
}

/// The tree's store of rendered guard messages emptied, a failure said in `notes` (`take`; split out for clippy's function length).
/// It is its last holder's (451 T486): left, `make guard-messages` named wordings this HEAD does not render (T485's two keys,
/// 2026-11-27); emptied, the next `make hooks-test` here fills it from this HEAD's suites.
fn empty_messages(tree: &Path, notes: &mut String) {
    match tree_git_dir(tree) {
        Ok(dir) => {
            let _ = std::fs::remove_dir_all(dir.join(MESSAGES));
        }
        Err(e) => {
            let _ = writeln!(notes, "builder-tree: its store of rendered guard messages was not emptied ({e}) - make hooks-test there refills it");
        }
    }
}

/// A parked task's work, `lost`, pinned to a keep ref and the tree taken over it (470 T28): false where it could not be pinned, the
/// tree left held by that work as before and the note saying why.
fn pinned_over(
    p: &Pool,
    tree: &Path,
    lost: &[String],
    start: &start::Start,
    env: &Env,
    notes: &mut String,
) -> bool {
    if lost.is_empty() {
        return true;
    }
    match pin::pin(p, tree, lost, env) {
        Ok(said) => {
            notes.push_str(&said);
            bring(tree, &start.sha, true);
            true
        }
        Err(why) => {
            let _ = writeln!(
                notes,
                "builder-tree: {} is free and held by uncommitted work that is not in {}: {} (not pinned: {why})",
                tree.display(),
                start.name,
                some(lost)
            );
            false
        }
    }
}

/// What `take`'s words past the feature ask of a handout besides its base: an integrate repair's conflict kept (461 T95), a
/// measurement's share by the memory line (470 T47).
#[derive(Clone, Copy, Default)]
struct How {
    kept: bool,
    measurement: bool,
}

/// What holds a new handout back before the memory line: the cutover's handout pause (463 T117, D7), then a full process table
/// (463 T108).
fn held_back(p: &Pool, env: &Env) -> Option<Reply> {
    pause::refusal(&p.common).or_else(|| pids::refusal(env))
}

/// The start a handout brings its tree to, or its refusal: a reserved task, a start not found, a discard with no reason.
fn starting(
    p: &Pool,
    at: Option<&str>,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Result<start::Start, Reply> {
    if reserved(tasks) {
        return Err(refused(RESERVED.to_owned()));
    }
    let start = start_of(p, at, tasks, feature, env)?;
    if !env.discard.is_empty() && !l7r_shared::escape::enough(&env.discard) {
        return Err(refused("builder-tree: DISCARD needs a reason of two words or more: it throws away a free tree's uncommitted work\n".to_owned()));
    }
    Ok(start)
}

/// The refusal at the stepped builder count (470 T66), the landed trees left held named first.
fn counted(
    p: &Pool,
    env: &Env,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
    notes: &str,
) -> Option<Reply> {
    let mut refusal = count::refusal(env, &p.common, trees, tasks, feature)?;
    refusal.stderr = format!("{notes}{}", refusal.stderr);
    Some(refusal)
}

fn take(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    how: How,
    at: Option<&str>,
    keep: Option<&str>,
    env: &Env,
) -> Reply {
    let start = match starting(p, at, tasks, feature, env) {
        Ok(s) => s,
        Err(refusal) => return refusal,
    };
    let turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    large::set(&p.clone);
    // 468 T201: a repair's tree held for a part of its bundle, a later ejection having joined it, grown to the whole
    if let Some(i) = grow::wanted(&trees, tasks, feature, keep) {
        drop(turn);
        let at_keep = (start.sha.as_str(), keep.unwrap_or_default());
        return grow::grow(p, &trees, i, (tasks, feature), at_keep, env);
    }
    if let Some(answer) = settled::settled(p, &trees, tasks, feature, env) {
        return answer;
    }
    // a tree the tasks already hold is handed back above; a new one waits out the cutover's pause and a full process table
    if let Some(refusal) = held_back(p, env) {
        return refusal;
    }
    // and the containers' memory past its line (470 T25), an ordinary handout yielding to a lane repair owed (470 T28), each
    // refusal on the pool's log (470 T32)
    // a measurement's warm handout takes its small share past it, unwarmed (470 T47)
    let share = match memuse::refusal(env, &p.common, &trees, tasks, feature, how.measurement) {
        Ok(share) => share,
        Err(refusal) => return refusal,
    };
    let mut notes = landed_held(p, &trees);
    // and the builders' trees held at the stepped count, a lane repair owed taking one past it (470 T66)
    if let Some(refusal) = counted(p, env, &trees, tasks, feature, &notes) {
        return refusal;
    }
    let mut blocked = false;
    for i in 0..trees.len() {
        let tree = trees[i].tree.clone();
        // 476 T92: a tool's tree - a reserved holder's, or one named for a tools' role though free - is never handed out
        if !trees[i].free() || trees[i].reserved() {
            continue;
        }
        if !tree.is_dir() {
            let _ = writeln!(notes, "builder-tree: {} is in the pool and gone from disk - make builder-tree-drop TREE={} REASON=\"<why>\"", tree.display(), tree.display());
            continue;
        }
        let was = text(&git(&tree, &["rev-parse", "HEAD"]).1);
        let lost = bring(&tree, &start.sha, !env.discard.is_empty());
        if !pinned_over(p, &tree, &lost, &start, env, &mut notes) {
            blocked = true;
            continue;
        }
        if !env.discard.is_empty() {
            note(p, env, "discard", &tree, &env.discard);
        }
        empty_messages(&tree, &mut notes);
        feature.clone_into(&mut trees[i].feature);
        trees[i].tasks = tasks.to_vec();
        trees[i].since.clone_from(&env.now);
        note(p, env, "take", &tree, &trees[i].holder());
        let _ = writeln!(
            notes,
            "builder-tree: {} is held by {}, at {} ({}), its build cache kept: warm",
            tree.display(),
            trees[i].holder(),
            start.name,
            start.sha.get(..10).unwrap_or(&start.sha)
        );
        notes.push_str(&save(p, &trees));
        // 468 T130: a held task taken is its go given, lifted from make pool-hold's hold
        notes.push_str(&crate::pool_hold::go(&p.common, tasks, feature));
        let holder = trees[i].holder();
        drop(turn);
        // outside the registry's turn (an apply can take longer than a waiting command's), before the pre-warm reads the tree
        let (said, based) = match base::based(p, &tree, tasks, feature, &start, env) {
            Ok(x) => x,
            Err(why) => return refused(format!("{notes}{why}")),
        };
        notes.push_str(&said);
        let built = if start.builds {
            crate::builder_done::build_on(p, &tree, tasks, feature, &holder, how.kept, env)
        } else {
            keep::keep_in(p, &tree, &holder, keep, env)
        };
        if let Err(why) = built.map(|said| notes.push_str(&said)) {
            let _ = release(p, tasks, feature, env);
            return refused(format!("{notes}{why}"));
        }
        let base = last_handout(&tree, &was, &based);
        notes.push_str(&warmed(p, &tree, (&base, &based), at, share.as_ref(), env));
        return reply(format!("{}\n", tree.display()), notes, 0);
    }
    if blocked {
        notes.push_str("builder-tree: refused - no tree handed out. Carry that work to the clone, or take the tree over it: make builder-tree T=<task> DISCARD=\"<why it may go>\" (a new cold tree is not made while a warm one waits)\n");
        return refused(notes);
    }
    if over_cap(p, &trees, env) {
        return at_cap(&trees, env.cap, notes);
    }
    if let Some(refusal) = share.and_then(|s| s.cold(&p.common)) {
        return refusal;
    }
    let cold = make_cold(p, trees, tasks, feature, env, notes, turn);
    let cold = base::cold_based(p, cold, tasks, feature, &start, env);
    if start.builds {
        return built_cold(p, cold, tasks, feature, how.kept, env);
    }
    keep::cold_kept(p, cold_at(cold, &start), tasks, feature, keep, env)
}

/// What a warm handout says of its pre-warm: a measurement's share note in place of one (470 T47), else the pre-warm started
/// from `base` - a batch's fix-up runs `make crate-checks`, so its pre-warm warms the coverage builds too (468 T229), its log kept by
/// its repair id (468 T255, `prewarm::kept_by`).
fn warmed(
    p: &Pool,
    tree: &Path,
    (base, based): (&str, &str),
    at: Option<&str>,
    share: Option<&memuse::Share>,
    env: &Env,
) -> String {
    if let Some(share) = share {
        return share.said.clone();
    }
    let fixup = at
        .filter(|r| r.starts_with(start::BATCH))
        .map(|r| prewarm::kept_by(p, r));
    prewarm::start(p, tree, (base, based), &prewarm::By::Handout { fixup }, env)
}

/// A cold handout built on its tasks' done commits as a warm one is (found by 461 T96: it applied none, so a repair's or a closing
/// half's builder handed a new tree started without the work its brief said stood applied); the new tree released on a refusal.
fn built_cold(
    p: &Pool,
    cold: Reply,
    tasks: &[String],
    feature: &str,
    kept: bool,
    env: &Env,
) -> Reply {
    if cold.code != 0 {
        return cold;
    }
    let tree = PathBuf::from(cold.stdout.trim());
    let holder = builder_pool::read(&p.common)
        .iter()
        .find(|t| t.tree == tree)
        .map(Tree::holder)
        .unwrap_or_default();
    match crate::builder_done::build_on(p, &tree, tasks, feature, &holder, kept, env) {
        Ok(said) => reply(cold.stdout, format!("{}{said}", cold.stderr), 0),
        Err(why) => {
            let _ = release(p, tasks, feature, env);
            refused(format!("{}{why}", cold.stderr))
        }
    }
}

/// The handout with no tree free and the pool under its cap: one more tree, made cold and said to be.
fn make_cold(
    p: &Pool,
    mut trees: Vec<Tree>,
    tasks: &[String],
    feature: &str,
    env: &Env,
    mut notes: String,
    turn: Lock,
) -> Reply {
    let taken = |c: &Path| c.exists() || trees.iter().any(|t| t.tree == c);
    // a builder's tree is the role `b<N>`, made where the resolver says (463 T063)
    let tree = (1..10_000)
        .map(|n| p.layout.role_tree(&format!("b{n}")))
        .find(|c| !taken(c))
        .unwrap_or_default();
    let tree_text = tree.to_string_lossy().into_owned();
    let (code, _) = git(
        &p.clone,
        &["worktree", "add", "-q", "--detach", &tree_text, &p.head],
    );
    if code != Some(0) {
        return refused(format!(
            "{notes}builder-tree: refused - git worktree add could not make {tree_text}\n"
        ));
    }
    trees.push(Tree {
        tree: tree.clone(),
        feature: feature.to_owned(),
        tasks: tasks.to_vec(),
        since: env.now.clone(),
    });
    notes.push_str(&save(p, &trees));
    notes.push_str(&crate::pool_hold::go(&p.common, tasks, feature));
    notes.push_str(&credentials::note(&p.common, &tree));
    note(p, env, "make", &tree, &trees[trees.len() - 1].holder());
    drop(turn);
    // a new tree's cache is warm for nothing: its first handout is what the next one's pre-warm is measured from
    last_handout(&tree, &p.head, &p.head);
    let _ = writeln!(notes, "builder-tree: {tree_text} is NEW and held by {}: COLD - its build cache is empty, so its first closing checks compile everything (14-30 minutes measured 2026-11-26); no pool tree was free ({} of {} now)", trees[trees.len() - 1].holder(), builders(&trees), env.cap);
    if build_guard(&tree, &env.guard_secs) {
        notes.push_str("builder-tree: its guard binary is built\n");
    } else {
        let _ = writeln!(notes, "builder-tree: its guard binary did NOT build (see {}/build.log): the disk floor of its first `make closing-checks`, `make done` or `make land` builds it, waiting up to L7R_GUARD_COLD_SECS (600 s) for another call's build", builder_pool::cache(&env.cache, &tree).display());
    }
    reply(format!("{tree_text}\n"), notes, 0)
}

/// A HOLD'S END DROPS THE ARBITER FIX ITS HAND-IN NEVER CARRIED (461 T151): `make builder-done ... ARBITER_FIX=` keeps the fix
/// pending before the hand-in's first pass and across a refusal (461 T144), so a tree released with no done commit left an entry
/// the task's later landing settled with that builder's note and test, for work that never landed. Each entry so dropped is a line
/// here; a hand-in that ended named its commit first (`builder_done`'s `kept_in`), and its entry stays. `make builder-tree-drop`
/// asks nothing more: it takes only a free tree, and a tree is freed only here, which asks this.
fn unended_fixes(p: &Pool, tree: &Path) -> String {
    let (Ok(said) | Err(said)) = landing::released(&p.clone, tree);
    said
}

pub(crate) fn release(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> Reply {
    if reserved(tasks) {
        return refused(RESERVED.to_owned());
    }
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    let mut said = String::new();
    for t in trees.iter_mut().filter(|t| holds(t, tasks, feature)) {
        let was = t.holder();
        let held = (t.feature.clone(), t.tasks.clone());
        base::unbase(p, &t.feature, &t.tasks);
        t.feature.clear();
        t.tasks.clear();
        t.since.clone_from(&env.now);
        let gone = !t.tree.is_dir();
        let (lost, parked) = if gone {
            (Vec::new(), None)
        } else {
            task_branch::detached(&t.tree);
            park::park(p, &t.tree, env)
        };
        // 477 T13: a task branch left at its hold's start is no hand-in for the next handout to carry
        task_branch::dropped(&p.common, &p.clone, &t.tree, &held.1, &held.0);
        note(p, env, "release", &t.tree, &was);
        let state = if gone {
            "GONE from disk (make builder-tree-drop takes it out of the pool)".to_owned()
        } else if let Some(at) = parked {
            at
        } else if lost.is_empty() {
            "at the clone's HEAD".to_owned()
        } else {
            format!(
                "left as it is, holding uncommitted work that is not in the clone's HEAD ({})",
                some(&lost)
            )
        };
        let _ = writeln!(said, "builder-tree: {} is free ({was} released), the tree and its build cache left in place, {state}", t.tree.display());
        said.push_str(&unended_fixes(p, &t.tree));
        // 468 T240: warmed while it is idle, where it stands at a commit with nothing of a builder's under it
        if !gone && lost.is_empty() {
            said.push_str(&prewarm::idle(p, &t.tree, env));
        }
    }
    if said.is_empty() {
        return reply(
            format!("builder-tree: {} holds no pool tree\n", tasks.join(",")),
            String::new(),
            0,
        );
    }
    let failed = save(p, &trees);
    let code = i32::from(!failed.is_empty());
    reply(said, failed, code)
}

/// `l7r-gate builder-tree <args>` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    run(args, cwd, &Env::live())
}

pub(crate) fn run(args: &[String], cwd: &Path, env: &Env) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let landed = arg(0) == "landed";
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => {
            let why = format!("builder-tree: {no}\n");
            return if landed {
                reply(
                    String::new(),
                    format!("builder-tree: the release failed - the landing stands: {why}"),
                    0,
                )
            } else {
                refused(why)
            };
        }
    };
    // a hold that named no feature would be read by no handout's freeing step and wait on a hand release (the plan review, 2026-11-26)
    let unnamed = |tasks: &str, feature: &str| !tasks.is_empty() && feature_key(feature).is_empty();
    if (arg(0) == "take" && unnamed(arg(1), arg(2)))
        || (arg(0) == "adopt" && unnamed(arg(2), arg(3)))
    {
        return refused(NO_FEATURE.to_owned());
    }
    match (arg(0), arg(1)) {
        ("take", t) if !t.is_empty() => {
            let (tasks, feature) = (task_list(t), feature_key(arg(2)));
            let at = arg(3).strip_prefix(AT);
            let keep = arg(4).strip_prefix(KEEP).filter(|_| at.is_some());
            let how = How {
                // read past a measurement's share word (470 T85)
                kept: args.iter().skip(3).any(|w| w == CONFLICT_KEPT),
                measurement: args.iter().skip(3).any(|w| w == MEASUREMENT),
            };
            let mut r = take(&p, &tasks, &feature, how, at, keep, env);
            if r.code == 0 {
                r.stderr.push_str(&task_branch::made(
                    &p.common,
                    Path::new(r.stdout.trim()),
                    &tasks,
                    &feature,
                ));
                // the held trees its queue entry or task line overlaps, said and never refused (451 T408, 470 T30)
                r.stderr.push_str(&crate::builder_queue::overlapping(
                    &p, &tasks, &feature, env.staged,
                ));
                r.stderr.push_str(&sampler(&p, env));
            }
            r
        }
        ("release", t) if !t.is_empty() => release(&p, &task_list(t), &feature_key(arg(2)), env),
        ("landed", f) if args.len() > 2 => {
            let mut r = release(&p, &task_list(&args[2..].join(" ")), &feature_key(f), env);
            if r.code != 0 {
                r.stderr = format!(
                    "builder-tree: the release failed - the landing stands: {}",
                    r.stderr
                );
                r.code = 0;
            }
            r
        }
        ("list", _) => list(&p, env),
        ("pushed", _) => pushed::pushed(&p),
        ("drop", t) if !t.is_empty() => drop_tree(&p, t, env),
        ("adopt", t) if !t.is_empty() => {
            adopt(&p, t, &task_list(arg(2)), &feature_key(arg(3)), env)
        }
        ("lane", _) => lane_start(&p, env),
        ("check", c) => check::check(&p, c, env),
        ("layout", _) => layout::run(&p, &args[1..], env),
        ("pause", _) => pause::pause(&p, env),
        ("unpause", _) => pause::unpause(&p, env),
        _ => refused(USAGE.to_owned()),
    }
}

mod base;
mod check;
pub(crate) mod count;
pub(crate) mod credentials;
mod env;
mod grow;
mod held;
pub(crate) mod keep;
mod large;
mod layout;
mod memuse;
mod park;
pub(crate) mod pause;
mod pids;
mod pin;
mod prewarm;
mod pushed;
mod settled;
mod standing;
mod start;
pub mod task_branch;

pub(crate) use base::record_crates;
use standing::{adopt, drop_tree, lane_start, list};
pub(crate) use start::staging_start_waiting;
use start::{cold_at, landed_held, start_of};

pub(crate) use env::Env;
#[cfg(test)]
use env::{apply_words, knobs, land_words, sampler_words};
use held::held;
#[cfg(test)]
use held::{differs, held_of};
#[cfg(test)]
use standing::size_word;

#[cfg(test)]
pub(crate) mod tests;
