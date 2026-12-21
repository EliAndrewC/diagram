# Feature 499: lane and builder follow-ups, seventh feature - 497's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-20

**Status**: Open

**Successors**: 501

**Affects**: tooling

**Approved**: overflow of 497 (the GM, 2026-12-18)

**Input**: `request.md`, "2026-12-19: a feature at its task cap is left open, not closed" (cited here as "the request"), whole. The
GM spoke there of the plan to close 490 and move its open tasks to 495. Applying their words to 497 is the session's
(`request.md`'s opening paragraph); reading them as "nothing is moved" and "it closes when its own tasks are done" is the session's
too, made in 497 and kept here (the request's last paragraph); 499 as a container that adds no requirement to its tasks is the
session's choice (its dispatch of 2026-12-20).

## Why

497 holds 99 task ids (observed 2026-12-20, method: the distinct ids in its `tasks.md`, the parts that lists and its archive, 97,
together with those the reservation file `task-ids.txt` in the git common directory holds for it, which adds T95 and T99), so
`make task-add` refuses its 100th (489 FR-001). The GM, on a feature at the limit: "I thought that we just had to stop adding tasks
to it and then open a new task in order to file the overflow features there" (the request). 499 is where 497's overflow is filed.

## Scope

In: the lane and builder follow-up tasks 497 can no longer file.

Out: 497's own tasks, which stay in 497; the cap and its refusal (489's); the wording elsewhere that still puts closing a full
feature first (494 T99's).

## User Scenarios & Testing

### User Story 1 - 497's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 497 at its cap and its Successors line naming 499, **When** a task is filed in 497, **Then** `make task-add` refuses it
   and names 499 (489 FR-002), and the task is filed here.
2. **Given** 497 at its cap, **When** 499 takes the new tasks, **Then** 497 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- 499 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 497 is, and a successor takes the rest.

## Requirements

- **FR-001**: 499 holds the tasks filed in it, each worked as its own line and plan section say; this spec adds no requirement to
  any of them (US1).
- **FR-002**: No task is moved from 497 to 499. 497 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 499 closes when every task in it is ticked or withdrawn (the session's trigger, as 497 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=497` is refused and names 499; `make task-add F=499` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 497 to 499.
- **SC-003** (FR-003): at its close, 499 holds no open task box.

## Review history

- 2026-12-20, round 1: FAITHFUL.
