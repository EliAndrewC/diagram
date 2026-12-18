# Implementation Plan: a 100-task cap on a feature, a tool that moves a closing feature's open tasks into its successors, and 477 and 485 closed by it (feature 489)

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-16 | **Spec**: `spec.md` (FAITHFUL, round 3, 725c852a0d)

**Input**: `spec.md`; `request.md` at a65de9c3c2, its two sections: the first, which the spec cites as "the request", and "2026-12-16:
moving the open tasks while they are being worked", D11's. This plan names the spec's ids; it quotes the GM's words only in D11, from
the second section.

## Summary

Three steps, in this order (D1): (1) the cap in `make task-add` - a feature's 100th task refused, a Closed feature's every task
refused, the refusal naming the feature's successors or, with none, the two routes (US1, FR-001 to FR-003, FR-010, FR-013); (2) the
move tool, `make task-move`, with the task map it writes, `specs/task-map.tsv`, and one resolver every reader of a task reference
calls (US2, FR-004 to FR-006, FR-011, FR-012); (3) the session's procedure for the two moves (D11), 477 into 489 and 485 into 490 and the
further successors the move claims, and both features closed (US3, FR-007, FR-008); five of its steps are the session's answer to the GM's 2026-12-16 delegation of the how
(D11), which the request's note records him accepting, the rest is the plan's own, and closing 485 with 477 is the session's
choice the spec's Input names. The dispatch's fourth item, request.md
sliced for review and arbiter bundles, is not planned (D13). Task sections come with `make task-add`, after this plan.

## Technical Context

Rust: the `task` crate (`rust/gate/crates/task/src/task_add.rs` and `task_add/`, a new `task_move` module), the shared crate
(`rust/guard/shared/src/speckit.rs`, a new `speckit/moved.rs`, `builder_queue/`, `pool_hold`), the `plan` crate's review record
(`rust/gate/crates/plan/src/plan/record.rs`, read, not changed, D7), the guards in `rust/guard/src` and the Makefile. Tested by
`make rust-test CRATE=<crate>`, `make static` and `make done`.

What the code holds today (observed 2026-12-16, method: the files read at 9056675d88):
- `task_add/id.rs`'s `next_id` already reads every id a feature holds - its tasks.md, the rolled-over parts its index lists, the
  archive index, the same files on `main`, `origin/main` and `staging`, and the shared reservation - and keeps only the highest.
- `task_add/closed.rs` files a task into a Closed feature and says it (470 T153, "said, not refused"). FR-010 reverses that
  decision: a filing there is refused.
- A plan review is keyed by the section's text: `plan-review.json`'s `tasks.<T>.section_sha256` is the SHA-256 of the task's
  section, headings included (`plan/sections/digests.rs`), its decisions' ids are `<T>-D<n>`, and `block_reviews` key a block by
  its heading (`### T308 ...`). Any byte a move changes in a section changes its digest.
- A queue entry's `waits=` names a bare `T<n>` of its own feature (the format line of every `queue.txt`).
- `speckit::feature_dirs` keeps directories only, so a file in `specs/` is passed over by every walk of the features.
- The move has precedent with no tool: 475 took 463's open tasks and 477 took 468's and 470's, by hand, each renumbered by `make
  task-add`, its old id named first, its plan section moved with its headings renumbered, the old box closed "moved to <new>"
  (477 spec FR-002, FR-003). No code moves a task today (`closing_split.rs`, `own_split.rs` and `task_add/carried.rs` split or
  find, and move nothing).
- Feature numbers are claimed by `make claim SLUG=<slug>` under the host-wide lock.

## Performance bookends

- `make task-add`: the count (D2) reads only the text `next_id` already reads, so it adds no file read and no git call. Bookend:
  its wall time filing into a 98-task test feature, five runs before and after step 1; within 5% (a GUESS tolerance).
- The resolver (D5): one read of `specs/task-map.tsv` (about 166 lines after both moves: the spec's SC-003 counts, 101 open tasks in 477 and 65 in 485, observed 2026-12-16, method: distinct open boxes in tasks.md and its listed parts; more by any box D8 finds only in an unlisted part) a process. Bookend:
  `make builder-next` wall time, five runs before and after step 2; within 2% (a GUESS tolerance).
- `make task-move`: run twice, ever; no bookend.

## Constitution Check

- **I, II, III, VII, VIII, IX, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - the map is the one record of where a moved task is (D5); a successor is recorded once, in the
  closing feature's spec (D3).
- **V. Protecting the GM's writing**: PASS - no request.md is edited; a further successor's request.md is a copy (D9).
- **VI. Verify before reporting done**: PASS - SC-001, SC-002, SC-005 are tests; SC-003 is run on the moves (D11).
- **X. Code discipline**: PASS - red-green tests first, functions under 100 lines, files under 1,000 lines (`task_add.rs` is at
  935 lines, 899 at 9056675d88; observed 2026-12-16, method: `wc -l` at c7d75d4b0b and at 9056675d88: the cap goes in a module
  of its own, `task_add/cap.rs`).
- **XIII. No known regressions**: PASS - `make done` before and after each step; SC-003's scratch clone runs the lane with both
  closed directories removed.
- **XIV. Fix defects where you find them**: PASS - each task section's "Found and left?".
- **XVI. Do the literal thing**: PASS - built as the spec's FRs; the plan's choices are named as its own below.

## The reference search (the spec's Assumptions, run 2026-12-16)

Method: the Assumptions' `rg`, with `specs/477-*`, `specs/485-*`, `.git` and `target` left out of the tree, then grouped by top
directory; its `find`; `git for-each-ref`. Result (observed 2026-12-16, matches / files): `rust/gate/crates` 3,370 / 751,
`rust/guard/shared` 1,438 / 190, `rust/guard/src` 679 / 123, `docs` 2,848 / 215, `specs` 419 / 191; in the git common directory,
the 477 and 485 event logs and memory samples (`l7r-events/`), `l7r-lane/{lane,repairs,watchdog}.jsonl`, `l7r-lane/reviews/`,
`l7r-process-format/`, `l7r-events/reversal/477-lane-builder-followups.idx` and `pool-hold.json`. File names: `l7r-reports` 637,
`l7r-lane/agents` 505 (18 more in `agents/briefing`), `l7r-close-out` 92, `l7r-handoffs` 30. Refs: nine task branches (`task/477-`
six, `task/485-` three) and one base ref, `refs/l7r/base/477-T624`.

Widened, forms the Assumptions did not list: `refs/l7r/base/<feature>-T<n>` and `refs/l7r/done/<feature>-T<n>` (task_refs.rs); a
branch's cross-feature segment `<feature>:T<n>`; the event logs keyed by the feature's slug, `l7r-events/<slug>.jsonl` and their
`reversal/<slug>.idx`; the lane's `repairs.jsonl`; `pool-hold.json`'s `run` key beside its `tasks`.

Sorted (the plan's reading, a GUESS but where a reader is named, each tested by step 2's walk, D10): LIVE - make's `F=`/`T=`
arguments, `pool-hold.json` (holds and run list), each `queue.txt`, `repairs.jsonl`, `lane.jsonl` (read by `lane_log`,
`builder_queue/policy/kept.rs`, `builder_queue/repairs.rs`, `lane_wake`), `findings.jsonl` (its `deferred` lines name `<feature>
T<n>`, read by `task_add/carried.rs` and `tier_review.rs`), a feature's `arbiter.jsonl` and `gm-review.jsonl` (D7), `builder-pool.json`, the task branches and the done and base refs, trigger ids and plan
triggers, `arbiter-ruled.jsonl` and `dropped-dispatches.jsonl`, the `l7r-cache` ranking, and the event logs while a task is in
flight. HISTORY, needing no map (the spec's last edge case) - citations of tasks in code, docs and other specs, `l7r-reports`,
`l7r-lane/agents`, `l7r-lane/reviews`, `l7r-handoffs`, `l7r-close-out`, `l7r-process-format`, the memory samples and
`watchdog.jsonl`.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d10.md`
- `plan/decisions-02-d11.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D12 - an old box in the closed feature.** The move ticks it in the withdrawn form `speckit::withdrawn_box` reads, `Withdrawn
<date>: moved to 489 T07`, the task's line otherwise kept, and every copy of a box D8 carried once is ticked the same way (the
plan's choice: no open copy is left in a stale part), as 477 FR-003 did by hand; its plan section and review record stay in
the closed directory as history. `make task-withdraw` is not called: it refuses a filled or reviewed section.

**D13 - request.md slicing for review and arbiter bundles is not planned.** The spec withdrew it in round 1 (FR-009, SC-004: "not
the GM's ask; the question is RN-199's") and lists it Out of Scope; the request holds no words for it. It needs his words and a spec
amendment first.

## The steps, as units for `make task-add`

1. **The cap** (D2, D3): `task_add/cap.rs`, `TASK_CAP` in the shared crate, the Closed refusal in `closed.rs`, the `**Successors**:`
   reader; SC-001. Before it lands: D11 (a).
2. **The move tool and the readers** (D4 to D10, D12): (2a) the reader walk recorded (D10); (2b) `speckit/moved.rs`, the map's
   reader, and `waits=`'s qualified form; (2c) `make task-move`, its fill, claims and rewrites, its carry from every part file (unlisted ones among them, a
   duplicate once) and its by-name refusal of a box it cannot place (D8), red-green on SC-002 and SC-005;
   (2d) the readers of (2a) moved onto the resolver.
3. **The moves** (D11): run by the session, SC-003 checked on them.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 1 item (Summary credits GM too much), applied.
- 2026-12-16, round 2: CHANGES REQUIRED, 1 item (Summary quote moved to D11), applied.
- 2026-12-16, round 3: FAITHFUL.
- 2026-12-16, round 1: FAITHFUL.

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/02-t05-to-t07.md`
- `plan/03-t08-to-t10.md`
- `plan/04-t12-to-t13.md`
- `plan/05-t14-to-t22.md`
- `plan/06-t23-to-t16.md`
- `plan/07-t18-to-t26.md`
- `plan/08-t27-to-t28.md`
- `plan/09-t31-to-t34.md`
- `plan/10-t35-to-t36.md`
- `plan/11-t39-to-t38.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T19 repair r615 (the correctness tier could not take origin/main c09739063a into staging dbba5d422d: batch lane-571's landed work beside staging's later state)

- **Approach**: the merge (base 14256b2ae9) left 21 paths unmerged, and git's rename detection renumbered staging's archive
  parts of 477, 486 and 489 (observed 2026-12-18, method: `git status` and `git diff --cached HEAD` in the merged tree). Every
  line main added since the base was looked for on staging, and 16 of main's 21 unmerged files are an older state of staging's
  own file, blob for blob (observed 2026-12-18, method: `git diff -U0` of the base against main, each added line searched by
  `git grep` in staging's file or feature; main's blob ids searched in staging's history). So every unmerged path and the three
  feature directories take staging's side, which undoes the renumbering, with two things only main held laid on top:
  - `runner/arena/tests.rs`: `let pin = [1_u8; 64];`, the lint fix of fix-up r614 (c09739063a), where staging still had `vec!`.
  - T29's plan stub: its box is open on staging, but T27's hand-in (ec9d7c7ea8) cut the stub with T27's own block.
- **What differs and stays staging's**: `validation` is `on` (the GM, 2026-12-18T03:41:32Z), set after main's `off`
  (2026-12-17T22:34:38Z); `elsewhere.rs` holds the same `Boxes` alias from r612, so main's second one is not taken; `work_loop.rs`
  keeps 477 T751's park arms around the two calls main has bare; T07 keeps its wait on T36; T05, T22 and T23 are ticked and
  archived (observed 2026-12-18, method: `git diff HEAD MERGE_HEAD` and `git grep` in staging's tree).
- **Red first**: not run red: the red is the merge's stop, a conflict with no behavior change. The arena line is a lint form,
  and a builder's tree runs no lint.

### T19 Approach (repair r615, checklist part A)

1. **The goal, in the world.** Staging holds origin/main c09739063a, so develop can move again, with nothing of either side lost.
2. **The constraints.** One merge commit on staging's tip, no history rewritten, staging's archive parts at their own numbers.
3. **Where each comes from.** O: the diffs and searches above, read 2026-12-18. G: the GM's `validation` setting of 2026-12-18
   in `docs/settings/switches.json`; constitution XIII (nothing of a side lost).
4. **Do they describe the world here?** Yes: `git diff HEAD` holds the arena line, T29's stub, T38's filing and this section alone.
5. **The order.** Before any later take of main: the merge records c09739063a as taken.
6. **The exits.** Green: nothing unmerged and `make builder-checks CRATE="rust/gate/crates/lane"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: every line main added was read against staging.
8. **The budget.** One hand-in.
9. **Done, measured.** `git ls-files -u` empty; the lane crate's 1,264 tests passed, 0 failed, its coverage clean (observed
   2026-12-18, method: `make builder-checks CRATE="rust/gate/crates/lane"`).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the take of main stopped, and T29 stood open on staging with no plan section.

**Found and left?**
- T27's hand-in dropped the open T29's stub while archiving T27's block. Not fixed here: a change to the hand-in's apply or
  archive, beyond a repair's merge. Filed as T38; lands before T07.

**Performance work?** No.

**Decided by a measurement?** No: a merge resolved by reading each side against the base.

### T41 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T41 Approach (checklist part A)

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

### T40 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T40 Approach (checklist part A)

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

### T42 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T42 Approach (checklist part A)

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

<!-- plan-archive: 477 T443 to 477 T443 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->
### T43 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T43 Approach (checklist part A)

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

### T44 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T44 Approach (checklist part A)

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

<!-- plan-archive: 477 T740 to 477 T740 moved to plan-done.md, 2026-12-17 (feature 375 FR-044) -->
### T45 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T45 Approach (checklist part A)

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

### T46 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T46 Approach (checklist part A)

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


<!-- plan-archive: 477 T652 to 477 T652 moved to plan-done.md, 2026-12-17 (feature 375 FR-044) -->
### T47 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T47 Approach (checklist part A)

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

### T48 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T48 Approach (checklist part A)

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

<!-- plan-archive: 477 T750 to 477 T750 moved to plan-done.md, 2026-12-18 (feature 375 FR-044) -->
### T50 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T50 Approach (checklist part A)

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

### T51 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T51 Approach (checklist part A)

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

