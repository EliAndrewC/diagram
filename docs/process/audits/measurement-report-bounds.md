---
kind: adopted
title: the measurement tools' report bounds
for: the sampler, the census, the run records and the cohort reports stay bounded in size and time, and read only what they claim to
measured: unmeasured
first-audit: each bound read against the largest value its tool met in thirty days (sample lines, census lengths, run records' failed counts)
measurement: none measured for its own value: ARGS_CAP 240 bytes (GUESS, 461 T209), MAX_S 4 h (GUESS, 461 T162 asked 45 min), FAILED_NAMES_KEPT 20, TOO_NEW_DAYS 7 (FR-001's definition), LINE_MIN 40, ACTIVE_HOURS 12 (375 D22), FRESH_BASE 10,000 (the first fresh seed, cohort/seeds.rs and fresh_tally.rs), ABSOLUTE_MIN 5 (run_plausible.rs), MUTEX_S 10 s and SAY_EVERY 30 s (the run lock, GUESS), KEPT (core/record/units.rs's 20,000 texts and scratch_sweep's 16 crate variants; the name also covers string constants), KEPT_COVER 4 (scratch_sweep's variants of one unit kind kept in a cover-* directory, 473 T04: keep 4 frees 11.5 GB of the 27 cover-* directories, 5.7 GB net of T515's prune, and 0 units recompiled warm on a copy of a pool tree's cover-gate; keep 3 took a live serde_json build-script run fingerprint and keep 2 cost 297.9 s and 62 units, measured 2026-11-27, docs/process/DISK_SWEPT_BY_AGE/measurements/2026-11-27/t278-variants/results.md), SUBJECT_CHARS 70 (check_changes.rs: an unclassed commit's subject cut to 70 characters in `make check-changes`'s list, ported from count.py's 70 under F477/measurements/2026-12-16/477-t616-bookkeeping-commits/, GUESS, 477 T620)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a report that cut what its reader needed (a run record missing the failed test that mattered, a sample line cut before the program's name), or a bound that held a run (a census stopped at four hours mid-question); for KEPT_COVER, a live unit taken from a cover-* directory (a warm coverage build recompiling units, as keep 3 did with serde_json's build-script run)
threshold: one of either in thirty days (GUESS)
cost: make task-time 26 runs, 57.2 min, and make under-load 16 runs, 90.2 min, in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: ARGS_CAP
covers: MAX_S
covers: FAILED_NAMES_KEPT
covers: TOO_NEW_DAYS
covers: LINE_MIN
covers: ACTIVE_HOURS
covers: FRESH_BASE
covers: ABSOLUTE_MIN
covers: MUTEX_S
covers: SAY_EVERY
covers: KEPT
covers: KEPT_COVER
covers: SUBJECT_CHARS
covers: DEFAULT_SECS
covers: LEAD_SECS
covers: SHARED_MAX
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/measure/src/measure/{sampler,census,runstats,tool_yield,fresh_tally,check_changes}.rs, trials/src/measure/subagent_cache.rs, cohort/src/{open_features/report.rs,cohort/seeds.rs}, checks/src/checks/run_plausible.rs, rustc/src/rustc/runlock.rs, core/src/record/units.rs, rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/cargo.rs. The run lock's CEILING_S, which the plan review named, is already the build slot's entry (build-slot.md).

S2255, 2026-12-28. `DEFAULT_SECS` is the window a report takes where none is given: three days in `check_changes.rs`, two in `holders.rs`
and `pool_count.rs`. `LEAD_SECS`, one day (`pool_count.rs`), is how far before the window its replay starts, so that the trees held as it opens are
in it; a tree held longer is missed. `SHARED_MAX`, 80 characters (`measure_where/src/measure/events/packed.rs`), is the longest text of a log line kept once for all
the lines that repeat it; it changes the memory a report takes and no figure. None is measured.
