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
- `plan/13-t35.md`
- `plan/14-t36-to-t25.md`
- `plan/15-t27-to-t40.md`
- `plan/15-t27-to-t41.md`
- `plan/16-t42-to-t47.md`
- `plan/17-t49-to-t50.md`
- `plan/18-t54-to-t57.md`
- `plan/18-t54-to-t55.md`
- `plan/19-t59-to-t61.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T58 (the GM 2026-12-15: a builder whose change is comments alone should not recompile - "that can happen at the promotion phase")

- **Approach**: a new verb `l7r-gate rust comments --base <rev>` (`rust/gate/crates/rustc/src/rustc/comments.rs`) reads the tree's delta against develop's merge base (`changed::delta`: the diff, the work tree, the untracked files) and prints `comments` or `code`; `make builder-checks` asks it first. On `comments` it runs the format alone (rustfmt compiles nothing) and no test, dependents' check, dependents' tests or lint, and says why on one line; on `code`, or no answer (no develop, a usage exit), every step as before. file-scale, spec-lint and process-idents, which compile nothing, run whatever it says. A `.rs` file is judged by comparing its two sides with every comment taken out by a small lexer (strings, raw and byte strings, chars and lifetimes told apart, nested block comments, whitespace outside literals read as one space), never by a line's look, so a `//` line inside a string literal reads as code. A shell file (by `.sh`, or a `#!` first line naming sh or bash), a Makefile or `.mk` is the same where its non-`#` lines are, in order, a `#` line after a line ending `\` kept as code; any `.md` change is plain (the task's words). Anything else, or a file not UTF-8, is code.
- **Doc comments are comments** (round 1's finding, T58-docs-branch, taken): the task line had a `///` or `//!` change run clippy alone, from lane-486's r530 (`doc_lazy_continuation` on a `//!` line); the GM's words part no comment from another and put the catching at the promotion, so a doc-comment change takes the `comments` path like a plain one, and a doc line clippy refuses goes red at the promotion's lint. With that the task line's citation clause (a PROCESS: citation written as a plain `//`, so citing costs no compile) has nothing left to save: every comment form now compiles nothing, so this task changes no citation rule and leaves 485 T54's sweep as T54 states it.
- **builder-done's first pass**: unchanged - at the live hand-in base `staged` it already compiles nothing (spec-lint, the audit register's delta check, the Decisions list; pinned by `land`'s `hand_in/tests.rs`, "the first pass at hand-in asks no coverage run, nor the gate", no `rust` call), so there is nothing there to skip.
- **Red-first**: the old `l7r-rust` refused `rust comments --base develop` with its usage text, exit 2, measured 2026-12-15 (the tree's binary before the change, run by hand). The new tests `rustc::tests::comments` pass, 4 of them, measured 2026-12-15 (make builder-checks' output): the lexer, each file's change, the verdict over a scratch repository, the verb's usage. `make builder-checks CRATE=rust/gate/crates/rustc` is clean, 331 tests, the 2 dependents `rust/gate` and `lane` compiled and their 15 reached tests clean, measured 2026-12-15 (make builder-checks' output).

### T58 Approach (checklist part A)

1. **The goal, in the world.** A builder whose task changes only comments (a PROCESS: citation, a doc line, a note in a script) waits on no compile, test or lint; the promotion's checks still run everything.
2. **The constraints.** The GM's sentence: a comment-only change does not recompile in the builder, the promotion phase doing it. The first tier stays (common.md, TWO TIERS): format, file-scale, spec-lint, process-idents still run.
3. **Where each comes from.** G: the GM 2026-12-15 (request.md). O: the recipe run in a scratch repository, below.
4. **Do they describe the world here?** Yes: the recipe's two branches were run and their calls logged, measured 2026-12-15 (make -s builder-checks in a scratch repository, a stand-in l7r-gate.sh logging its calls): `comments` ran format and process-idents alone; `code` format, test, check --dependents, test --dependents and process-idents.
5. **The order.** Before 485 T54, which waits on it.
6. **The exits.** Green: builder-checks clean and the two branches' calls as above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The scratch-repository run of the recipe's two branches and `rustc::tests::comments` green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a map defect: a builder's comment-only change no longer waits minutes on builds and tests whose outcome it cannot move. What it lets through to the promotion - a doc line clippy refuses, and a `#` line inside a shell heredoc read as a comment, the one case the line reading cannot tell (named in the module's head) - is caught there, which runs every check.

**Found and left?** none

**Performance work?** yes - it makes the builders' loop faster (a comment-only builder-checks runs no cargo build), a tooling-speed task, not an engine-speed one; no figure of minutes saved is claimed here.

**Decided by a measurement?** no


### T58 repair r541 (check-2760 red in hooks-changed's test-l7r-guard.sh, a tier-only red T58's files do not reach)

- **The red**: check-2760 (snapshot 7989adf6ec, T58 alone over develop a5311990db) failed `make check-tier hooks-changed` on `test-l7r-guard.sh`, 28 of 192, every one a detached-build or link-heal check reading build.log, where 477 T82's line says `the detached build (pid ...) began; its stderr is /dev/null (NOT build.log)`, measured 2026-12-15 (/diagram/.git/l7r-lane/attempts/check-2760.log).
- **Not T58's**: T58's 17 files touch no hook source (the Makefile's builder-checks recipe, the rustc crate, specs); `l7r-guard deps --own` over them names neither `l7r-guard.sh` nor `l7r-gate.sh`, measured 2026-12-15 (run by hand in this tree). The same 30 failures, the same `/dev/null (NOT build.log)` line, are in the kept log of 2026-12-14T01:56Z with no T58 in the tree (/diagram/.git/l7r-hooks-failed/20261214T015627...-l7r-guard.sh-p2406992.log), the red 477 T82 named tier-only (check-1591..1594).
- **Red-first**: none possible - no code of T58's is wrong, and the red is not reproduced outside the tier: `make hooks-test SUITE=l7r-guard.sh` in pool tree b5 with T58 applied is green, 345.0 s, measured 2026-12-15 (its output). So T58 is handed in again unchanged.
- **Found and left?** The tier-only red itself. Not fixed here: its cause is in the tier's environment, not seen outside it (a probe of the close loop at l7r-guard.sh line 206 with an inherited descriptor kept stderr, measured 2026-12-15, so that guess is out). Filed as 477 T573; lands before no 485 task (it blocks no T58 work, only the tier's next run of that suite).
- **Decided by a measurement?** yes - the suite's green run in b5 and the 2026-12-14 kept log decide it is not T58's.

### T66 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T66 Approach (checklist part A)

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

### T67 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T67 Approach (checklist part A)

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

### T68 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T68 Approach (checklist part A)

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
