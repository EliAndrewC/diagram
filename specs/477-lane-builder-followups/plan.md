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

### T314 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T314 Approach (checklist part A)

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

<!-- plan-archive: T315 to T315 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T316 (a stub carrying the archive's marker on its tail rode in plan-delta's bundles; 477 T292's and T315's builders, 2026-12-09)

- **Approach**: `template::stub_block`, the one stub test, sets the tick's archive markers (`<!-- plan-archive: ... -->`) on a block's tail aside as it does its ending newlines, so `status::written_only` leaves the last-filed stub out of `make plan-delta`'s bundle again. Cause, measured 2026-12-09 by `make plan-delta F=477` on this tree before the fix: the bundle `blocks-T316-97da873c` held 2 blocks, both T316's unfilled stub, its last block ending in `<!-- plan-archive: T292 to T292 moved to plan-done.md, 2026-12-09 ... -->`, which the tick writes on the tail of the section before the ones it moved - at the plan's end, the newest stub (T313's for T292's and T315's builders, T316's here). After the fix the same command said no block is owed. A marker among a block's words is not set aside (no stub). No setting added.

### T316 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make plan-delta` bundles its own written section, never another task's unfilled stub.
2. **The constraints.** 451 T462 (an unwritten section rides in no bundle); 461 T74 (archive markers stand on a section's tail and are no one's words); `stub_block` stays the one stub test (451 T307 part 2).
3. **Where each comes from.** O: the bundle `blocks-T316-97da873c` (2026-12-09); the task line; R: `carry/sections.rs`'s marker rule.
4. **Do they describe the world here?** Yes: the red test `a_stub_carrying_the_archive_s_marker_on_its_tail_rides_in_no_bundle` (both stub forms) failed on the old code, as did the new `stub_block` case, measured 2026-12-09 (`make rust-test` ONLY the two modules: 2 failed, 4 passed); both pass after.
5. **The order.** Independent; 477 T317 (the push's plan clause) touches other functions of this crate.
6. **The exits.** Green: the red tests pass and the live `make plan-delta F=477` bundles no stub. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one comparison in one function, every stub reader (`unwritten`, `show::only_stub`, a withdrawn block's `stub_of`) going through it.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/plan` green; `make plan-delta F=477` before this section was written: "no block ... is owed a review".
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reviewer judged an empty placeholder in place of the asking builder's section, and the builder's own section went unreviewed (477 T292, T315).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T292 to T292 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T317 (under review-tier builder the push still asked a CLEAR review of a feature's whole plan, which no builder's review covers)

- **Approach**: the push's plan gate (`task.rs`'s `push_held`, `l7r-gate plan push <range>`, `plan-gate.sh`) now judges a PUSH SCOPE (`status.rs`'s new `push_scope`), read against the range's base (`task.rs`'s new `range_base`: `a...b`'s merge base, `a..b`'s `a`, a lone ref itself): what the push LANDS - each task whose box it ticks (ticked at the reference, open or absent at the base, tasks.md and tasks-done.md joined), with its section and what it cites, as 477 T311's tick scope (`cited_scope`), a landed section the tick archived read from plan-done.md for its citations - and what it CHANGES or REMOVES that a ticked task or no task owns: a ticked task's section, a block outside every task's section. A block the push leaves as it was is not asked: the tick names it (477 T311) and `make plan-delta` bundles it. An open task's section stays its own tick's (451 T84). A base the range does not resolve falls back to 451 T84's whole scope. `in_scope`'s removed-block arm now reads the scope's outside keys (a push holds a shared block it removes; a tick's, read from the live plan, still never holds one). Red-first: `plan::task::tests::push` failed on the old code, 2 failed of 3 (both push cases refused on `preamble, ## Summary`, unchanged by the push; the third, `range_base`'s, new), observed 2026-12-09, method: `make rust-test CRATE=rust/gate/crates/plan ONLY=plan::task::tests::push` with `range_base` added and `push_held` unchanged. Replay: at d662d328a8 (filed after T308's refused tick) 477 had no `plan-review.json`, so no scope differs there; at this tree's tip the new and old push name the same one row (483's missing record), observed 2026-12-09, method: `scripts/gates/l7r-gate.sh plan push origin/main...HEAD` before and after.
- Decisions:
  - **T317-D1** the push asks the landed tasks' cited scope AND every block it changes outside an open task's section - the union of the task line's two ways: the first alone would land a shared block edited in the range (the session's own plan edits among them) on main with no review; the second alone would not ask a stale `D<n>` block a landing task relies on.
  - **T317-D2** what the push lands is read from the range (boxes ticked at the reference, open at the base), not from `L7R_LAND_TICKS` or the lane's batch: one reading for a lane batch of several features (each feature's own boxes), a hand landing and a promotion's push (the box ticks at promotion onto develop, so the push to main carries the tick commits). At a hand-in the gate reads HEAD, the base itself, so nothing is landed or changed there and only a missing plan or record holds, as the tick asks the builder's own section.
  - **T317-D3** a shared block changed since its review but before the range (already on the branch pushed to) is not asked and not named by the push: `plan push`'s output is its refusal rows alone, read empty as passing by `plan-gate.sh`; the tick names it (477 T311) and `make plan-delta` bundles it.
  - **T317-D4** the review tiers past builder are unchanged: `plan push` asks `push_owed` only at `builder` (`tier.at_builder()`), the develop-to-main batch's tier review standing in otherwise (`tier_review_owed_for`).
  - **T317-D5** a range that resolves to no commit keeps 451 T84's whole scope, the stricter reading, rather than asking nothing.
- Built on: 477 T311 (b16b16131e, on develop): its `cited_scope` is the landed tasks' part of this scope.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the push's scope | pinned by `plan::task::tests::push` | this block | none | n/a |

### T317 Approach (checklist part A)

1. **The goal, in the world.** A push of a busy feature's work under review-tier builder passes once what it lands and what it changes are reviewed CLEAR, whatever stale blocks it leaves untouched.
2. **The constraints.** Feature 243 (a plan's decisions reviewed before they land); feature 375 FR-043 (blocks reviewed by digest); 451 T84 (a push never answers for an open task's section); 477 T311 (the tick's scope); 461 T173 (the push asks a builder's plan only at review-tier builder); 477 T290's pre-review trial.
3. **Where each comes from.** R: T317's task line; R: `push_held`'s wide scope in `task.rs`; O: check-2132's refusal of 477 T308 (2026-12-09T15:22:03Z, T311's section) on blocks outside every task's section; R: the brief's neighbors (several features, a hand landing, a changed shared block, the develop-to-main tier).
4. **Do they describe the world here?** Yes: the red test reproduces the push's refusal on unchanged shared blocks with every landing section CLEAR.
5. **The order.** After 477 T311 (on develop, b16b16131e), whose `cited_scope` it reuses.
6. **The exits.** Green: the red test passes and the plan crate's tests pass, the crates built on it compiled. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `push_held` is the one production reader of the push's scope (`plan push`, through `push_owed`); `scope_of`'s other readers (`delta_keys`, `tick_held`'s unasked list) are untouched.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/plan` clean.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The push refused a feature whose landing sections were CLEAR, for blocks the push did not change and no builder's review covers: a wrong outcome (every push of 477's work held or needing a whole-plan review).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

