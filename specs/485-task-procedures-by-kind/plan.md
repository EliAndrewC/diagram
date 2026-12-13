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
- `plan/07-t13-to-t14.md`
- `plan/10-t19.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T20 to T20 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->

### T18 (483 T59's conversion brief was refused a second time, its queue entry declaring no `files=`, 2026-12-13)

- **Approach**: a kept filing whose line runs `process-decision-conversion` (`task_add/procedure.rs`'s new `queued`, called last
  in `task_add.rs`'s `kept`) writes its queue entry through `make queue-add`'s own code, `builder_queue::run("queue-add", ...)` -
  so its box check, its clone-only rule and its procedure copy stand as for a hand `make queue-add`: `<T> fix crates=-
  files=docs/process/<IDENT>,<citing files> procedure=process-decision-conversion`. The citing files are a `git grep -l -F
  <IDENT>` over the filing tree's tracked files, each kept only where the brief's own reading (`builder_brief/procedure.rs`'s
  `cites`, made `pub(crate)`) finds a `PROCESS:` line naming the ident whole; a file under the directory is left to the
  directory's path. The brief reads the clone's queue alone, so a filing from any other tree keeps its box and says the exact
  `make queue-add F= T= KIND=fix FILES="..."` to run there, never a refusal (the box is written by then). The procedure file's
  opening check and `make task-add`'s help say it. T17 landed first, so this was not folded into it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| queue entry at filing | `a_conversion_s_filing_queues_it_with_its_files` (red on the old code: 2 passed, 1 failed of `task_add::tests::procedure`, no queue.txt written) | n/a | none | n/a |
| from a pool tree | the same test's last case: the box kept, `T04 not queued` and its `make queue-add` said | n/a | none | n/a |

Decisions: the entry by queue-add's code in process, not a second writer (its refusals and the procedure copy kept one); from a
non-clone tree a notice with the command, not a refusal (the box already written and kept, as `closed` says its notice);
`crates=-` (a conversion's code change is comment lines alone; a citing crate's checks are the working checklist's
`make builder-checks`); `docs/process/GATE_PREFLIGHT_FIRST/measurements/quiz/questions.md` taken from `staging`'s text, its line
41 the bare `quick_engine_last` staging already holds, so `check process-idents` over this tree's delta is clean and the hand-in
onto `staging` carries no change to it.

Repair r500 (lane-447's gate, 2026-12-13, log `lane-447-3.log`): the gate refused T18's tick because its snapshot 3a52536776
held the unfilled stub and no CLEAR review, so the lane ejected 101021e353 from `staging` while `develop` kept it (ticked by
check-2520), and the correctness tier's check-2527 caught the revert. The repair re-applies the ejected change's code on
`staging`'s tip byte-identical to `develop`'s copy (`git diff --cached develop` over the eight code and doc files: none,
2026-12-13) and keeps this section inline here, filled; the commit's `plan/09-t18.md` part, the same text, is dropped so the
section stands once. No new decision: the code is the one reviewed above; `make builder-checks CRATE="rust/gate/crates/task"`
clean (607 passed, 2026-12-13).

### T18 Approach (checklist part A)

1. **The goal, in the world.** A conversion filed by `make task-add PROCEDURE=process-decision-conversion` in the coordinator's
   tree is briefed at once: its queue entry stands with the `files=` the opening check reads.
2. **The constraints.** D4 (the opening check: each `files=` path under the ident's directory, a `PROCESS: <IDENT>` citer or a
   conversion record), 485 T07 (one reader: the brief's own `cites`), queue-add's clone-only rule (the queue every reader reads
   is the clone's).
3. **Where each comes from.** O: 483 T59's two refused briefs, 2026-12-13 (the task line's figures); the rule read in
   `builder_brief/procedure.rs`'s `conversion`.
4. **Do they describe the world here?** Yes: the old filing wrote no queue entry (the red-first run, 2026-12-13), which the
   brief refuses as "its queue entries declare no files=".
5. **The order.** After T17 (the ident in backticks at filing, which `queued` reads).
6. **The exits.** Green: the test the table names and the task crate's first tier. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one call of `kept` per kept box, the queue's one writer reused, found by grep 2026-12-13.
8. **The budget.** One landing.
9. **Done, measured.** The new test passes; `make builder-checks CRATE="rust/gate/crates/task"` clean (599 passed, 2026-12-13).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** `task_add.rs` stood at the 1,000-line bar: the call takes the line `incoming`'s doc
    comment gave up by one rewording, the code in `task_add/procedure.rs`.
12. **Before any fix.** A conversion filed as the procedure asks was refused at its brief for want of an entry the filing could
    write (a wrong outcome), costing a hand `make queue-add` and a second brief.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T21 (483 T59, 2026-12-13: make procedure-close still could not close GATE_PREFLIGHT_FIRST's conversion - T20's NONE triage.json read `{"units": {}, "checked": []}`, every process claim never judged and so owed process-drift, not a triage; and the hand-in ref 7237f27e26 stood on was settled away by the carry)

- **Approach**: two changes, red-first. (1) `rust/gate/crates/claims/src/claims/process.rs` (`triage`) and
  `process/bundles.rs` (`checked_in`, `none`, `triage`): every `triage.json` the process triage writes names beside `units` and
  `checked` the key `cited`, every claim the triage read - its never-judged claims too, which are owed process-drift and no
  triage and so stood in neither list. `rust/gate/crates/plan/src/plan/procedure/close.rs` (`triage_refusal`): a reply, NONE or
  another ident's, stands where `cited` names a claim of the ident and no `units` key names one (the ident was owed no triage);
  an ident owed a triage still needs its `TOUCHES` line or the NONE beside its units, as before. (2)
  `procedure/close/scope.rs` (`commits_of`, `carries`): the close-out reads the task's hand-in refs AND every non-merge commit on
  any ref (`git log --all`) whose subject opens `<number> <task>` followed by no letter or digit (`483 T59: ...`, `483 T59 (fix
  round 1): ...`, never `483 T590`), each once; a failed read is said, never read as none (462 T650). The task's own commits
  carry its `make queue-add` line, so the feature's `queue.txt` is in the close-out's scope by path (a make target's write, as
  D6's other records are; the queue entry's `files=` were already read from the tree, not the commit). Red-first, measured 2026-12-13
  (`make rust-test ONLY=`): the old code failed 2 of 22 `claims::process::tests` (no `cited` written) and 2 of 9
  `plan::procedure::close` tests (a NONE beside a `cited` triage refused; no commit read where no ref stands). Measured on the
  real case 2026-12-13 in this tree: `make claims-triage KIND=process` read 265 claims, `cited` naming
  `rust/gate/crates/measure/src/preflight.rs::(file)#GATE_PREFLIGHT_FIRST`; `make procedure-close F=483 T=T59` with that reply
  refused only the missing FORMAT and QUIZ files given as placeholders - the triage and the scope over 483 T59's 10 subject
  commits on `--all` passed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | - | - | - | - |

### T21 Approach (checklist part A)

1. **The goal, in the world.** 483 T59's conversion of `GATE_PREFLIGHT_FIRST` closes out by `make procedure-close` with the
   triage's own recorded reply and the commits that carry it, after a carry has settled its hand-in ref away.
2. **The constraints.** Plan D6 (TRIAGE names the ident's process claims; the task's diff held to D4's scope; no escape); 479
   T15's triage form (`units` read by `make claims-triaged`, untouched: `cited` is a new key beside it); 462 T650 (a failed read
   never read as none).
3. **Where each comes from.** O: the task line (483 T59's close-out, 2026-12-13, under `ask:t59-r488-uncarried-done-ref`); O:
   `make claims-triage KIND=process` in this tree, 2026-12-13 (`{"units":{},"checked":[]}`, 265 claims all `new`); O: `git log
   --all --grep` for `483 T59`, measured 2026-12-13 (`time`, `wc -l`: 10 commits, 0.33 s).
4. **Do they describe the world here?** Yes: the red tests reproduce both refusals on scratch repositories, and the real case
   passes on the new code.
5. **The order.** None: 483 T59's close-out waits on it.
6. **The exits.** Green: the claims and plan crates' tests whole by `make builder-checks`, measured 2026-12-13 (its run). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The 4 red cases green; claims 253 and plan 336 tests pass whole, measured 2026-12-13 (`make builder-checks`).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it answers: a conversion's close-out could not be recorded where its claims were never judged or its hand-in ref was carried away.

**Found and left?**

- A `PROCESS:` mention written mid-line in a comment (`derived_quick.rs:67`, `Makefile:1546`) is read as no process claim, so
  GATE_PREFLIGHT_FIRST's triage shows one claim of its three citing files. Not fixed here: whether such a mention is a citation
  is a ruling on `process/cite.rs`'s forms, outside a close-out fix. Filed as T22; lands before T06 (the next conversion trial, whose triage would miss such citations).

**Performance work?** no

**Decided by a measurement?** no

### T22 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T22 Approach (checklist part A)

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

