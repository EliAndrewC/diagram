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

### T398 (the GM, 2026-12-12, RN-188: a mechanical watchdog that checks the Stop hooks' conditions and wakes a coordinator stopped when it should not be; the 16-hour stall of 2026-12-11)

- **Approach**: a new `l7r-gate lane watchdog` (`rust/gate/crates/lane/src/watchdog.rs`, `watchdog/find.rs`, `watchdog/judge.rs`)
  behind `make watchdog` (run with `run_in_background: true`), `make watchdog-stop REASON=` and `make watchdog-report`. Every
  `LANE_WATCHDOG_S` (60 s, GUESS; the GM's addition of 2026-12-12, relayed by the session: a check each minute) it asks the
  conditions the coordinator's Stop hooks hold a stop over, each by the reader those hooks or `make lane-wait` already ask: an owed
  item due (`l7r_shared::owed_due::due_open`, which 477 T397's conditions extend), a free tree with work offered
  (`wake::offer::free_pick`, the pool-idle Stop's walk with the real held trees, sharing one `walked` with `offer::pick`), a dispatch
  the lane owes that no event log or the transcript holds (`lane_wake::owed`), `origin/main` stalled with no runner
  (`lane_wake::heartbeat::stall`, `runner_lives`), and open owed items with no builder tree held and no agent of the session
  running (477 T385's unwoken rule's reading: `owed_due::open_ids`, `set_down_hooks::running_briefs`). It exits naming those that
  hold - its notice wakes the session - only once the session's transcript (found by `CLAUDE_CODE_SESSION_ID` under
  `~/.claude/projects`) has been quiet `LANE_WATCHDOG_IDLE_S` (60 s, GUESS); a check with nothing found, or a session at work,
  wakes nothing (the GM's addition: never a wake on every check). Each start, wake (its time, conditions, evidence and idle
  seconds) and stop (the session's reason) is a line of `l7r-lane/watchdog.jsonl`; `make watchdog-report` judges each wake past
  its window `LANE_WATCHDOG_ACT_S` (600 s, GUESS) correct where an owed item closed, a builder was
  briefed, a task was filed (a commit on `develop` or `staging` adding an open box to a `tasks.md`, its commit time in the
  window) or the owed dispatch was made in it, and prints the share, by kind. One a clone: `l7r-lane/watchdog.lock` refuses a
  second (exit 2). In the guard:
  the pool-idle Stop's unwoken rule (477 T385) reads that lock as a wake source and its block names `make watchdog` beside
  `make lane-wait`; the stall watchdog's long-run warning passes a `make watchdog` over as it does `make lane-wait`
  (`pass::watchdog_make`). Red first: the two guard cases failed on the old code (2 of 5 in their modules, measured 2026-12-12 (`make rust-test CRATE=guard ONLY=...`, its test result line)); the lane crate's 12 cases were written beside the code and pass, measured 2026-12-12 (`make rust-test CRATE=rust/gate/crates/lane ONLY="watchdog wake::offer"`, "12 ran"). The edit took
  `pool_idle_hooks.rs` to 1,001 lines, so its lane rule moved whole to `pool_idle_hooks/lane.rs` (771 and 250 lines, measured 2026-12-12 (`wc -l`)).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T398 Approach (checklist part A)

1. **The goal, in the world.** A coordinator that ends its turn with work it could do, or owes, is woken within about two
   minutes of falling idle, without being woken while it works; the share of wakes that led to an act is countable.
2. **The constraints.** RN-188 and the GM's additions (477 request.md, 2026-12-12); 477 T385's unwoken rule names the watchdog as
   a wake source; the readers reused, not copied (the brief); every new knob a `PROCESS: GUESS` citation and the module
   `PROCESS: POOL_TREES_KEPT_BUSY` (the session's relay: cite the rules there for now); NO_POLLING: the loop lives in the binary,
   run as one backgrounded make the harness tracks, no shell sleep loop.
3. **Where each comes from.** G: the GM's words in 477 request.md ("every five minutes it could check for the kinds of
   conditions that the stop hooks also check for") and his additions relayed 2026-12-12 (every minute; wake only after the session
   is inactive; every wake recorded and judged). R: `pool_idle_hooks.rs`, `wake/offer.rs`, `owed_due.rs`. O: none measured; the
   knobs are GUESSes the report is built to tune.
4. **Do they describe the world here?** The 2026-12-11 stall (owed #234 open, no builder, no wait) would have been found by the `unwoken` condition one minute past the session's last write, measured 2026-12-12 (RN-188's context in docs/process/reviewer-notes/part-15.md read against the conditions `watchdog/find.rs` asks); the 2026-12-12 case (an owed act whose condition held) by the same, and by `owed-due` once 477 T397 gives `make owe` checkable conditions.
5. **The order.** After 477 T385 (landed); beside 477 T397 (b5), whose conditions reach the watchdog through `owed_due`.
6. **The exits.** Green: the crates' tests pass and the guard suite's messages are checked. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make watchdog-report` prints the share of correct wakes once the session runs it; the first figures tune
   the three knobs.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a defect fix: a new mechanism (the GM's layer 3 of RN-188).

**Found and left?** none - a filing counts as an answer (the plan review of 2026-12-12, D9: the
GM's relayed list of a correct answer names a filing), read from `develop` and `staging` once `make file-staged` commits it; one committed after the window counts as
none, said in `judge.rs`'s doc.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T399 to T400 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->
### T401 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T401 Approach (checklist part A)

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

