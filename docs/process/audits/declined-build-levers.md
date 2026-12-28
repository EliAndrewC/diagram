---
kind: declined
title: build levers - line-table debug info, incremental off, a shared compiler cache, an eager drop of coverage builds
for: the options - each would trade build or test time for disk in the Rust target directories (13-14 GB a fresh worktree, 94 GB the session clone's, 55 GB of that coverage builds)
measured: 2026-11-26
measurement: against main (debug = 0, incremental on; gate cold 327 s, warm 55 s, 2.86 GB; guard cold 91 s, warm 24 s, 0.68 GB) - line tables cold +12-14%, warm +1-25%, disk +76-114%; incremental off disk -81% but warm 363 s (gate) and 100 s (guard); sccache 0 hits of 18 in a fresh target directory, cold +23%; a dropped coverage build costs up to 512 s cold against 123 s warm to free about 41 GB and 24 GB
command: docs/process/RUST_BUILD_SETTINGS/measurements/2026-11-26/build-levers/m9-run.sh <label> <gate|guard> <test|cover> <cold|warm|keep> [ENV=VAL ...]
falsifier: what would reopen each - a tool that needs DWARF; a tree that builds once and is thrown away (incremental off); (sccache showing hits across worktrees: met 2026-12-25, S158, its trial S1527, closed by S1811: it stays); the disk pressing again, when the GM may take about 6 minutes a landing for about 65 GB
threshold: a lever is adopted only where no build or test time is lost beyond the measured noise (the GM's pre-approval, 2026-11-25); warm-rebuild noise was about 1-2 s
cost: none: not built
last-audited: 2026-12-27
cadence-days: 30
---

Declined under the GM's pre-approval of 2026-11-25 for the talk's item 9 (`docs/process/process-decisions.md`, "Declined so far"). The
measurement's caveats: a shared machine (load 5 to 86), one quiet cold baseline for the gate family, sccache tried on the guard
family only. Its finding acted on: stale incremental variants under the coverage builds, 451 T278.

The GM's words on it, 2026-11-26: `F503/rulings-2026-11-26/part-2.md`, "Three build levers for disk and time (2026-11-26)".

**The shared compiler cache is reopened (S158, 2026-12-25)**: its 0 hits came from the target directory's path in sccache 0.13.0's key.
0.23.0 leaves it out, and served 24 of 24 cacheable compiles across two trees, at 61% less CPU; a miss cost 14% more. It is worth a trial for a
task's first build only, S1527. The other levers were not measured again and stay declined.
Record: `docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s158-shared-cache/results.md`.
The trial is built (S1527): its compiles keep to the compiler tokens and end with their build,
`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s1527-shared-build/results.md`. S1572 reads its day's hit share and keeps it or takes it out.
First read (S1572, 2026-12-25): 1.1% served, because each tree's own libraries hold its path and so change the key of all built on them;
`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s1572-shared-cache-misses/results.md`. Mended the same day:
every tree's libraries are written with one path, and a replay of the later 22 of 43 first builds would have been served 33%, over the 19% needed. Kept; the
real share is read once more (S1811).
**The verdict (S1811, 2026-12-27)**: 78% served over a day of real builds, once promotion filled the cache (S1947). It stays, and its trial is closed;
`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-27/standalone-s1811-share-served/results.md`.
