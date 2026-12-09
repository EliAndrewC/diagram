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

<!-- plan-archive: T158 to T309 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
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

<!-- plan-archive: T311 to T311 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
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

<!-- plan-archive: T286 to T286 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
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

### T314 (the lane runner formed no batch 14:35Z-15:56Z on 2026-12-09 with 18 hand-ins waiting, and logged no reason)

- **Approach**: the cause read from `/diagram/.git/l7r-lane/lane.jsonl` (lines of 2026-12-09T13:00Z-16:00Z, read 2026-12-09 16:10Z) against the batch step (`runner/run.rs`'s `step`, `snapshot.rs`'s `step`, `bring.rs`'s `outrun`) and git's ancestry of the tips it names. Two states, one after the other, neither said:
  - 14:35:39Z-15:14:58Z (39.3 min, measured 2026-12-09 (lane.jsonl's line times)): `snapshot.rs`'s `main_in_flight` (468 T136, T150) - lane-368's push took main to c08b459c9a, its take-main conflicted (r430), develop 782133b16e and before did not hold main and did not merge clean with it (`git merge-tree` exit 1), and `staging` held main from r430's hand-in (14:48:55Z, cec254c3ee) - until check-2131 promoted develop to ed146e782e (holds c08b459c9a, merges clean). By design, but silent; to 14:48:55Z `quiet`'s 477 T30 rule held too, r430's entry keyed `main-<main>` as a base red's is.
  - 15:14:58Z-15:56:17Z: a defect. Each step took 2.9 to 6.5 minutes, measured 2026-12-09 (lane.jsonl's line times), from the runner's `start` line to its `rebuild` line at `outrun` (15:23:15-15:28:06, 15:28:38-15:35:07, 15:39:36-15:44:38, 15:44:50-15:47:47, 15:48:20-15:52:56, 15:53:23-15:56:17); the correctness tier promoted develop, the tools' ref, inside each (check-2133 to check-2146), so each compare found the tool moved and the runner started again with its batch unformed - six restarts; the hand stop at 15:39:33Z changed nothing, and lane-369 formed at 15:56:17Z only because no promotion fell in that step.
  - The fix: `bring.rs`'s `current` reads at the step's start whether the runner's build id (clean) is of the tools' ref's tip - one `rev-parse` - and `outrun` asks no compare where it was; a build behind is compared at the batch as before, so a runner started again forms on its first step. New `declines.rs`: every state the step declines a batch in while hand-ins wait writes one `declines` line (`why`, `at`), once a state, `cleared` when it ends with no batch; past `OWED_S` (900 s, GUESS, `PROCESS: GUESS`) one `owed` line `declines` the session wakes on; `make lane` prints the standing one. `quiet` and `main_in_flight` return their reasons; the event is registered in `l7r_shared::lane_log::write::EVENTS` and data-model.md.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a (tooling) | n/a | n/a | n/a | n/a |

### T314 Approach (checklist part A)

1. **The goal, in the world.** A runner with hand-ins waiting forms a batch as soon as the step can, and when it cannot, `lane.jsonl` and `make lane` say why, and the session is woken once a reason has stood `OWED_S` (GUESS).
2. **The constraints.** 461 T153 (the batch served by the tree's build), 468 T136/T150 (no batch over a taking of main in flight), the lane log's one event list (`lane_log::write::EVENTS`), data-model.md.
3. **Where each comes from.** G: the session's brief (every declining state writes its reason line and an owed line past about a quarter hour). O: the lane log's lines of 2026-12-09 above. R: none.
4. **Do they describe the world here?** Yes: every interval above is a pair of lines of the log; ancestry by `git merge-base --is-ancestor` and `git merge-tree` over develop's tips 782133b16e..46ad4b67d8.
5. **The order.** After 477 T315 (develop 76dfd2f5f4); no task waits on it.
6. **The exits.** Green: the red-first test forms the batch and `make builder-checks` is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `runner::run::tests::outrun`'s `a_runner_current_as_its_step_begins_forms_the_batch_though_the_tool_moved_during_the_step`: red on the code before (`Ok(false)`, 1 of 6 failed with the step-start reading disabled), green after; `a_decline_is_said_once_and_owed_once_past_its_bound` and the hold test's `declines` line.
10. **Before moving a constant.** n/a: `OWED_S` is new (GUESS: a batch forms 1.5-2.4 min after the step can; the tier's slowest run that day 15.4 min, check-2130 - measured 2026-12-09 (lane.jsonl's line times)).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane's runner lost 41 minutes (15:15Z-15:56Z, measured 2026-12-09 (lane.jsonl's line times)) of landings to restarts with 18 hand-ins waiting, and a further 40 minutes (measured 2026-12-09, the same lines) of waiting on the tier said nothing; after it, a promotion during a step no longer discards it, and each wait is said.

**Found and left?**

- the snapshot step's 477 T30 quiet rule reads an open take-main repair's entry (keyed `main-<origin/main>`, as a base red's is) as a base red's and holds the batch until it is answered, even where develop merges clean with main, which `main_in_flight` (468 T136) forms at once: a batch held back up to the repair's life (r430: 13.4 min, measured 2026-12-09 (lane.jsonl and builder-pool.log's line times), where it coincided with `main_in_flight`, so nothing was lost that day); its `declines` line now names the repair. Not fixed here: it changes which repairs hold the step, a rule of its own beyond this task's reason lines. Filed as T318; lands before T151.

**Performance work?** no - a defect fixed (landings lost to restarts), not a speed-up.

**Decided by a measurement?** no

<!-- plan-archive: T315 to T317 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T299 (finished-run's Stop counted a running spec-cycle agent's `make wait-reply` runs as the session's own)

- **Approach**: the defect was not in finished-run's attribution but in the transcript reading it asks (`set_down_hooks::still_running`,
  `rust/guard/shared/src/guards/set_down_hooks/last_words.rs`): every run was attributed to its starter `abb4c436946c34944`, a
  spec-cycle agent, by its launch line's `by` (observed 2026-12-09, method: `<common .git>/l7r-events/*.jsonl`, `"make":"wait-reply"`
  lines from 13:42:13Z), but the agent read as finished. Its "finished" notice was enqueued at 13:50:53.452, the session resumed it
  by SendMessage at 13:51:18.813, and the harness wrote the notice's dequeue (`queue-operation` `remove`, 13:51:21.363) and its
  mid-turn delivery (`attachment` `queued_command`, stamped 13:50:53.452) AFTER the resume (transcript lines 441612-441640,
  observed 2026-12-09, method: the coordinator transcript `c6fd72d1-...jsonl`); read in file order its last word was that stale
  "finished", so each live `make wait-reply` it started was a stopped agent's run and the Stop was refused (13:52:23Z, 13:57:26Z,
  14:06:35Z, 14:08:23Z, 14:09:18Z, observed 2026-12-09, method: `~/.claude/guard-log/20261209T1*.json`, rule `run-still-going`).
  Both readings now take each id's latest word by its record's own top-level `timestamp` and skip a queue's bookkeeping lines
  (every operation but `enqueue`); a record with no time keeps file order. `read_in_order` and `Read` moved from
  `set_down_hooks.rs` (at the 1,000-line bar) into `last_words.rs`. Red first: `tests/late_notice.rs`'s
  `a_notice_enqueued_before_a_resume_and_delivered_after_it_ends_nothing` failed on the old code, 1 failed of 3 (left
  `(false, false)`, right `(true, true)`), observed 2026-12-09, method: `make rust-test ONLY=`; green after, the shared crate 1,118
  passed and its 33 dependents checked, observed 2026-12-09, method: `make builder-checks`. Replayed on the coordinator's transcript
  cut at line 441,700 (13:57Z, 766 MB): the agent reads running, the end-read 1 MB in 1-18 ms (observed 2026-12-09, method: a
  scratch test, removed).

### T299 Approach (checklist part A)

1. **The goal, in the world.** The coordinator's Stop is not refused over a `make` run a still-running subagent of the session
   started (a spec-cycle's `make wait-reply`), and still refused over one the session itself started and nothing will wake it for.
2. **The constraints.** The task line ("skip runs whose ancestor is a live subagent of the session"); the guard's real case kept
   (the brief); 477 T288's cheap Stop (the brief: ~1.3 s, observed 2026-12-09, method: 477 T288's commit message), 451 T65's reading rules (resume is a launch, interim notices).
3. **Where each comes from.** G: the task line and brief. O: the guard log's five fires and the transcript lines above.
4. **Do they describe the world here?** Yes: the starter was already found by the event log's `by`; the run was refused only
   because the live agent read as stopped, so making it read as running is the task line's skip, through the existing rule.
5. **The order.** After 477 T288 (68f4257ba9), whose end-reading this extends.
6. **The exits.** Green: the new tests, the shared crate whole and finished-run's own tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `late_notice.rs`: the measured order reads running by both readings, and the resumed run's own later end
   ends it; a delivered notice is read back only to its enqueue (under half the file); an untimed notice keeps file order.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The five refusals of 2026-12-09 replay as a running agent (the replay above).

Decisions:
- Fixed in the shared transcript reading, not by a new skip in finished-run: the attribution (`Starter::Builder` for a running
  agent of any type) was right, the agent's liveness was misread, and the same misreading fed the idle check's `running` and
  the pool-idle wait's `launched.rs`.
- Order by the record's own top-level `timestamp` (parsed with `serde_json` only on a line holding an event), not by text match of
  a delivery to its enqueue: 164 of 6,903 deliveries in the coordinator's transcript match no enqueue's text exactly (observed
  2026-12-09, method: a scratch count).
- The harness meta's `finished` flag was not used: it is undocumented, and whether a resume clears it is unmeasured.
- The end-read reads past an id's first word from the end only when that word is a notice with a time, back to the id's word
  before it (its enqueue, milliseconds earlier), so 477 T288's bound holds; a launch is never written late and ends the read.
- No new setting: `QUEUED` is the harness's line shape, not a knob.

**Found and left?** none

**Performance work?** no

### T296 (the trial's five figures ran as a 7-minute script; its check-ins, T304 and T305, rerun them)

- **Approach**: `l7r-gate measure pre-review` (`rust/gate/crates/measure/src/measure/pre_review.rs`, its builders' reader `pre_review/builders.rs`), `make pre-review-figures [UNTIL=] [HOURS=168] [N=60] [START=] [OUT=]`: 477 T289's `baseline.sh` ported, its method and units unchanged - the changes of the lane's `landed` events before `UNTIL`, each one's subject's tasks and the boxes its `specs/*/tasks.md` diff adds, its findings and carried findings from `findings.jsonl`; the builders read from the transcripts once each (first and last timestamp, `measure spent`'s fold), a non-builder left at its first user record. The output keeps `results.txt`'s lines, the window and last-N blocks labeled `window` and `last <N>`. Red-first: `measure::tests::the_door_says_how_to_use_it_and_the_helpers_hold` failed on the old dispatch (`pre-review` fell to the usage, exit 2, against 1 wanted; 4 passed, 2 failed with the module's own test, observed 2026-12-09T16:07Z by `make rust-test CRATE=rust/gate/crates/measure ONLY="measure::tests measure::pre_review"`). Rerun over the baseline's window (`UNTIL=2026-12-09T13:30:00Z`) it printed every figure of `results.txt` but the fix builders' sums (11,391 minutes against 11,362, tokens +0.18%: transcripts written since, the drift `record.md` names, every median and p90 the same) in 16.7 s wall, 79 MB resident, against the script's 7 min 04 s, measured 2026-12-09 (`/usr/bin/time -v make pre-review-figures UNTIL=2026-12-09T13:30:00Z`, a warm binary, diffed against `results.txt`).
- Decisions:
  - **T296-D1** `START` (the round arbiter's `ask:pre-review-switch-blocks-old-ticks` (c), the brief's note): the window opens at it where `HOURS` reaches earlier, and every line counts the sample alone - the tasks first briefed at or after START, a task's first brief the earliest start of ANY builder transcript naming it, read by `pre_review/builders.rs`'s `first_briefs` from every transcript's opening however long ago last written (so a task whose first builder ended before START, as T294, T298 and T307 did, stays outside whatever builder it gets later; the test's `old2` pins it). A change, builder or task row counts where every task it names is in the sample; a change naming no task is outside it. The review lines count the sample's reviewed changes (one that did not land read from git for its tasks), their findings and those findings' carries; the batch line counts a batch that landed none of the sample's changes with those that landed nothing, and says so. Without START every line is the baseline's, unchanged (the rerun over the baseline window matched it).

  - **T296-D2** a change's subject and boxes come from one `git show -U0` over the whole diff, the boxes counted inside `specs/*/tasks.md` sections only: with a pathspec git prints nothing of a commit that does not touch it, its subject included (the first build lost the task of every change touching no `tasks.md`; the test's `c2` pins it).
  - **T296-D3** the cuts `bc` made are kept (minutes to a tenth from whole seconds, rates to two places, the reviewed-change ratio to three) so a check-in's figures compare with the baseline's digit for digit; the defaults `HOURS=168`, `N=60` are the baseline's W7 and N60 (PROCESS: `BUILDER_PRE_REVIEW` at each constant).
  - **T296-D4** `baseline.sh` stays in its record directory as the baseline's evidence; `decision.md`'s rerun command and `record.md` name the make target; the tables are named `-window`/`-last` where the baseline's say `-w7`/`-n60`, since `HOURS` and `N` are asked.
  - **T296-D5** transcripts are found by `reads::every_transcript` (one a file name, as the other measures find them) where the script's `find` took every path: a transcript copied under two projects counts once.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the five figures as a command | pinned by `measure::pre_review::tests` | this block | none | n/a |

### T296 Approach (checklist part A)

1. **The goal, in the world.** The trial's check-ins (477 T304, T305) get the five figures by one make target, in seconds, over the trial's own sample.
2. **The constraints.** 461 T211 (a repeat analysis is a command); the GM's rule that everything runs through `make`; 477 T289's record (its five figures and units); the round arbiter's `ask:pre-review-switch-blocks-old-ticks` (the sample starts at 477 T308's brief, 2026-12-09T14:48:38Z).
3. **Where each comes from.** R: T296's task line; R: `docs/records/measurements/2026-12-09/477-t289-builder-pre-review-baseline/` (`baseline.sh`, `record.md`, `results.txt`); R: the brief's note on START; O: the port's rerun over the baseline window, 2026-12-09T16:10Z.
4. **Do they describe the world here?** Yes: the rerun reproduced the baseline's figures from the same lane logs and transcripts.
5. **The order.** Before T304's first check-in, which runs it.
6. **The exits.** Green: the red test passes, the rerun matches `results.txt`, `make builder-checks CRATE=rust/gate/crates/measure` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `measure spent`'s fold and `reads::every_transcript` reused, not copied.
8. **The budget.** One landing.
9. **Done, measured.** The rerun's figures equal the baseline's (but the drift named), 7 min 04 s to 16.7 s, measured 2026-12-09 (`/usr/bin/time -v`, the rerun of item 3).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A new command; D2's git pathspec loss was this task's own first build's, caught by its test.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T318 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T318 Approach (checklist part A)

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

