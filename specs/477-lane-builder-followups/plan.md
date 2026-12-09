# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/03-t308-to-t310.md`
- `plan/04-t312-to-t319.md`
- `plan/05-t326.md`
- `plan/06-t323-to-t325.md`
- `plan/07-t322-to-t327.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T328 (the open plan's writers roll it over themselves at the md-size bar)

- **Approach**: 477 T238 built the roll-over (`l7r_shared::speckit::archive::plan_parts`) and `make plan-split`, run by hand; 477's plan.md reached 48,580 bytes on staging against its 25,108-byte row (measured 2026-12-09 (wc -c, T238's report)) and reddened every lane batch (ask:lane-370-stuck-on-rows-naming-no-change). Now each writer that appends to a plan rolls it over itself: (1) `make task-add` (`task_add.rs`'s `rolled`) rolls the plan over BEFORE its section goes in, where the section's bytes would carry plan.md past `MD_BOUND` (`plan_parts::write_room`, a new `split_room` under `split`), so the stub lands in plan.md and its withdrawal still finds it there; `wrote.rs` names the new parts among the filing's records. (2) A builder's section is written by hand, so the hand-in (`land`'s `hand_in/plan.rs`) rolls the feature's plan over after the apply onto the base and before the first pass, the parts in the commit. (3) `make file-staged` (`file_staged/rolled.rs`) rolls each plan.md it commits past the bar over, as it splits a request.md (477 T308); a staged roll-over task-add made is spared step 1's staged-path refusal where the index's plan read whole equals HEAD's, and `sections.rs`'s task-add test reads the plan whole on both sides. (4) `docs/settings/md-rolling.jsonl`'s plan.md row rolls true (477 T328); md-size's rolling refusal of a plan names `make plan-split`. Red-first measured on the old code below.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| task-add rolls over before its section | `task_add::tests::md_size::at_the_builder_s_review_tier_a_filing_rolls_a_plan_near_the_bar_over_into_its_parts_first`: old code 3 passed, 1 failed, measured 2026-12-09 (make rust-test ONLY=) (refused, quick's bar stand-in red) | n/a (tooling) | none | `make plan-split` by hand |
| file-staged rolls over and files a task-add roll-over | `file_staged::tests::plan` (2 tests): old code 0 passed, 2 failed, measured 2026-12-09 (make rust-test ONLY=) (filed whole with no line; a staged roll-over refused as unfinished work) | n/a | none | `make plan-split`, then file |
| the hand-in rolls over | `hand_in::tests::plan`: old code 0 passed, 1 failed, measured 2026-12-09 (make rust-test ONLY=) (committed past the bar, no line) | n/a | none | `make plan-split` in the tree |

### T328 Approach (checklist part A)

1. **The goal, in the world.** No feature's plan.md grows past the md-size bar through its tools: task-add, a builder's hand-in and a filing each start the next part at the bar, so no lane batch is reddened by a plan.
2. **The constraints.** 477 T238's plan_parts (the plan never changed by the cut, read back whole by `full`); md-size's rolling rule (484 T40); file-staged's step 1 refusal of a staged path somebody began (464 T95).
3. **Where each comes from.** O: 477's plan.md 48,580 bytes on staging, measured 2026-12-09 (wc -c, T238's report); G: the task line (T238's remainder, the session's filing).
4. **Do they describe the world here?** Yes, measured 2026-12-09 (grep of the writers of plan.md in rust/gate/crates/task and land): the three appending writers of a plan are task-add (its stub, a SECTION= file, PERF=1), a builder's own edit (handed in) and the session's filings; the tick's late split writes tasks.md alone (`tick/late.rs`), so it rolls no plan.
5. **The order.** After T238 (landed on staging, 92b096e834). T329 (the readers outside the plan crate) was to land first per T238's review note 3, measured 2026-12-09 (T238's report); this task now rolls any feature's plan past the bar, so that reader gap spreads to the next feature whose plan passes 20,000 bytes - said to the session.
6. **The exits.** Green: the three red-first tests and the shared `write_room` test pass, `make builder-checks` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above turn green (task-add 4 of 4, file-staged 2 of 2, hand-in 1 of 1), and md-size reads the plan row as rolling.
10. **Before moving a constant.** n/a: KEEP and FILL stand as T238 set them.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A session or lane reader sees no md-size red on a feature's plan.md after a filing or a hand-in, and a filing past the bar names its new parts.

**Found and left?**
- Not fixed here: the tasks file's roll-over, the task line's last clause, needs a parts format and a whole-file reader for every reader of it (the tick, builder_queue, policy, the carry's tasks_union), the size of T238 itself, so its md-rolling row stays false (observed 2026-12-09, method: T238's own census of plan readers and a grep of tasks.md reads in rust/gate/crates). Filed as T330; lands before T151.
- Not fixed here: until T329 lands, a plan any writer rolls over is read whole only by the plan crate and the tick (T238's review note 3). Filed as T329; lands before T151.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: T329 to T329 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
### T238 (477's plan.md stood past its md-size row, every section an open task's, and every lane batch failed make done's preflight on it: ask:lane-370-stuck-on-rows-naming-no-change)

- **Approach**: the open plan rolls over into parts. `l7r_shared::speckit::archive::plan_parts` (beside the request's split, 477 T294)
  moves a plan's oldest open task runs (a task's `##`/`###` headings, whole), byte for byte, into `plan/<nn>-<first> to <last>.md`,
  each written within half the bar, until plan.md stands within half the bar (`KEEP` and `FILL`, GUESS knobs); plan.md lists the parts where they stood, between two
  comment lines, and its newer sections follow. `full` reads the plan back exactly as it stood unsplit (477's: equal, measured 2026-12-09
  (the split's text joined back and compared with HEAD's plan.md)). Readers: the plan crate's one read of a plan.md (`once::read`) reads it whole, so `make plan-section`,
  `make plan-delta`, `make decide`, the verdict's record and the review cut read the parts; the push reads its reference's and its
  base's parts by `full_with` over `git show`; the tick's section lookup, its id census and its built-inside stub removal read
  them. The writer: the tick's archive takes a finished section from the file holding it, then `tidy` drops an emptied part.
  `make plan-split F=` runs it; the md-size refusal of a plan.md names it; md-rolling.jsonl rows 7-8 name 477 T238. Red-first:
  0 of 3 plan tests passed on the old readers (plan-delta owed 9 moved blocks; plan-section found no moved section; the archive
  moved none), 0 of 1 tick test on the old tick.rs.

### T238 Approach (checklist part A)

1. **The goal, in the world.** 477's plan.md within its md-size row, every lane batch past make done's preflight on it.
2. **The constraints.** The ruling's release condition: make plan-delta owes nothing beyond the moved blocks; md-size's bar.
3. **Where each comes from.** R: arbiter.jsonl's ruling on ask:lane-370-stuck-on-rows-naming-no-change; O: plan.md 40,984 bytes, measured 2026-12-09 (wc -c).
4. **Do they describe the world here?** plan.md 40,984 bytes before and 8,728 after the split, measured 2026-12-09 (wc -c); make plan-delta F=477 owes nothing, measured 2026-12-09 (its run).
5. **The order.** Lands before T328 and T329, which build on plan_parts.
6. **The exits.** Green: make quick's md-size passes 477's plan.md at develop's tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** plan.md 8,728 bytes on the split (before the two filings' stubs), its parts 2,594 to 9,169 bytes, measured 2026-12-09 (wc -c).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of plan.md alone misses a section in a part: 48 Rust files name plan.md, observed 2026-12-09, method: grep -rln of `"plan.md"` over rust/ outside tests; those beyond the plan crate and the tick are T329's.

**Found and left?**
- Not fixed here: the readers outside the plan crate and the tick (the read guard, the plan hold, the carry and take-tip merges, task-add's in-flight take, task-withdraw's stub removal, and others) read plan.md alone and miss a section in a part - the brief's smallest part first. Filed as T329; lands before T328.
- Not fixed here: make task-add and the tick's late split do not roll over on their own yet (plan.md may grow past its row again until `make plan-split` is run) - the brief's smallest part first. Filed as T328; lands before T151.

**Performance work?** no

**Decided by a measurement?** no

### T330 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T330 Approach (checklist part A)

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

### T331 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T331 Approach (checklist part A)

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

### T295 (on 2026-12-09 a SendMessage resumed 483's spec-cycle, its notice repeated an old round-1 stop, and the session dispatched a second spec-cycle on 483; the two drafters met in specs/483-process-ident-format/)

- **Approach**: `rust/guard/src/guards/pool_idle_hooks/amending.rs`, called from `pool-idle-hooks`' PreToolUse beside 477 T216's `twice.rs`: the session's `Agent` dispatch (no `agent_id`) of `spec-cycle` or `spec-amend` whose prompt names a feature (`FEATURE=<n>`, `SPECIFY_FEATURE=<n>-`, `Feature <n>` or `specs/<n>-`, the first form found) is refused while a `spec-cycle` or `spec-amend` of the session on that feature runs, naming its agent id, type, description and the age of its last write; `SPEC_CYCLE_OK="<why>"` in the prompt escapes, recorded. RUNNING is read from the session's subagents directory: a meta file (`agent-<id>.meta.json`) with no `"finished": true` and a transcript moved within `WINDOW_S`. The harness writes `finished` when an agent stops and drops it when a `SendMessage` resumes it - observed 2026-12-09 on a probe agent (haiku), its meta read while it ran, after it stopped, while a `SendMessage` resumed it and after that stop. The live case on the record: 483's spec-cycle abb4c436946c34944 ran 13:16Z to 14:09Z, resumed turn by turn, and wrote its transcript at 13:51:33Z; the second, a961ed2cc3f8db4ef, was dispatched at 13:51:35Z and committed d1f78d3de2 at 13:55:39Z (observed 2026-12-09, method: the coordinator session's subagent metas and transcripts' timestamps, `git show -s`). Red-first: the suite's three refusal cases failed on the old guard (rc 0, 97 passed, 3 failed); 100 of 100 now, and the 4 Rust tests of `pool_idle_hooks::amending` pass (`make builder-checks CRATE=rust/guard`, 1,030 of 1,030, 2026-12-09). TIME: on the coordinator's session (12,477 subagent files) a spec-cycle dispatch took 64 to 74 ms through the suite's shim against 38 to 42 ms for a `spec-fidelity` dispatch that reads nothing, so the reading costs some 30 ms, paid only on a spec-cycle or spec-amend dispatch, measured 2026-12-09 (5 and 3 runs, `date +%s%N` around `tests/hooks/pool-idle-hooks.sh pretool` with the session's own transcript path).
- Decisions:
  - **T295-D1** home: `pool-idle-hooks`, already PreToolUse on every tool and the home of 477 T216's one-tier-cycle-a-batch refusal, which this task's line names as its model; `coordinator_hooks` matches no `Agent` call, so it would need a new hook entry.
  - **T295-D2** running is the meta's `finished` flag, not the session transcript's notices: the live case's notice is what misled the session, and the flag tracks a resume (above).
  - **T295-D3** `WINDOW_S` 3,600 s, a GUESS knob (`PROCESS: GUESS`): an agent killed with its session never writes `finished` (16 of the coordinator session's 6,238 metas lack it, the oldest from 2026-11-17, observed 2026-12-09); an hour passes the spec-cycle's own 45-minute ceiling on a child's silence.
  - **T295-D4** the session's dispatches only: a spec-cycle's own spec-amend is dispatched from the cycle (its payload carries `agent_id`) and must pass; a spec-amend dispatched by the session beside a running cycle is refused, since it drafts in the same directory.
  - **T295-D5** the escape's form in the refusal is `TOKEN="<why>"`, the form and floor of the shared bare-escape text (`shared::escape::no_reason`), on message-check's FIDELITY fail of the first wording's `TOKEN: <why, two words or more>`; the parser takes both.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the refusal | pinned by `pool_idle_hooks::amending::tests` and the suite's spec-cycle cases | n/a (a guard) | none | `SPEC_CYCLE_OK="<why>"` |

### T295 Approach (checklist part A)

1. **The goal, in the world.** One drafter a feature's `specs/` directory at a time: the session cannot start a second spec-cycle on a feature whose cycle still runs.
2. **The constraints.** 477 T216 (the tier-cycle twin); `.claude/agents/spec-cycle.md` (the session's ONE dispatch an amendment, its spec-amend its own); the brief's bound on the guard's time, well under 0.1 s (a GUESS bound, the brief's).
3. **Where each comes from.** R: the task line and the brief's notes; R: the tier-cycle twin's `twice.rs`; O: the probe agent's meta and the live case's metas and transcripts, observed 2026-12-09, method: reading them in the coordinator session's subagents directory.
4. **Do they describe the world here?** Yes: the meta's flag tracks a run and a resumed run, measured 2026-12-09 (the probe agent's meta read during and after each). The live case's first agent was mid-turn 2 s before the second dispatch, measured 2026-12-09 (its transcript's last timestamp against the second agent's first).
5. **The order.** After 477 T216 (on the base); before none.
6. **The exits.** Green: the suite's refusal cases red on the old guard and green on the new, the crate whole clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The suite 100 of 100 and `make builder-checks CRATE=rust/guard` 1,030 of 1,030 (2026-12-09); the read's cost some 30 ms on the coordinator's 12,477-file directory, measured 2026-12-09 (above).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: two drafters committed into one feature's spec directory, one backing off (483, 2026-12-09); the fix refuses the second dispatch.

**Found and left?**

- a `SendMessage` resuming a finished spec-cycle on a feature while another spec-cycle on it runs passes: this guard reads `Agent` dispatches alone (the plan review's note on this section). Not fixed here: it reads another tool's call, a second operation past the task line's dispatch. Filed as T332; lands before T307.

**Performance work?** no

**Decided by a measurement?** no

### T332 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T332 Approach (checklist part A)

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

