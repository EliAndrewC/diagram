# `task_tree`: the builders' pool of worktrees

A tree taken, kept, released and listed. A file's head comment says how it works and why; the opening of `builder_tree.rs` describes each
command of the pool. The registry on disk is the guard's `l7r_base::builder_pool`. Under `src/`:

| open | for |
|---|---|
| `builder_tree.rs` | `make builder-tree`, `builder-trees`, `builder-tree-release` and the rest |
| `dones.rs` | the commits handed in and not yet carried |
| `overlap.rs`, `tasks_of.rs`, `go.rs` | the overlap a handout says, a task's text, and the hold a handout lifts |
| `told.rs`, `world.rs` | the tests' pools: a repository described with no git started, and one on real git |

In `src/builder_tree/`, a tree handed out:

- Whether one is: `settled.rs` (already held, or the main checkout has commits to file first), `count.rs`, `pids.rs`, `pause.rs`.
- Which free tree: `launched.rs` (its last builder still lives), `rehold.rs` (freed by hand with its work in it), `pin.rs` (someone's
  uncommitted work kept first), `cold.rs` (none free, so one is made).
- Where it starts: `start.rs`, `base.rs` (`develop`'s tip), `keep.rs`, `rehand.rs` and `grow.rs` (a lane repair's), `task_branch.rs`.
- What it is given: `prewarm.rs` (its build started early), `credentials.rs`, `hooks_path.rs`, `large.rs`.

A tree given back or kept:

- `occupied.rs` refuses to free a tree its builder works in. `park.rs` says which commit it rests at, `shed.rs` drops the trees past the count.
- `back.rs`: a light tree's work turned back to the Rust builders. `stopped_merge.rs`: a fix-up's merge its builder still owes.
- `close_out.rs`: a tree held for a close-out. `pushed.rs`: a tree whose work the push landed. `held.rs`: what a tree would lose.

The rest: `standing.rs` (list, drop, adopt), `check.rs` (the correctness tier's own tree), `turn.rs` (the registry's lock), `env.rs` (what a run
reads of the world outside). `layout.rs` and `layout/` are feature 463's move to the present branches and trees and its way back.

In `src/dones/`: `build_on.rs` (a handout built on a commit not yet carried), `whole.rs` (a build half that waits), `rest.rs` (a repair's
later changes), `lost.rs` (a commit no ref keeps), `pool_log.rs` (the pool's log read), `listing.rs`.
