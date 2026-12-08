# COMPILER_RUNS_SUPERVISED: the Rust checks' runs are supervised: their leaks, locks and loads bounded

## The decision

The Rust crates' checks (`l7r-gate rust`) wait a bounded time for a build directory's lock, read a run's pipes to their end and name the processes it left, keep a bounded record of slow runs, and bound a run under load, so a leaked or stuck run is reported and never hangs or falsely reds the batch gate (451 T316, T340, T363, T473, T535, T104, T304).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `DRAIN`, `AGAIN` (gate `rustc/src/rustc/drain.rs`) | 250 ms, 50 ms | GUESS (451 T340, T535) | a leaked pipe's cost on a loaded machine |
| `GRACE` (gate `rustc/src/rustc/left.rs`) | 1 s | GUESS (451 T363) | false leak reports on a loaded machine (load 37, 2026-11-27) |
| `LOCK_S` (gate `rustc/src/rustc/stale.rs`) | 120 s | GUESS (451 T316) | the longest single crate's build (82.7 s) |
| `MAX_MINUTES_CAP` (gate `rustc/src/rustc/under_load.rs`) | 60 min | GUESS (451 T104, T304) | the hand loads' lengths |
| `KEEP` (gate `rustc/src/rustc/alive.rs`) | 50 records | GUESS (451 T473) | slow test runs recorded a week (`docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time/results.md`) |
