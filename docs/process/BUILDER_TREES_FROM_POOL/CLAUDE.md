A builder's worktree comes from the standing pool and nothing else, so its build cache is warm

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

**Passes**: a worktree made anywhere else, the removal of a tree no registry names, an `rm` or `mv` of single files of a cache
or of anything inside a pool tree, a file moved into either, a mention, and a git call made inside a
script or a make target.

**Escape**, both refusals: the command ending `# BUILDER_TREE_OK: <reason>`, two words and eight characters or more, logged.

The same guard's refusal of a kill of the lane's runner is `LANE_STOPPED_BY_COMMAND`'s.
