# Implementation Plan: money research - pilgrimage (diagram#56), medicines (diagram#57), gambling and the pleasure quarters (diagram#58) (feature 518)

**Spec**: `spec.md` | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #56, #57 and #58 in three page-session queues, one an issue: pilgrimage (A), medicines (B), gambling and
the quarters (C). Each queue searches first, writes in two sessions, then checks. Each issue's reply follows its own queue (FR-002). No
code, map or canon change.

## Technical Context

- **The search is each queue's own first session** (D1): its passes stand in `passes/` before a write session starts. They are leads, not
  citations: a write session reads every passage itself before citing it.
- **What the record and other features' trees hold** is named by file, and this feature writes what they do not (acceptance scenario 5; D5).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the things it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each pass ranks its own sources.

| Queue | Issue | Search | Write sessions | Check |
|---|---|---|---|---|
| A | #56 | P1 | S1 (Q1, Q2), S2 (Q3, Q4) | C1 |
| B | #57 | P2 | S3 (Q1, Q2), S4 (Q3, Q4) | C2 |
| C | #58 | P3 | S5 (Q1, Q2), S6 (Q3, Q4) | C3 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the search sessions and the archive searches owed; D2 to D4 the
  queues' matter; D5 the searches' hits and what waits on other features; D6 the queues; D7 the implementation check, the replies and the
  canon.

## Task sections

<!-- plan-archive: T01 to T03 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue A has landed, whatever B and C do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #56 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5, D7; FR-001, FR-002, FR-006 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A and T04, whatever queues B and C do.
6. **The exits.** Green: the reply posted on #56. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #56: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, the days a trip took, how it was paid for and how a club chose among them; the periods, places, grades, ranks and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue C has landed, whatever A and B do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #58 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5, D7; FR-001, FR-002, FR-006 to FR-011, FR-014.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C and T08, whatever queues A and B do.
6. **The exits.** Green: the reply posted on #58. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #58: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, the house's cut, the charges of an evening by rank and what kept a term from ending among them; the periods, places, grades, ranks and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T10 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After the three queues, T04, T06 and T08 have landed, with the correction tasks their handoffs asked for filed, and no archive search of this feature still owed or its reason said.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=518` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T11 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T11 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T11 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the wording of pages 0250, 0274, 0403 and 0539
2. **The population and the share sampled.** the seven corrections listed
3. **What it must run before.** four shared pages say a figure is missing that another page holds
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

