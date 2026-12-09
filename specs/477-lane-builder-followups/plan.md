# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


### T01 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T10 to T10 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T11 to T11 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T12 to T12 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T14 to T14 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

<!-- plan-archive: T17 to T17 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

<!-- plan-archive: T20 to T20 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T21 to T21 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T23 to T23 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T24 to T24 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T26 to T26 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T28 to T28 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T29 to T29 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
### T31 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T31 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T32 to T32 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T35 to T35 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T36 to T36 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T40 to T40 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T42 to T42 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T43 to T43 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->

<!-- plan-archive: T54 to T54 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T55 to T55 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T58 to T58 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T60 to T60 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T61 to T61 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T63 to T63 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T65 to T65 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T66 to T66 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T69 to T69 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T70 to T70 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T71 to T71 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T72 to T72 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T74 to T74 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T75 to T75 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T76 to T76 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->

<!-- plan-archive: T83 to T83 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T91 to T91 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T95 to T95 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T102 to T102 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T104 to T104 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T106 to T106 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
### T122 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T122 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T123 to T123 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T125 to T125 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->

<!-- plan-archive: T128 to T128 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T129 to T129 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T130 to T130 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T135 to T135 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T136 to T136 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T137 to T137 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->

<!-- plan-archive: T139 to T139 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->

<!-- plan-archive: T146 to T146 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
<!-- plan-archive: T149 to T149 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
<!-- plan-archive: T154 to T154 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
### T151 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T151 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T158 to T206 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T309 (ask:pre-review-switch-blocks-old-ticks, ruled process-fault: the switch to review-tier builder refused 477 T307's tick)

- **Approach**: `make builder-brief`'s pool-log `brief` line records `tier` (`builder_brief.rs`'s `logged`); the tick's plan asks
  (CLEAR review, Approach block, a host's verdict) read the task's last brief line's tier (`tick/briefed.rs`); none reads as
  develop-to-main before T308's brief (2026-12-09T14:48:38Z, the first at builder), as builder from it on; the tier in force for a
  task no brief names. Red first: `tick/tests/briefed_tier.rs` failed on the old
  code, 1 failed of 1 (T05, briefed with no tier, refused), observed 2026-12-09, method: `make rust-test ONLY=`; green after, the
  task crate 540 passed, observed 2026-12-09, method: `make builder-checks`.

### T309 Approach (checklist part A)

1. **The goal, in the world.** A tier switch never refuses a tick for a review the task's brief told its builder not to ask.
2. **The constraints.** The arbiter's tooling_fix and the task line (no tier reads as develop-to-main).
3. **Where each comes from.** G: the ruling, 2026-12-09T14:50Z, in arbiter.jsonl. O: the test.
4. **Do they describe the world here?** Yes: T307's tick refused on the missing plan-review.json alone (check-2129).
5. **The order.** Before the blocked ticks, which the session runs once this lands.
6. **The exits.** Green: the test and the crate's suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `a_tick_asks_the_plan_review_only_of_a_task_briefed_at_builder`: pre-switch no-tier, staged and bundle briefs pass; builder, post-switch no-tier, re-briefed and unbriefed tasks refused.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** 477 T307's and the in-flight tasks' ticks no longer refused.

Decisions:
- The last brief naming the task decides (a re-brief across the switch is judged by its later block); a repair's brief counts.
- An unbriefed task (the session's own) is asked as the tier in force, not exempted.
- The seam for T311: this decides WHETHER the clause is asked (`refusal.rs`'s `later`); WHAT it judges stays `tick_gate_in`'s scope, which T311 narrows.

**Found and left?**
- The hand-in's Decisions-list and review-again asks still read the tier in force. Not fixed here: land crate, and plan.md has no md-size room for its stub. Not filed: the session files it.

**Performance work?** no

**Decided by a measurement?** no

### T308 (make request-split was run by hand: a request.md the session appends past the md-size bar reached staging whole)

- **Approach**: `make file-staged` - the one road the session's request.md edits take to `staging` under the tiers - now splits
  each changed `specs/<feature>/request.md` past the md-size bar (`archive::MD_BOUND`) before its commit, by
  `make request-split`'s own step (`l7r_shared::speckit::archive::request::write`, 477 T294), which stages the index and the new
  parts, so the filing's one commit takes them; a reply line names each request split and its parts
  (`rust/gate/crates/land/src/land/file_staged.rs`, `requests_split`). Red first: the new test
  (`file_staged/tests/request.rs`) failed on the old code, 1 failed of 1 (the request filed whole, past the bar, no split
  line), observed 2026-12-09, method: `make rust-test ONLY=`; green after, the land crate 683 passed, observed 2026-12-09, method: `make builder-checks`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T308 Approach (checklist part A)

1. **The goal, in the world.** No request.md the session files reaches `staging` past the md-size bar: the next lane gate's
   md-size stays green without a hand `make request-split`.
2. **The constraints.** The task line's own choice ("run the split when a commit or make file-staged finds a request.md over the
   bar"); 477 T294's split rules (the GM's words never cut, whole dated sections); 462 T626 (a filing commits only the
   coordinator's own paths - the parts are kept paths since T294).
3. **Where each comes from.** G: the task line, filed from the session's run of T294. O: the test below.
4. **Do they describe the world here?** Yes: under the tiers the session files request.md by `make file-staged`
   (`coordinator.rs` keeps request.md and its parts; its Edit of any other file is refused), so the filing sees every append.
5. **The order.** After 477 T294 (bbd7b2490d), which built the split.
6. **The exits.** Green: the test passes and the land crate's whole suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `a_filing_splits_a_request_past_the_md_size_bar_into_its_parts_and_files_them`: a request.md within the
   bar filed as it stands, nothing split; one past it filed as its index (under 20,000 bytes) and its parts in the one commit,
   `staging` at it, `request::full` reading back the whole text byte for byte, another agent's draft left alone.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane gate's md-size red on a request.md the session grew (483's, observed 2026-12-09, method: 477 T294's commit message, 21,532 bytes) no longer
    reaches `staging`.

Decisions:
- The split runs in `make file-staged`, not a commit hook or a new append target: every request.md the session writes reaches
  `staging` through the filing's commit step, and the split's step already stages what it writes, so the filing's commit carries
  the parts with no new path rule.
- Only a request.md the filing changes is split: an untouched one past the bar on its md-size baseline row (449's among them, observed 2026-12-09, method:
  `docs/settings/md-size-baseline.jsonl`) is not the filing's to move; once the session appends to one, its row would refuse the growth, so it is
  split then.
- `COMMITTED=1`, the held-tree door and the pages door commit nothing of the session's, so they split nothing.
- The Makefile's `file-staged` help line is left as it stands (its text is already the longest; the reply says the split); the
  land crate's CLAUDE.md gains the row.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T310 (make plan-delta refused every builder's plan review for open tasks filed with no plan section)

- **Approach**: `make plan-delta`'s feature 430 D5 check (`plan/lint.rs`'s `tasks_without_approach`) owed an Approach block of every open task of tasks.md. Past review-tier `builder`, `make task-add` files a task with no section at all (`task_add.rs`'s `stubless`, 484 T56), so every task filed before the trial's switch (477 T290) had none, and every builder's review at review-tier `builder` was refused for them. The check now owes the block only of an open task with a section of its own (a heading opening with its id, or a bundle heading listing it, `l7r_shared::plan_text::leading_tasks`); a task with no section owes its block when its builder writes the section, where `make decide`'s approach gate (`approach.rs`) already refuses a task's own missing block. Red-first: `an_open_task_with_no_section_of_its_own_owes_no_approach_block_yet` failed on the old code (1 of 27 `plan::lint` tests, `["T02", "T03", "T04"]` against `["T02"]`, observed 2026-12-09, method: `make rust-test CRATE=rust/gate/crates/plan ONLY=plan::lint::tests` on the old code); the three older tests whose owed tasks had no section now give them one.
- Built on: not on 477 T309's pool-log brief tier, which has not landed (b1 in flight). The section, not the brief's tier, decides here: a task briefed at review-tier `builder` writes its section and its block before `make decide`, and one briefed earlier or not yet briefed has no section for the check to judge, so no second reader of the pool log's brief lines is added and the check needs no change when T309 lands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the D5 check | pinned by the new lint test | this block | none | n/a |

### T310 Approach (checklist part A)

1. **The goal, in the world.** A builder at review-tier `builder` gets its plan review on its own section, never refused for another open task that has no section yet.
2. **The constraints.** Feature 430 D5 (a plan review is never dispatched on what a script can see); 484 T56 (no stub past review-tier `builder`); the round arbiter's ruling `ask:pre-review-switch-blocks-old-ticks` (a tier switch never applied retroactively to work briefed before it).
3. **Where each comes from.** O: T310's task line (the refusal observed by T308's builder); R: the ruling in 477's arbiter.jsonl; R: `task_add.rs`'s `stubless`.
4. **Do they describe the world here?** Yes: the four of the listed tasks read by `make plan-section` (T238, T296, T300, T307) each print "no section of its own", measured 2026-12-09 (make plan-section in this tree).
5. **The order.** Independent of 477 T309; lands before or after it.
6. **The exits.** Green: the new lint test and the plan crate's tests pass, and `make plan-delta F=477` no longer lists the sectionless tasks. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the one caller is `plan_delta` in `plan.rs`.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/plan` clean, the crates built on it compiled.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The check broke builders' plan reviews at review-tier `builder`: a wrong outcome, the refusal named tasks the reviewed builder had no part in.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T311 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T311 Approach (checklist part A)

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

### T313 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T313 Approach (checklist part A)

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

### T286 (477 T278's sweep reaches only a builder's own rows at its make builder-done; 43 left by ended builders predate it)

- **Approach**: the 43 rows removed once by hand, under the owed lock (`arbiter-owed.json.lock`, flock), each row's author
  checked live first (its transcript `agent-<by>.jsonl` written in the last hour: none, the newest 21 h idle, observed 2026-12-09, method: `stat` of each transcript). Red first: 43
  reversal rows, every one `by` set, 38 authors, oldest t=1795401656, newest 2026-12-08T17:44:59Z (all before T278 landed,
  2026-12-09T13:02Z), 6 on pool-tree paths (b1, b2, b4, b5) where an ungated `blocking()` (no `Who`) still counts them,
  observed 2026-12-09, method: `jq` over the file; after, `{}`, 0 rows. No code changes: the task line's "once, by hand".

### T286 Approach (checklist part A)

1. **The goal, in the world.** No reversal row of an ended builder in `arbiter-owed.json`.
2. **The constraints.** Only rows whose `by` names no live agent; the session's own rows (no `by`) and any live builder's kept.
3. **Where each comes from.** G: the task line. O: the file before and after (a copy kept as `477-t286-arbiter-owed.before.json`
   in the scratchpad).
4. **Do they describe the world here?** Yes: the file held exactly the 43 rows the task line counts, measured 2026-12-09 (`jq length`).
5. **The order.** After 477 T278 (904c3ad5be), so no new row of a handed-in builder stays.
6. **The exits.** Green: no stale row left. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`; a live author's row kept and reported.
7. **The search smell.** none.
8. **The budget.** One command.
9. **Done, measured.** `jq length` 43 before, 0 after, observed 2026-12-09.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The 43 rows, observed 2026-12-09, method: `jq length`.

Decisions:
- By hand, not a one-off sweep tool: the task line allows either and nothing re-runs it; the gap T278 leaves (a builder ending
  without its own make builder-done, a context-cap handoff or a kill) is the finding below.
- Live means a transcript written within the hour (a GUESS knob): no live-agent registry exists, and every author was 21 h or more idle, observed 2026-12-09, method: `stat` of each transcript.

**Found and left?**
- A builder that ends without its own make builder-done (a context-cap handoff, a kill) leaves its rows, the sweep never
  reaching them. Not fixed here: a sweep by liveness is new behavior past the task line. Filed as T312; no open task waits on it.
- plan.md stands past its md-size baseline (27,108 of 25,108 bytes before this section, observed 2026-12-09, method: `wc -c`), so
  every append here is md-size red; its roll-over is unfiled. Not fixed here: a roll-over tool past the task line. Not filed: plan.md
  takes no more appends; named to the session.

**Performance work?** no

**Decided by a measurement?** no

### T312 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T312 Approach (checklist part A)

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

