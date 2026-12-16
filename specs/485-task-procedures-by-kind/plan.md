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
- `plan/34-t121.md`
- `plan/35-t123-to-t126.md`
- `plan/36-t127.md`
- `plan/37-t129-to-t131.md`
- `plan/39-t134-to-t137.md`
- `plan/40-t138.md`
- `plan/41-t139-to-t141.md`
- `plan/42-t142-to-t143.md`
- `plan/43-t144-to-t147.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T141 (history_on_change's mechanical half, found by 485 T135: 64 of the 520 format findings a task the code credits with a change no entry names)

- **Approach**: a new mode of the process-idents check, `l7r-gate check process-idents --history-gaps <IDENT>`, behind `make
  process-history-gaps IDENT=` (`rust/gate/crates/checks/src/checks/process_idents/history_gaps.rs`). It reads the citing files
  the ident's `refs.json` lists (`citations[].file`), adds each `.rs` file's tests (`<stem>/tests.rs` and every file under
  `<stem>/tests/`, the procedure's "(their tests too)"), reads each `<feature> T<n>` they name with `capture.rs`'s `ids` (a
  `461 T148, T255` run read as two), and prints each one `history.md` does not name, sorted, with the files naming it and its
  task line (`capture.rs`'s `task_line`, cut at 300 characters). It lists and refuses nothing, exit 0; an ident with no
  directory, of the old layout or with no readable `refs.json` exits 2, the last naming `make process-refs IDENT=`. The
  conversion procedure's `history_on_change` step names the target; the crate's guide gains its row; the target is ruled out
  in `docs/records/measurement-ruled-out.jsonl` (a list, no figure).
  Decision: the Makefile and every `.md` citer are left out and named in the reply, as the task line's measurement left them
  out: the Makefile's citation sits in a file whose help lines name hundreds of tasks of every subject, and a document is no
  code a task changed (deliberate deviation from "the files refs.json lists", for the noise).
  Decision: a reading aid, never a refusal: whether a named task changed a rule is the converting builder's judgment (T135's
  decision), and `history_on_change` stays the `process-format` agent's.
  Decision: the tests are each `.rs` citer's own test module alone, not its other submodules, which are code of their own and
  cite the ident themselves where they carry its rule.
  Measured 2026-12-16 (`make process-history-gaps IDENT=NO_POLLING` in this tree): 34 of 39 ids named lack an entry, the
  tests adding 17 to the task line's 22 (its comm left them out).
  Red-first, measured 2026-12-16 (make rust-test ONLY= and make builder-checks, their summaries): `process_idents/tests/history_gaps.rs`, 3 of 3 failed on the old code (exit 2, the mode unknown); green with the
  cut's case, 4 of 4; `make builder-checks CRATE=rust/gate/crates/checks` clean, 516 tests.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T141 Approach (checklist part A)

1. **The goal, in the world.** A converting builder runs one target and has each task its ident's citing code names that history.md does not, to weigh or call no change.
2. **The constraints.** 485 T141's line; `process-format.md`'s `history_on_change`; the conversion procedure's step; the md-size bar on the procedure.
3. **Where each comes from.** O: T141's line (measured 2026-12-16 (comm over grep, and the scratchpad's format-findings.md): 22 beside 7 on NO_POLLING, 64 of 520 findings); R: the procedure's step.
4. **Do they describe the world here?** Measured 2026-12-16 (make process-history-gaps IDENT=NO_POLLING in this tree): 39 named, 5 in history.md, 34 listed.
5. **The order.** Before T136-T140's conversions, which use it.
6. **The exits.** Green: the tests and builder-checks. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The target's listing on NO_POLLING, above; the next conversions' `history_on_change` findings against T135's 64.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** The procedure at 19,972 of 20,000 bytes, measured 2026-12-16 (wc -c): the base grew to 19,954 meanwhile, so the step was reworded to name the target in 18 more bytes.
12. **Before any fix.** Not a defect fix: a new lister, the finding it serves `history_on_change`'s 64.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - the left-out files follow the task line's own measurement, recorded here.


### T141 repair r565 (lane-537's audit-register refusal of `LINE_CAP`)

- **Approach**: the lane ejected 6221b6f5c0 because `audit-register` read `history_gaps.rs`'s `LINE_CAP` (300, the characters of a
  task line shown before it is cut) as a new threshold by its `CAP` word and found no audit entry covering it. It is a display
  width (`PROCESS: NONE - a display width` on the constant), no wait, cap or budget costing a session time or tokens, and
  `audit_register/detect.rs`'s word list drops display sizes by name (`SHOWN`). Renamed `LINE_SHOWN` in the module and its test,
  value and behavior unchanged.
  Decision: renamed, not covered by an audit entry or passed with `AUDIT_ENTRY_OK`: an entry would register a display width as a
  mechanism with a falsifier it cannot have, and the detector's own rule names display sizes as what it leaves out.
  Red-first, measured 2026-12-16 (`l7r-gate check audit-register --delta` in this tree): exit 1 on the ejected change, the
  refusal naming `LINE_CAP`; exit 0 after, 166 entries well formed. `make builder-checks CRATE=rust/gate/crates/checks` clean.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T141 repair r566 (origin/main eba2c85e17, T141's eject, could not be merged into staging)

- **Approach**: main's one commit past the merge base 6c4f8cc786, eba2c85e17, is the lane's eject of T141 (6221b6f5c0); staging
  already holds the same revert as 78ebfef2f3 (`git show` of the two diffed: identical) and re-landed T141 after it with repair
  r565 (dec370d122), renumbering its archive parts to `plan-done/091-T141-T141.md` and `tasks-done/089-T141-T141.md`. Merged,
  git read the revert against a base that has T141: 9 paths auto-merged to main's side, which would undo r565, and 8 stood
  unmerged (the two archive parts and `history_gaps.rs` with its tests deleted by main, `refs.json`, the archive index and
  `INDEX.md`, `plan.md` both changed). The archive merge's same-name-part rule then ran `git checkout --theirs` on 091, which main
  never had, and stopped. Resolved by taking staging's side whole for all 17 paths (`git checkout HEAD --`), so the merge
  commit's tree is staging's 90f6e0bd32 plus this section.
  Decision: staging's side whole, not a per-file merge: main's change is already in staging's ancestry as 78ebfef2f3, and every
  difference past it is r565's deliberate re-landing, which the correctness tier has yet to judge on its own.
  Red-first, observed 2026-12-16: the runner's merge of eba2c85e17 into 90f6e0bd32 aborted (`git checkout --theirs -- .../091-T141-T141.md`:
  "does not have their version"), 8 unmerged paths; after, `git diff HEAD` empty but for this section and 477 T609's filing, nothing unmerged.
  Not fixed here: the archive merge's `--theirs` on a part the incoming side deleted (`rust/guard/shared/src/speckit/archive/merge.rs:395`), a guard crate outside an integrate repair's merge. Filed as 477 T609; lands before the next eject re-landed beside a main that carries it.

### T141 repair r566 Approach (checklist part A)

1. **The goal, in the world.** staging and develop take origin/main eba2c85e17 and the lane moves again, T141 as r565 re-landed it.
2. **The constraints.** Never rewrite history; the hand-in is the merge; r565's re-landing kept.
3. **Where each comes from.** T: the repair's brief. O: `git log 90f6e0bd32..eba2c85e17` (one commit) and the two reverts' diffs compared, 2026-12-16.
4. **Do they describe the world here?** Yes: the tree is staging's tip with eba2c85e17 merged in, its MERGE_HEAD eba2c85e17.
5. **The order.** Before staging and develop move past r566.
6. **The exits.** Green: nothing unmerged, the tree staging's. Red: what failed recorded and the repair set down.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `git diff 90f6e0bd32` names this plan.md and 477 T609's filing alone.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding: the integrate merge's stop, repair r566.

**Found and left?**
- Not fixed here: the archive merge's `--theirs` on a part the incoming side deleted lies in the guard crate, outside an integrate repair's merge. Filed as 477 T609; it orders before no open task, firing only on the next ejected change re-landed while main carries its revert.

**Performance work?** no

**Decided by a measurement?** no
