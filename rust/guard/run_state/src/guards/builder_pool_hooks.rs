// PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
// PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
//
// `builder-pool-hooks` (feature 451 T285; the GM, 2026-11-26: "we should make it so that whatever tooling we use to create
// worktrees automatically enforces and performs the correct behavior without the opportunity for this kind of mistake in the
// future"): A BUILDER'S WORKTREE COMES FROM THE POOL AND NOTHING ELSE. On 2026-11-26 the coordinating session made each builder a
// fresh worktree by hand (`git -C <clone> worktree add --detach /diagram/.clones/<clone>-<tag> HEAD`) and removed it and its build
// cache after the landing, against the reused-worktrees rule it had recorded that morning, so every builder's first closing checks
// compiled everything: 14-30 minutes against about one (`docs/process/process-decisions.md`, "Two code builders at once").
//
// Refused, each naming the pool's command (`make builder-tree`, `rust/gate/crates/task_tree/src/builder_tree.rs`):
// - `git worktree add` of a tree under the clones directory (`<mirror>/.clones/`). The trees the tooling makes there - the
//   lane's (`<clone>-land`, once the retired `scripts/land-alone.sh`'s), the tooling landing's (`scripts/land-tooling.sh`), the review's
//   (`scripts/gates/review-tree.sh`) and the pool's own - are made inside those programs, which no hook reads: they are exempt by
//   where the call is made, not by a name a hand command could take. In the develop branch layout (463 T013, the layout
//   resolver's `Shape::Layout`) the main checkout's `.worktrees/` is refused alike, and the refusal names it first (490 T83); a
//   scratch worktree outside both passes.
// - `git worktree remove` or `move` of a pool tree, named by its path or by its last whole components, which git takes first
//   wherever it runs (490 T89: `git worktree remove b1`) (a move chills its cache as a removal does: measured 2026-11-26, 0.11 s to
//   66.5 s), and an `rm` or a plain `mv` (490 T82) that takes away a pool tree, its build cache, a directory holding either, or
//   what the cache holds: a directory in it, or a glob of every file of one (`chill.rs`).
//
// A pool tree is one a clone's registry names (`l7r_base::builder_pool`, `<clone>/.git/builder-pool.json`), never a name's shape -
// the lane's tree (held by `lane`, 461 T13) among them, though the builders' reading of the pool leaves it out (461 T45).
// The command is read by the shared walk (`l7r_tree_walk::tree::walk`: each write with where it lands, its variables and `cd`s followed),
// so a mention - a `grep`, an `echo`, a commit message - is no invocation. `BUILDER_TREE_OK` with a reason of two words or more is
// the escape, checked first.
//
// And (464 T89, `runner.rs`) a `kill`, `pkill` or `killall` of a live lane runner, refused naming `make lane-stop NOW=1`, its own
// escape `LANE_KILL_OK`.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::layout::{self, Layout, Shape};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::shape::shlex;
use l7r_base::spelled;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_tree_walk::tree::walk;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-pool-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

const ADD: &str = "BLOCKED (builder-pool): don't make a worktree by hand under the main checkout's .worktrees/ or the clones directory. A cold tree's first closing checks take 14-30 minutes, not about 1.

Run: make builder-tree T=<task> [F=<feature>] (prints the path).
A scratch worktree for a measurement goes outside both, under /tmp. Otherwise append `# BUILDER_TREE_OK: <reason, two words or more>`.";

const REMOVE: &str = "BLOCKED (builder-pool): don't remove or move a pool tree or its build cache by hand; they keep the next builder's first closing checks warm (cold: 14-30 min, not about 1).

To free a tree: make builder-tree-release T=<task> (keeps the cache; make land does it for a landed task).
To remove one for real: make builder-tree-drop TREE=<path> REASON=\"<two words or more>\".
Otherwise append `# BUILDER_TREE_OK: <reason, two words or more>`.";

// What a write's command does to a tree: `add`, `remove` (`git worktree remove` or `move`), `rm` or `mv`; None for any other.
fn verb(head: &str) -> Option<&'static str> {
    let toks = shlex(head).unwrap_or_else(|| head.split_whitespace().map(str::to_owned).collect());
    // the command word past its wrappers, by its name however spelled (451 T295: `command git worktree add` was read as `command`)
    let toks = &toks[spelled::command_at(&toks)..];
    match toks.first().map(|t| spelled::name_of(t)) {
        Some("rm") => Some("rm"),
        Some("mv") => Some("mv"),
        Some("git") => {
            let at = toks.iter().position(|t| t == "worktree")?;
            match toks.get(at + 1).map(String::as_str) {
                Some("add") => Some("add"),
                Some("remove" | "move") => Some("remove"),
                _ => None,
            }
        }
        _ => None,
    }
}

// The worktree a `git worktree remove` or `move` head names: its first operand as written, past its flags (neither takes a
// valued option); None for any other head, or none given.
fn worktree_named(head: &str) -> Option<String> {
    let toks = shlex(head)?;
    let at = toks.iter().position(|t| t == "worktree")?;
    let mut flags = true;
    toks.get(at + 2..)?
        .iter()
        .find(|t| {
            if flags && *t == "--" {
                flags = false;
                return false;
            }
            !(flags && t.starts_with('-'))
        })
        .cloned()
}

// Whether git takes `tree` for `name` by its last whole components before it reads `name` as a path (490 T89; git's
// `find_worktree_by_suffix`: `name` the path's end, standing at its start or just past a `/`). Git takes none where two
// worktrees end so; the guard reads the registry alone and refuses all the same.
fn ends_in(tree: &Path, name: &str) -> bool {
    !name.is_empty()
        && tree
            .to_string_lossy()
            .strip_suffix(name)
            .is_some_and(|head| head.is_empty() || head.ends_with('/'))
}

// The refusal `cmd` earns, run from `dir` with the mirror at `main`: the first of its writes that makes a worktree under the
// clones directory, or removes or moves away a pool tree, its build cache under `cache` or what that holds.
pub(crate) fn refusal(
    cmd: &str,
    dir: &str,
    main: &Path,
    home: &str,
    cache: &Path,
) -> Option<&'static str> {
    let clones = main.join(layout::CLONES);
    // where the tooling makes trees (463 T013, FR-008): the clones directory, and in the develop branch layout - the layout
    // resolver's word, the main checkout's registry naming the coordinator's tree - the main checkout's `.worktrees/` as well
    let trees = Layout::of(main)
        .filter(|l| l.shape() == Shape::Layout)
        .map(|l| l.main_checkout().join(layout::WORKTREES));
    let by_hand = |path: &Path| {
        [Some(&clones), trees.as_ref()]
            .into_iter()
            .flatten()
            .any(|d| path.starts_with(d) && path != d)
    };
    // the registry whole: the lane's tree and its cache are kept as a builder's are (461 T45); the main checkout's registry, the
    // new layout's one, read first (463 T004)
    let pool = builder_pool::pools_all(&clones);
    walk(cmd, Some(dir), &main.to_string_lossy(), home)
        .targets
        .iter()
        .find_map(|t| {
            let path = PathBuf::from(t.path.as_deref()?);
            match verb(&t.head)? {
                "add" => by_hand(&path).then_some(ADD),
                "remove" => {
                    let named = worktree_named(&t.head);
                    pool.iter()
                        .any(|p| {
                            p.tree == path || named.as_deref().is_some_and(|n| ends_in(&p.tree, n))
                        })
                        .then_some(REMOVE)
                }
                // what is moved INTO a directory takes nothing from it
                "mv" if t.into => None,
                _ => pool
                    .iter()
                    .any(|p| chill::chills(&path, &p.tree, &builder_pool::cache(cache, &p.tree)))
                    .then_some(REMOVE),
            }
        })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let home = l7r_base::env::var("HOME");
    let cache = l7r_base::env::opt("L7R_BUILDER_CACHE").map_or_else(
        || Path::new(&home).join(".cache/l7r-cargo-target"),
        PathBuf::from,
    );
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    // 464 T89: a kill of the lane's runner, with its own escape (`runner.rs`)
    if let Some(answers) = runner::decide(cmd, event, session) {
        if !answers.is_empty() {
            return answers;
        }
    }
    if !["worktree", "rm", "mv"].iter().any(|w| cmd.contains(w)) {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    match escape_or_refuse(cmd, "BUILDER_TREE_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "builder-pool",
                "escaped",
                &why,
                "builder-tree-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "builder-pool",
                "blocked",
                &shown,
                "BUILDER_TREE_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    let dir = if session.cwd.is_empty() {
        "/"
    } else {
        &session.cwd
    };
    let Some(text) = refusal(cmd, dir, session.main(), &home, &cache) else {
        return Vec::new();
    };
    let rule = if text == ADD {
        "hand-made-worktree"
    } else {
        "pool-tree-removed"
    };
    log::fire(
        "builder-pool",
        "blocked",
        &shown,
        rule,
        &event.input,
        session,
    );
    vec![Answer::Refuse(text.to_owned())]
}

// `pub(crate)`: `finished_run_hooks` reads a lane runner by its `is_runner` (477 T461)
pub(crate) mod runner;

mod chill;

#[cfg(test)]
mod tests;
// GUARD_EDIT_OK: feature 451 T285 - adding a guard, the builder pool's
// GUARD_EDIT_OK: feature 461 T45 - the guard reads the registry whole, so the lane's tree and its warm cache are kept
// GUARD_EDIT_OK: feature 464 T89 - adding an operation, a kill of the lane's runner refused naming make lane-stop NOW=1
// GUARD_EDIT_OK: feature 463 T013 - the trees' directory read from the layout resolver, the develop branch layout's `.worktrees/` too
// GUARD_EDIT_OK: feature 490 T82 - a plain mv of a pool tree or its cache, and an rm of what the cache holds, refused too
// GUARD_EDIT_OK: feature 490 T89 - a git worktree remove or move naming a pool tree by its last path components refused too
