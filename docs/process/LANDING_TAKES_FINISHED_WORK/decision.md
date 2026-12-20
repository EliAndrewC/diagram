# LANDING_TAKES_FINISHED_WORK: a feature in progress lands only its finished work

## The decision

A push lands a feature's finished work and holds back the active task that is still open; the push of a feature's `specs/` directory alone always passes, and a task nobody has started holds nothing.

Feature 405 T32 retired the box that lands open, and since 451 T101 the active task does not hold a landing whose every task `make land` ruled ready beside it.

## Its guards

| rule | mechanism |
|---|---|
| a feature in progress lands only its finished work (GM 2026-08-25; feature 405 T32, the GM 2026-10-20): the feature is derived from any `specs/NNN-*/tasks.md` with an open task that the delta touches or the pointer names, and it holds the landing only through the clone's ACTIVE task (`make task-start`) while that task is open - or a box nested under it - and the landing does not tick it (`L7R_LAND_TICKS`, set by `make land`); a task nobody has started holds nothing; the push of a feature's `specs/` directory alone (the number claim) always passes; no flag | [`scripts/sync-with-main.sh`](../../../scripts/sync-with-main.sh) at PUSH time, asked before its slower checks (feature 405 T34); `tests/hooks/test-sync-with-main.sh` 7d proves it fires on both routes and stays quiet on the claim, on unstarted tasks and on a finished feature |
| the box that lands open RETIRED (feature 405 T32, D4; the GM 2026-10-20: "I do not want each landing to owe a lands open line"): a `[lands-open]` mark is text, the `**Lands open**:` line is no longer read, and `make tick` no longer refuses a mark; what holds a landing is the row above. Since 451 T101 the active task does not hold a landing whose every task `make land` ruled ready beside it - started in the clone (`task-starts.jsonl`), its plan section CLEAR (`l7r-gate plan decided`), no delta file holding another open task's edit - which the landing names to the push and the CI merge in `L7R_LAND_READY` (the T81, T88 and T93 refusal "held by T97", 2026-11-21). (Its landing alone, which committed the task's own plan section, tasks.md line and verdict apart from the other open tasks', retired with `scripts/land-alone.sh`, 461 T30: a landing's tree is clean.) `**Waits on**: NNN` in a spec still holds its ticks while NNN is open | `l7r-gate open-features --holding` (`rust/guard/shared/records/src/features.rs`, feature 449 T118), run by `sync-with-main.sh` and `l7r-gate land` (`rust/gate/crates/land_run/src/inproc.rs`, the ruling `ready.rs`), and asked in process by the CI merge (`rust/gate/crates/ci/src/ci/features.rs`); `l7r-gate tick` (`rust/gate/crates/task_tick/src/tick/refusal.rs`, feature 449 T131); `tests/tooling/test_lands_open.py` |
