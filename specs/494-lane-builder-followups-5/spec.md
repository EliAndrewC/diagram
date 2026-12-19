# Feature 494: lane and builder follow-ups, fifth feature - a further successor of 477, receiving 38 of its open tasks at 489's move and holding them under the 100-task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Successors**: 497

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "yes I approve the creation of these new features"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. 494's `request.md` is a copy of 489's index (489 plan D9), and its parts were copied beside it by hand
(bd84098a54), byte-identical to 489's, so the section is read in
`specs/494-lane-builder-followups-5/request/01-2026-12-16-close-out-a-long-lived.md`. Its quotation speaks of "this feature" (477). Three things here are not the GM's words, and are written as the choices they are: 494 as a
further successor of 477, claimed by 489's move once 489, 492 and 493 were filled (489 FR-011, plan D9; the session's ruling of
2026-12-16 that 489's spec records); the fill of at most 50 tasks a successor, which left 38 here (489 FR-011, the session's
number, a GUESS); and this spec as a container for the tasks it holds, adding no requirement of its own to any of them (the
session's dispatch of 2026-12-18).

## Why

477 had filed 600+ tasks, and some files in its directory are megabytes that tools read whole (the request's preface). The GM:
"no feature growing beyond 100 tasks or something", and "I think that we should close out the feature entirely as a preference"
(the request). Feature 489 closes 477 and moves its open tasks into its successors (489 FR-007, FR-011). 489's move, 489 T07,
carried 147 of 477's open tasks: 9 to 489, 50 to 492, 50 to 493 and 38 to 494 (observed 2026-12-18, method: the `477` rows of
`specs/task-map.tsv` counted by their new feature, and 494's `tasks.md`, 38 boxes, all open). 494 is where those 38 are worked.

## Scope

In: the 38 open tasks 489's move carried here from 477 (US1), each with what it carries - its task line, plan section, plan-review
record, queue entry, run-list place and holds (489 FR-004); 494's own tasks under the 100-task cap (US2).

Out: the move tool, the task map, the move itself and the cap's tooling (489's); closing 477 (489 FR-007); which of 477's open
tasks reached 494 and which 489, 492 or 493 (the move's, 489 US2); any design of a held task's own, each carried in its plan
section; tasks.md's size and tasks as individual files (477 T589's, moved to 493 as 493 T22); the megabyte files and round
histories left in 477's directory; the general question of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

### User Story 1 - The tasks moved here are worked from 494 (Priority: P1)

494 holds 38 of 477's open tasks, moved by 489 T07 on 2026-12-18 and mapped old to new in `specs/task-map.tsv` (`477 T671` to
`494 T01` through `477 T743` to `494 T38`). Each is worked as its own line and plan section say; this feature builds none of the
move or the cap. Its tasks stay held until this spec is FAITHFUL, then are lifted on their new references (489 plan D9, D11 (e)).

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`477 T<n>`), **Then** it
   acts on the task in 494 (489 FR-005).
2. **Given** this spec FAITHFUL, **When** the lane's run list is read, **Then** no 494 task is held for the move (its holds with the
   move's reason lifted), and a task's own earlier hold stays as it was (489 plan D11 (b), (e)).

### User Story 2 - 494 under the cap (Priority: P1)

494 files its own tasks until its 99th, the 38 moved in among them (489 FR-001); its 100th is refused as any feature's is, and
goes to 494's successor by the GM's routes (489 FR-013).

**Acceptance Scenarios**:

1. **Given** 494 holding 99 tasks, **When** `make task-add F=494` files another, **Then** it is refused as 489 FR-001 and FR-002
   say.

### Edge Cases

- A reference in a moved line or section to another 477 task (`477 T676` in 494 T07, "477 T631's after" in 494 T01), whether
  that task went to 489, 492, 493 or here, or stayed done in 477: 489's to resolve (489 FR-005, FR-008 and its Edge Cases).
- A bare `FR-`, `SC-` or `US` id in moved material: none cites 477's spec by a bare id (observed 2026-12-18, method: a grep of
  494's `tasks.md` and `plan.md` for `FR-`, `SC-` and `US<n>`; every hit carries its feature's number - `451 FR-013` in the
  plan template and `375 FR-044` in the plan-archive comments - so none cites 477's spec by a bare id), so this spec's ids name
  its own requirements alone.
- 494 reaching 99 tasks while every open task is being worked or scheduled: the GM's exception, 489 FR-013, applies as to any
  feature.

## Requirements

- **FR-001**: 494 holds the 38 open tasks 489's move carried here from 477, each with what it carries (489 FR-004), and adds no
  requirement to any of them (US1).
- **FR-002**: 494's tasks count toward the 100-task cap as 489 FR-001 counts, the moved ones among them; its 100th task is
  refused and goes to its successor by 489 FR-013's routes (US2).
- **FR-003**: The feature closes when every task in its `tasks.md` is ticked or withdrawn (the session's trigger, as 477
  FR-010's).

## Success Criteria

- **SC-001** (FR-001): the 38 `477` rows of `specs/task-map.tsv` naming 494 each match one box in 494's `tasks.md`, once.
- **SC-002** (FR-002): `make task-add F=494` is refused at 494's 100th task, as 489 SC-001 tests for any feature.
- **SC-003** (FR-003): 494's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 494.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 2 items (Input names copied request parts; bare-id census names both hits), applied.
- 2026-12-18, round 2: FAITHFUL.

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries only what they share.
