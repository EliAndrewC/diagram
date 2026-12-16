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
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T141 to T141 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->

### T150 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T150 Approach (checklist part A)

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

### T148 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T148 Approach (checklist part A)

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

### T149 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T149 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T143 (tested_behaviors_stated's baseline: 2,657 tests in 342 rows of the ten new-layout idents' citing code named no card rule, 485 T131; measured 2026-12-16 (l7r-gate check process-idents with the baseline emptied))

- **Approach**: each test the baseline counted is sorted one of two ways. A test that asserts a rule of the card carries
  `// Asserts <IDENT>.<rule>.` as the last line of its doc (a guard suite's numbered section a `# Asserts <IDENT>.<rule>.`
  line under its heading). A test that asserts none - the citing code's other behavior, a seam, a parser's corner, another
  ident's rule - is listed in the ident's `ident.json` `untested_by_design`, a whole file where none of its tests asserts the
  card, one test where its file's others do, each with its why. The baseline file is left empty: `l7r-gate check process-idents`
  with no baseline row reads 0 problems, measured 2026-12-16 (l7r-gate check process-idents with the baseline emptied); 344 rows red before the sort, the 2 owed date triggers
  unchanged. Each ident's `refs.json` is regenerated with `make process-refs`. Three test files the citation lines carried past
  the 1,000-line bar (measured 2026-12-16, check file-scale --delta) are split, cited tests moved whole into a module of their own: `task/src/builder_queue/tests/owed_tick.rs`,
  `guards/coordinator_hooks/tests/unbriefed.rs`, `guards/pool_idle_hooks/tests/pause.rs`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| sort and empty the baseline | n/a: comments, ident.json and refs.json alone | n/a | none | file what cannot be sorted |

### T143 Approach (checklist part A)

1. **The goal, in the world.** Every test of the code citing a new-layout ident says which card rule it asserts or why none,
   so the process-format review reads the claim beside the test, and the baseline is empty.
2. **The constraints.** 485 T131's checked rule (`docs/process/process-format.md` `tested_behaviors_stated`): a citation in
   the test's doc or body comment, a suite case's in its section's `#` comment; an `untested_by_design` entry names a test
   found and gives a why; the baseline only shrinks.
3. **Where each comes from.** R: `process-format.md`'s rule; O: the check's own listing of each unstated test, run with the
   baseline emptied (2026-12-16).
4. **Do they describe the world here?** Yes: the check run on the sorted tree names no unstated test, no unused entry and no
   stale refs (0 problems, measured 2026-12-16 (l7r-gate check process-idents with the baseline emptied)).
5. **The order.** After 485 T131 (the rule and its baseline); before any later edit adds a test to the citing code.
6. **The exits.** Green: `check process-idents` clean with an empty baseline and the first tier's checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the check lists each test by file and name.
8. **The budget.** One landing.
9. **Done, measured.** `check process-idents` 0 problems with `docs/settings/tested-behaviors-baseline.jsonl` empty.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a reader of the map sees; not a defect - the baseline counted a known debt, now paid.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

**Decisions:**

- A test's rule is read from its name and doc where they decide it, and from its body where they do not: every listed Rust
  test's body was screened for its card's rule words (each rule's constants, commands, refusal wording and helper names; 246 of
  1,521 listed tests held one, measured 2026-12-16 (a scratch screen over the ten ident.json files)), and each hit whose name left
  it open was read. Ten read as asserting a rule and are cited now: wait_ceiling three times and proof_of_life once
  (WAIT_BOUNDED_BY_PRODUCER: `wait/tests.rs`, `no_poll_hooks/tests.rs`), leaks_named (`rustc/tests/cover.rs`),
  filings_own_files three times (`file_staged/tests/committed.rs`), queue_file (`shared/src/builder_queue/tests.rs`). Why: the
  plan review (2026-12-16) ruled that a name and doc alone mis-list a test whose body asserts a rule.
- A whole file is listed only where none of its tests asserts the card; in a file holding a cited test each uncited test is
  listed by name, as the check names them. Why: a file entry covers every test of its file, so a later uncited card test added
  beside a cited one would pass unseen (the plan review, 2026-12-16). Four files moved from a file entry to named tests, measured 2026-12-16 (l7r-gate check process-idents
  naming each file's uncited tests) (`runner/run/snapshot/pending.rs`, `shared/src/builder_brief.rs`, `rustc/tests/cover.rs`, the finished-run suite);
  `committed.rs`'s three tests are all cited, its entry dropped.
- The two suites (measured 2026-12-16, check process-idents with their file entries dropped) whose section headings opened `--- <n>.`, which the check does not read as a section, now open `<n>.`
  (`tests/hooks/test-gate-write-hooks.sh`, `tests/hooks/test-finished-run-hooks.sh`), and each section that asserts a card rule is
  cited under its heading: gate-write's four (tree_still, and unseen_changes in its section 3), finished-run's dead-producer
  section (dead_waiter_reported, writer_alive). The finished-run suite's other cases are listed by name under
  WAIT_BOUNDED_BY_PRODUCER, and the file whole under GUARD_MESSAGE_TERSE, none of its cases asserting that card. Why: citing is
  possible, and a heading's changed printed line is no regression.
- The three files past the bar (measured 2026-12-16, check file-scale --delta) are split by moving cited tests whole, never by trimming comments. Why: `check file-scale`
  says split, never trim.

