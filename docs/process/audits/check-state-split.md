---
kind: adopted
title: the check state split into files, so a finished call waits for no lock
for: a Bash, Write or Edit call of any tree returns at once while a plan review runs elsewhere (rust/guard/shared/check_rounds/src/checks/store.rs, handle.rs)
measured: 2026-12-23
measurement: docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-12-22/502-t44-checks-state-lock/results.md - bench.py, both builds at one load (105 to 111), on a copy of the live 10 MB state: eight calls in eight trees, each saving, took 6.4 s at the median and 10.2 s at the most before, 77 ms and 96 ms after; the build handed in, once, 179 ms and 192 ms. The slow rows before, 2026-12-22 15:30Z to 19:08Z: 587 rows of checks-hooks, 3506 s, the longest 58.8 s. The same rows after are not measured: they need the build landed.
command: python3 -I docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-12-22/502-t44-checks-state-lock/bench.py <guard> <a copy of checks-open.json> 8 change split; and overlap.py beside it for the slow rows
falsifier: over a working day after the landing, checks-hooks' PostToolUse rows in ~/.claude/guard-log/stop-timing.tsv still sum to a tenth or more of the 3506 s above; or a check's agent returns after its row has left the state (KEPT_S, UNHEARD_S) and its reply is booked nowhere
threshold: 350 s of slow rows over a like window, or one lost reply (GUESS, both)
cost: a hook call's own milliseconds, in make task-time's hook rows; a history reader parses the log of ended checks beside the state
last-audited: never
cadence-days: 30
covers: KEPT_S
covers: UNHEARD_S
---

502 T44: every call of every tree under a plan review took one lock on one file, and a call that saved wrote all of it again. Now the
plan holds have a small file with its own lock, a page's earlier texts a file a page, and the records of ended checks a log that no
hook parses, but for a cascade count over a window older than `UNHEARD_S`. Only a call that changes one of them takes a lock.

How long an ended check's record stays in the state for a late return of its agent: `KEPT_S`, an hour, where the agent has returned once
(S1757: over 3,386 first returns and 2,085 transcripts' last words the latest came 10.9 minutes after its dispatch, measured 2026-12-26,
`docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/results/2026-12-26T01-02-00Z/late.txt`); `UNHEARD_S`, two days, a GUESS, where it was
never heard from, well past the 6 hours a wave's row waits. Longer keeps the file larger; shorter risks a late return that finds no row. Weighed and not built:
a holds file per tree. Calls in every tree ask of the holds, and the one file is small and read with no lock.
