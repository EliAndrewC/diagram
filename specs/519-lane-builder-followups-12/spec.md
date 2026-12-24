# Feature 519: lane and builder follow-ups, twelfth feature - 516's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-23

**Status**: Open

**Successors**: 522

**Affects**: tooling

**Approved**: overflow of 516 (the GM, 2026-12-18)

**Predecessors**: 516 (lane and builder follow-ups, eleventh feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it. No words of the GM's were given for opening this feature; the section of
his that file holds (2026-12-23, a process nobody watches) is for one task filed here, worked under FR-001, and this spec adds no
requirement for it. Four things here are not the GM's words and are written as choices: 519 as 516's successor at the cap, rather
than a feature of its own scope (the session's dispatch of 2026-12-23, received shortly before 18:58Z); the tasks filed here worked
as they would have been in 516, this spec adding none (the same dispatch, "no rule of its own", and 516 FR-001's precedent); that
516 at its cap closes when its own tasks are done, nothing moved (the session's reading of the cap ruling, its last paragraph, as
516's spec makes it); and that 511, whose Successors line names 516, goes on naming it alone (516's precedent, whose spec leaves
502's line naming 511 alone). The overflow line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18:
overflow features need no new approval"): his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a
feature and a new one is filed".

## Why

516 holds 99 task ids (observed 2026-12-23 at about 18:59Z, method: the distinct ids in its `tasks.md`, the parts that lists and its
archive, `tasks-done.md`, 98, together with those the reservation file `task-ids.txt` in the git common directory holds for it,
which adds T23), so `make task-add` refuses its 100th (489 FR-001), as the session reports it did (the same dispatch, seen 18:48Z).
The GM, on a feature at the limit: "I thought that we just had to stop adding tasks to it and then open a new task in order to file
the overflow features there" (the cap ruling). 519 is where 516's overflow is filed.

## Scope

In: the tasks 516 can no longer file under its cap, each worked as a task of 516 would be (FR-001).

Out: 516's own tasks, which stay in 516; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 516's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 516 at its cap and its Successors line naming 519, **When** a task is filed in 516, **Then** `make task-add` refuses it
   and names 519 (489 FR-002), and the task is filed here.
2. **Given** 516 at its cap, **When** 519 takes the new tasks, **Then** 516 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 511, at its cap: `make task-add` refuses it and names 516, whose own refusal names 519, and the task is filed here.
- 519 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 516 is, and a successor takes the rest.

## Requirements

- **FR-001**: 519 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 516; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 516 to 519. 516 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 519 closes when every task in it is ticked or withdrawn (the session's trigger, as 516 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=516` is refused and names 519; `make task-add F=519` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 516 to 519.
- **SC-003** (FR-003): at its close, 519 holds no open task box.

## Review history

- 2026-12-23, round 1: FAITHFUL.
