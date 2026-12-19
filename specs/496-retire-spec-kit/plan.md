# Implementation Plan: feature 496, retire Spec Kit

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-18 | **Spec**: `spec.md` (FAITHFUL, 2026-12-19 round 2, 6103f1b6bc)

**Input**: `spec.md`; `request.md`, both sections, as it stood at 775383552b, and its section of 2026-12-19, at d3f62ecd75. A bare `T<n>` is this feature's. Where this plan says "the
session's choice", neither the GM nor the proposal he approved says it. Out: the extraction into another project, and what
features, tasks and backlogs become (489 T92, T93).

## Summary

The inventory comes first and only reads and writes the rulings (T01 to T07). The session rules on the list in the GM's place, and
nothing is deleted before it has (T08). Then the rules still wanted go to their homes (T09 to T11), the citations follow (T12, T13),
the constitution is deleted (T14), the live documents give our own route (T15) and Spec Kit's files are deleted (T16). Our own files move to `.tooling/`
(T17 to T20). Last, the name leaves our code, once 494 T39 and T40 land (T21 to T23), and T24 runs the closing searches. The task
lines are in `plan/d10-task-list.md`.

## Technical Context

Markdown for T01 to T16, Rust for T12 and T16 to T23: the gate's `author`, `archive`, `record`, `downloads`, `research`, `checks`,
`cohort`, `land`, `plan`, `trials` and `measure_time` crates, `rust/guard/`, `rust/embed/`. HELD files, each opened by `make
guard-edit FILE=<file> WHY="<reason>"` before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`,
`scripts/*.sh`. Tested by `make rust-test CRATE=<crate>`, `make hooks-test` and `make done`. Single-artifact target and performance
bookends: N/A, no generator or engine change.

## Constitution Check

It stands until T14 deletes it, so this plan answers it.

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no interface, pool content, in-world text, generator or map change; their rules
  are ruled by the inventory like the rest.
- **IV, V**: PASS - a GM quotation moves whole, with its date, to one home (D4); no SOURCE block is edited, and no words of
  his in `request.md`.
- **VI, XIII**: PASS - each task line says what proves it; `make done` is green at each landing, each deleting or moving line naming
  what must change in the same landing (D5 to D7).
- **X, XVIII**: PASS - red-first tests; the shared ledgers' test is SC-006's (D7).
- **XIV, XV, XVI, XVII**: PASS - no README of ours is touched (the one deleted is Spec Kit's own extension's); every choice is labeled.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d6.md`
- `plan/decisions-02-d7-to-d8.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D9 - what waits, and how the tools read it.** A line's `(waits: ...)` holds one task or one range of this feature alone
(`set_down_hooks.rs`'s `LANDS`), so T21's wait on 494 is in its words and in its queue entry, which the session writes: `make queue-add
F=496 T=T21 KIND=build-half WAITS="494:T39 494:T40"`. Were one of those
two withdrawn, its wait is dropped. T22 and T23 wait on T21. T08 and T19 are the session's own, and the queue reads no words that say
so: the session gives each its entry as it files it, `make queue-add F=496 T=T08 KIND=closing-half WAITS=session` and the same for T19,
the word that keeps a task from every builder (470 T72). So no builder can tick T08 and release the tasks that delete. T24 waits on
every other task and runs SC-003, SC-005, SC-007 and SC-008 over the whole tree.

**D10 - the tasks** are in `plan/d10-task-list.md`. T01 was filed by `make task-add`; the session files the rest from the list in its
order, since each such filing also joins the pool's standing run list.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 3 items (the constitution's opening unassigned; T14's search before T16; the legacy pool's
  notes in no task), applied, with the `request.md` wording.
- 2026-12-18, round 2: FAITHFUL.
- 2026-12-18, D7's resolver amended, round 1: CHANGES REQUIRED, 2 items (`feature.json`'s writer an exception; T24's wait unread),
  applied.
- 2026-12-18, D7's resolver amended, round 2: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/06-t11-to-t12.md`
- `plan/07-t13-to-t14.md`
- `plan/08-t15-to-t16.md`
- `plan/09-t17-to-t18.md`
- `plan/10-t19-to-t20.md`
- `plan/11-t21-to-t22.md`
- `plan/12-t23-to-t24.md`
- `plan/13-t25-to-t26.md`
- `plan/15-t29.md`
- `plan/16-t30.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T31 to T31 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->

### T33 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T33 Approach (checklist part A)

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

### T33 Filing checklist (in place of the plan review)

1. **Every figure the line names.** three copies, 657 bytes each, sha256 compared 2026-12-19
2. **The population and the share sampled.** 3 decisions hold the block, all 3 read
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T11 (spec FR-003, FR-007, US2 scenario 1: units d, e and f's wanted rules stand in their homes before anything is deleted)

- **Approach**: each of the 83 `wanted` rows of units d, e and f (46, 22 and 15, measured 2026-12-19 (a script over the rows)) was read
  against its source and its home. 44 were written into the home or are held there by text T09 or T15 wrote; 39 stood there whole and
  are unchanged. Each row now says where its rule stands. Nothing is deleted from the constitution or Spec Kit's files.
- **The GM's words**: three passages stood in no live file but the constitution (rows XV-02b, XVII-01 and GV-05). They are now entries of
  `docs/gm-rulings/part-12.md`, found word for word against the constitution, measured 2026-12-19 (a script). Where a row's other words
  stand already in `docs/gm-rulings/` or a feature's `request.md`, the home is not given a copy: row IV-01, itself wanted, has his words
  in one home and others point there.
- **XIV-01 narrowed as T08 ruled**, and XIV-07 with it: a defect in the code being worked on is fixed there with its test; one that needs
  other files or another review round, or that is an edge case, is filed in the same turn. `spec-kit-and-reviews/part-2.md`,
  `reviews/part-2.md` and the root `CLAUDE.md` say the same thing.
- **Corrected on the way**: part 2 gave the grant of a waiver to the GM and now gives it to the round arbiter (XIII-17a); its pointer to
  a deleted Python file is gone; part 1's bullet on one constitution for the whole repository now says only what outlives it, that a
  domain's rules live in that domain's `CLAUDE.md`.
- **Two decisions gained a rule**, each with its history entry: `GM_SOURCE_BLOCKS_UNEDITABLE` (a session's text stands outside the markers)
  and `README_WRITTEN_BY_GM` (where the knowledge goes, and a README found wrong). No guard or message changes.
- **I-01 and I-02** are a new section of `docs/guidance/engine/interactive-page.md`, named in the engine's two indexes; the section says
  that no check holds it.

### T11 Approach (checklist part A)

1. **The goal, in the world.** A session that looks where a subject's rules stand finds these there, so the constitution and Spec Kit's files can go and take no wanted rule with them.
2. **The constraints.** FR-003, FR-007 and US2 scenario 1; plan D4; T08's rulings; each document's 20,000-byte bar, which `research/CLAUDE.md` is already past.
3. **Where each comes from.** G: the proposal he approved on 2026-12-18 (a rule still wanted moves to the document that owns it); O: each row's home, the units' judgment.
4. **Do they describe the world here?** Yes: each home was opened and each rule's present state (a check, or none) is written beside it as the row found it.
5. **The order.** After T08 and T27; before T12 and T13, which repoint the citations, and T14 and T16, which delete.
6. **The exits.** Green: every wanted row of the three units marked, its home holding the rule. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: a fixed list of rows, each written once.
8. **The budget.** One landing.
9. **Done, measured.** 83 of 83 rows marked, measured 2026-12-19 (a script over the rows).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** `spec-kit-and-reviews/part-3.md` is the fullest home under the bar, 19,177 bytes of its 20,000, measured 2026-12-19 (`wc -c`).
12. **Before any fix.** Not a defect: a task the spec orders.

### T11 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The rows T08 ruled wanted again, I-01, I-02 and GV-01: written. The passages carried verbatim: in `docs/gm-rulings/part-12.md`. The 2,566 bytes part 2 had left: 1,655 are left after its rows, measured 2026-12-19 (`wc -c`).
2. **The population and the share sampled.** 83 wanted rows, all read, with the constitution's lines they cite.
3. **What it must run before.** T12, T13 and T14 wait for it by their lines, and T16 deletes what unit f's rows came from; it waited for T08 and T27.
4. **What is left and where filed.** The GM's one passage copied in three decisions, filed as T33. The citations of the constitution in the files edited here are T13's, as its line says.

**Found and left?**

- One SOURCE block stands in three decisions (row IV-01), so an edit of his to one would leave two stale. Not fixed here: the blocks are the GM's writing, which the guard refuses a session to change. Filed as T33; lands before T14.

**Performance work?** no

**Decided by a measurement?** no
