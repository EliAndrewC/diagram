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
- `plan/31-t396.md`
- `plan/32-t397.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T398 to T398 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->

### T401 (477 T400's report: the soft cap's pool pause of 2026-12-10T00:18:39Z still stood after the GM raised the cap)

- **Approach**: `make pool-pause SOFT_CAP=1` (`rust/gate/crates/task/src/pool_hold.rs`'s `pause_with`) reads the session's own usage
  reading (`latest-<CLAUDE_CODE_SESSION_ID>.json` under `USAGE_CAP_DIR` or `~/.claude/usage-cap`, a reset week read as none) and
  its account's cap in force (`caps.json`, 90 where it names none), refuses where there is no live reading or the figure is under
  the cap, and records `"soft_cap": {"account", "usage", "cap"}` in the pause (`rust/guard/shared/src/pool_hold/soft_cap.rs`,
  `Pause::soft_cap`); with no `REASON=` its reason is written for it. `shared::pool_hold::paused` - every reader: the pool-idle Stop,
  the lane's offers, a filing's hold, `make pool-hold`'s list - reads a soft cap's pause as none once its account's cap in force is
  above the figure it was made at; the coordinator's Stop (`rust/guard/src/guards/pool_idle_hooks/paused.rs`, moved out of
  `pool_idle_hooks.rs`) takes it out of the file with `lift_raised` and says so once - ending the block where a rule holds the
  Stop, else printed - recorded `soft-cap-lifted`. Every other write of the hold's file keeps the stored pause whole (`stored`),
  and a run list's lifted pause carries its record too (`run.rs`, `pause_as`). `event_log_hooks/soft_cap.rs` now uses the one
  copy of `cap_dir`, `safe` and `object`. Red first (observed 2026-12-12, method: `make rust-test ONLY=` on each module, the lift
  stubbed to the old behavior): `pool_hold::tests` 7 passed 1 failed (at cap 85 the pause still stood), the task crate's
  `pool_hold::tests` 4 passed 1 failed, the guard's `pool_idle_hooks::tests::unwoken` 4 passed 1 failed (no lift said); all pass
  now. The guard's suite gains the case (`tests/hooks/test-pool-idle-hooks.sh`: paused at cap 60, lifted at 85, said once).
- **Decision**: the pause reads the cap and figure itself (`SOFT_CAP=1`), not a `CAP=<pct>` the session types. WHY: the hook's
  own state is the source, and a typed figure can be wrong; the refusal under the cap keeps a non-cap pause off this route.
- **Decision**: it lifts when the cap in force is above the 7-day figure the pause was made at (the brief's rule), not the live
  figure. WHY: the literal ask; where the live figure is past a raised cap, the hook's wind-down fires again (its `warned` mark is
  per cap) and the session pauses again.
- **Decision**: a pause made with `REASON=` alone - the GM's stop - records no cap and never lifts itself.
- **Decision**: the standing pause of 2026-12-10T00:18:39Z is the soft cap's but was made with `REASON=` before this, so it
  records no cap and no reader can lift it; its reason names 60% and the cap is 85% (observed 2026-12-12, method:
  `pool-hold.json`'s reason and `caps.json` read). Clearing it is a step of T401's landing, the coordinating session's: once
  T401 lands, `make pool-resume`, its line recorded in the landing. WHY: a builder does not end the coordinator's pause (477
  T400's report left it to the session and the GM), and a pause made again with `SOFT_CAP=1` is refused while the figure is
  under the cap in force, so that is no route. Named in T401's report's FOR THE SESSION.
- **Decision**: every reader sees the lift at once (a pure read in `paused`); only the coordinator's Stop writes the file, so the
  line is said once and recorded. WHY: the lane's runner would otherwise hand out nothing until the coordinator next stopped.
- **Decision**: `DEFAULT_CAP` 90 mirrors `usage_cap.py`'s own default, cited `PROCESS: NONE` (the user's hook's value, read, no
  setting of the project's); `usage_cap.py` is read and never written.
- **Decision**: the lift's line reads "pool-idle: the weekly soft cap's pause lifted (the cap now <N>%); handouts resume" - the
  first draft's old cap, figure, time and task id cut by `message-check` (key 7f1199f213b7731f FAIL on brevity; the cut 4a7c5b4f1c115049 PASS).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the pause records its cap | the task crate's `the_soft_cap_s_pause_records_its_reading_and_lifts_itself`, red first (4 passed 1 failed, observed 2026-12-12) | n/a | n/a | none |
| every reader sees the lift | `a_soft_cap_pause_lifts_itself_once_the_cap_passes_its_usage`, red first (7 passed 1 failed, observed 2026-12-12) | n/a | n/a | none |
| the Stop says it once | `a_soft_cap_pause_is_lifted_at_the_stop_once_the_cap_passes_its_usage`, red first (4 passed 1 failed, observed 2026-12-12); the suite's case | n/a | n/a | none |
| the crates and messages | `make builder-checks CRATE="rust/guard/shared rust/guard rust/gate/crates/task"` green, `make guard-messages SUITE=pool-idle-hooks` green (28 wordings), observed 2026-12-12 | n/a | n/a | none |

### T401 Approach (checklist part A)

1. **The goal, in the world.** A pause the soft cap made lifts itself once the GM raises that account's cap above the figure it
   was made at, said once; a pause the GM made stands until `make pool-resume`.
2. **The constraints.** 468 T140's pause (handouts stopped, filings held); 477 T400 (the wake layers hold under any pause); the
   brief: `~/.claude/hooks/usage_cap.py` and its state are the user's, read and never written; every new setting a `PROCESS:`
   citation.
3. **Where each comes from.** O: 477 T400's report (the standing pause, read 2026-12-12); G: the brief's note (the lift rule, the
   GM's pause never lifting); R: `usage_cap.py`'s `_soft_cap`, `_live_pct` and its state files.
4. **Do they describe the world here?** Yes: `pool-hold.json`'s pause holds a reason alone (observed 2026-12-12, method: read
   the file), and `caps.json` holds a cap per account (observed 2026-12-12, method: read the file).
5. **The order.** After 477 T400; before T404.
6. **The exits.** Green: the three red-first tests passing, the suite's case, `make builder-checks` and `make guard-messages`;
   at the landing, the session's `make pool-resume` of the 2026-12-10T00:18:39Z pause, recorded. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests green, `make builder-checks` and `make guard-messages SUITE=pool-idle-hooks` green;
   after the landing, `make pool-hold` lists no pause.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: a pause made for the soft cap keeps handouts stopped after the GM raises the cap, so no
   builder is briefed while he wants work - a wrong outcome, not a difference (constitution XIV).

**Found and left?**
- A soft cap's pause does not lift when its week resets: the figure falls and the hook's wind-down stops, but the pause stands
  until `make pool-resume`, handouts stopped. Not fixed here: the brief asks the raise alone, and the reset is a second trigger
  with its own record. Filed as T404; lands after T401.

**Performance work?** no

**Decided by a measurement?** no

### T402 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T402 Approach (checklist part A)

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

### T403 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T403 Approach (checklist part A)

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

### T405 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T405 Approach (checklist part A)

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

### T404 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T404 Approach (checklist part A)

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

