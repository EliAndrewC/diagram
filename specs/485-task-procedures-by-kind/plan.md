# Implementation Plan: task procedures by kind - the framework and the process-decision conversion kind

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-12 | **Spec**: `spec.md` (FAITHFUL, 2026-12-12 round 3, b502757416; since then its Affects line rewritten at d83817f29d and three SC citations fixed for spec-lint at bea3db3bcd)

**Input**: `spec.md`; `request.md`, whose GM sections the spec points to. This plan quotes none of his words; it names the spec's ids.
The first cut only: the framework (US1) and the conversion kind (US2), then US3's list and reading. The GM's later words on nesting
procedures under categories (request.md at 43ba5b18dd) are the next amendment's and stay out.

## Summary

A task carries a procedure tag on its line and queue entry (D1); a procedure is one file of three parts (D2); the builder's brief
names the tagged procedure - its three parts, their counts and its file - in place of the default's opening steps where it replaces the
plan review, beside them where it does not (D3), after its opening check passes (D4). Where the plan
crate judges a task's review owed, it judges a task whose procedure replaces the plan review on its close-out record instead of a
CLEAR verdict, so the gates reading it ask the close-out; the builder-stop hold and the hand-in ask neither (D5). The
close-out is recorded by one command that checks its evidence (D6). The conversion kind is built first, since 483's next
single-decision trial waits on it (D8).

## Technical Context

Rust: the shared crate `rust/guard/shared` (the procedure reader, beside `change_kind`), the gate's `task` crate (`task_add`,
`queue-add`, `builder_brief`, `builder_done`), its `plan` crate (`decided`, `decide`, the close-out recorder), and the guard
`rust/guard/src/guards/builder_stop_hooks.rs`. Docs: `docs/process/procedures/`, `scripts/container/builder/common.md`. Tested by
`make rust-test CRATE=<crate>`, `make hooks-test` for the guard, `make static` and `make done`. HELD files, each opened by `make
guard-edit FILE=<file> WHY="<reason>"` before its first edit: `rust/guard/src/**` and `rust/guard/shared/src/**` but their tests,
and the root `Makefile`. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - a procedure lives in its one file (D2); the tag on the task line is read by one reader (D1),
  the queue entry's copy checked against it.
- **V. Protecting the GM's writing**: PASS - no task edits request.md or text inside SOURCE markers.
- **VI. Verify before reporting done**: PASS - each task's section names its test; SC-004's measurement is its own task (T06).
- **X. Code discipline**: PASS - red-green tests first, `make static` (lint, format, 100% coverage of each crate touched),
  functions under 100 lines, files under 1,000 lines.
- **XIII. No known regressions**: PASS - a default task's brief, gates and hand-in are unchanged, each held to a test (SC-002,
  SC-003).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".
- **XVI. Do the literal thing**: PASS - each choice the spec left open is named a choice here, the GUESSes labeled.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d7.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D8 - the order (the GM: the conversion kind first; 483's trial waits on it).** T01 (the procedure file) and T02 (the tag) first,
in parallel; T03 (the brief and the opening check) and T04 (the gates and the recorder) after T02, in parallel. T01-T04 are the
conversion kind; 483's next single-decision trial waits on all four. T05 (US3's list and reading, to the GM) after T04. T06
(SC-004's measurement) waits on that 483 trial's landing.

**D9 - the working checklist's steps (US2 scenario 2).** Source notes: 477 T410 has landed (7b8509d928) process-format.md's `source_notes` rule -
the converting builder writes `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md` before it hands in, outside the tree,
the builder's and never the ident's, and `make builder-brief` names it in that task's later briefs
(`rust/gate/crates/task/src/builder_brief/handoffs.rs`). The procedure file names that rule and path (US2 scenario 2's last
line); it is in no diff. Cheap checks first: `l7r-gate check process-idents` and `check md-size` run alone before `make quick`;
where 477 T409, still open, lands a tool for it, the procedure file names it instead.

## Review history

- 2026-12-12, round 1: CHANGES REQUIRED, 5 items (source notes at T410's path; unfiled kinds run default; diff held to declared scope; batched review skips every procedure; default brief checked, not byte-matched), applied.
- 2026-12-12, round 2: FAITHFUL.
- 2026-12-12, round 1: FAITHFUL.
- 2026-12-16, round 1: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/03-t05.md`
- `plan/04-t06-to-t10.md`
- `plan/06-t09-to-t12.md`
- `plan/10-t19.md`
- `plan/11-t22-to-t28.md`
- `plan/12-t30-to-t25.md`
- `plan/12-t30-to-t34.md`
- `plan/13-t26.md`
- `plan/14-t36-to-t25.md`
- `plan/15-t27-to-t40.md`
- `plan/15-t27-to-t41.md`
- `plan/16-t42-to-t47.md`
- `plan/17-t49-to-t50.md`
- `plan/18-t54-to-t55.md`
- `plan/19-t59-to-t61.md`
- `plan/22-t68-to-t72.md`
- `plan/23-t73-to-t74.md`
- `plan/24-t75-to-t78.md`
- `plan/25-t79-to-t74.md`
- `plan/26-t82-to-t95.md`
- `plan/26-t82-to-t85.md`
- `plan/27-t86-to-t94.md`
- `plan/28-t96-to-t98.md`
- `plan/28-t94-to-t104.md`
- `plan/29-t99-to-t108.md`
- `plan/30-t105-to-t100.md`
- `plan/31-t111-to-t110.md`
- `plan/32-t112-to-t113.md`
- `plan/33-t114-to-t120.md`
- `plan/36-t127.md`
- `plan/39-t134-to-t137.md`
- `plan/40-t138.md`
- `plan/41-t139-to-t141.md`
- `plan/43-t144-to-t147.md`
- `plan/44-t150-to-t149.md`
- `plan/47-t152-to-t153.md`
- `plan/49-t159-to-t162.md`
- `plan/51-t164-to-t167.md`
- `plan/52-t168.md`
- `plan/53-t171-to-t174.md`
- `plan/54-t175.md`
- `plan/55-t176-to-t177.md`
- `plan/56-t178.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T179 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T179 Approach (checklist part A)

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

### T176 (485 T174 found a procedure line in tasks/04-t49-to-t59.md and read the plan crate as missing it)

- **Approach**: the premise does not hold; the miss was stale data, not the reader. `procedure.rs`'s `replacing_in` reads
  `once::tasks`, which reads tasks.md through `tasks_parts::SERIES.full_with`, every part tasks.md LISTS read back in place - the
  same text `tasks::open_text` gives. `tasks/04-t49-to-t59.md` (and `02-t54.md`, `03-t56-to-t43.md`) are listed by no line of
  tasks.md: 30da71c46d (2026-12-15 09:51) rolled tasks.md over into parts 03 and 04, and fdce6c393f a minute later restored tasks.md
  by hand "as staging holds it", un-split, dropping the list; a later roll-over cut the tasks again into the four listed parts. Of the
  21 task ids in the three unlisted files, every one stands in a listed part (15) or the archive (6: T11, T35, T54, T56, T57, T59;
  T57, the procedure line 485 T174 counted, ticked in `archive/tasks-done/044-T57-T57.md`) - measured 2026-12-16 by grep of each id
  over tasks.md, the listed parts and `archive/`. So the three stale files are to be removed (T179, below), and a test pins the task's
  scenario: a procedure line rolled into a LISTED part is held on its close-out and passes once it is recorded, and the same part
  unlisted is no open task (`procedure/tests.rs`, `a_procedure_task_rolled_into_a_listed_part_is_held_on_its_close_out`).
  Red-first: the test passed on the old code (1 of 1 green, 0 failing; `make rust-test ONLY=plan::procedure::tests`, 10 ran) - no
  code bug in the reader, so no change to it.
- **The hand-in's bug the removal met**: the first `make builder-done` stopped on "No such file or directory (os error 2)", the work
  put back uncommitted. The carry's `clean_boxes` (`rust/gate/crates/land/src/land/carry/resolve.rs`) reads every tasks.md and
  tasks part the picked commit names from the tree to restore bare boxes' lines, and a part the commit removes is not there, so no
  removal of a tasks part could be handed in. Fixed here: a path absent from the tree is passed over (a removed part has no boxes
  to restore). Red-first: `carry/tests/spec.rs`'s `a_tasks_part_the_work_removes_is_carried_removed`, 1 of 1 failing on the old code
  (exit 2, "carry: No such file or directory (os error 2)"), green on the new (observed 2026-12-16, method: `make rust-test
  CRATE=rust/gate/crates/land ONLY=...`). The flow test's case (common.md's THE FLOW TEST, the change being the hand-in's):
  `flow/tests/hand_in.rs`'s `a_hand_in_that_removes_a_tasks_part_puts_the_removal_on_staging`, 1 of 1 failing with the fix taken
  out ("hand-in: No such file or directory (os error 2) - the work is back in the tree uncommitted"), green with it (observed
  2026-12-16, method: `make rust-test CRATE=rust/gate/crates/lane ONLY=...`); in this task's one commit, a builder making no other.
- **The removal waits for the fix**: the hand-in runs the coordinator's built tool, not this tree's, so it stopped the same way a
  second time with the fix in the tree (observed 2026-12-16, method: `make builder-done`, the Makefile's recipe running
  `$coord/scripts/gates/l7r-gate.sh` at hand-in-base `staged`). The three parts are put back and their removal filed as T179, to
  run once this fix is on develop; T176 hands in the fix and the tests alone.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the scenario pinned, the stale parts' removal filed (T179) | the test, green before and after | none | none | none |
| a removed tasks part carried | the carry test, red before, green after | none | none | none |

### T176 Approach (checklist part A)

1. **The goal, in the world.** A procedure task whose line was rolled into a `tasks/` part is held on its close-out as from tasks.md;
   a hand-in can carry a tasks part's removal, so 485's stale parts can go (T179).
2. **The constraints.** 485 plan D5 (a procedure task judged on its close-out row), 477 T330 (the open tasks' parts, read whole by
   every reader through the list).
3. **Where each comes from.** O: grep of 485's `tasks/*.md` against tasks.md's list and the archive (2026-12-16); `git log -S` of the
   list lines (30da71c46d, fdce6c393f).
4. **Do they describe the world here?** Yes: the three files were last written by 30da71c46d and 123f03a95d (observed 2026-12-16, method: `git log` of
   each file and a grep of each id over tasks.md, the listed parts and the archive), every id in
   them found elsewhere.
5. **The order.** After 485 T174, which filed it; before T177 and T179.
6. **The exits.** Green: the pinning, carry and flow tests green, `make builder-checks CRATE="rust/gate/crates/plan rust/gate/crates/land rust/gate/crates/lane"` clean.
   Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** The task line named a reader bug; the probe showed the reader reads every listed part, so the fault was the
   files the list dropped.
8. **The budget.** One landing.
9. **Done, measured.** The pinning, carry and flow tests green; the carry and flow tests red on the old code (observed 2026-12-16,
   method: `make rust-test ... ONLY=`). 485's stale parts stand until T179.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of 485's tasks/ saw an open T57 the feature had archived, and filed a false finding (T176 itself);
    no map changes.

**Found and left?**
- A part file its list does not name goes unseen by every check, so a stale one stood a day and misled 485 T174's builder; a
  grep of plan.md's backquoted names also found 5 plan parts unnamed (477 `plan/90-t561.md`; 485 `plan/03`, `19`, `20`, `21`),
  unconfirmed against the plan's HEAD series. Not fixed here: a new check over every record's parts is a mechanism of its own,
  beyond this data fix. Filed as T177; lands before T172.
- 485's three stale parts still stand, an open T57 that 485 archived among them, which misled one builder. Not fixed here: the
  hand-in that would carry their removal runs the coordinator's built tool, which stops on it until this task's fix lands. Filed as
  T179; lands before T177.

**Performance work?** no

**Decided by a measurement?** no

### T176 repair r580 (lane-555's batch gate red on lint and coverage)

- **What the gate named** (`/diagram/.git/l7r-lane/attempts/lane-555-2.log`, 2026-12-16): `static`'s rust lint red on
  `measure` (2 errors), `plan` (1) and `l7r_shared` (2), and rust cover red on `measure` (`check_changes.rs` line 153) and `task`
  (`task_add.rs` line 631). Only the `plan` lint is T176's own (its test's `held` beside `head`); `measure`'s came with 477 T620's
  `check_changes.rs`, and `l7r_shared`'s and `task`'s with 477 T626's detection filing.
- **Mended here, T176's own**: `procedure/tests.rs`'s `held` (beside `head`) renamed `refused` (`similar_names`), no behavior
  changed; `make builder-checks` with lint clean on `plan` (observed 2026-12-16).
- **Not mended here, the base holding it**: while this repair ran, staging ejected T626 and then took its repair r581
  (7f00dd406c, the hand-in's base), which mended T626's reds and T620's `check_changes` lint and coverage beside them. This
  repair's own fixes of those lines (the same renames, the hasher generics, a `ceil_log2` test) were met as a conflict at the
  hand-in and the base's text kept; nothing of `measure`, `l7r_shared` or `task` is in this hand-in.
- **Red-first**: the old code's count is the gate's own - 1 lint error in `plan` (the log above); the rename passes on the old
  behavior, a lint and not a behavior change.
- **The gate's other red, hooks-test, not this repair's**: `test-discard-hooks.sh`'s `git checkout -- mine.txt` (1 of 33) passed
  33 of 33 run again in this tree (observed 2026-12-16, `bash tests/hooks/test-discard-hooks.sh`), and `test-l7r-gate.3.sh`'s embed
  serve ended rc 137, a kill, while memguard was killing builds at the 10 GB cap that hour - neither reproduced, nothing changed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the plan lint | clippy clean on plan | none | none | none |
