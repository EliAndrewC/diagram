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
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T337 to T337 moved to plan-done.md, 2026-12-10 (feature 375 FR-044) -->
### T340 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T340 Approach (checklist part A)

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

<!-- plan-archive: T341 to T341 moved to plan-done.md, 2026-12-10 (feature 375 FR-044) -->
### T339 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T339 Approach (checklist part A)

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


### T295 repair r437 (batch lane-372: the eject could not revert b6fd96bb7c, and the lane's real refusal was the audit register's: `FIRST_LINE_MAX` named by no entry)

- **Approach**: T295's change kept. The revert of b6fd96bb7c is resolved to staging's side, which holds T295 alone since 69970755bf
  ejected T332, so the repair lands no change to the guard, its suite, its guide line or its message rows. The lane's refusal
  (lane-372-1.log, lane-373-2.log: `audit-register: REFUSED - this delta adds a numeric constant FIRST_LINE_MAX
  (rust/guard/src/guards/pool_idle_hooks/amending.rs) that no entry under docs/process/audits/ names in a covers: line`) is
  answered by `docs/process/audits/spec-cycle-one-a-feature.md`, covering `amending.rs` and `FIRST_LINE_MAX`. Its measurement:
  the first line of all 227 spec-cycle and spec-amend transcripts under the container's `~/.claude/projects/*/*/subagents/` is
  665 to 9,872 bytes, median 1,888, so the 262,144-byte cap reads every prompt seen whole, 26 times the largest, measured
  2026-12-09 (`head -n1 | wc -c` over each transcript whose meta names the type). Red first: `l7r-gate check audit-register
  --range b6fd96bb7c~1 HEAD` refuses `FIRST_LINE_MAX` on the old register; `--delta` over this tree passes, 150 entries well
  formed, the delta's 2 mechanisms each named, measured 2026-12-09 (the two commands' output).
- Decisions:
  - **T295-R1** keep T295 and add the entry, not complete the revert: the eject's refusal was the register's alone, and the
    guard's own suite and crate were green at its hand-in (T295's section, archived).
  - **T295-R2** a new entry, not a `covers:` line on `pool-idle-queue.md` (the entry `pool_idle_hooks.rs` belongs to): that
    entry's measurement, falsifier and threshold are the builder queue's and say nothing of this cap, so an audit of it could
    never falsify the cap.
  - **T295-R3** the entry's threshold (1 prompt past the cap, or 1 second drafter running unescaped beside a first) and its
    30-day cadence are GUESS knobs.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** yes - `FIRST_LINE_MAX` kept at 262,144 on the 227 transcripts' first lines above, recorded in `docs/process/audits/spec-cycle-one-a-feature.md`

### T295 Approach (checklist part A)

1. **The goal, in the world.** T295's one-drafter-a-feature refusal lands with the audit entry the lane's register owes for its cap, so the batch's gate passes and the guard stays in force.
2. **The constraints.** The audit register (451 T259: every numeric constant a delta adds named by an entry's `covers:` line); the eject's rule that a revert touches only its change's own files; the brief's route (keep T295, add the entry).
3. **Where each comes from.** R: lane-372-1.log and lane-373-2.log's refusal; R: `rust/gate/crates/checks/src/checks/audit_register.rs`'s fields; O: the 227 drafter transcripts' first lines, observed 2026-12-09, method: `head -n1 | wc -c` over each.
4. **Do they describe the world here?** Yes: `--delta` over this tree names both mechanisms and passes, measured 2026-12-09 (`l7r-gate check audit-register --delta`).
5. **The order.** On staging's tip after 69970755bf (T332 ejected); before T332's rebuild.
6. **The exits.** Green: the register's delta check passes and the tree carries no change to T295's code. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The register's delta check passes, measured 2026-12-09 (`l7r-gate check audit-register --delta`).
10. **Before moving a constant.** `FIRST_LINE_MAX` is not moved: its value stands on the measurement above.
11. **Before fitting things into room.** n/a

### T342 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T342 Approach (checklist part A)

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

### T332 (spec-fidelity's plan review of 477 T295, 2026-12-09: a SendMessage resuming a finished spec-cycle is no Agent dispatch, so T295's guard never met it while another drafter of its feature ran)

- **Approach**: `rust/guard/src/guards/pool_idle_hooks/amending.rs` (477 T295's guard) reads a second call: the session's `SendMessage` (no `agent_id`) whose `to` is an agent id with a meta file in the session's subagents directory naming a `spec-cycle` or `spec-amend`; its feature is the one that agent's transcript's first prompt names (T295's four forms), and the call is refused while another drafter of that feature runs (T295's running read, the resumed agent itself left out), naming the running one; `SPEC_CYCLE_OK="<why>"` in the message escapes, recorded. The Agent path is unchanged, its wording too. Red-first: the suite's two refusal cases of the resume (the refusal, the bare escape) failed on the old guard (rc 0; 106 passed, 2 failed, 2026-12-09); 108 of 108 now (`make guard-messages SUITE=pool-idle-hooks`, 2026-12-09), and `pool_idle_hooks::amending`'s new Rust test with them (`make builder-checks CRATE=rust/guard`, 1,032 of 1,032, 2026-12-09). TIME: on the coordinator's session (some 12,500 subagent files) a `SendMessage` to a finished spec-cycle took 57 to 80 ms through the suite's shim (115 ms on the first, cold run) against 39 to 49 ms for one to an id with no meta, which reads one absent file, measured 2026-12-09 (5 runs each, `date +%s%N` around `tests/hooks/pool-idle-hooks.sh pretool` with the session's own transcript path): about 30 ms, as T295's, paid only on a resume of a drafter.
- Decisions:
  - **T332-D1** the target is `to` read as an agent id (its `agent-<to>.meta.json`); a name, a session address or an id with no meta passes unread past one file open. The coordinator's session addressed its subagents by raw id in every `SendMessage` (its other sends named other sessions), observed 2026-12-09, method: the `to` values of its transcript's `SendMessage` calls listed; a subagent meta carries no name to resolve one by.
  - **T332-D2** the resumed agent is left out of the running set, finished or not: resuming the one drafter of a feature is never a second drafter; any other running drafter of the feature refuses it.
  - **T332-D3** the same escape token as T295, read from the message, since a `SendMessage` has no prompt; the refusal's last sentence says "To resume it anyway: a message line" in place of "To dispatch one anyway: a prompt line", and names the resume as `resuming <type> <id>` (message-check PASS, key d2ec994be1acc437).
- **Repair r440** (batch lane-373, refusal): T332's change (2330c5ecaa) restored whole on staging's tip, which holds repair r437 (a8bbd8af4b). The lane's one refusal (lane-373-1.log) was the audit register's on `FIRST_LINE_MAX`, a constant of 477 T295 (b6fd96bb7c) in the same batch; T332's own commit adds none (`l7r-gate check audit-register --range 2330c5ecaa~1 2330c5ecaa`: 0 items). Red first: `--range b6fd96bb7c~1 2330c5ecaa` on the register as it stood refuses `FIRST_LINE_MAX`; `--delta` over this tree passes, 150 entries well formed, its 2 mechanisms each named by r437's `docs/process/audits/spec-cycle-one-a-feature.md`, measured 2026-12-09 (the commands' output). `make quick`'s check-process-idents shows none owed (it has no audit-register step); `make builder-checks CRATE=rust/guard` and `make guard-messages SUITE=pool-idle-hooks` (26 wordings) clean. The plan conflict resolved to staging's side, this section added whole.
  - **T332-R1** restore the change unaltered, not re-cut it: the refusal named no line of T332's, and r437's entry answers it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the resume refusal | pinned by `pool_idle_hooks::amending::tests` and the suite's T332 cases | n/a (a guard) | none | `SPEC_CYCLE_OK="<why>"` in the message |

### T332 Approach (checklist part A)

1. **The goal, in the world.** One drafter a feature's `specs/` directory at a time, whichever way the session sets the second to work: a dispatch (T295) or a resume.
2. **The constraints.** 477 T295's guard, its running read and escape; `.claude/agents/spec-cycle.md` (the session's one dispatch an amendment); the brief's bound on the guard's time, about T295's 30 ms (a GUESS bound, the brief's).
3. **Where each comes from.** R: the task line and the brief's notes; R: T295's plan section and report; O: the coordinator session's `SendMessage` targets and a spec-cycle's meta file, observed 2026-12-09, method: read in its transcript and subagents directory.
4. **Do they describe the world here?** Yes: a subagent send's `to` is the raw agent id in the coordinator's session, and a spec-cycle's meta holds `agentType` and `finished`, observed 2026-12-09 (above).
5. **The order.** After 477 T295 (on the base); before none.
6. **The exits.** Green: the suite's resume refusal cases red on the old guard and green on the new, the crate whole clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The suite 108 of 108 and `make builder-checks CRATE=rust/guard` 1,032 of 1,032 (2026-12-09); the read's cost some 30 ms on a resume of a drafter, measured 2026-12-09 (above).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: a resumed drafter and a running one would draft in one feature's spec directory, as 483's two did on 2026-12-09; the fix refuses the resume beside a running drafter.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

