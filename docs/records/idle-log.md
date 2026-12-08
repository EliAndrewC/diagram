# `idle-log/` - what the idle runs found

Load this file when: you read an idle run's verdict, or ask where the idle runs' records are kept.

Where it lives (feature 484 T12, as 462 T595 moved the other run records): the run records' store,
`<git common dir>/l7r-records/idle-log/` (`/diagram/.git/l7r-records/idle-log/`), one store every worktree shares
(`rust/guard/shared/src/records.rs`, the one path helper), carried to the PRIVATE tooling-state repository by
`scripts/state-sync.sh`. It was tracked in the tree until then; git history keeps those files, and `make records-move` copied them
into the store. Nothing commits a record.

One JSON file per idle run (feature 136): when, session, commit, target, rc, wall seconds, suspends
detected during the wait, deferrals (the lock or a running make), the failing checks, the log path.
Written by `l7r-guard --idle-tests timer` (`rust/guard/src/guards/idle_tests_hooks.rs`) after an idle session's staggered wait; the next
prompt's hook prints the newest record once, and the session ACTS on a red - a red here is a
regression found on the night it was made, which is the whole point.

A directory and not one file, for the reason [`perf-log.md`](perf-log.md) records: several sessions append at once and disjoint
new files never conflict. Never edit or delete an entry; a record is the measurement, not a report to tidy.
