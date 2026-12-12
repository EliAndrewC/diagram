# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/22-t370-to-t372.md`
- `plan/24-t374-to-t378.md`
- `plan/25-t379.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T385 (the GM's report, 2026-12-11, 477 request.md: the coordinator sat idle about 15 hours with owed #234 waiting and nothing to wake it)

- **Approach**: the pool-idle Stop's lane rule (`judge_lane_in`, `rust/guard/src/guards/pool_idle_hooks.rs`) gains one exit where
  it was quiet - no stall, no open batch, no hand-in waiting: `unwoken` reads the owed list's open items
  (`owed_due::open_ids`, new in `rust/guard/shared/src/owed_due.rs`: every open item, due or waiting on an event) and, where any
  stands and no wake source runs, holds the Stop as `Lane::Unwoken`, naming the ids, `make -C <clone> lane-wait` with
  `run_in_background: true` and the `LANE_WAIT_OK` escape (message-check PASS on its second round, the first's brevity cuts applied).
  The wake sources: a `make lane-wait` of the clone (the lane rule's own `waiting`: `/proc`, or a background call of the transcript
  with no notice yet) or an agent or background task of the session's own (`set_down_hooks::running_briefs`, the kept in-order
  reading of 477 T373), whose notice wakes it. Recorded on the guard log as `owed-unwoken`.
- **Decision**: the rule is the coordinator's alone and stands down under the pool's pause, as the lane rule does (`ruled` is
  none while `make pool-pause` stands; a subagent's Stop and a lane runner's session pass first). WHY: a pause is the GM's own stop
  of the run, and 468 T140 measured ~10 forced turns of the whole context from rules that held the Stop under one; a wait started
  then wakes a session the GM has stopped.
- **Decision**: every open item counts, not only a due one. WHY: #234's trigger was an event ("477 T384's line reaching develop"),
  which the hook cannot see come and `owed_due::due` never calls due; the wait wakes the session on the lane's lines and at a dated
  item's time, which is what such an item waits on. The live list held 25 open items of 235 lines (121,651 bytes; measured
  2026-12-12, `wc` and `grep -c` over `/diagram/.git/l7r-owed.jsonl`), so the coordinator's Stop is held whenever no wait runs -
  the discipline the GM asked for.
- **Decision**: a running builder or background task is a wake source for this rule only; the older lane rules (open batch,
  waiting hand-in, stall) keep their reading, a wait alone. WHY: loosening them is no part of the task; this rule's case is the
  session's own wake, which any notice gives.
- **Decision**: a scheduled wakeup is not read. WHY: `wakeup_hooks` refuses a `ScheduleWakeup` outside a live `/loop`, and a cron
  is rare; `LANE_WAIT_OK: <why>` passes such a Stop, recorded. Reading the transcript's cron calls would cost a reading of their own.
- **Decision (cheap first)**: the list is read first (one file); the `/proc` scan and the transcript's kept readings only where an
  item is open. No new setting or knob. Not timed here. The added work is one read of the list a quiet-lane Stop, 121,651 bytes
  measured 2026-12-12 (`wc -c`). With items open, the two kept transcript readings are added, 78K instructions and 9 ms warm
  measured 2026-12-10 (477 T373's callgrind and `Instant` runs).
- **Decision (the process record)**: the rule is written into `POOL_TREES_KEPT_BUSY` (`docs/process/POOL_TREES_KEPT_BUSY/`, old
  layout): a sentence in `decision.md`'s decision, a row in its guards table with the why (the 2026-12-11 idle, about 15 hours,
  the GM's words) and the escape, and a dated `history.md` entry; `unwoken` cites it (`PROCESS: POOL_TREES_KEPT_BUSY`). WHY: the
  ident the pool-idle Stop already cites (the coordinator's ask, 477 request.md, 2026-12-12); no decision recorded the lane rule.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| an open owed item with no wake source holds the Stop | `pool_idle_hooks::tests::unwoken::an_open_owed_item_with_nothing_to_wake_the_session_holds_the_stop_naming_the_wait` (red: 1 of 1 failed on the old code, Quiet; measured 2026-12-12, `make rust-test`) | n/a | n/a | `LANE_WAIT_OK: <why>` |
| each wake source, a done list, a subagent and the escape pass | `pool_idle_hooks::tests::unwoken::a_lane_wait_a_running_agent_a_done_list_a_subagent_and_the_escape_pass` (red: 1 of 1 failed on the old code, the ended agent's Stop passed; measured 2026-12-12, `make rust-test`) | n/a | n/a | none |
| the open items read | `owed_due::tests::the_open_due_items_by_their_line_numbers` (extended; observed 2026-12-12, not run red: a new function) | n/a | n/a | none |
| the block as the hook prints it | `tests/hooks/test-pool-idle-hooks.sh` (6 new cases, observed 2026-12-12) | n/a | n/a | none |

### T385 Approach (checklist part A)

1. **The goal, in the world.** The coordinator never ends a turn with owed work and nothing that will wake it.
2. **The constraints.** The Stop stays cheap (the GM's sub-second bar); a subagent's Stop and the pool's pause untouched; the
   older lane rules unchanged; 100% line coverage of the new code; a message-check on the new wording.
3. **Where each comes from.** G: the GM, 2026-12-11 (477 request.md: "which is many many hours ago"). O: the live owed list
   (measured 2026-12-12, above).
4. **Do they describe the world here?** Yes: owed #234 was written 2026-12-11T12:55:33Z with the event trigger "T384 on develop",
   which `owed_due::due` never calls due, measured 2026-12-12 (line 234 of `/diagram/.git/l7r-owed.jsonl`, read with `sed`). No
   wait ran through the idle, by the GM's report in this feature's request.md.
5. **The order.** After T373 (its kept transcript reading, which the wake check asks); none waits on it.
6. **The exits.** Green: the red tests green and the suite's cases. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The two red-first tests (2 of 2 failed on the old code, measured 2026-12-12) pass with the guard's whole
   suite (`rust/guard` 1,051 and `rust/guard/shared` 1,197 tests, `test-pool-idle-hooks.sh` green; measured 2026-12-12).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on the map; the coordinator's Stop holds where it passed.

**Found and left?**

- The set-down idle check (`SESSION_SET_DOWN_CHECKED`, `set_down_hooks/idle.rs`) said nothing to the coordinator in the same 15 hours (its visible effect: the session idle with work owed, which this task's Stop now prevents at its source). Not fixed here: why it was silent is unread and lies outside the Stop rule this task changes. Filed as T387; lands before the feature's GM review, no open task waiting on it.

**Performance work?** no.

**Decided by a measurement?** no.

### T386 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T386 Approach (checklist part A)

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

### T387 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T387 Approach (checklist part A)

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

