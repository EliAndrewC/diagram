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

### T330 (477 T238 and T328 rolled the open plan over into plan/ parts, its writers at the bar and its readers over the parts; a feature's tasks.md had neither, so the two series could land apart)

- **Approach**: the roll-over of 477 T238 becomes one series (`l7r_shared::speckit::archive::series::Series`: list, `full`/`full_with`, `files`, `is_part`, `split_room`/`write_room`, `tidy`), `plan_parts` its first and the new `tasks_parts` its second: a tasks.md past the 20,000-byte bar moves its oldest task blocks (a column-0 `- [ ] T<n>` line to the next) whole into `tasks/<nn>-<first>-to-<last>.md`, the last block - and the GM's box below it - never moved, and `full` reads it back byte for byte. The writers roll it at the bar as they roll the plan: `make task-add` before its box (`rolled`, now over both series), the hand-in after its apply (`hand_in/plan.rs`), `make file-staged` before its commit (`file_staged/rolled.rs`, both series). The tick's archive (`speckit::tasks::archive`) takes ticked tasks from each file and tidies an emptied part; a writer of one task's lines (the tick, task-withdraw, task-tag, the escalation tag, fold, the claims carry, the late note) writes the file holding it (`tasks_parts::holding`, or the task crate's new `open_tasks::write`). Every reader of the open tasks reads them whole: `speckit::tasks::open_text`, `all_text`, `TextsAt` (the parts in its second `cat-file`), `holding_with`, the plan crate's `once::read`, and each direct reader found. A part merges by the tasks driver (`.gitattributes` `specs/*/tasks/*.md merge=tasks`; the carry, take-tip.sh and fast-track take a part as tasks.md), and md-rolling.jsonl's tasks.md row rolls true. Found by one search, `grep -rln 'tasks\.md'` over rust/, scripts/ and the Makefile, 218 files with test paths left out (272 non-comment code lines), measured 2026-12-09 (grep -rln ... | wc -l), each read and swept: shared (queue facts, spec_reads, passed, closed, unpromoted, coordinator `kept_path`, touch, set-down, stalls, feature-approval), guards (builder-stop, phase-source, scratch-sweep, escalation owed and defer, pair), task (tick, refusal, late, withdraw, tag, start and its bundle, plan-hold, set-down, builder-tree, the queue's boxes, own-split, task-add's id, fold, in-flight, released, carried, wrote), land (ready, cheap, completes, moot, writers, snapshot_box, taken_ids, carry, resolve, taken, fast-track, late, hand-in, file-staged, take-tip.sh), plan (once, show, split, status, approach, task), reviews (calibration, ledger passes, declared, gm-review), measure (preflight, docs-audit, ticked, regressions, stepback, feature report, rank), arbiter, claims carry, lane spec_taken, spec-lint, ci features.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T330 Approach (checklist part A)

1. **The goal, in the world.** A feature's open tasks.md never passes the md-size bar: its writers roll it over into parts, and every reader, writer and merge sees a task in a part as one in tasks.md.
2. **The constraints.** 477 T238's parts model and T328's writers for the plan; the brief's "in the one change - writers roll at the bar and every reader reads the parts - so the two never land apart"; 449 T142's archive (the GM's box and the head never move).
3. **Where each comes from.** O: the census above; G: the brief's note; O: T328's report (its CANDIDATES line, T330's).
4. **Do they describe the world here?** 477's tasks.md 18,137 bytes on 2026-12-09 (wc -c) with no row; baselined tasks.md files far past the bar (328's 257,126, 405's 142,992, measured 2026-12-09, wc -c specs/*/tasks.md) roll over at their next filing.
5. **The order.** After 477 T238, T328 and T329 (on staging); shares their `plan_parts` by making it a `Series`, its tests unchanged and green.
6. **The exits.** Green: red-first 0 of 1 (shared) and 0 of 3 in each of task, land and the rest on the old code, then the new tests and `make builder-checks` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: one search, every hit read; left are comments, message text, test fixtures, `.is_file()` existence checks (tasks.md stays), the `## Occasions` reads of the head (never moved), the diff counts of new boxes (a filing writes tasks.md; a roll-over only moves boxes) and 463 H3's one-off layout check.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests pass: shared `a_rolled_over_tasks_md_is_read_with_its_part_and_archived_from_it`; task `a_task_in_a_rolled_over_tasks_part_is_ticked_there`, `a_task_in_a_rolled_over_tasks_part_is_withdrawn_there`, `a_filing_rolls_a_tasks_md_near_the_bar_over_into_its_parts_first`; land `a_hand_in_rolls_a_tasks_md_past_the_bar_over_into_its_parts`, `a_filing_rolls_a_tasks_md_past_the_bar_over_and_files_a_task_add_roll_over_as_its_own`, `a_rolled_over_tasks_part_both_trees_changed_keeps_both_sides_boxes`; others `a_rolled_over_tasks_md_s_part_is_kept`, `a_rolled_over_tasks_md_is_read_with_its_parts`, `an_open_box_in_a_rolled_over_part_keeps_the_gms_box_from_closing_the_feature`; and, test as you go, `tasks_parts`' own three, `open_tasks`', task-tag's, touch's, the queue facts' and md-size's tasks row.
10. **Before moving a constant.** n/a: KEEP and FILL (half the bar, PROCESS: GUESS) are T238's, now the series'.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A filing on a feature whose tasks.md stood at the bar was refused by md-size with no roll-over; once rolled over, a task in a part would have been unqueued, unticked, unwithdrawn and unmerged by every reader of tasks.md alone; observed 2026-12-09, method: one `grep -rln 'tasks\.md'` over rust/, scripts/ and the Makefile, every hit read.

**Found and left?**
- `task_start/bundle.rs` read plan.md alone (a gap T329 left): fixed here, it reads the whole plan.
- `task_add/released.rs` committed no `plan/` parts (a gap T328 left): fixed here, it commits `plan/` and `tasks/`.

**Performance work?** no

**Decided by a measurement?** no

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

<!-- plan-archive: T306 to T306 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
