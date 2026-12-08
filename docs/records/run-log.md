# `run-log/` - how the gate has actually been used

Load this file when: you read or write a gate run's record, or ask what the run log holds.

Where it lives (feature 462 T595, the GM 2026-11-29: "changing the paths in the code without symlinks is probably actually best ...
we can use the existing diagram tooling state repo"): the clone's run records' store, `<git common dir>/l7r-records/run-log/`, one store
for the clone and every pool tree (`rust/guard/shared/src/records.rs`, the one path helper), carried to the PRIVATE tooling-state
repository by `scripts/state-sync.sh`. It was tracked under `dev/run-log/` until then; git history keeps those files, and
`make records-move` copied them into the store. Nothing commits a record.

One JSON file per gate run: target, scope, ELAPSED SECONDS, result, commit. Read it with
`make audit`; never edit or delete an entry to make the history look better.

A `make done` entry that RAN (not an `already-verified` reuse) also carries, since 2026-10-03 (GM: whether
streaming failures would let a session start fixing early needs these numbers, and an outlier run needs telling
from a slowdown):

- `first_failure_s`, `last_failure_s` - seconds after the gate's start; a failed test marks its own moment, a
  failed non-test phase the moment it ended. `failed_tests` - how many tests failed.
- `host` - `load` and `mem_avail_mb` (MB) as `[start, end]`; `stall_s` - seconds over the run that some task
  waited for `cpu`, for the disk (`io`, `io_full`: every task waiting) or for `memory` (the kernel's pressure
  stall totals); `cpu_temp_c` as `[start, end]`; `throttle_ms` - thermal-throttle time over the run (`core`
  summed over CPUs, `package`). A figure the host does not expose is left out.

The record is written by `rust/gate/crates/core/src/logs.rs`, these figures by the gate's `measure runstats`
(`rust/gate/crates/measure/src/measure/runstats.rs`: what each figure reads and why only one read each), pinned by
`runstats/tests.rs` beside it. The Python `scripts/_runstats.py` and `tests/tooling/test_runstats.py` they replaced (feature
449 T76) are gone.

## Why a folder per month

Each entry goes in `<YYYY-MM>/`, named from its own UTC stamp (2026-10-02). Both logs gain an entry per gate run
or escape, about a thousand files a week between them, with no end; no tracked directory may pass 5,000 files
(the file-scale check, `rust/gate/crates/checks/src/checks/file_scale.rs`, which held the log while it was tracked under
`dev/run-log/`; the Python `scripts/check-file-scale.py` before it is gone), and a shell glob over one flat folder would
reach the argument limit within a year. Every reader searches recursively, so an entry a clone wrote flat before syncing past the move still counts.

## Why a directory and not one log file

Several clones append at once, and disjoint new files never conflict where one shared file conflicts on every
concurrent push: the rule and the GM's 2026-08-24 ruling behind it are in [`perf-log.md`](perf-log.md).

## Why it exists at all

GM 2026-08-24: *"if there exists a make done that can be run in order to run the full tests, do we
still have the ability to audit that it is only being run when we have fully completed a feature?
... not just confirming that in the moment, but also being able to audit after the fact."*

Before this, only BYPASSES were recorded, so plain `make done` usage was invisible and that question
had no answer. Elapsed seconds are recorded too: a target that quietly gets slower shows up in the
history rather than in someone's memory, which is how `make quick` reached 254 s unnoticed.
