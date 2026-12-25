# Feature 523: lane and builder follow-ups, fourteenth feature - 522's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Successors**: 524

**Affects**: tooling

**Approved**: overflow of 522 (the GM, 2026-12-18)

**Predecessors**: 522 (lane and builder follow-ups, thirteenth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Four things here are not the GM's words
and are written as choices: 523 as 522's successor at the cap, rather than a feature of its own scope (the session's dispatch of
2026-12-24, received about 08:45Z); the tasks filed here worked as they would have been in 522, this spec adding none (the same
dispatch, "exactly what 522 was to 519, no more", and 522 FR-001's precedent); that 522 at its cap closes when its own tasks are
done, nothing moved (the session's reading of the cap ruling, its last paragraph, as 522's spec makes it); and that 519, whose
Successors line names 522, goes on naming it alone (522's precedent, whose spec leaves 516's line naming 519 alone). The overflow
line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18: overflow features need no new approval"):
his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed".

## Why

522 holds 99 task ids (observed 2026-12-24 at 08:44Z, method: the distinct ids of the task lines in its `tasks.md`, the parts under
`tasks/` and its archive, `tasks-done.md`, as commit 5864d7607f holds them, 94, together with those the reservation file
`task-ids.txt` in the git common directory holds for it, which adds T12, T14, T17, T80 and T97), so `make task-add` refuses its
100th (489 FR-001). One such refusal is reported: 522 T10's hand-in (`l7r-reports/522-T10.md` in the git common directory, its first
line) quotes `make task-add` refusing that task's close-out, "this would be its 100th", and saying that 522's spec "names no
**Successors**:". The GM, on a feature at the limit: "I thought that we just had to stop adding tasks to it and then open a new task
in order to file the overflow features there" (the cap ruling). 523 is where 522's overflow is filed.

## Scope

In: the tasks 522 can no longer file under its cap, each worked as a task of 522 would be (FR-001).

Out: 522's own tasks, which stay in 522; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 522's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 522 at its cap and its Successors line naming 523, **When** a task is filed in 522, **Then** `make task-add` refuses it
   and names 523 (489 FR-002), and the task is filed here.
2. **Given** 522 at its cap, **When** 523 takes the new tasks, **Then** 522 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 519, at its cap: `make task-add` refuses it and names 522, whose own refusal names 523, and the task is filed here.
- 523 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 522 is, and a successor takes the rest.

## Requirements

- **FR-001**: 523 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 522; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 522 to 523. 522 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 523 closes when every task in it is ticked or withdrawn (the session's trigger, as 522 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=522` is refused and names 523; `make task-add F=523` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 522 to 523.
- **SC-003** (FR-003): at its close, 523 holds no open task box.

## Review history

- 2026-12-24, round 1: FAITHFUL.
