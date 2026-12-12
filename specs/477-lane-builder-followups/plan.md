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
- `plan/28-t386-to-t388.md`
- `plan/29-t390-to-t391.md`
- `plan/30-t392.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T393 to T395 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->

### T396 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T396 Approach (checklist part A)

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

### T397 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T397 Approach (checklist part A)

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

### T398 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T398 Approach (checklist part A)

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

### T399 (the GM, 2026-12-12, RN-188: the coordinator's wake layers as their own process decision)

- **Approach**: a new-layout ident, `docs/process/COORDINATOR_KEPT_AWAKE/` (`CLAUDE.md`, `why.md`, `history.md`, `ident.json`,
  `measurements/`, `refs.json`), written by `docs/process/process-format.md` (read from `staging`), its named rules the
  GM's layers as RN-188 lists them, with the owed dispatch's hold below: `lane_wait_running` (461 T20, T21, T64; 461 T107 and 464 T160's stall and heartbeat),
  `unwoken_stop` (477 T385's rule, moved out of `POOL_TREES_KEPT_BUSY`: its sentence and guards row removed there, a dated
  history entry saying where it went), `wait_for_conditions` (477 T397) and `watchdog_idle_wake` (477 T398), the last two
  written as rules whose code is still to come, and said so on the card and in `why.md`. History from the sources: 461 plan
  D9 (the Monitor tool weighed), 464 T160 (lane-43's 12 h), 477 T385's plan (every open item, the wake sources, the pause),
  RN-188 (the 2026-12-11 idle from 12:50Z to about 04:40Z, and the 2026-12-12 unwatched owe of 477 T397), the GM's choice of
  record (477 T399), each figure as its source records it (observed 2026-12-12, method: the task lines, plan sections and note
  read). `rust/guard/src/guards/pool_idle_hooks.rs` re-cited, no behavior changed: `unwoken`'s `PROCESS:` line names
  `COORDINATOR_KEPT_AWAKE` with its summary (`make process-cite`), the module's header carries it, and the `Lane` enum's doc names
  `COORDINATOR_KEPT_AWAKE.lane_wait_running`, `.unwoken_stop` and `.owed_dispatch_stop`. The self-assessment run,
  `measurements/results/2026-12-12T14-52-43Z/` (`make guard-log GUARD=pool-idle SINCE=2026-11-27`, measured 2026-12-12): 108
  `lane-unwatched` and 32 `lane-stalled` holds, 918 `LANE_WAIT_OK` escapes, no `owed-unwoken` hold; no `LANE_WAIT_OK` in the
  last 50 landed tasks' span. `refs.json` regenerated last (`make process-refs`). `make request-split F=477` run: request.md was
  20,323 bytes, over the bar on `staging` too, and `make quick` red on it (measured 2026-12-12, `wc -c`).
- **Decision**: one decision of its own, not rules of `POOL_TREES_KEPT_BUSY`. WHY: that decision rules on a free tree and a
  READY task; the wake layers hold where no tree or queue figures, and no decision had recorded the lane rule (477 T385's plan).
- **Decision**: `lane_wait_running` covers the wait, the open-batch and waiting-hand-in hold and the stall's hold; the owed tier
  review dispatch's hold (464 T66) is a fifth rule, `owed_dispatch_stop`, with its own history entry (464 T66, T85, 477 T323),
  and the `Lane` enum's doc names it. WHY: it is a Stop hook keeping the coordinator from ending a turn while work is owed,
  one of the GM's classes (RN-188; plan review round 1, D2); a rule of its own since it holds whatever wait runs.
- **Decision**: the pool's pause, the soft cap's included, is written as a limit on the card (it silences the three Stop rules)
  and under `unwoken_stop` in `why.md`, pointing at the run. WHY: the incident's Stops passed through that pause (plan review
  round 1, D9).
- **Decision**: no code citation in `rust/gate/crates/lane/src/wake.rs`. WHY: the brief asks the unwoken exit re-cited; the card
  names `wake.rs` and `refs.json` records it; a citation there is a crate's checks more for no reader.
- **Decision**: label `RULED` (the GM asked for the decision, RN-188); triggers a stop the layers missed, `LANE_WAIT_OK` above 10%
  of the last 50 landed tasks, and the watchdog's correct-wake share under 80% of its last 20 wakes, each a GUESS.
- **Decision**: no red-first. WHY: nothing behaves differently - documents and a doc comment's citation; `check process-idents`
  over the delta and `make builder-checks CRATE=rust/guard` are its checks.
- **Decision**: the process-format review and the decision quiz are not run here. WHY: both are dispatches, and a builder
  dispatches none but its plan review (the brief); the task line gives the quiz to 483 T40, and the process-format review
  (`make process-format-bundle IDENTS=COORDINATOR_KEPT_AWAKE`, under the stopping rule) is the session's, named in the report.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the ident's files pass the checked format rules | `l7r-gate check process-idents` (no problem in the delta's 11 files, observed 2026-12-12) | n/a | n/a | none |
| `unwoken` cites the new ident with its summary | `make process-cite IDENT=COORDINATOR_KEPT_AWAKE` (2 citations rewritten, observed 2026-12-12) | n/a | n/a | none |
| the guard crate unchanged in behavior | `make builder-checks CRATE=rust/guard` (green, observed 2026-12-12) | n/a | n/a | none |

### T399 Approach (checklist part A)

1. **The goal, in the world.** A reader of `docs/process/` finds every way the coordinator is kept from a stop with work owed in
   one decision, with its limits, and which parts are still to be built.
2. **The constraints.** `docs/process/process-format.md`'s checked and judged rules; the GM's four layers; no behavior change.
3. **Where each comes from.** G: the GM, 2026-12-12 (477 request.md, "The GM on what catches a stopped coordinator"; RN-188). O:
   the guard log (above). R: 461 plan D9, 477 T385's plan.
4. **Do they describe the world here?** Yes: the guard log read 2026-12-12 with `make guard-log`; the code read at the tree's
   HEAD.
5. **The order.** Before 477 T397 and T398, which build the last two rules and should cite them.
6. **The exits.** Green: `check process-idents` and `make builder-checks` green, the plan review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The checks above green (observed 2026-12-12).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on the map; the guard behaves as before.

**Found and left?**
- The pool's pause silences `unwoken_stop`, the soft cap's pause included: all 78 coordinator Stops from 2026-12-12T05:13Z to
  14:46Z passed as `pool-paused` before the rule was asked, the 14:31:23Z Stop over 477 T397's unwatched owe among them, and so
  did the last Stop before the 2026-12-11 idle (observed 2026-12-12, method: `make guard-log GUARD=pool-idle`, every coordinator
  Stop of the window). Not fixed here: whether a soft-cap pause should silence the wake layers is a decision the GM's, and the
  fix a guard behavior change. Filed as T400; lands before T398.

**Performance work?** no

**Decided by a measurement?** no - the run under `docs/process/COORDINATOR_KEPT_AWAKE/measurements/results/` is the ident's
self-assessment, named in its `history.md`.

### T400 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T400 Approach (checklist part A)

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

