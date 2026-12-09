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

<!-- plan-archive: T329 to T238 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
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

<!-- plan-archive: T331 to T332 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
### T333 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T333 Approach (checklist part A)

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

### T306 (the tier review of batch lane-368's f427: the small doc edit's quotation bar reads only the Edit's two strings)

- **Approach**: `coordinator_hooks/doc.rs`'s `large()` judged a quotation changed from `old_string` and `new_string` alone, one line at a time, so the usual minimal Edit of a quotation passed as a small doc edit. Now `judge` reads the file the edit lands in (`clone.join(rel)`), and where `old_string` is in it `large()` compares the quotations of the whole file before the edit with those after it (`text.replacen(old, new, 1)`, the Edit's own one replacement): a quotation of the file missing after the edit refuses `it changes a quotation`, one new after it refuses `it adds a quotation` (the decision "Adding a quotation passes" withdrawn). `quotations()` reads quoted spans over a paragraph (lines up to a blank or `>` line), so a span wrapped over two lines is one, and compares each with its whitespace runs made one space. Where `old_string` is not in the file (no file, or an Edit that will fail anyway) the two strings are compared the same way. The refusal's route line and the module doc say "no quotation changed or added". Red-first measured on the old code below.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the file's quotations, fragments and wrapped spans | `coordinator_hooks::tests::doc::a_part_of_a_quotation_in_the_file_is_refused_where_the_edit_names_only_the_part`: old code 5 of 5 refusal cases passed through (a `>` line's fragment, a quoted span's fragment, a wrapped span's first and second lines, an added quotation), measured 2026-12-09 (make rust-test ONLY=) | n/a (tooling) | none | `COORDINATOR_EDIT_OK` stays the session's permit |
| an added quotation | `coordinator_hooks::tests::doc::a_quotation_added_by_the_edit_alone_is_refused`: old code 3 of 3 passed through (straight, `>` and corner quotes), measured 2026-12-09 (make rust-test ONLY=) | n/a | none | as above |

### T306 Approach (checklist part A)

1. **The goal, in the world.** The coordinating session's small doc edit cannot change or add a quotation of the GM's or a source's words (T273's task line; the GM 2026-12-09, 477 request.md), whatever fragment its Edit names.
2. **The constraints.** T273's small-edit route (`SMALL_LINES`, `SMALL_BYTES`, the held files) unchanged; a quotation the edit keeps, a value after `=` and a code span's quotes stay no quotation changed (`tests/doc.rs`'s first test).
3. **Where each comes from.** G: the task line (f427's fix: a `>` line's fragment, a quoted span's fragment, a wrapped span, an added quotation); T273's own tests.
4. **Do they describe the world here?** Yes, read 2026-12-09: `doc.rs` is on this tree (T273 rebuilt, d94d4e0beb), its bar as f427 describes.
5. **The order.** After T273's rebuild (on this tree); no task waits on it.
6. **The exits.** Green: the two red-first tests and T273's three pass, `make builder-checks CRATE=rust/guard` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first cases above refused (5 of 5, 3 of 3), the prose beside a quotation and past a stray mark's paragraph still passing; measured 2026-12-09 (make rust-test ONLY="guards::coordinator_hooks", 34 of 34).
10. **Before moving a constant.** n/a: no knob moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A small Edit naming a fragment of a `>` line or of a quoted span, wrapped or not, is refused; prose beside it still passes.

**Decisions.**
- An edit is refused where it CHANGES or ADDS a quotation of the file, not wherever `old_string` overlaps one, as f427's fix words it: an `old_string` that takes a closing mark into its span but leaves the quotation's words whole (the test's `" then, and`) changes no one's words, and T273's own decision passes a quotation the edit keeps; the before-and-after comparison is the stricter reading of "not a quotation of the GM's or a source's words" with that kept.
- A quoted span pairs within its paragraph alone: a stray mark (`5" of rain`) would otherwise pair with a mark pages on and bar every edit between.
- Whitespace runs are made one space, so a quotation rewrapped over its lines is the same quotation, as a span wrapped over lines is one.
- `old_string` not in the file falls back to the two strings: the Edit fails anyway, and no file is read for a doc not yet written.

**Found and left?**
- none: nothing found and left (not a defect: a fenced code block's quotes read as quotations, as before this task, which bars a small edit there and refuses nothing it should pass).

**Performance work?** no.

**Decided by a measurement?** no.

### T334 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T334 Approach (checklist part A)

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

