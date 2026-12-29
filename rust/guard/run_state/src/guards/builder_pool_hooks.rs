// PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
// PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
//
// `builder-pool-hooks`: a builder's worktree comes from the pool and nothing else. A worktree made by hand has no build cache, and
// its first closing checks take 14 to 30 minutes where a pool tree's take about one; a pool tree removed by hand costs the next
// builder the same.
//
// Refused, each refusal naming the pool's own command for it (`rust/gate/crates/task_tree/src/builder_tree.rs`):
// - `git worktree add` of a tree under the clones directory (`.clones/`) or, in the develop branch layout (the layout resolver's
//   `Shape::Layout`), under the main checkout's `.worktrees/`. The trees the tooling makes there are made inside its programs,
//   which no hook reads, so they are exempt by where the call is made and not by a name that a hand command could take. A scratch
//   worktree outside both passes.
// - `git worktree remove` or `move` of a pool tree, named by its path or by its path's last whole components, which git tries first
//   wherever it runs. A move chills the build cache as a removal does, since cargo's records hold the tree's absolute path.
// - An `rm` or `mv` that takes away a pool tree, its build cache, a directory holding either, or what the cache holds: a directory
//   in it, or a glob of every file of one (`chill.rs`).
//
// A pool tree is one that a registry names (`karo_text::builder_pool`), never one whose name has the shape. The lane's own tree is
// among them, though a reading of the pool for builders leaves it out.
//
// The command is read by the shared walk (`karo_tree_walk::tree::walk`), which gives each write with where it lands, its variables
// and `cd`s followed, so a mention in a `grep`, an `echo` or a commit message is no invocation. `BUILDER_TREE_OK` with a reason of
// two words or more is the escape, checked before these rules.
//
// A `kill`, `pkill` or `killall` that reaches a live lane runner is refused here too, with an escape of its own (`runner.rs`).
// Asked before it, a `kill` or `pkill` that can reach process 1 or every process, with no escape (`whole.rs`).

use std::path::{Path, PathBuf};

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_lane_facts::builds_outside::real;
use karo_os::log;
use karo_os::session::Session;
use karo_text::builder_pool;
use karo_text::layout::{self, Layout, Shape};
use karo_text::shape::shlex;
use karo_text::spelled;
use karo_tree_walk::tree::walk;

pub const GUARD: Guard = Guard {
    name: "builder-pool-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

const ADD: &str = "BLOCKED (builder-pool): don't make a worktree by hand under the main checkout's .worktrees/ or the clones directory. A hand-made tree is cold: its first closing checks compile everything.

Run: make builder-tree T=<task> [F=<feature>] (prints the path).
A scratch worktree for a measurement goes outside both, under /tmp. Otherwise append `# BUILDER_TREE_OK: <reason: 2+ words, 8+ characters>`.";

const REMOVE: &str = "BLOCKED (builder-pool): don't remove or move a pool tree or its build cache by hand; they keep the next builder's first closing checks warm.

To free a tree: make builder-tree-release T=<task> (keeps the cache; make land does it for a landed task).
To remove one for real: make builder-tree-drop TREE=<path> REASON=\"<2+ words, 8+ characters>\".
Otherwise append `# BUILDER_TREE_OK: <reason: 2+ words, 8+ characters>`.";

// What a write's command does to a tree: `add`, `remove` (`git worktree remove` or `move`), `rm` or `mv`; None for any other.
fn verb(head: &str) -> Option<&'static str> {
    let toks = shlex(head).unwrap_or_else(|| head.split_whitespace().map(str::to_owned).collect());
    // the command word past its wrappers, by its name however it is spelled: `command git worktree add` is git's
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

// The worktree that a head [`verb`] reads as `remove` names: its first operand as written, past its flags (neither `remove` nor
// `move` takes a valued option); None where none is given.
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

// Whether git takes `tree` for `name` by its last whole components, as it does before it reads `name` as a path (git's
// `find_worktree_by_suffix`: `name` is the path's end, standing at its start or just past a `/`). Git takes none where two
// worktrees end so; the guard reads the registry alone and refuses all the same.
fn ends_in(tree: &Path, name: &str) -> bool {
    !name.is_empty()
        && tree
            .to_string_lossy()
            .strip_suffix(name)
            .is_some_and(|head| head.is_empty() || head.ends_with('/'))
}

// The refusal `cmd` earns, run from `dir` with the main checkout at `main`: the first of its writes that makes a worktree where the
// tooling makes them, or that removes or moves away a pool tree, its build cache under `cache` or what that holds.
pub(crate) fn refusal(
    cmd: &str,
    dir: &str,
    main: &Path,
    home: &str,
    cache: &Path,
) -> Option<&'static str> {
    let clones = main.join(layout::CLONES);
    // where the tooling makes trees: the clones directory, and in the develop branch layout the main checkout's `.worktrees/` as
    // well
    let trees = Layout::of(main)
        .filter(|l| l.shape() == Shape::Layout)
        .map(|l| l.main_checkout().join(layout::WORKTREES));
    let by_hand = |path: &Path| {
        [Some(&clones), trees.as_ref()]
            .into_iter()
            .flatten()
            .any(|d| path.starts_with(d) && path != d)
    };
    // the registry whole, since the lane's tree and its cache are kept as a builder's are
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
                    .any(|p| {
                        let cache = builder_pool::cache(cache, &p.tree);
                        // the folder on the external drive that a linked cache leads to, too
                        [real(&cache), cache]
                            .iter()
                            .any(|c| chill::chills(&path, &p.tree, c))
                    })
                    .then_some(REMOVE),
            }
        })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let home = karo_text::env::var("HOME");
    let cache = karo_text::env::opt("KARO_BUILDER_CACHE").map_or_else(
        || Path::new(&home).join(".cache/l7r-cargo-target"),
        PathBuf::from,
    );
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    // a kill that can reach the whole container, first, since it takes no escape
    if let Some(refused) = whole::decide(cmd, event, session) {
        return vec![refused];
    }
    // a kill of the lane's runner, which has its own escape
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

// `pub(crate)` because `finished_run_hooks` knows a lane runner by its `is_runner`
pub(crate) mod runner;

mod chill;
mod whole;

#[cfg(test)]
mod tests;
