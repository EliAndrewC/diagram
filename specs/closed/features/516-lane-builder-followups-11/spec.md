# Feature 516: lane and builder follow-ups, eleventh feature - 511's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-23

**Status**: Open

**Successors**: 519

**Affects**: tooling

**Approved**: overflow of 511 (the GM, 2026-12-18)

**Predecessors**: 511 (lane and builder follow-ups, tenth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Four things here are not the GM's words
and are written as choices: 516 as 511's successor at the cap, rather than a feature of its own scope (the session's dispatch of
2026-12-23, 14:27Z); the tasks filed here worked as they would have been in 511, this spec adding none (the same dispatch; the
simpler route, as 511 FR-001 adds none to its own); that 511 at its cap closes when its own tasks are done, nothing moved (the
session's reading of the cap ruling, its last paragraph, as 511's spec makes it); and that 502, whose Successors line names 511,
goes on naming it alone (the same dispatch). The overflow line above rests on the GM's standing words of 2026-12-18, quoted in
`overflow.rs`: his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is
filed".

## Why

511 holds 99 task ids (observed 2026-12-23 at about 14:29Z, method: the distinct ids in its `tasks.md`, the parts that lists and its
archive's `index.json` and `tasks-done` parts, 85, together with those the reservation file `task-ids.txt` in the git common
directory holds for it, which adds T03, T24, T25, T28, T32, T36, T62, T84, T91, T92 and T96 to T99), so `make task-add` refuses its
100th (489 FR-001), as the session reports it did (its dispatch of 2026-12-23, 14:27Z). The GM, on a feature at the limit: "I
thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there" (the cap
ruling). 516 is where 511's overflow is filed.

## Scope

In: the tasks 511 can no longer file under its cap, each worked as a task of 511 would be (FR-001).

Out: 511's own tasks, which stay in 511; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 511's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 511 at its cap and its Successors line naming 516, **When** a task is filed in 511, **Then** `make task-add` refuses it
   and names 516 (489 FR-002), and the task is filed here.
2. **Given** 511 at its cap, **When** 516 takes the new tasks, **Then** 511 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 502, at its cap: `make task-add` refuses it and names 511, whose own refusal names 516, and the task is filed here.
- 516 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 511 is, and a successor takes the rest.

## Requirements

- **FR-001**: 516 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 511; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 511 to 516. 511 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 516 closes when every task in it is ticked or withdrawn (the session's trigger, as 511 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=511` is refused and names 516; `make task-add F=516` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 511 to 516.
- **SC-003** (FR-003): at its close, 516 holds no open task box.

## Review history

- 2026-12-23, round 1: FAITHFUL.
