`make land` runs only in the landing lane's tree; a landing by hand elsewhere states why the lane cannot land the work

- `lane_tree_only`: `make land`, and `make land-batch`, the same command, is refused (exit 2) in any tree but the lane's, before any step
  of the landing runs. The refusal names the lane's tree and the route.
- `tree_from_registry`: the lane's tree is the one the builder pool's registry holds under the holder `lane`, the two paths compared
  canonical. No environment variable makes a tree the lane's.
- `escape_for_lane_failure`: `LAND_HERE_OK="<reason>"` lets a landing run in another tree where the lane itself cannot land the work. A
  reason under two words or eight characters (`GUARD_ESCAPE_STATES_REASON`'s floor) is refused. The landing keeps all its checks.
- `firings_recorded`: `lane_tree_only`'s refusal, the refusal of a thin reason and each use of the escape write a guard-log line,
  `land-here`. The lane's own landings write none, nor does a refusal made before the tree is judged: an empty `T=` outside a lane
  batch, an empty `NOTE=`, a mistaken `F=` or `T=`.
- `tickless_in_lane_alone`: a landing with an empty `T=` is a lane batch's, in the lane's tree alone; `LAND_HERE_OK` does not open it.

**Escape**: `LAND_HERE_OK="<why the lane cannot>" make land F=<feature> T="<tasks>" NOTE="<what was verified>"`, for `lane_tree_only`
alone. The other rules have none.

**Instead**: hand the work in, `make builder-done T=<task> F=<feature> MSG="<subject>"`; `make lane-start` starts the lane, which lands
it. Where the refusal says no lane tree is adopted, adopt it first: `make builder-tree-adopt TREE=<checkout>/.worktrees/land`.

Owners: the hold a landing by hand puts on the lane `LANE_HOLD_RELEASED`; the lane's tree in the pool `BUILDER_TREES_FROM_POOL`; what a
landing ticks `TASK_TICK_BRANCH`.
