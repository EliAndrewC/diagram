# `perf-log/` - how long the generator took, over time

Load this file when: you read the performance records, or ask why the logs are directories of one file a record.

Where it lives (feature 462 T595, the GM 2026-11-29: `specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-29 (early): the committed run records move to the tooling-state repository now, by changing the paths in the code"): the run records' store, `<git common dir>/l7r-records/perf-log/`
(`/diagram/.git/l7r-records/perf-log/`), one store every worktree shares (`rust/guard/shared/src/records.rs`, the one path
helper), carried to the PRIVATE tooling-state repository by `scripts/state-sync.sh`. It was tracked under `dev/perf-log/` until then; git history keeps those files, and
`make records-move` (deleted by 503 T60) copied them into the store. Nothing commits a record.

One JSON file per snapshot. **Never edit these; never delete one to make a trend look better.**

HISTORY: nothing writes or reads a snapshot now. The commands that did - `make perf LABEL=<NNN>-start` (and `-end` before
shipping), `make perf-report` (the trend, newest against the one before) and `make perf-report AGAINST=<NNN>-start` - timed the
Python engine and were deleted with it (feature 444 T39, ea5638968e; their names removed by 449 T223). The newest JSON snapshot
kept is `20261031T173305Z-444-start-diagram-backlog.json`. What replaced them measures counted work, not time (feature 443,
constitution VI as restated by v2.37.0):

    make work-budget                    # each hamlet stage's counted operations at 10/20/40/80 households against its budget
    make work-budget WRITE=1            # the same, replacing the standing record docs/generated/work-budget.md (runs under .tooling/logs/work-budget/)
    make budget-sheets PHASE= COUNTS=   # a Mode A stage's counted operations against its per-sheet budget
    make work-budget-review ROUTE=      # the push's ratchet: every accepted stage held to its accepted figure and twice its budget

## Why a directory and not one log file

<!-- PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.one_file_an_entry -->

The rule for every log of the store, stated in the header of `rust/guard/shared/records/src/records.rs`; what follows is how it came.
Several sessions' trees change this engine at the same time, and an append-only shared log conflicts on every
concurrent push - two sessions add lines at the same offset, the merge is textual, the content is not, and resolving
it by hand is exactly the kind of chore that ends with someone deleting rows. A file per entry never conflicts,
because git merges disjoint new files without being asked.

The rule had to be learned twice. It was written here (as a README) and then broken on 2026-08-24 by a session that
had read it the same day, which created a single-file `run-log.jsonl`. The GM caught it, asking whether the single file was a choice or his instructions had been dropped (`specs/503-top-level-tidy/rulings-2026-08-24.md`, "A run record is a directory of files, never one file (2026-08-24)"). Neither - the
pattern was in the repo and went unapplied. Hence a `CLAUDE.md` and not a README: a README is never loaded into a
session's context, and anything a session must KNOW belongs in a `CLAUDE.md` or a doc one points at.

The filename carries `<utc>-<label>-<clone>`, so the trend reconstructs WHO changed WHAT and WHEN
without opening anything: a run of slow snapshots all from one clone is a feature that regressed,
while a step across every clone at once is the machine or a dependency. That rule is history: every
snapshot kept was written before 463's cutover (2026-12-02), each naming the session clone that ran it, and nothing writes a
snapshot now (the Python engine's `make perf` went with it, 444 T39), so a name for a worktree in its place is unwritten
([`docs/process/worktrees.md`](../process/worktrees.md), "History: the session clone").

## What a snapshot measured

The REFERENCE HAMLET - Inashiro's spec, held fixed - rolled across a fixed set of seeds, timed per
stage. Seeds rather than maps, because one map proves nothing about performance: a seed can be
pathologically good as easily as bad. The seed set deliberately included the slowest seeds known
when it was chosen, so a comfortable average could not hide a stalled outlier. The work budget keeps
the rule: `make work-budget` counts the same reference spec over seeds 4, 25, 39 and 47 (`docs/generated/work-budget.md`'s header).

It did NOT replace `GEN_TIME_BUDGETS` in `tests/test_villages.py`, the Python sweep's per-gen CEILING
that fired when one pool map went pathological (gone with the Python engine too). A snapshot was a
TREND, and it answered the other question: is the generator getting slower, and since when.

## The bookends (history)

Constitution VI required a diagram spec-kit feature to record `<NNN>-start` before it changed
anything and `<NNN>-end` before it shipped, and to diagnose any seed more than 5% slower (the 5% the
project's own threshold for a whole-process speedup mattering, applied in the other direction); 375
amendment 5 made the comparison a flag and 427 T03 its timings information only. Since v2.37.0 (449 T228) VI's
bookends are counted work instead - `make work-budget` (a Mode A stage: `make budget-sheets`) before
the first edit and again before the push, the plan template's performance table - and its snapshot
rules are kept in the constitution, labeled RETIRED, as the record of what the GM ruled and why.
