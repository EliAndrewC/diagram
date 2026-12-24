---
kind: adopted
title: the edit hook's sync-in ended after 25 seconds, the edit then refused as on a stale base
for: an edit never waits long on a sync that is stuck, and is still never made on a stale base (SYNC_IN_LOCK_BOUNDED.stale_base_synced_first)
measured: unmeasured
first-audit: the hook runs ended at the bound over the span of the last 50 landed tasks, by the command
measurement: none of the bound itself, a GUESS. Beside it, 1,118 ended hook runs of 2026-12-08 to 2026-12-22, read 2026-12-24: the steps other than the fetch and the lock wait took a median 0.95 s a run, 3.3 s at the 90th percentile, 28.9 s at the longest, 25 of them past 10 s (docs/process/SYNC_IN_LOCK_BOUNDED/measurements/results/2026-12-24T00-28-01Z/steps-all.txt)
command: bash docs/process/SYNC_IN_LOCK_BOUNDED/measurements/results/2026-12-24T00-28-01Z/steps.sh /diagram/.worktrees/.sync-in.steps.log
falsifier: edits refused because the sync was ended at the bound, where a longer one would have let it finish
threshold: more than 2 hook runs ended there in the span of the last 50 landed tasks (4%, a GUESS; the decision's own trigger)
cost: at most 25 s of one edit's wait, then a refused edit and the sync by hand
last-audited: never
cadence-days: 30
covers: SYNC_BOUND_S
---

`SYNC_BOUND_S` (`rust/guard/upkeep/src/guards/clone_sync_hooks.rs`) names the 25 s the hook has had since feature 212; the name came with
500 T70 (2026-12-23). The script's own waits under `--hook` must end inside it with room for the merge: 10 s for the fetch
(`SYNC_FETCH_SECS`) and 5 s for the lock (`SYNC_HOOK_LOCK_WAIT`). What was weighed is `docs/process/SYNC_IN_LOCK_BOUNDED/history.md`'s. The
guard itself is audited in `guards-git-safety.md`.
