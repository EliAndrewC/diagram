A builder's worktree comes from the standing pool alone, so its cache is warm, and stays held while work goes on in it

**Refused** by `rust/guard/run_state/src/guards/builder_pool_hooks.rs` in a Bash command, each refusal naming the pool's command:

- `made_by_pool`: a `git worktree add` of a path under the main checkout's `.worktrees/` (or the directory
  trees stood in before it). Instead: `make builder-tree T=<task> [F=<feature>]`, which hands out a free pool tree and makes
  one more only where none is free; a worktree already made joins by `make builder-tree-adopt TREE=<path>`.
- `removed_by_pool`: a `git worktree remove` or `move` of a pool tree, and an `rm` or `mv` that takes away a pool tree, its
  build cache (`~/.cache/l7r-cargo-target/<tree's name>`), a directory holding either, a directory inside the cache, or by a
  glob every file of one. A pool tree is one the registry
  (`<git common dir>/builder-pool.json`) names, the reserved ones included. Instead: `make builder-tree-release T=<task>` to
  free it, tree and cache kept; `make builder-tree-drop TREE=<path or b<N>> REASON="<why>"`, the one removal
  but for `shed_past_count` and the layout migration's rollback, `make layout-restore STEP=trees` (why.md).

**Done by the pool**, refusing nothing and so with no escape:

- `shed_past_count`: as a tree comes free, and before a runner stops at the disk floor, each free, clean, unused tree past the
  pool's cap - the builder count plus the knob `tree-spare` - is dropped with its cache, but for a light tree and one a close-out
  holds. To keep more trees warm, raise either: `make builders-set N=<count>`, `make tiers SET=tree-spare=<n> REASON="<why>"`.

- `built_times_kept`: across a hand-in, a park and the next handout, a source that holds again what it held at the hand-in has its time
  of then back, so cargo does not compile it again. Anything built in the tree meanwhile, or being built, leaves every new time.
- `comments_compile_nothing`: as a run of the crates' checks begins, a Rust file changed in plain comments or spacing alone has its time of
  the last run back, so nothing is compiled for it; a red run names such files, whose line numbers may be off. A doc comment still compiles,
  as does any file for the coverage run and the lint. To compile them: `make rust-test CRATE=<dir> FRESH=1 REASON="<why>"`.
- `same_bytes_keep_time`: in every tree the pool gives no builder - promotion's, validation's, a session's - a file that holds again the very
  bytes the last run of the checks found has its time of then back, so a checkout away and back compiles nothing. A changed comment compiles
  there; anything built since, or a run with `FRESH=1`, leaves every new time.
- `put_back_file_compiled`: in every tree, as a run of the crates' checks begins, a source that is not as the last run knew it and stands at
  a time older than its writing (`tar`, `cp -p`, `mv`) is given a new time, so cargo compiles it. A launcher of the tools does the same
  before it runs a build, but for a file the gate gave its old time, which the tree's `given-times` list names; and for every source under a
  directory moved in since its last look.

- `task_left_out`: in a builder's tree, a target about the tree's own task (`OWN_TASK_GOALS` in the `Makefile`: `decide`, `plan-section`,
  `builder-done` and more) run with no `T=` or no `F=` takes them from the registry, every task of the hold, and says which it took. A
  `T=` or `F=` given is never replaced; a `T=` of another task is read in the tree's feature, unless `SPECIFY_FEATURE` names another. Where the registry settles nothing, the target refuses as it does anywhere else.

- `made_beside_busy`: a take that finds each free tree's launched builder still alive makes one more tree, up to the pool's cap; at the cap it
  is refused and the runner's next pass asks again. A repair's take is held to that cap here too.

**Freeing a tree and holding it**, by the pool's commands:

- `working_tree_not_released`: `make builder-tree-release` is refused while a process stands in the tree or a running agent's brief of
  the asking session names it. Instead: wait for the builder's report. Escape, where the builder is gone though it reads as at work:
  `RELEASE_OK="<why>"`, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks.
- `freed_work_held_again`: a tree freed by hand with changes or a process still in it goes back, as it stands, to the tasks that held
  it when they ask for a tree, past the builder count. Their kept commits not yet carried are applied where the
  tree is clean at its base, and otherwise logged and named for the builder to apply. No escape.
- `ended_builders_tree_freed`: the watchdog frees, waking nobody, a held tree whose builder ended or whose repair is closed, where it has
  no live builder and carries no work. No escape.
- `close_out_holds_tree`: a close-out holds the pool tree it runs in from its take to its record. No handout takes the tree; a
  release leaves it where it stands; a second close-out is refused it. Instead: run the second in another tree, or wait for the first's
  record. No escape; the hold of one that died is dropped by `make procedure-free F= T=`.

**Passes**: a worktree made anywhere else, the removal of a tree no registry names, an `rm` or `mv` of single files of a cache
or of anything inside a pool tree, a file moved into either, a mention, and a git call made inside a
script or a make target.

**Escape**, both of the guard's refusals: the command ending `# BUILDER_TREE_OK: <reason>`, two words and eight characters or more, logged.

The same guard's refusal of a kill of the lane's runner is `LANE_STOPPED_BY_COMMAND`'s.
