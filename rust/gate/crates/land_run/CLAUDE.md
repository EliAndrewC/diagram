# `land_run`: the landing on main, `make land`

<!-- PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow -->
It runs in the lane's tree alone, lands commits already handed in, and ticks nothing. A file's head comment says how it works and why. A
changed landing extends the flow test's cases in `lane_flow/src/flow/tests/`. Under `src/`:

| open | for |
|---|---|
| `lib.rs` | the landing whole, and its command line |
| `route.rs` | the refusal outside the lane's tree, and `LAND_HERE_OK=` |
| `groups.rs` | several features in one landing |
| `carry_done.rs` | the tasks' commits carried in first |
| `ticked.rs`, `snapshot_box.rs` | a task already ticked, or whose box only the batch's snapshot holds |
| `cheap.rs` | the first pass, every refusal that takes seconds; a hand-in may ask it too, and the lane asks its rows and gates again after an ejection |
| `named.rs`, `writers.rs`, `ready.rs`, `parity.rs` | refusals of the first pass: a named file missing, another writer's changes, another task's hold, the push's own holds |
| `long_runs.rs`, `memory.rs` | the gate and the cohort, and how many workers the cohort gets |
| `claims_wait.rs` | the wait for the claims round |
| `ticks.rs` | the push, whatever its name says |
| `rows_filed.rs`, `carry_filed.rs`, `pool_filed.rs` | records the landing made, filed onto `staging` and never committed on main |
| `phase.rs` | the timing lines of a landing and of a hand-in |
| `stop.rs` | `make land-stop` |
| `inproc.rs` | the ledger, hold and claims questions, behind a trait that tests replace |
| `testkit.rs` | the tests' repository with its stub tools; `testkit/held.rs` the same in memory, no process started (491 T60) |
| `take_tip.rs` | tests alone, of `scripts/take-tip.sh`, in its `e2e.rs` |
