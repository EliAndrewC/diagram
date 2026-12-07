# STATIC_RUNS_PER_TASK: a task's runs of `make static` between landings are bounded

## The decision

A task runs `make static` at most a set number of times between its landings, the next run refused with the crate-scoped checks for the crates its delta changes: the full static run was the edit loop, 30.8 of a window's tool-minutes (451 research R1), where the approved route is a crate-scoped check while iterating and `make static` once at the end (451 T14, FR-007, plan D11).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `STATIC_RUNS_A_TASK` (guard `guards/static_runs_hooks.rs`) | 2 | GUESS (451 D11) | runs of `make static` per task between landings (SC-005's count, the event log); moot under the two tiers (472 T01) |
