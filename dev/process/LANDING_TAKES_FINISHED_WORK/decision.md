# LANDING_TAKES_FINISHED_WORK: a feature in progress lands only its finished work

## The decision

A push lands a feature's finished work and holds back the active task that is still open; the push of a feature's `specs/` directory alone always passes, and a task nobody has started holds nothing.

## Its guards

| rule | mechanism |
|---|---|
| a feature in progress lands only its finished work (GM 2026-08-25; feature 405 T32, the GM 2026-10-20): the feature is derived from any `specs/NNN-*/tasks.md` with an open task that the delta touches or the pointer names, and it holds the landing only through the clone's ACTIVE task (`make task-start`) while that task is open - or a box nested under it - and the landing does not tick it (`L7R_LAND_TICKS`, set by `make land`); a task nobody has started holds nothing; the push of a feature's `specs/` directory alone (the number claim) always passes; no flag | [`scripts/sync-with-main.sh`](../../../scripts/sync-with-main.sh) at PUSH time, asked before its slower checks (feature 405 T34); `tests/hooks/test-sync-with-main.sh` 7d proves it fires on both routes and stays quiet on the claim, on unstarted tasks and on a finished feature |
