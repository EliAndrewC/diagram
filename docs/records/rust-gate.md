# `rust-gate/` - the Rust stage gate's records

Load this file when: a feature's record cites a Rust stage gate record (`rust-gate/<UTC>.json`), or you ask what the cohort's Rust
stage refusal reads.

Where it lives (feature 484 T12, as 462 T595 moved the other run records): the run records' store,
`<git common dir>/l7r-records/rust-gate/` (`/diagram/.git/l7r-records/rust-gate/`), one store every worktree shares
(`rust/guard/shared/src/records.rs`, `RUST_GATE`), carried to the PRIVATE tooling-state repository by `scripts/state-sync.sh`. It
was tracked in the tree until then; git history keeps those files, and `make records-move` copied them into the store. A record a
feature cites by its old path is the file of the same name here.

One JSON file per run of `make rust-gate` (2026-10-31 to 11-06): the engine key, the seeds and their verdicts, the count failing;
`failing.json` the gate's failing list.

HISTORY: nothing writes a record now. `make rust-gate` left with the Python driver (feature 444 T39); the cohort's `rust_refusal`
(`rust/gate/crates/cohort/src/cohort.rs`) still reads the newest record on the engine being landed and says so where there is none.
