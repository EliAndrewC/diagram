# Implementation Plan: the landing, lane and tier pipeline - feature 462's open tasks of that category

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: `spec.md`

**Input**: `request.md`; feature 462's `plan.md`, whose task sections these are.

## Summary

A container (`request.md`): the tasks of this category open in feature 462 on 2026-12-01, moved here by 462 T645. It has no design of its own: each task's plan is the section it carried from 462, moved whole, its headings renumbered to this feature's id and nothing else changed. A bare `T<n>` in a section means 462's task of that number (and, in a section 462 took from 451, 451's; a D-number, FR or SC such a section names is 451's or 462's, as it was there). A section's review verdict, where 462's or 451's `plan-review.json` holds one, stays in that record.

## Task sections

<!-- plan-archive: T02 to T281 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->

### T282 (the round arbiter's tooling fix of `ask:lane-370-stuck-on-rows-naming-no-change`, ruled process-fault 2026-12-09T18:33Z)

- **Approach**: `rust/gate/crates/lane/src/attribute.rs` reads `make done`'s preflight red: where the attempt's output holds
  `GATE FAILED: preflight` (the Makefile's `done` recipe), each `md-size: <file> is <N> bytes` line is one unit `<file> md-size`
  (`md_size_units`, `Kind::MdSize`), its path read from the tree's root. It is READ AS A FIRST-PASS ROW, its text the line whole
  (`is_row`, `row_text`, `row_naming`, `refusal`'s rows): `touches` names a change whose delta holds the file, so `refusal`
  routes it `Named` with the line, and a file no change holds is `Unnamed`, which `attempt::read_refusal` hands to `unowned::read`
  (a snapshot batch ends naming the file and its owner, otherwise the runner stops) - never halved. Other md-size lines (`was moved
  from`, `line <n> is not a row`) name no size and are no unit, and md-size lines with no preflight failure beside them are none.
  Measured 2026-12-09, method: `l7r-lane/attempts/lane-370-2.log` read - five md-size lines and `GATE FAILED: preflight`, journaled
  `red:[]` by the old reader.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| md-size units read as rows | `attribute/tests/md_size.rs` (3 tests; red on the old code, 3 of 3, measured 2026-12-09 (`make rust-test ONLY=attribute::tests::md_size`)) | n/a (lane tooling, no engine output) | none | n/a |

### T282 Approach (checklist part A)

1. **The goal, in the world.** A batch whose `make done` stops at preflight on md-size is named to the change that grew the file, or
   stops the lane on a row naming no change with the md-size units in its `run` line - never halved into cuts that separate a fix
   from the change it fixes.
2. **The constraints.** The ruling's `tooling_fix` (specs/477-lane-builder-followups/arbiter.jsonl, 2026-12-09T18:33:31Z) read
   literally; 461 T15's attribution doc and 461 T109's routing of rows (a row naming several changes routes each).
3. **Where each comes from.** R: the ruling's tooling_fix; O: lane-370's attempt logs 2 and 3.
4. **Do they describe the world here?** Yes: the test's fixture is lane-370 attempt 2's tail, the md-size lines verbatim, measured 2026-12-09 (`grep md-size` over `l7r-lane/attempts/lane-370-2.log`).
5. **The order.** Independent of 477 T238 and the md-size splits the ruling also asks; lands through the lane.
6. **The exits.** Green: the three md_size tests and the lane crate's 1,043 tests pass, measured 2026-12-09 (`make builder-checks CRATE=rust/gate/crates/lane`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY=attribute::tests::md_size`: 0 of 3 on the old code (units
   `[]`, refusal `None`), 3 of 3 on the new.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The session sees a preflight md-size stop as the md-size file and the change that grew it, where lane-370's
    attempt 3 raised plan-gate and FEATURE_DIGITS rows later changes of the batch already answered.

**Found and left?**
- A file several changes of a batch hold (a feature's plan.md that many of its tasks append to) routes every one of them `refusal`,
  as any row naming several changes does (461 T109) - each handed back to re-hand in the same growth, where the ruling's own
  route for such a file was its roll-over. Not fixed here: the ruling names a holding change as named, and whether a shared
  file is the session's stop is a routing judgment past it. Filed as T284; lands before the feature's GM review (468 has no other open task it precedes).

**Performance work?** no

**Decided by a measurement?** no

### T284 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T284 Approach (checklist part A)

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

