# Feature 522: lane and builder follow-ups, thirteenth feature - 519's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Successors**: 523

**Affects**: tooling

**Approved**: overflow of 519 (the GM, 2026-12-18)

**Predecessors**: 519 (lane and builder follow-ups, twelfth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Four things here are not the GM's words
and are written as choices: 522 as 519's successor at the cap, rather than a feature of its own scope (the session's dispatch of
2026-12-24, received by 05:06Z); the tasks filed here worked as they would have been in 519, this spec adding none (the same
dispatch, "exactly what 519 was to 516, no more", and 519 FR-001's precedent); that 519 at its cap closes when its own tasks are
done, nothing moved (the session's reading of the cap ruling, its last paragraph, as 519's spec makes it); and that 516, whose
Successors line names 519, goes on naming it alone (519's precedent, whose spec leaves 511's line naming 516 alone). The overflow
line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18: overflow features need no new approval"):
his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed".

## Why

519 holds 99 task ids (observed 2026-12-24 at 05:07Z, method: the distinct ids of the task lines in its `tasks.md`, the parts under
`tasks/` and its archive, `archive/tasks-done/`, 92, together with those the reservation file `task-ids.txt` in the git common
directory holds for it, which adds T05, T73, T89 and T96 to T99), so `make task-add` refuses its 100th (489 FR-001); no such
refusal is reported yet. The GM, on a feature at the limit: "I thought that we just had to stop adding tasks to it and then open a
new task in order to file the overflow features there" (the cap ruling). 522 is where 519's overflow is filed.

## Scope

In: the tasks 519 can no longer file under its cap, each worked as a task of 519 would be (FR-001).

Out: 519's own tasks, which stay in 519; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 519's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 519 at its cap and its Successors line naming 522, **When** a task is filed in 519, **Then** `make task-add` refuses it
   and names 522 (489 FR-002), and the task is filed here.
2. **Given** 519 at its cap, **When** 522 takes the new tasks, **Then** 519 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 516, at its cap: `make task-add` refuses it and names 519, whose own refusal names 522, and the task is filed here.
- 522 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 519 is, and a successor takes the rest.

## Requirements

- **FR-001**: 522 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 519; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 519 to 522. 519 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 522 closes when every task in it is ticked or withdrawn (the session's trigger, as 519 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=519` is refused and names 522; `make task-add F=522` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 519 to 522.
- **SC-003** (FR-003): at its close, 522 holds no open task box.

## Review history

- 2026-12-24, round 1: FAITHFUL.
