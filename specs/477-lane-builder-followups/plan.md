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

<!-- plan-archive: T311 to T313 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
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

<!-- plan-archive: T314 to T318 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
### T319 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T319 Approach (checklist part A)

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


<!-- plan-archive: T297 to T320 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
### T321 (a round-arbiter ruling recorded in one tree did not clear its trigger in the others: written owed again from a tree that lacked it, and nothing could pop it)

- **Approach**: three places read a trigger's ruling, and each read too narrowly. (1) `try_trip_row` (rust/guard/shared/src/checks/arbiter.rs), which writes a trigger owed, read the rulings of the tree it ran in and its coordinator's home tree; a plan review's ruling stays in the tree that asked it (468 T59), so 483 T07's `accept` of `round:spec-fidelity|plan:483-process-ident-format#T06@4`, recorded in its pool tree at 17:11:10Z, was invisible to the session's tree behind staging, whose round-4 dispatch wrote it owed again at 17:21:44Z. (2) `make arbiter-ruled` (`ruling_at` and `record_batch`, rust/gate/crates/arbiter/src/arbiter.rs) found the ruling and refused a second one without popping the row, so the row outlived its ruling until the session removed it by hand. (3) The round-arbiter dispatch guard (`dispatch_mode`, rust/guard/shared/src/checks/handle.rs) read `arbiter::rulings(root, "")`, the ACTIVE feature's rulings, where the gate's `home::ruled_in` reads the trigger's own feature (the arbiter's lead, confirmed): a 483 trigger dispatched under 477 was never seen as ruled. The fix: every ruling's last step is now `pop_ruled` - under the owed lock it appends `{trigger, feature, t}` to the git common directory's `arbiter-ruled.jsonl` (`checks::RULED`, one file every tree shares, as `arbiter-owed.json` is) and pops the owed row; `try_trip_row` checks that record, keyed by trigger AND feature, under the same lock before it writes; `make arbiter-ruled`'s "already ruled" refusal (single and batch) pops the row with `pop_ruled` before refusing; and the dispatch guard asks `arbiter::ruled(root, trigger)` (the trigger's own feature's rulings, or the common record) and pops the row with its refusal, its wording unchanged. Red-first, observed 2026-12-09 on base 1dd1a59788: `make rust-test CRATE=rust/gate/crates/arbiter ONLY="arbiter::tests::reowed"` 0 passed, 2 failed (the re-trip returned `Ok(true)` at reowed.rs:43; the owed row still held after the refused second ruling at reowed.rs:76), and `make rust-test CRATE=rust/guard/shared ONLY="checks::handle::tests::an_arbiter_dispatch"` 0 passed, 1 failed (the dispatch went through, tests.rs:870). After: `make builder-checks CRATE="rust/guard/shared rust/gate/crates/arbiter"` 1,120 and 70 passed, 0 failed, the 32 crates built on them compiled (observed 2026-12-09, method: that run's output).
- Decisions:
  - **T321-D1** a record in the common directory, not a read of every tree or of `staging`'s blob: after its builder's hand-in the pool tree that recorded a plan review's ruling is released, so no working tree may hold it, and a guard running git on each trip is a cost on every round cap; the common directory is shared by every tree at once and already holds the owed file and its lock.
  - **T321-D2** keyed by trigger and the feature it was ruled in: `cascade@<n>`, `hour:` and `reversal:` triggers carry no feature, so a trigger alone would let 999-x's ruled `cascade@1` keep 998-y's own `cascade@1` from ever being owed (pinned in `a_trigger_ruled_in_any_tree_is_never_owed_again_in_its_feature` and the gate's `a_plan_round_ruled_in_a_builder_s_tree_is_not_owed_again_from_another`).
  - **T321-D3** the refusals pop too: a row written owed again before this fix, or by an older build's guard, is cleared by the command that finds the ruling, so no row needs a hand edit of `arbiter-owed.json` again; the refusal itself still stands (one ruling per trigger, binding).
  - **T321-D4** `home::pop_owed` (gate) is folded into `home::pop_ruled`, its one caller gone; `checks::arbiter::pop_owed` (shared) stays, the public pop its own tests pin.
  - **T321-D5** the guard's message is unchanged, so no `make guard-messages` run is owed; the record is a state file, not a setting or knob, so no PROCESS: citation is owed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the common record of rulings, read before a trip writes | pinned by `reowed.rs` and the shared arbiter test | this block | none | n/a |
| the "already ruled" refusals pop the row | pinned by `a_second_ruling_refused_still_clears_its_trigger_s_owed_row` | this block | none | n/a |
| the dispatch guard reads the trigger's feature | pinned by `an_arbiter_dispatch_on_another_feature_s_ruled_trigger_is_refused_and_its_owed_row_cleared` | this block | none | n/a |

### T321 Approach (checklist part A)

1. **The goal, in the world.** A trigger the round arbiter has ruled stops being named owed in every tree, at once, with no hand edit of the owed file.
2. **The constraints.** One ruling per trigger, binding (375 FR-011); a plan review's ruling stays in the tree that asked it (468 T59); every other ruling in the coordinator's tree (468 T50); the owed file is one per repository, in the common directory (476 T26), written under its lock.
3. **Where each comes from.** R: T321's task line and the round arbiter's trace in specs/483-process-ident-format/arbiter.jsonl's second look at `round:spec-fidelity|plan:483-process-ident-format#T06@4`; R: `home_of`, `home_root`, `rulings_at`; O: the red runs above.
4. **Do they describe the world here?** Yes: the red gate test rules in a builder's `check` tree and trips from the coordinator's, as on 2026-12-09.
5. **The order.** After 468 T59 and 476 T26, both on the base.
6. **The exits.** Green: the three red tests pass and `make builder-checks` over both crates is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** Every writer of an owed row goes through `try_trip_row` (`trip`, `trip_in`, `try_trip_in`, `trip_as`, `trip_under`), and every pop of a ruled trigger through `ruling_at` (observed 2026-12-09, method: a search of rust/ for `trip(`, `pop_owed`, `already ruled`).
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/arbiter"`: 1,120 and 70 passed, 0 failed, 32 dependent crates compiled (observed 2026-12-09, method: that run's output).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: a ruled trigger stayed owed in every prompt (12 minutes and counting, observed 2026-12-09, method: the task line) and the session re-dispatched the arbiter, its cause is traced in the Approach above, each of three readers pinned by its own red test.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T326 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T326 Approach (checklist part A)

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

### T323 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T323 Approach (checklist part A)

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

### T324 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T324 Approach (checklist part A)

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

### T325 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T325 Approach (checklist part A)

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


<!-- plan-archive: T300 to T302 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T322 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T322 Approach (checklist part A)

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


<!-- plan-archive: T303 to T303 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T297 (make tier-counts took a quarter hour a week's window: 477 T289's reading)

- **Approach**: measured by phase, then cut the two scans that grew with the window, each answer unchanged. Before, over the fixed
  window 2026-12-02T12:00Z to 12-09T12:00Z, the old code took 13m21s wall, 584 s user and 2.25 GB resident at load 21 to 31 on 22
  cores, measured 2026-12-09 (`/usr/bin/time -v make tier-counts SINCE= UNTIL=`, the load from `/proc/loadavg`). Temporary phase
  timers (removed) put 509 s of 692 s in `where_time::columns::ran::tie` and 85 s in the report's counts, `moved` 29 s and `landed`
  13 s a column, measured 2026-12-09 (`Instant` timers printed to stderr, the same window). (a) `tie` weighed each of a 72-hour
  read's 107,358 `Phase` lines against every run of its session, one session holding 22,937 of 28,058 runs because every pool
  builder shares its id, measured 2026-12-09 (a temporary count printed by `columns::runs`, `make tier-counts SINCE=24h`). Now each
  run is filed under the spells of `SPELL_S` seconds its span meets (900, a GUESS work knob) and a line weighs its own spell's runs
  alone, in the runs' order, so the same run is chosen: a run holding a line holds its start, and a line whose `t1` is before its
  `t0` weighs the spells from `t1` to `t0`. (b) `tier_counts::counts` read the whole lane log again for each hand-in's push, `landed`
  line and `moved` line (a `moved` line's snapshots once a `moved` line); a `Lane` index built in one pass a column now answers each,
  and `lane_log::Mentions` the ejection. After, the same window took 1m05s wall, 37 s user and 2.25 GB at load 30 to 57, the report
  byte for byte the old one's, measured 2026-12-09 (the same command, the two reports compared by `diff`). Red first on the old code, its
  counters added, `ran_tests::a_line_weighs_only_the_runs_near_it` weighed 10,100 runs for 101 lines against its bar of 303, measured
  2026-12-09 (`make rust-test ONLY=`). Likewise `tier_counts::tests::a_column_reads_the_lane_about_once` read 140,100 lane lines for a
  400-line log against its bar of 1,600, measured 2026-12-09 (`make rust-test ONLY=`). Each held the old figures right, so each pins
  the answer too. Repair r433: both counters cite `PROCESS: NONE` (a test build's counter); `check process-idents` named them, 2 problems,
  then none, measured 2026-12-09.

### T297 Approach (checklist part A)

1. **The goal, in the world.** A trial check-in reads a week's `make tier-counts` in about a minute, not a quarter hour.
2. **The constraints.** The figures stay what they were (the report compared whole); `make task-time`, which shares `tie`, books
   the same.
3. **Where each comes from.** O: 477 T289's reading; O: the phase timings and the before and after runs above.
4. **Do they describe the world here?** Measured on this clone's logs, the window fixed so both runs read the same lines.
5. **The order.** Independent of open tasks.
6. **The exits.** Green: the after-run's time with the report unchanged. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The approach's before and after runs, the report identical.
10. **Before moving a constant.** n/a: `SPELL_S` moves work alone, never which run a line ties to.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of the figures: a wait each trial check-in paid.

**Found and left?**
- The rest of the after-run's minute and its resident memory are `task_time::gathered::gather`'s shared readers (the transcripts
  and the event logs), which `make task-time` pays too, measured 2026-12-09 (the phase timers above). This is not a defect (a wait, the figures right):
  a reader of every transcript of the window, its own measurement, which T319 holds.

**Performance work?** Yes - the gate's measurement tooling, not the engine: no performance-checklist answers owed.

**Decided by a measurement?** No.
