Engine code lands only when the gated route's conditions pass

- `route_by_delta`: a push to `main` whose own commits change engine code takes the GATED route, any other the DIRECT one, a plain
  locked push. The delta chooses, never the session. What was merged in from `main` is not counted.
- `engine_listed`: engine code is what one list names, `ENGINE_DIRS` in `rust/gate/crates/tree/src/delta.rs`. Any edit of such a file
  counts, a comment's too.
- `undecided_refused`: a push whose route cannot be told is refused, never taken as DIRECT.
- `conflict_refused_first`: a gated push whose merge with `main` conflicts is refused before any condition is asked. Merge `main` in the
  tree, resolve, commit.
- `feature_complete`: a gated push names its feature, and that feature is complete: its directory holds a `tasks.md`, its spec is
  reviewed FAITHFUL, and no task of it holds the landing. The standalone tasks have no spec: each one the push ticks has its plan section
  reviewed instead. Write the `tasks.md`, have the spec or the section reviewed, or finish and
  tick the task being worked, then push again.
- `green_since_edit`: the last check recorded is a green one, of exactly the code as it stands. After a failed gate or an edit, run a
  green check again.
- `merged_engine_green`: a green local `make done` ran on exactly the engine content the merge would land. Where `main` moved it, merge
  `main` and run `make done` again.
- `all_conditions_shown`: the three conditions are each evaluated and printed even after one fails, and the first failure is the verdict.

A refusal pushes nothing and leaves the work in the tree. `make ci-status` shows the route and each condition.

**Escape**: `EXPEDITE_OK="<reason>"` on the push excuses `green_since_edit` and `merged_engine_green` alone, for a fix of the
gate itself that would wait behind it (`docs/process/EXPEDITE_BYPASSES_FULL_GATE/`). The other rules have none.
