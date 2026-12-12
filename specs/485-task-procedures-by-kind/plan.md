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

**D1 - the kind on a task (US1 scenario 3, FR-003; how is the plan's).** The tag is `[procedure: <name>]`, written after a task
line's leading tags beside `[kind: <change kind>/<domain>]`; the word "procedure" keeps it apart from 477 T343's change kind and the
brief's KIND= (this plan's choice). The first name is `process-decision-conversion`. One reader in the shared crate,
`l7r_shared::procedure`, lists the procedures and reads a line's tag; `make task-add PROCEDURE=<name>` writes it. It accepts a
name with a procedure file, or one of US3's list with none yet (`research`, `implementation`, `tooling`, `documentation`), whose
task runs the default (FR-002, Edge Cases); it refuses only a name with neither. `make queue-add` copies the line's tag into the entry as `procedure=<name>`, refusing a `PROCEDURE=` that
differs from the line. A line with no tag runs the default (FR-002).

**D2 - the procedure file (US1 scenario 1, FR-001; where is the plan's).** `docs/process/procedures/<name>.md`, three `## `
headings in order - `Opening check`, `Working checklist`, `Close-out` - and one line under the first naming whether it replaces the
plan review (`replaces: plan review` or `replaces: nothing`). A checklist step is a list line, its pitfall a nested line under it.
The reader refuses a file missing a part or the `replaces:` line, and `make quick` runs it over every procedure file. A
`replaces: plan review` file whose Close-out names no recorder command is refused too (US1 scenario 4: no replacement named, no
skip). `docs/process/procedures/CLAUDE.md` holds US3's list (T05).

**D3 - the brief (US1 scenario 3, SC-003).** `make builder-brief` reads the task's tag. For a procedure replacing the plan review,
its standing block names the procedure file's three parts, their counts and the file, in place of its plan-section, `make decide`
and plan-review lines, and its STOP POINT line reads: hand in; the close-out is the session's. For a `replaces: nothing`
procedure, the block names its three parts beside the plan-section, `make decide` and plan-review lines, with today's STOP POINT. The
brief names the parts and does not print their text, as T03 built it: the file is read whole by the builder, and the block stays
under the size `agent-prefix-hooks` refuses a repeat of (this plan's reading of SC-003's "carries"). A default task's block is held to a test that it still carries
its plan-section, `make decide` and plan-review lines and today's STOP POINT, and none of a procedure's text (FR-002, SC-003). `scripts/container/builder/common.md` gains a paragraph THE PROCEDURE beside THE REVIEW
TIER saying so.

**D4 - the opening check (US2 scenario 1, FR-006).** `make builder-brief` runs the procedure's opening check before it takes the
pool tree, so before any edit; a refusal names the task and the default (re-file without the tag), with no escape (the spec gives
none). For `process-decision-conversion`: the task line names exactly one ident in backticks that is a `docs/process/<IDENT>/`
directory at the tree's base, and each path of the queue entry's `files=` is under that directory, is a file carrying a
`PROCESS: <IDENT>` citation, or is one of the conversion's own records, the files a make target writes for it:
`specs/<feature>/tasks.md` and the plan stub `make task-add` writes for a filing, and `specs/<feature>/plan-review.json`, whose
row `make procedure-close` writes (D6). The scope bounds the builder's own edits: what `make task-add`, `make procedure-close`
and the other make targets that write records write is the tool's write, not the conversion's edit, and stands outside it; no
other file of `specs/<feature>/` is in it (this plan's choice; its source notes are outside the tree, D9). T03 as built admits any
file under `specs/<feature>/`; T10 narrows its opening check to this scope. A diff that grows past that scope later is caught by
the close-out recorder (D6).

**D5 - the gates (US1 scenario 4, FR-004; the hold's place, left to the plan, settled here).** The change is made where the plan
crate judges a review owed, `rust/gate/crates/plan/src/plan/status.rs` (`owed_for`, `owed`, its record `plan-review.json`): for a
task whose procedure replaces the plan review it judges the task's close-out record (D6), never a CLEAR verdict. `l7r-gate plan
decided`, `scripts/gates/plan-gate.sh` (the push's hold, run also among the landing's cheap checks,
`rust/gate/crates/land/src/land/cheap.rs`), the tick's hold, `plan-delta` and the landing's first pass
(`rust/gate/crates/land/src/land/ready.rs`) read it; T04 confirms at its base that each reaches `status.rs`, and changes beside it
any that reads `plan-review.json` itself (this plan read only `status.rs`'s record constant and plan-gate.sh's header, observed
2026-12-12, method: grep). The builder-stop hold returns quiet for such a
task, beside 461 T171's tier return, and the hand-in (`make builder-done`) asks neither: the close-out's process-format runs and
quiz are dispatches the session makes after the hand-in (483 T33's brief; 483 T36's line, "agent dispatches a builder may not
make"), so a hold at the stop or the hand-in would wait on what cannot run yet. The hold therefore sits at the tick, the push and
the landing's first pass alone. `make decide` for such a task prints that its procedure replaces the plan review, names the
close-out command, writes nothing and exits 0. Past review tier `builder`, the tier's batched review leaves out every task whose
procedure replaces the plan review, recorded or not; the tick, the push and the landing still hold it until its close-out is
recorded. T04 reruns the spec's search (US1 scenario 4) at its base and lists each caller with its handling in its
Done line; one it finds beyond these is handled the same way, through `plan decided`; quiet only where the caller is a hold at the builder's stop or the hand-in. T04's line carries
`` changes `PLAN_REVIEWED_BEFORE_TICK.tick_held` ``, `` changes `PLAN_REVIEWED_BEFORE_TICK.push_held` `` and `` changes
`PLAN_REVIEWED_BEFORE_TICK.reviewer_records` ``, and that ident's `history.md` gains the entry `check process-idents` asks.

**D6 - the close-out record (US1 scenario 4: "recorded as the plan review's verdict is").** `make procedure-close F=<feature>
T=<task> FORMAT=<verdict file> QUIZ=<summary.md>|unsampled TRIAGE=<claims-triaged reply>` writes the task's row into its
`plan-review.json` in the verdict's form, `as: procedure` and its evidence paths, after checking each: FORMAT's verdict is the
last of the stopping rule's runs and passes, or an arbiter ruling of accept is named; QUIZ's summary reads the bar PASS, or
`unsampled` is allowed by D7; TRIAGE names the ident's process claims; and the task's diff holds to D4's scope: each touched file
outside the ident's directory is in the queue entry's declared `files=` or carries the ident's `PROCESS: <IDENT>` citation, and
changes comment lines alone (`//` in a `.rs` file, `#` in a shell, Makefile or Python file, `<!--` in a `.md` file, a GUESS of
what a citing comment is), past the records D4 leaves to the make targets that write them (`make task-add`'s `tasks.md` line and plan stub, `make
procedure-close`'s `plan-review.json` row), which stand outside the builder's own edits, and `docs/process/claims-index.json`,
which the triage's record writes. A refusal names the
evidence missing; there is no escape, as `reviewer_records` has none. The check tells a make target's write from a builder's
hand edit by path alone, and for the first cut that is enough (this plan's choice). What already stands behind it: a hand edit of
`plan.md` meets the plan-text edit hold (`rust/guard/shared/src/checks/planhold.rs`), which refuses a write to plan text whose
review is running; a task line edited by hand meets the tick's line checks. Any other hand edit of `tasks.md` or `plan.md`
inside a conversion is an accepted limit of this cut (a GUESS, revisited if a trial shows one).

**D7 - the quiz sample (US2 scenario 4; 483 FR-035 beside it, left to the plan, settled here).** 485 FR-005's sample governs
every conversion run under the kind. 483 FR-028's roll-out sample, and FR-035's dropping it on a passed trial, were set before
the kind existed; the roll-out's conversions run under the kind, so FR-035's pass leaves 485's 1 in 5 standing (this plan's
reading: the spec, FAITHFUL later on the GM's later order, sets it). Whether a passed FR-035 trial should set the knob to 0 is
put to the GM with T05's question. The knob is `conversion-quiz-every` (`make tiers`): 1 while the kind is on trial (every
conversion quizzed, 483's next single-decision trial among them), 5 (the spec's 1 in 5, a GUESS) once the GM moves to batches of five (the session sets it
with his words as the REASON). `make procedure-close` refuses `QUIZ=unsampled` where the knob is 1, or where none of the last
conversions, the knob's value less one, recorded under the kind was quizzed; so the quizzed one of a batch is the session's pick, the first unquizzed
past the window by default.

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
- `plan/01-t01-to-t02.md`
- `plan/02-t03-to-t04.md`
- `plan/03-t05.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T06 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T06 Approach (checklist part A)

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

### T10 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T10 Approach (checklist part A)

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

### T07 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T07 Approach (checklist part A)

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

