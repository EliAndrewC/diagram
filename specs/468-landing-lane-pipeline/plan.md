# Implementation Plan: the landing, lane and tier pipeline - feature 462's open tasks of that category

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: `spec.md`

**Input**: `request.md`; feature 462's `plan.md`, whose task sections these are.

## Summary

A container (`request.md`): the tasks of this category open in feature 462 on 2026-12-01, moved here by 462 T645. It has no design of its own: each task's plan is the section it carried from 462, moved whole, its headings renumbered to this feature's id and nothing else changed. A bare `T<n>` in a section means 462's task of that number (and, in a section 462 took from 451, 451's; a D-number, FR or SC such a section names is 451's or 462's, as it was there). A section's review verdict, where 462's or 451's `plan-review.json` holds one, stays in that record.

## Task sections

<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T18 to T18 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T47 to T47 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T45 to T45 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T51 to T51 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T53 to T53 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T62 to T62 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T65 to T65 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->

<!-- plan-archive: T68 to T68 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T69 to T69 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T70 to T70 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->

<!-- plan-archive: T73 to T73 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T78 to T78 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->

<!-- plan-archive: T81 to T81 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T90 to T90 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T91 to T91 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->

<!-- plan-archive: T95 to T95 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T133 to T133 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->
<!-- plan-archive: T148 to T148 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->

<!-- plan-archive: T150 to T150 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->

<!-- plan-archive: T151 to T151 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->
<!-- plan-archive: T152 to T152 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->
<!-- plan-archive: T153 to T153 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T155 to T155 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T156 to T156 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T157 to T157 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T158 to T158 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T160 to T160 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T161 to T161 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T163 to T163 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T165 to T165 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T170 to T170 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T173 to T173 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T175 to T175 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T176 to T176 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T177 to T177 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T178 to T178 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T191 to T191 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T198 to T198 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T199 to T199 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T200 to T200 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T201 to T201 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T203 to T203 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T205 to T205 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T223 to T223 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T231 to T231 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T262 to T262 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T271 to T271 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T272 to T272 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T274 to T274 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T275 to T275 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

<!-- plan-archive: T276 to T276 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

<!-- plan-archive: T279 to T279 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T280 to T280 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

### T281 (make quick's md-size step red on every lane batch: ask:lane-370-stuck-on-rows-naming-no-change)

- **Approach**: docs and spec text only, each file split by topic, its text moved whole, nothing that states a requirement or
  quotes the GM cut or reworded; the original keeps the index. Red-first, measured 2026-12-09 (`scripts/gates/l7r-gate.sh check md-size`
  in the pool tree at 8c342db43c, and `wc -c`): it named `rust/gate/crates/land/CLAUDE.md` (20,954 against its 20,184 row),
  `specs/461-landing-lane/data-model.md` (28,496 against 27,847) and `specs/483-process-ident-format/spec.md` (20,026, over the
  20,000 bar), and the two rows of 468's own `plan-done.md` and `tasks-done.md`, which 3e67545c1a archived under
  `archive/plan-done/` and `archive/tasks-done/` and whose rows stayed; after, it names none of them (by `wc -c`: 12,513, 25,707
  and 19,244 bytes).
  - `rust/gate/crates/land/CLAUDE.md`: the carry and hand-in rows (`carry.rs`, `carry/`, `lay.rs`, `hand_in.rs`, `hand_in/`,
    `branches.rs`, `take_main.rs`; 10 rows, measured 2026-12-09 (`awk` line numbers, `md5sum`), the sorted rows of both files equal to the old file's by md5) moved to
    `rust/gate/crates/land/guide/01-carry-and-hand-in.md`, the guard's `guide/` form (481 T04); the original lists both parts.
    Its baseline row goes: the file is under the bar.
  - `specs/461-landing-lane/data-model.md`: "The three branches (2026-11-28, `plan.md` D16 to D24)" moved whole to
    `specs/461-landing-lane/data-model-three-branches.md`, a pointer heading left; the sections code comments cite by name ("A
    hand-in", "A batch", "The log line", "Recovery") stay.
  - `specs/483-process-ident-format/spec.md`: User Story 4's body moved whole to `spec-us4-proposal.md`, its heading and a
    pointer left as User Story 5's already are; Review history stays, since `review_round_hooks.rs` and `builder_queue/unqueued.rs`
    read it from spec.md.

### T281 Approach (checklist part A)

1. **The goal, in the world.** A lane batch's `make done` preflight passes make quick's md-size step, no file named.
2. **The constraints.** The md-size bar (484 T08): a row may shrink or go, never rise; the split moves text whole (the brief).
3. **Where each comes from.** O: the red-first above; G: the brief's "move text whole, cut or reword nothing that states a
   requirement or quotes the GM".
4. **Do they describe the world here?** Measured in the pool tree by the check itself, before and after.
5. **The order.** Before the lane's next batch; T282 (the lane's attribution of this red) is separate.
6. **The exits.** Green: `check md-size` naming none of these files. Red: what failed recorded and the task set down, a claim
   that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `scripts/gates/l7r-gate.sh check md-size` after: only `specs/477-lane-builder-followups/plan.md`, left to 477
   T238.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A lane batch's preflight reads red on files no change in it holds (ask:lane-370-stuck-on-rows-naming-no-change).

**Found and left?**
- The baseline's rows for `specs/468-landing-lane-pipeline/plan-done.md` and `tasks-done.md`, stale since 3e67545c1a archived
  both, reddened the same step: fixed here (both rows removed). observed 2026-12-09, method: the md-size check's own output
  over every row.

**Performance work?** no

**Decided by a measurement?** no

### T282 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T282 Approach (checklist part A)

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

