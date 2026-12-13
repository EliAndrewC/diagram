# Implementation Plan: one writer, one home, one flow test - first phase, the crucial fixes

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-13 | **Spec**: `spec.md` (FAITHFUL, 2026-12-13 round 1, 5a0de14383; SC-010 and SC-011 added since, under review)

**Input**: `spec.md`; `request.md` at 9c6411955e, whose section "The GM's words, 2026-12-13" the spec cites. This plan quotes his words in D7 alone;
it names the spec's ids. The first phase alone: the four crucial fixes (spec Scope). The later phases - conversion with per-rule
citations, cluster by cluster; the shared-fact library; retiring the `rust/*/guide/` file tables - are the next plans, not this one.

## Summary

The flow test lands first: a scratch repository with `staging`, `develop` and main, the real hand-in, promotion, landing, merge
back and ejection run on it, each of US3's five cases (measured 2026-12-13 (`spec/01-user-scenarios.md`'s US3, scenarios 1 to 5)) red today held out by name until the task that turns it green (D1). Then the
fixes, each with its case: `waits=` reads `develop` before anything else moves (D6); the hand-in writes its task's tick, archive
move, plan-review ledger rows and feature report into its one commit, after the tick's checks (D2); promotion, the lane's three
routes onto main and `make land` tick nothing (D3); the ejection reverts the tick inside the ejected commit (D4); `make tick`
files onto `staging` (D5); the landing's own records go onto `staging` or into the hand-in, never onto main (D7); a round-arbiter
fix's state lives in tracked rows (D8); each runner's own supervisor restarts it when it dies (D9). Every writer the spec's searches
found is in `plan/d12-writers.md` with its outcome and test (D12, SC-008).

## Technical Context

Rust: the gate's `land` crate (`hand_in`, `eject_revert`, `ticks`, `cheap`, `file_staged`), `lane` crate (`snapshot/promoted.rs`,
`snapshot/direct.rs`, `runner/run/other_route.rs`, `owed_tick.rs`, `runner`, `runner/check`, `wake`), `task` crate (`tick`, `builder_done`), `arbiter`
crate (`fixes.rs`), `reviews` crate (`closing/landing.rs`, `ledger_passes`), and `rust/guard/shared` (`builder_queue/facts.rs`,
`policy/on_main.rs`). Docs: `docs/process/TASK_TICK_BRANCH/`, `scripts/container/builder/common.md`. Tested by `make rust-test
CRATE=<crate>`, `make builder-checks`, `make done`. HELD files, each opened by `make guard-edit FILE=<file> WHY="<reason>"`
before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`, `scripts/*.sh`. Performance goals,
single-artifact target and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II, III, VII, VIII, IX, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - a task's state has one writer, the commit carrying its work (D2), or the filing (D5); the
  landing's records one route each (D7); a fix's state one tracked row (D8).
- **V. Protecting the GM's writing**: PASS - no task edits request.md.
- **VI. Verify before reporting done**: PASS - each fix turns its flow case green (D1), SC-005 to SC-010 each a named test,
  SC-011 a read of the decision and `check process-idents` (T14).
- **X. Code discipline**: PASS - red-first, `make static`, functions under 100 lines, files under 1,000 lines.
- **XIII. No known regressions**: PASS - the order keeps every intermediate state working (D11).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".
- **XVI. Do the literal thing**: PASS - each choice the spec left to the plan is named a choice below; the knobs are GUESSes.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d8.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D9 - a dead runner restarts itself, by its own supervisor (US4, FR-010).** Each runner is started (`runner::start`,
`runner::check::start`, through `setsid` as today, from `make lane-start` or a hand-in's `runner::on_hand_in`) under a supervisor:
one parent process per runner, `l7r-gate lane --supervise <lane|check>`, that spawns the runner's command (`lane --work`, or
`--work --tier check`, `runner/check.rs`'s `argv`) as its child in a process group of the child's own (so a kill of the runner's
group leaves the supervisor) and waits on it. It never takes the runner's lock (whose `flock` stays the truth of whether the runner
lives); it holds its own, `l7r-lane/supervise-<lane|check>.lock`, which the lane's wait reads: while it is held the wait writes
no dead-runner line, so a restart and a death line never both wake the session. When the child exits, the supervisor waits `LANE_DEAD_GRACE_S` (`wake.rs`, so a
stopper's `stop` line, written after its kill, is read) and judges it by US4 scenario 1: a stop by design (a `stop` line - `make
lane-stop`, `NOW=1`, the idle exit, the hold's) ends the supervisor with it, as does a child that left with no `stop` line because a hold stands (`work_cli`'s leave
under a hold; `hold::release` starts the runner again) or another runner holds the lock; a death with work waiting starts the runner again as
its child, whose Recovery resumes an open batch (edge case 4), with one `restart` line in the runner's log - `LANE_DEAD_GRACE_S` (30 s, a GUESS knob, `wake.rs`) plus the start's `START_WAIT_S`
(5 s, a GUESS, `runner.rs`) after the death, under `RESTART_S`, the bound SC-007's test asserts; a death with no work
waiting ends it, the next hand-in starting both as today. The plan's choice over the runners restarting each other: each idles
out by its own clock (`LANE_IDLE_S`, `runner.rs`, `runner/check.rs`), so one may have stopped by design when the other dies with
work waiting, and none would restart it. `RESTART_S` (300 s), `RESTART_MAX` (3) and `RESTART_WINDOW_S` (3,600 s) are GUESS
knobs in `l7r_shared::tiers::KNOBS`; past the cap the supervisor writes one `gave-up` line naming the runner and its restarts
and exits; the lane's wait (`wake.rs`, beside its dead-runner line) reads that line as owed once, waking the session once. The
coordinator watchdog restarts nothing: it may report a `restart` line it reads. **An exception, ruled within FR-010 and US4
scenario 2 by `spec-fidelity` (2026-12-13, round 3)**: a supervisor that is itself killed (the host's OOM killer, a reboot) leaves
its runner unsupervised, restarted only by the next hand-in or `make lane-start` until then, the lane's wait writing its
dead-runner line as today.

**D10 - `TASK_TICK_BRANCH` is kept and rewritten (US1 scenario 7, FR-007, SC-011; T14).** The ident is kept, the plan's choice (29 files name
it, 26 before 486's own files did, measured 2026-12-13 (`git grep -l TASK_TICK_BRANCH` at 4cd2405d15 and at 9c6411955e); a rename touches each for no reader's gain): its decision says a box ticks inside the hand-in that
carries the work, so it reaches `develop` with that hand-in, the landing and promotion tick nothing, and `waits=` is met on
`develop`; its history records the 477 T198 mechanism replaced by 486 and why; `ident.json` notes the change.

**D11 - the order, and what holds between.** T01 then T02, the flow test, first: every other task waits on T01, and each that
turns a case of T02's green waits on T02. T03 (D5), T04 (D6) and T12 (D9) after T01. T08 (D4) after T02 alone, built against a
fixture hand-in carrying its own tick, and BEFORE T05: once a hand-in carries its tick, an eject that reverts only a later tick
would leave the box ticked over reverted work. T05 (D2) after T02, T04 and T08. From T05 until T06 and T07 land, the promotion's
and the landing's ticks meet boxes already ticked: the tick drops a ticked box as "already ticked", as the landing dropped 485 T20
(spec Input) - T05's tests pin that, and make it so if it is not. T15 (the feature report at the hand-in) after T05. T06 and T07
after T05 and T03 (`make tick` files before the owed ticks go). T09 (D7's rows; it removes flow case 3's `#[ignore]`, the
landing's ledger row being what case 3 is red on, and adds case 5's "its ledger rows stand", as T02's plan block
sets them, 2026-12-13) after T02 and T05; T10 (D7's other
records, adding their assertions - the make-targets page, `refs.json` - to case 3, and case 4) after T06, T07 and T09, waiting on nothing of the GM's (D7); T11 (D8's writers)
after T05; T16 (D8's readers and SC-009) after T08 and T11; T13 (the owed ticks of earlier hand-ins) after T06 and T07; T14 (the
decision) after T05, T06 and T07; T17 (the closing audit) last. Each task line carries this order as its `(waits: ...)` clause, so
the run list dispatches in it (tasks.md, "The order").

**D12 - every writer the spec's searches found.** The three searches (US1 scenario 3, US2 scenarios 3 and 5) and each file's
outcome and test are in `plan/d12-writers.md`.

**Later phases** (spec Scope "Out"): conversion with per-rule citations cluster by cluster, deduplication, the shared-fact library,
retiring the `rust/*/guide/` file tables, and builders' plans naming their readers - each its own plan, after this one lands.

## Review history

- 2026-12-13, round 1: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01.md`
- `plan/02-t02.md`
- `plan/03-t03.md`
- `plan/04-t04.md`
- `plan/05-t05.md`
- `plan/06-t06.md`
- `plan/07-t07.md`
- `plan/08-t08.md`
- `plan/09-t09.md`
- `plan/10-t10.md`
- `plan/11-t11.md`
- `plan/12-t12.md`
- `plan/13-t13.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T14 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T14 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T15 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T15 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T16 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T16 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T17 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T17 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

