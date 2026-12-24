// `l7r-gate builder-tree`, the builder pool: a builder's worktree comes from a standing pool and goes back to it with its build cache, so
// the next builder starts warm. The registry, and why a tree's name does not make it a member: `l7r_base::builder_pool`.
//
// - `take <tasks> <feature>` (`make builder-tree`): the tree the tasks already hold, else the first free tree brought to its start
//   (`start.rs`) and marked held, its path on stdout. With none free, one more is made (`cold.rs`) up to the cap; at the cap, who holds
//   each. A tree that would start at the clone's HEAD waits while that HEAD holds commits its hand-in's base lacks (`settled.rs`).
//   A batch's fix-up (`at=<ref>`, which `make builder-brief KIND=fixup` asks) starts at the commit that ref names and builds on no done
//   commit: the batch's changes stand committed there already, and their done refs would apply them a second time.
// - The pre-warm: a warm handout starts, detached, the test builds of the crates that moved since the tree's cache was last warm, so
//   they build while the builder reads. A release does the same for the freed tree while it is idle (`prewarm.rs`).
// - The sampler: every handout asks for the repository's memory and load sampler, so the samples the builder count rests on never wait
//   on someone remembering to start it. Nothing it does fails the handout.
// - What holds a free tree: an uncommitted path - modified, deleted or untracked - whose content is not the start's. A released tree can
//   still hold edits that have landed since; those are no work to lose, so the tree is brought over them. Anything else is a parked
//   task's work: it is pinned to a keep ref and the tree taken over it (`pin.rs`). A tree whose pin fails is passed over, its paths
//   named, and while one stands so no new tree is made: a cold tree is what the pool exists to avoid. `DISCARD="<reason>"` takes the
//   tree over the work unpinned (ignored files stay), the reason on the pool's log.
// - `release <tasks> [feature]` (`make builder-tree-release`) and `landed <feature> <tasks>` (after a landing): the tree freed, it and
//   its build cache left in place, and parked for the next holder (`park.rs`). Tasks holding no tree are a quiet exit 0, and `landed`
//   exits 0 whatever happens, since a release never fails a landing. A held tree whose tasks are all ticked is named at each handout
//   and left held: its builder may still be working there.
// - `close-out <feature> <task>` and `close-out-free` (`make procedure-hold`, `procedure-free`): the tree a close-out runs in, held from
//   its take to its record (`close_out.rs`).
// - `list` (`make builder-trees`): each tree, who holds it, since when, its cache's size, and `LANDED` beside a held tree whose work
//   `origin/main` holds.
// - `pushed` (`scripts/sync-with-main.sh done`, after its push): each held tree whose work is on `origin/main` named with its release
//   and left held (`pushed.rs`).
// - `pause` and `unpause` (`make layout-pause`, `make layout-unpause`): the cutover's stop on new handouts (`pause.rs`).
// - `drop <tree>` with `REASON` (`make builder-tree-drop`): the way a pool tree and its cache are removed by hand, but for the layout
//   migration's rollback (`make layout-restore STEP=trees`). The tool itself drops the free, clean trees past the cap (`shed.rs`).
// - `adopt <tree> [<tasks> <feature>]` (`make builder-tree-adopt`): a worktree made outside the pool joins it under its own name, its
//   cache as warm as it was.
// - The lane's tree, `.worktrees/land` (`L7R_LANE_TREE` names another), is adopted by the same command with no task, under the reserved
//   holder `lane` (`builder_pool::LANE`): it is never free, so no handout takes it; it holds no feature, so no landing frees it; and it
//   is outside the cap, which counts builders' trees. `lane`, which the runner calls at each batch's start, brings it to `origin/main`
//   whatever it holds, since nobody's work lives there. With none adopted that is refused, the adoption named: a tree made there would
//   be cold.
// - `check [<commit>]`: the correctness tier's tree (`check.rs`).
//
// The pool's log is `<git common dir>/builder-pool.log`, a JSON line an event. Two commands at once take turns on the registry
// (`turn.rs`), and a turn is held only while the registry is read and written, never over the guard's build.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_base::builder_pool::{self, Tree};
use l7r_base::layout::Layout;
use l7r_gate_core::Reply;
use l7r_queue::builder_queue::light;
use l7r_records::features::marks;
use serde_json::json;

pub use l7r_gate_task_base::place::feature_key;

use crate::{git, reply};

const USAGE: &str = "usage: l7r-gate builder-tree take <tasks> <feature> [conflict-kept | at=<ref> [keep=merge|revert:<sha> | keep=pick:<sha>[,<sha>...]]] | release <tasks> [feature] | landed <feature> <tasks...> | close-out <feature> <task> | close-out-free <feature> <task> | list | pushed | drop <tree> | adopt <tree> [<tasks> <feature>] | lane | check [<commit>] | layout check [trees|cutover|park] | pause | unpause\n";
const RESERVED: &str = "builder-tree: refused - `lane`, `check` and `coordinator` are the landing lane's, the correctness tier's and the coordinator's reserved holders (feature 461 D1, D20; 463 D3): no task takes, frees or adopts a tree by them; the lane's tree joins by make builder-tree-adopt TREE=<its path> with no T=, the correctness tier's is made by its runner (builder-tree check)\n";
const NO_FEATURE: &str = "builder-tree: refused - a hold names its feature (F=<feature>, or SPECIFY_FEATURE): a tree is freed when that feature's tasks.md shows its tasks ticked, and a hold naming none would never be\n";
const LOG: &str = l7r_base::names::POOL_LOG;
// The lane's tree's role, as the resolver knows it (`l7r_base::layout::Layout::role_tree`).
pub(crate) const LAND: &str = "land";
// `take`'s word for an integrate repair's handout and for a brief that is no repair: a done commit's apply that stops in conflict is left
// in the tree, its paths unmerged, for the builder to resolve. Without it such an apply refuses the handout, the tree put back.
pub const CONFLICT_KEPT: &str = "conflict-kept";
// `take`'s word for a batch's fix-up handout, the ref after it: the tree is handed out at that ref's commit and builds on no done
// commit (the module's doc).
pub const AT: &str = "at=";
// `take`'s word after `at=` for a repair's handout: the merge, the revert or the ejected changes applied in the tree at that ref, a
// conflict left for the builder (`keep.rs`).
pub const KEEP: &str = "keep=";

// The clone a command runs in: its git common directory, its layout (where each role's tree is made), the coordinator's tree and that
// tree's HEAD.
pub struct Pool {
    pub common: PathBuf,
    pub layout: Layout,
    pub clone: PathBuf,
    pub head: String,
    // The top of the tree the command ran in, as [`places`] read it.
    pub top: PathBuf,
}

#[must_use]
pub fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).trim().to_owned()
}

// Why [`pool`] found none. A git that did not start is told apart: under load a start can fail, and read as no repository it would send
// the reader after the wrong fault.
#[derive(Debug)]
pub enum NoPool {
    NotARepo,
    NoStart(String),
}

impl NoPool {
    // A command's refusal for a git that did not start; none for no repository, where the command has nothing to refuse.
    #[must_use]
    pub fn refusal(&self, verb: &str) -> Option<Reply> {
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

impl From<std::io::Error> for NoPool {
    fn from(e: std::io::Error) -> Self {
        NoPool::NoStart(e.to_string())
    }
}

// The common directory and the top of the tree `cwd` is in, git's start retried (`l7r_base::spawn`), or why there are none.
pub fn places(cwd: &Path) -> Result<(PathBuf, PathBuf), NoPool> {
    let at = l7r_gate_core::spawn::output(&mut marks::places_ask(cwd))?;
    marks::places_of(&at).ok_or(NoPool::NotARepo)
}

pub fn pool(cwd: &Path) -> Result<Pool, NoPool> {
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

// A line of the pool's log. It carries the builder count the pool runs at, so a later report reads the count of its window and not the
// knob as it stands when the report is made.
fn note(p: &Pool, env: &Env, event: &str, tree: &Path, detail: &str) {
    log_line(
        p,
        &json!({"utc": env.now, "event": event, "tree": tree, "detail": detail, "builders": env.builders}),
    );
}

pub fn log_line(p: &Pool, line: &serde_json::Value) {
    log_in(&p.common, line);
}

pub fn log_in(common: &Path, line: &serde_json::Value) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(common.join(LOG))
    {
        let _ = writeln!(f, "{line}");
    }
}

// The registry written; what went wrong as a line, empty when nothing did.
fn save(p: &Pool, trees: &[Tree]) -> String {
    let done = builder_pool::write(&p.common, trees);
    done.err()
        .map(|e| format!("builder-tree: {e}\n"))
        .unwrap_or_default()
}

// The tasks of a `T=` value: commas or spaces between them.
#[must_use]
pub fn task_list(t: &str) -> Vec<String> {
    t.split([',', ' '])
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// `tree` is held by one of `tasks` (of `feature`, where both name one); a reserved tree (the lane's, the correctness tier's) by none.
#[must_use]
pub fn holds(tree: &Tree, tasks: &[String], feature: &str) -> bool {
    !tree.reserved()
        && tree.tasks.iter().any(|t| tasks.contains(t))
        && (feature.is_empty() || tree.feature.is_empty() || tree.feature == feature)
}

// `tree` brought to `target`, detached, unless a path holds it (those returned); `discard` brings it over them.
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

// The first few of `paths`, and how many more.
fn some(paths: &[String]) -> String {
    let more = paths.len().saturating_sub(5);
    let shown = paths.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if more == 0 {
        shown
    } else {
        format!("{shown} and {more} more")
    }
}

// The new tree's guard binary, built before the tree is handed out by the tree's own hook wrapper, with a limit a cold build fits: under
// load a cold build outlasts the wrapper's own limit, and the tree's first closing checks would fail on it. A print-fresh call waits
// within that limit for another call's build, then builds, so no `L7R_GUARD_COLD_SECS` is set: it would add a second wait before that one.
fn build_guard(tree: &Path, secs: &str) -> bool {
    Command::new(tree.join("scripts/hooks/l7r-guard.sh"))
        .env("L7R_GUARD_PRINT_FRESH", "1")
        .env("L7R_GUARD_BUILD_SECS", secs)
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success())
}

// Every task holding `tree` is ticked in its feature's `tasks.md` or archived in `tasks-done.md`, by whatever route. Such a tree is
// named with its release at each handout and left held: its builder may still be working, and its hand-in needs the tree. A hold naming
// no feature never reads as landed.
fn landed(p: &Pool, tree: &Tree) -> bool {
    // every directory of its number, in either layout of `specs/`
    let dirs = l7r_records::features::feature_dirs(&p.clone.join("specs"));
    let text: String = dirs
        .iter()
        .filter(|d| {
            d.file_name().is_some_and(|n| {
                l7r_records::features::lookup::same_number(&n.to_string_lossy(), &tree.feature)
            })
        })
        .flat_map(|d| {
            [
                // the whole open tasks, a rolled-over part's too
                l7r_records::features::tasks::open_text(d).unwrap_or_default(),
                l7r_records::features::tasks::done_text(d).unwrap_or_default(),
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

// The tree's own git directory: where the tree keeps the commit it was last handed out at and its pre-warm's log. It is read from the
// tree's `.git` where that settles it, since one hand-in asks it a dozen times over; else git names it, its start retried
// (`l7r_base::spawn`). A git that did not start, failed or named no absolute path is an error, never an empty path:
// an empty one would put those files, and the wipe of the message store, in the process's working directory.
//
// # Errors
//
// What git said, or why it did not start, with the tree named.
pub fn tree_git_dir(tree: &Path) -> Result<PathBuf, String> {
    if let Some(dir) = l7r_base::layout::settled_git_dir(tree) {
        return Ok(dir);
    }
    let asked = crate::unstarted(
        crate::git_out(tree, &["rev-parse", "--absolute-git-dir"]),
        &format!(
            "git did not start to name {}'s git directory: ",
            tree.display()
        ),
    )?;
    let named = PathBuf::from(text(&asked.stdout));
    // a pool tree stands inside the main checkout, so git reads one whose `.git` file is gone as the checkout itself - which a hand-in
    // would then stage, commit and reset in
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
// The commit the tree's build cache is warm for, under its own git directory. The pre-warm writes the same name (`rustc/prewarm.rs`'s
// `BUILT`); the two crates share no module, so each one's tests pin it.
const BUILT: &str = "prewarm-built";
// The tree's store of rendered guard messages, under its own git directory (the guard's `suite_tools::messages::store`).
const MESSAGES: &str = "hooks-test/messages";
// The pre-warm's word for a fix-up's coverage builds too (`rustc/prewarm.rs`'s `COVER`; each crate's tests pin it).
const PREWARM_COVER: &str = "--cover";
// The pre-warm's word naming a fix-up's repair entry after `--cover` (`rustc/prewarm.rs`'s `REPAIR`).
const PREWARM_REPAIR: &str = "--repair";
// What a crate's build reads: the crates and the workspace's manifests, cargo's configuration and the toolchain's pin.
const BUILT_FROM: [&str; 4] = ["rust", ".cargo", "rust-toolchain", "rust-toolchain.toml"];

// The commit `tree`'s build cache was last warm for. This handout's commit, `head`, is kept as the tree's last handout's (`BASE`, the
// start of the tree's own work, which `pushed` reads). The warm commit (`BUILT`) moves on only as far as a pre-warm built: `prewarm`
// moves it to `head` where nothing a build reads moved, and the pre-warm itself where it built all it was asked. Moved on here, it
// would hide the crates a pre-warm ended early left unbuilt from the next handout. A tree with no warm commit kept counts from its last
// handout, else from `was`, its HEAD before this one.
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

// This repository's memory and load sampler asked for, which starts where none is running. What it said, or that it could not be asked;
// never a failed handout.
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

#[must_use]
pub fn refused(why: String) -> Reply {
    reply(String::new(), why, 2)
}

// The Rust builders' trees of `trees`, the reserved and the light ones not counted: what the cap holds to.
fn builders(trees: &[Tree]) -> usize {
    trees.iter().filter(|t| !t.reserved() && !t.light()).count()
}

// `tasks` names a reserved holder: a word that, alone, makes a tree [`Tree::reserved`]. Asked of `Tree` itself, so a holder added there
// is refused here with no second list to drift.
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

// Where the lane's tree is: `L7R_LANE_TREE` - a path, or a name in the directory the resolver's own `land` tree stands in - else that
// tree.
fn lane_path(p: &Pool, env: &Env) -> PathBuf {
    let land = p.layout.role_tree(LAND);
    if env.lane_tree.is_empty() {
        return land;
    }
    land.parent().unwrap_or(&land).join(&env.lane_tree)
}

// Whether a new tree would pass the builders' cap. The builders the lane's runners start stand outside it: their trees are not counted,
// and a runner's brief (`env.lane_agent`) takes a new tree past a full pool, as a close-out's fix round does. A tree held idle, its
// builder ended, is not counted either.
fn over_cap(p: &Pool, trees: &[Tree], env: &Env) -> bool {
    let theirs = l7r_queue::builder_queue::repairs::runner_held(&p.common, trees);
    let idle = l7r_queue::handout::idle::held_idle_in(&p.common, &env.proc, trees);
    let idle = idle
        .iter()
        .filter(|(t, _)| !t.light() && !theirs.contains(t));
    let outside = theirs.len() + idle.count();
    !env.lane_agent && !env.close_out && builders(trees).saturating_sub(outside) >= env.cap
}

// The refusal when every builder's tree is held and the pool is at its cap: each holder and since when, and how to free one.
fn at_cap(trees: &[Tree], cap: usize, mut notes: String) -> Reply {
    let _ = writeln!(notes, "builder-tree: refused - the pool is at its cap of {cap} (the recorded builder count plus its tree-spare trees - make builders-set N= REASON= in the clone raises it) and none is free:");
    for t in trees.iter().filter(|t| !t.reserved() && !t.light()) {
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

// The tree's store of rendered guard messages emptied, a failure said in `notes`. The store is its last holder's: left, `make
// guard-messages` would name wordings this start does not render. The next `make hooks-test` here fills it again.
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

// A parked task's work, `lost`, pinned to a keep ref and the tree taken over it: false where it could not be pinned, the tree left as it
// stood and the note saying why.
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

// What `take`'s words past the feature ask of a handout besides its base: a done commit's conflict kept.
#[derive(Clone, Copy, Default)]
struct How {
    kept: bool,
}

// What holds a new handout back: the cutover's pause, then a full process table. Memory in use holds none back: a held builder adds
// little of its own, its compiles wait on the build slots, and one instant's reading bounds nothing.
fn held_back(p: &Pool, env: &Env) -> Option<Reply> {
    pause::refusal(&p.common).or_else(|| pids::refusal(env))
}

// The start a handout brings its tree to, or its refusal: a reserved task, a start not found, a discard with no reason.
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
    if !env.discard.is_empty() && !l7r_base::escape::enough(&env.discard) {
        return Err(refused("builder-tree: DISCARD needs a reason of two words or more: it throws away a free tree's uncommitted work\n".to_owned()));
    }
    Ok(start)
}

// The refusal at the builder count (`count.rs`), or for a `light` handout at the light one, the landed trees left held named first.
fn counted(
    p: &Pool,
    env: &Env,
    trees: &[Tree],
    (tasks, feature): (&[String], &str),
    light: bool,
    notes: &str,
) -> Option<Reply> {
    let mut refusal = if light {
        count::light_refusal(env, &p.common, trees, tasks, feature)
    } else {
        count::refusal(env, &p.common, trees, tasks, feature)
    }?;
    refusal.stderr = format!("{notes}{}", refusal.stderr);
    Some(refusal)
}

// Whether the take passes over pool entry `t`: held, a tool's, of the other set (`light`), gone from disk, held by a close-out, or free
// with the runner's launched builder still working there (`busy` set). The last three are said in `notes`.
fn passed_over(
    p: &Pool,
    (t, light): (&Tree, bool),
    env: &Env,
    notes: &mut String,
    busy: &mut bool,
) -> bool {
    // a tool's tree - a reserved holder's, or one named for a tool's role though free - is never handed out
    if !t.free() || t.reserved() || t.light() != light {
        return true;
    }
    if !t.tree.is_dir() {
        let _ = writeln!(notes, "builder-tree: {} is in the pool and gone from disk - make builder-tree-drop TREE={} REASON=\"<why>\"", t.tree.display(), t.tree.display());
        return true;
    }
    if let Some(h) = close_out::holding(&p.common, &t.tree) {
        let _ = writeln!(
            notes,
            "builder-tree: {} is free but held by {} since {} - passed over (500 T06)",
            t.tree.display(),
            h.holder(),
            h.since
        );
        return true;
    }
    if let Some(w) = launched::working(&p.common, &env.proc, &t.tree) {
        notes.push_str(&w);
        *busy = true;
        return true;
    }
    false
}

// The pool's trees handed out: a free one of the task's set, else one more made cold under the cap.
// PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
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
    hooks_path::set(&p.clone);
    // a repair's tree held for a part of its bundle, a later ejection having joined it, grown to the whole
    if let Some(i) = grow::wanted(&trees, tasks, feature, keep) {
        drop(turn);
        let at_keep = (start.sha.as_str(), keep.unwrap_or_default());
        return grow::grow(p, &trees, i, (tasks, feature), at_keep, env);
    }
    // a tree freed by hand from these tasks with their work still in it is held again, past the gates below
    if let Some(again) = rehold::rehold(p, &mut trees, tasks, feature, env) {
        return again;
    }
    if let Some(answer) = settled::settled(p, &trees, tasks, feature, env) {
        return answer;
    }
    // a tree the tasks already hold is handed back above; a new one waits as `held_back` says
    if let Some(refusal) = held_back(p, env) {
        return refusal;
    }
    let mut notes = landed_held(p, &trees);
    // a light tree where the tasks' tags say they compile nothing, whatever asks: a brief, a repair's, a close-out's
    let light = light::Lights::at(&p.clone, &p.common, env.lights).takes(feature, tasks);
    if let Some(refusal) = counted(p, env, &trees, (tasks, feature), light, &notes) {
        return refusal;
    }
    let mut blocked = false;
    let mut busy = false;
    for i in 0..trees.len() {
        let tree = trees[i].tree.clone();
        if passed_over(p, (&trees[i], light), env, &mut notes, &mut busy) {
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
            "builder-tree: {} is held by {}, at {} ({}), {}",
            tree.display(),
            trees[i].holder(),
            start.name,
            start.sha.get(..10).unwrap_or(&start.sha),
            if light {
                NO_CACHE
            } else {
                "its build cache kept: warm"
            }
        );
        notes.push_str(&save(p, &trees));
        // taking a task that `make pool-hold` held is its go given, so the hold is lifted
        notes.push_str(&crate::go::go(&p.common, tasks, feature));
        let holder = trees[i].holder();
        drop(turn);
        // outside the registry's turn (an apply can take longer than a waiting command's), before the pre-warm reads the tree
        let (said, based) = match base::based(p, &tree, tasks, feature, &start, env) {
            Ok(x) => x,
            Err(why) => return refused(format!("{notes}{why}")),
        };
        notes.push_str(&said);
        let built = warm_work(
            p,
            &tree,
            (tasks, feature, &holder),
            (&start, how, keep),
            env,
        );
        if let Err(why) = built.map(|said| notes.push_str(&said)) {
            let _ = release(p, tasks, feature, env);
            return refused(format!("{notes}{why}"));
        }
        let base = last_handout(&tree, &was, &based);
        notes.push_str(&warmed(p, &tree, (&base, &based), at, env));
        return reply(format!("{}\n", tree.display()), notes, 0);
    }
    if blocked {
        notes.push_str("builder-tree: refused - no tree handed out. Carry that work to the clone, or take the tree over it: make builder-tree T=<task> DISCARD=\"<why it may go>\" (a new cold tree is not made while a warm one waits)\n");
        return refused(notes);
    }
    if busy {
        notes.push_str(launched::REFUSED);
        return refused(notes);
    }
    if !light && over_cap(p, &trees, env) {
        return at_cap(&trees, env.cap, notes);
    }
    let cold = make_cold(p, trees, (tasks, feature), light, env, notes, turn);
    let cold = base::cold_based(p, cold, tasks, feature, &start, env);
    cold::finished(p, cold, (tasks, feature), (&start, how, keep), env)
}

// The work a warm handout of `tasks` of `feature` starts with, applied onto `tree`, held for `holder`: a turned-back light builder's,
// which holds what the rest would apply; else the tasks' done commits not yet carried, or `keep`'s. What was said.
fn warm_work(
    p: &Pool,
    tree: &Path,
    (tasks, feature, holder): (&[String], &str, &str),
    (start, how, keep): (&start::Start, How, Option<&str>),
    env: &Env,
) -> Result<String, String> {
    if let Some(back) = back::applied(p, tree, (tasks, feature), holder, keep, env) {
        return back;
    }
    if start.builds {
        return crate::dones::build_on(p, tree, tasks, feature, holder, how.kept, env);
    }
    keep::keep_in(p, tree, holder, keep, env)
}

// What a warm handout says of its pre-warm, started from `base`. A batch's fix-up runs `make crate-checks`, so its pre-warm warms the
// coverage builds too, its log kept by its repair's id (`prewarm::kept_by`).
fn warmed(
    p: &Pool,
    tree: &Path,
    (base, based): (&str, &str),
    at: Option<&str>,
    env: &Env,
) -> String {
    // a light tree has no build cache to warm
    if builder_pool::is_light(tree) {
        return String::new();
    }
    let fixup = at
        .filter(|r| r.starts_with(start::BATCH))
        .map(|r| prewarm::kept_by(p, r));
    prewarm::start(p, tree, (base, based), &prewarm::By::Handout { fixup }, env)
}

// The trees `tasks` of `feature` hold freed ([`freed`]), then the free clean trees past the cap dropped (`shed.rs`).
#[must_use]
pub fn release(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> Reply {
    let (mut r, idle) = match briefing_turn(p, tasks, feature, env) {
        Ok(_turn) => freed(p, tasks, feature, env),
        Err(no) => return no,
    };
    if r.code == 0 {
        r.stdout.push_str(&shed::shed(p, env).0);
    }
    // each still in the pool warmed while it is idle - after the drop, which a pre-warm running in the tree would stop
    for tree in idle
        .iter()
        .filter(|t| t.is_dir() && !builder_pool::is_light(t))
    {
        r.stdout.push_str(&prewarm::idle(p, tree, env));
    }
    r
}

// The release itself: what it said, and the trees freed with nothing of a builder's under them.
fn freed(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> (Reply, Vec<PathBuf>) {
    if reserved(tasks) {
        return (refused(RESERVED.to_owned()), Vec::new());
    }
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    let mut said = String::new();
    let mut idle = Vec::new();
    for t in trees.iter_mut().filter(|t| holds(t, tasks, feature)) {
        let was = t.holder();
        let held = (t.feature.clone(), t.tasks.clone());
        base::unbase(p, &t.feature, &t.tasks);
        t.feature.clear();
        t.tasks.clear();
        t.since.clone_from(&env.now);
        let gone = !t.tree.is_dir();
        let mut stood = None;
        // a tree a close-out holds is left where it stands, its HEAD detached at its commit, unparked and unwarmed
        let closing = close_out::holding(&p.common, &t.tree).map(|h| h.holder());
        let (lost, parked) = if gone {
            (Vec::new(), None)
        } else if let Some(h) = &closing {
            stood = task_branch::detached(&t.tree);
            (
                Vec::new(),
                Some(format!("left where it stands, held by {h} (500 T06)")),
            )
        } else {
            stopped_merge::put_back(&t.tree);
            stood = task_branch::detached(&t.tree);
            park::park(p, &t.tree, env)
        };
        // a task branch left at its hold's start is no hand-in, and left standing the next handout would read it as one
        task_branch::dropped((&p.common, &p.clone), &t.tree, (&held.1, &held.0), stood);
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
        if !gone && lost.is_empty() && closing.is_none() {
            idle.push(t.tree.clone());
        }
    }
    if said.is_empty() {
        let none = format!("builder-tree: {} holds no pool tree\n", tasks.join(","));
        return (reply(none, String::new(), 0), idle);
    }
    let failed = save(p, &trees);
    let code = i32::from(!failed.is_empty());
    (reply(said, failed, code), idle)
}

#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    run(args, cwd, &Env::live())
}

#[expect(
    clippy::must_use_candidate,
    reason = "its callers run many a step (a release) for its effect alone"
)]
pub fn run(args: &[String], cwd: &Path, env: &Env) -> Reply {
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
    // a hold that names no feature never reads as landed, so no handout would name it for release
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
                // read wherever it stands after the feature
                kept: args.iter().skip(3).any(|w| w == CONFLICT_KEPT),
            };
            // a repair's take of a tree a plain brief holds hands it out again, or refuses where it carries work
            let again = match rehand::stale(&p, &tasks, &feature, at, env) {
                Ok(said) => said,
                Err(refusal) => return refusal,
            };
            let mut r = take(&p, &tasks, &feature, how, at, keep, env);
            r.stderr.insert_str(0, &again);
            if r.code == 0 {
                r.stderr.push_str(&task_branch::made(
                    &p.common,
                    Path::new(r.stdout.trim()),
                    &tasks,
                    &feature,
                    at,
                ));
                // the held trees its queue entry or task line overlaps, said and never refused
                r.stderr.push_str(&crate::overlap::overlapping(
                    &p, &tasks, &feature, env.staged,
                ));
                r.stderr.push_str(&sampler(&p, env));
            }
            r
        }
        // the hand release, refused while its builder reads as at work there
        ("release", t) if !t.is_empty() => {
            occupied::release(&p, &task_list(t), &feature_key(arg(2)), env)
        }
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
        ("close-out", f) if !f.is_empty() && !arg(2).is_empty() => {
            close_out::hold(&p, &feature_key(f), arg(2), env)
        }
        ("close-out-free", f) if !f.is_empty() && !arg(2).is_empty() => {
            close_out::free(&p, &feature_key(f), arg(2), env)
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

mod back;
mod base;
mod check;
pub mod close_out;
mod cold;
pub mod count;
pub(crate) mod credentials;
mod env;
mod grow;
mod held;
mod hooks_path;
pub mod keep;
mod large;
mod launched;
mod layout;
pub mod occupied;
mod park;
pub mod pause;
mod pids;
mod pin;
mod prewarm;
mod pushed;
mod rehand;
mod rehold;
mod settled;
pub mod shed;
mod standing;
mod start;
pub mod stopped_merge;
pub mod task_branch;
mod turn;

pub use back::turned_back;
pub use base::record_crates;
use cold::{make_cold, NO_CACHE};
use standing::{adopt, drop_tree, lane_start, list};
use start::{landed_held, start_of};
pub use start::{staging_start_waiting, CLOSE_OUT_START};
// `lock` is public so the lane's runner can launch a builder into a pool tree under the registry's turn
use turn::briefing_turn;
pub use turn::{lock, Lock};

pub use env::Env;
#[cfg(test)]
use env::{apply_words, knobs, land_words, sampler_words};
use held::held;
#[cfg(test)]
use held::{differs, held_of};
#[cfg(test)]
use standing::size_word;

#[cfg(test)]
pub mod tests;
