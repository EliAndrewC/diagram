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
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/41-t421-to-t425.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/50-t450-to-t453.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/58-t477.md`
- `plan/59-t479-to-t475.md`
- `plan/60-t459.md`
- `plan/61-t461-to-t440.md`
- `plan/62-t464-to-t480.md`
- `plan/63-t453-to-t482.md`
- `plan/64-t484-to-t486.md`
- `plan/65-t487-to-t491.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/68-t493.md`
- `plan/69-t496-to-t499.md`
- `plan/70-t500-to-t476.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/73-t494.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T509 (the stall watchdog marked a headless builder's stall on the GM's own pane, %0, for 4h38m)

- **Approach**: two halves, each red first. (1) `rust/guard/src/guards/stall_watchdog_hooks/pass.rs`: a registry entry whose
  `entrypoint` starts `sdk` (`claude -p`, the SDK) is `headless`; its `tmux` names the pane it was started from, never its own,
  so `host_pane` neither reads it as the session's own pane nor offers it as a host's (`with_pane`). Such a session falls to the
  host rules alone (its dispatcher's pane by `L7R_DISPATCHER`, a parker's, an interactive session of its tree), and with none
  holding, as for 59455a97, its stall is logged `no tab, logged only; resume: ...`, never marked and never nudged. Measured
  2026-12-13 by reading `~/.claude/sessions/*.json`: the live runner-started builder `b5-c0` (pid 2797118) reads
  `"entrypoint":"sdk-cli"`, `"tmux":"0:@0.%0"`, `"agent":"builder"` - the same `%0` as the GM's interactive session
  (`"entrypoint":"cli"`). (2) `rust/gate/crates/lane/src/dispatch/run.rs`: the run list's sweep first ends each run-list builder
  that still lives and whose report file is written (or whose output holds its final message, `reap::ran_out`), past the reap's
  grace (`LANE_AGENT_REAP_S`, 900 s, a GUESS knob) after the later of that write and its output's, by `reap::Sweep::end` (TERM to its group and
  tree, KILL 60 s on), its `reap` moves keyed by its output file (`outlived`); `ended` then reads its end as before and its line
  adds `its process outlived its report and the runner ended it`. `reap::written` is made `pub(crate)` for it.
- Red first, the old code: `make rust-test CRATE=rust/guard ONLY=guards::stall_watchdog_hooks::pass` 22 passed, 1 failed
  (`a_headless_session_is_never_marked_on_the_pane_it_inherited`: `host_pane` gave `("%0", true)`); `make rust-test
  CRATE=rust/gate/crates/lane ONLY=dispatch::run` (with `outlived` a stub returning nothing, the old behavior) 18 passed, 1
  failed (`a_run_builder_that_outlives_its_report_is_ended_and_its_end_says_so`). Green after: `make builder-checks
  CRATE="rust/guard rust/gate/crates/lane"` clean (guard 1,088 passed; lane 1,131 passed); `make guard-messages
  SUITE=stall-watchdog-hooks` green, no message changed. The lane test signals only the stand-ins it started (fix.md, 468 T190).

### T509 Approach (checklist part A)

1. **The goal, in the world.** The GM's own tab is retitled only for his own session's stall; a headless builder's stall is
   logged with its resume command; a runner-started builder that has written its report is gone within the grace, its tree
   free and its end said on the lane's line.
2. **The constraints.** Feature 295's FR-005c and plan D6 (a stall lands on the session's own pane, else its host's; typing only
   into its own); 477 T05, T12 (the reap: grace, TERM then KILL, one `reap` move a signal); 477 T416 (the run list's end read from
   its report); fix.md 468 T190 (signals only to a test's own children).
3. **Where each comes from.** G: the task line (the coordinator's record of the GM's tab reading `STALLED 4h38m - b1-db`); O: the
   registry entries read 2026-12-13; R: none (tooling).
4. **Do they describe the world here?** Yes: the registry entry of a live runner-started builder carries the inherited `%0`
   with `entrypoint` `sdk-cli`, measured 2026-12-13 (a read of `~/.claude/sessions/*.json`); the run list's `DISPATCHED` move already holds the pid, marker, output and report path the reap
   needs.
5. **The order.** None: both halves stand alone.
6. **The exits.** Green: the two red-first tests pass with the crates' suites. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests above, and `make builder-checks` over both crates.
10. **Before moving a constant.** n/a: the reap's grace is reused, not moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The GM saw his own tab retitled `STALLED 4h38m - b1-db` for a session that was not his; a builder held
    its pool tree 4 h 46 min after its work ended, observed 2026-12-13, method: the task line's record of session 59455a97. After it, his tab is untouched and the tree is freed within the reap's grace (`LANE_AGENT_REAP_S`, a GUESS knob of 15 minutes).

Decision (not dictated by the task line): a headless session is still marked on a host's pane where a host rule holds (its
dispatcher's, by `L7R_DISPATCHER`; a parker's; an interactive session of its tree) - that is FR-005c's design (feature 295, plan D6), and the task line's words, never marked on another's pane, are read as the inherited pane, the one the defect showed;
what a host rule finds is a session the stalled one works for, not a pane it merely started under.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T510 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T510 Approach (checklist part A)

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

### T511 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T511 Approach (checklist part A)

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

