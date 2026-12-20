# LANE_STOPPED_BY_COMMAND: the lane's runner is stopped by its own command

## The decision

The lane's runner is stopped by its own command, `make lane-stop NOW=1` with `TIER=lane` (validation's runner) or `TIER=check` (promotion's), which ends that runner's process group, writes its stop line and leaves the other running; a `kill`, `pkill` or `killall` reaching a live `l7r-gate lane --work` process is refused, since a hand kill leaves its gate running and writes no stop line.

Label `CONVENTION`: the rule follows the session's `kill` of the lane's runner on 2026-11-30 (464 T89); the row quotes no ruling of the GM's on it.

## Its guards

| rule | mechanism |
|---|---|
| a builder's worktree comes from the pool and nothing else (feature 451 T285; the GM 2026-11-26: "whatever tooling we use to create worktrees automatically enforces and performs the correct behavior", after the session made each builder a fresh worktree by hand and deleted it and its build cache at the landing - a cold first closing-checks run of 14-30 minutes against about one): `git worktree add` of a tree under `/diagram/.worktrees/` (or the parked session clone's directory, while it stands: 463 T013) is refused, naming `make builder-tree T=<task>`; `git worktree remove` or `move` of a pool tree (one the registry `/diagram/.git/builder-pool.json` names) and an `rm` of a pool tree, its build cache or a directory holding either are refused, naming `make builder-tree-release` and `make builder-tree-drop TREE= REASON=`; the landing's, the tooling landing's and the review's trees are made inside their scripts, which no hook reads; a scratch worktree outside those directories, another tree's removal and a mention pass; escape `BUILDER_TREE_OK` with a reason. And (464 T89, after the session's `kill 1387051` of the lane's runner at 01:27Z on 2026-11-30 left its `make land` gate running in the lane's tree) a `kill`, `pkill` or `killall` reaching a live `l7r-gate lane --work` process - the lane's runner or the correctness tier's, read from `/proc` - is refused naming `make lane-stop NOW=1` with the runner's `TIER=`; `kill -0`, another pid and a mention pass; escape `LANE_KILL_OK` with a reason | [`rust/guard/run_state/src/guards/builder_pool_hooks.rs`](../../../rust/guard/run_state/src/guards/builder_pool_hooks.rs) - asks git whether each named path is dirty in the tree the command names; `tests/hooks/test-builder-pool-hooks.sh` (28 cases), the kill rule `builder_pool_hooks/runner.rs` |
