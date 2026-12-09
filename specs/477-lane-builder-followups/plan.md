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

### T329 (477 T238 rolled 477's open plan into plan/ parts and taught the plan crate and the tick to read them; every other reader of a section still read plan.md alone)

- **Approach**: every reader outside the plan crate and the tick reads the whole plan (`l7r_shared::speckit::archive::plan_parts::full`, or `full_with` at a revision), and every writer that takes a section or stub out takes it from the file holding it (`plan_parts::files`); a merge treats a part (`specs/<feature>/plan/<n>.md`, the new `plan_parts::is_part`) as plan.md is treated, by section. Found by one search, `grep -rln 'plan\.md'` over rust/, scripts/ and the Makefile (101 files, 223 Rust files naming it, most in comments, tests or the Mode A engine's own unrelated plan.md; measured 2026-12-09 (grep -rln 'plan\.md' rust scripts Makefile, wc -l)), each named site read and swept:
  - guards: the builder read guard `builder_confine_hooks/plan.rs` (`is_plan` takes a part, a search of `plan/` reaches it, `served` reads the parts' headings); the plan hold `checks/planhold.rs` (a held section is judged and written back in the file it stands in, `plan_of`; a shell redirect into a part is a write); `set_down_hooks.rs` and the queue's `facts.rs` and `policy/spec_reads.rs` (performance headings read in the whole plan, at `staged` through the queue's own reads); `coordinator_hooks.rs`'s `Rule::Spec` holds a part as it holds plan.md; `speckit/touch.rs`'s `judged` treats a part as sectioned.
  - task crate: `task_withdraw.rs` (a filled section in a part refuses; a stub is taken from the part holding it), `task_start.rs` (the held-feature ask reads the whole plan), `own_split.rs` (a part is sectioned).
  - land crate: `named.rs` (files a part's section names new), `hand_in/review_again.rs` (both sides whole, the ejected commit's at it), `carry.rs` (`plan_file`: a conflicted part merged by section; the record's own-entry sides and the merged plan beside a record read whole), `carry/taken.rs` (`unstubbed` over each file), `carry/pull_stubs.rs`, `pull_archive.rs`, `fast_track/spec_files.rs` (a part by section) and `take_main.rs` (the plan beside a record read whole).
  - arbiter `bundle.rs` (the bundle carries plan.md and its parts), measure `feature_report.rs` (the decision log's skeleton reads the whole plan), `scripts/take-tip.sh` (a part is a sectioned file, cut as plan.md is; `sync-with-main.sh` runs it and `land --merge-archive`, so it needed no change of its own).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T329 Approach (checklist part A)

1. **The goal, in the world.** A task whose section stands in a plan/ part is read, held, withdrawn, merged and landed as one in plan.md is: no guard, landing check or merge reads it as missing.
2. **The constraints.** 477 T238's plan_parts (its `full`, `full_with`, `files`, `tidy`); 477 T328 (b1, in flight) owns the WRITERS' roll-over at the bar, so nothing here splits a plan (the brief's note).
3. **Where each comes from.** O: the census above and T238's report (its CANDIDATES list, T329's line); G: the brief's "keep to the readers".
4. **Do they describe the world here?** 477's plan.md lists 7 parts holding 15 open tasks' sections, measured 2026-12-09 (ls specs/477-lane-builder-followups/plan/; T238's report), so every reader swept here misses those sections today.
5. **The order.** After 477 T238 (on staging); beside T328, touching none of its writers (task-add's filing, the tick's late split, file-staged's split).
6. **The exits.** Green: red-first 0 of 4 on the old code, the new tests and `make builder-checks` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: one search, every hit read; the hits left are comments, tests, the plan crate T238 swept, and the Mode A engine's unrelated plan.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests pass: the read guard's part (`a_rolled_over_plan_s_part_is_a_plan_file_served_where_its_task_s_heading_stands`), the coordinator's held part, the withdrawal's part (`a_rolled_over_plan_s_stub_is_removed_from_its_part_and_a_filled_section_there_refuses`), named's part (`a_section_in_a_rolled_over_part_is_read`); and, test as you go, the hold's (`a_held_section_in_a_rolled_over_part_is_held_there`), touch's, the spec reads', own-split's, the carry's part merge (`a_rolled_over_part_both_trees_changed_is_merged_by_section`) and `is_part`'s.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A builder reading a part directly passed the plan read guard; withdrawing a task whose filled section stood in a part ticked it withdrawn where it must refuse; a stub in a part stayed after a withdrawal; a landing let a task through whose part-held section named a file HEAD lacks; a held section in a part could be edited under its running review; a conflicted part stopped the carry for a hand.

**Found and left?**
- History (plan/history.rs) reads earlier texts from plan.md's commits alone, and the plan lint's `plan.md:<line>` counts lines over the plan with its parts inlined, so a finding in a part names a wrong line. Not fixed here: both are the plan crate's own readers, which T238 swept, and each needs its own redesign (History's version index over several files; a finding placed by file and line). Filed as T331; lands before T328.
- `task_add/in_flight.rs`'s take and put of a live filing's section stay on plan.md: a filing writes its section after the parts' list in plan.md, where a split leaves the newest sections, so it is always there. Decided, not a defect.

**Performance work?** no

**Decided by a measurement?** no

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

