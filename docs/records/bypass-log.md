# `bypass-log/` - every attempt to run the expensive path, and what came of it

Load this file when: you read or write an escape's record, or ask what the bypass log holds.

Where it lives (feature 462 T595, the GM 2026-11-29: `specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-29 (early): the committed run records move to the tooling-state repository now, by changing the paths in the code"): the clone's run records' store, `<git common dir>/l7r-records/bypass-log/`, one store
for the clone and every pool tree (`rust/guard/shared/src/records.rs`, the one path helper), carried to the PRIVATE tooling-state
repository by `scripts/state-sync.sh`. It was tracked under `dev/bypass-log/` until then; git history keeps those files, and
`make records-move` copied them into the store. Nothing commits a record.

One JSON file per attempt: target, outcome (permitted / cancelled / refused), the written
reason, and the commit. Read it with `make audit`; never edit or delete an entry to make the history look better.

A directory and not one file, for the reason (and the GM's 2026-08-24 ruling) in
[`perf-log.md`](perf-log.md); each entry goes in `<YYYY-MM>/`, for the reason in
[`run-log.md`](run-log.md). The question both logs answer, and the GM's words asking it, are there too.

## What the outcomes are for

`permitted` / `cancelled` / `refused`. Without `outcome` a session that read the warning and backed
out is indistinguishable from one that never tried, and the log cannot answer the question it exists
for. **A rising count of `cancelled` is the early signal that the cheap path has stopped being
sufficient** - at which point the answer is to make the fast path better, not to keep refusing.

An audit trail records a decision; it does not make one: the 2026-08-24 audit found 3 of 5 pre-guard bypasses
unjustified, all recorded and none stopped, because the override could be supplied on the command line and skipped the
prompt. Don't let an override skip the prompt.
