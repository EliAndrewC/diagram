# Feature 493: lane and builder follow-ups, fourth feature - a further successor of 477 claimed at 489's move, holding 50 of 477's open tasks under the 100-task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Predecessor**: feature 477 (`specs/477-lane-builder-followups/`), whose open tasks feature 489's move carried here and into
its sibling successors 489, 492 and 494

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "yes I approve the creation of these new features"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. 493's `request.md` is a copy of 489's index (489 plan D9); the parts it lists were not copied, so the
section's words stand in `specs/489-lane-builder-followups-2/request/01-2026-12-16-close-out-a-long-lived.md`, read as it stood at
e230117ee7. Its quotation speaks of "this feature" (477). Four things here are not the GM's words and are written as their
owners' choices: 493 as a further successor of 477, its number claimed at the move (489's spec, FR-011, and plan, D9); the fill of
at most 50 tasks (489 FR-011, the session's number, a GUESS held until the process reviewer rules); this feature as a container
for the moved tasks, carrying no scope of its own beyond them (this spec's choice, as 490's carries 485's); and no requirement of
477's restated here (this spec's choice: no task line 493 holds cites a 477 requirement, story or success criterion by id,
observed 2026-12-18, method: a grep of 493's `tasks.md` for `FR-`, `SC-` and `spec US`, none found).

## Why

The GM, on 477's 600+ tasks and files some tools read whole: "it sounds like we might want to close out this feature just as a
precaution", "no feature growing beyond 100 tasks or something", and "I think that we should close out the feature entirely as a
preference" (the request). Feature 489 closes 477 and moves its open tasks into 489 and further successors the move claims, each
filled to at most 50 (489 FR-007, FR-011). 493 is one of them. At the move, 147 of 477's open tasks went to 489 (9), 492 (50),
493 (50) and 494 (38) (observed 2026-12-18, method: `specs/task-map.tsv` rows whose old reference is `477 T<n>`, counted by the
new reference's feature).

## Scope

In: the 50 tasks 489's move carried into 493 (`477 T516` to `477 T670`, as `specs/task-map.tsv` pairs them with 493 T01 to T50),
each worked as its own line and plan section say (US1); 493's own tasks filed after the move, under the 100-task cap (US2).

Out: the move tool, the task map, the cap and its refusal (489's); which of 477's open tasks reached 493 and which 489, 492 or 494
(the move's, 489 US2); 477's own requirements and any design of a moved task's beyond its own line and plan section; tasks.md's
size and tasks as individual files with a directory for completed ones (the GM asked "Does that sound right to you?"): 477 T589
carries that question and is here as T22, moved as filed, and this feature neither designs nor changes it beyond carrying it;
where a review finding on 468's or 470's changes is filed once 477 is closed (477 FR-006, FR-007: not this feature's to settle);
the megabyte files and round histories left in 477's directory; the general question of feature size (reviewer note RN-199's,
for the process reviewer).

## User Scenarios & Testing

### User Story 1 - The moved tasks are worked here (Priority: P1)

Each of the 50 tasks 489's move carried in is worked as filed in 477: its line, its plan section, its plan-review record, its
queue entry, run-list place and holds came with it (489 FR-004), and its plan review stands (489 FR-006). It ranks as its line
says - its tags, `[benefit: ...]` and waits as moved - and this feature adds none. Its tasks are held until this spec is
FAITHFUL (489 plan D9, D11 (e): the plan's own rule, not the GM's words nor this spec's).

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`477 T<n>`), **Then** it acts
   on the task in 493 (489 FR-005).

### User Story 2 - 493 under the cap (Priority: P1)

493 files its own tasks after the move until its 99th; its 100th is refused as any feature's is (489 FR-001), and goes to 493's
successor by the GM's routes (489 FR-013): "closing out that feature and moving things over", his preference, "or by filing a new
one and leaving the old one" where "every task is either currently being worked or is scheduled to be worked" (the request). This
feature builds none of the move or the cap.

**Acceptance Scenarios**:

1. **Given** 493 holding 99 tasks, **When** `make task-add F=493` files another, **Then** it is refused as 489 FR-001 and FR-002
   say.

### Edge Cases

- A moved task's bare `T<n>`, or its wait on a 477 task that went to 489, 492 or 494 or stayed done in 477: 489's to resolve
  through the map (489 FR-005, FR-008, its Edge Cases).
- A moved task citing by number in prose a 477 task the move did not carry (`477 T631` in T49's line, in no row of
  `specs/task-map.tsv`): history in 477's directory, needing no map entry (489's Edge Cases).
- 493 reaching 99 tasks while every open task is being worked or scheduled: the GM's exception, 489 FR-013, applies as to any
  feature.

## Requirements

- **FR-001**: 493 holds the tasks 489's move carried into it, each with what came with it (489 FR-004), and works each as its own
  line and plan section say; this feature adds no scope, tag or wait to them (US1).
- **FR-002**: 493's own new tasks are filed under the 100-task cap (489 FR-001, FR-013), counted as 489 FR-001 counts (US2).

## Success Criteria

- **SC-001** (FR-001): the 50 tasks the map pairs with 493 are each in 493's `tasks.md` once, open at the move, with their old
  reference named on the line (`moved from 477 T<n>`).
- **SC-002** (FR-002): `make task-add F=493` refuses the feature's 100th task, its count taking in the 50 moved in.

## Review history

- 2026-12-18, round 1: FAITHFUL.
- 2026-12-18, round 2: FAITHFUL (plan part 07, T16's deferral of T19 given its order, 0d35e7fed9).

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries only the requirements they are
  held under.
- 489's resolver and map serve every old reference into 493 (489 FR-005); this feature changes neither.
