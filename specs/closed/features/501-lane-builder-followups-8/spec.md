# Feature 501: lane and builder follow-ups, eighth feature - 499's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-21

**Status**: Open

**Successors**: 502

**Affects**: tooling

**Approved**: overflow of 499 (the GM, 2026-12-18)

**Predecessors**: 499 (lane and builder follow-ups, seventh feature), at its task cap.

**Input**: `request.md`, "2026-12-19: a feature at its task cap is left open, not closed" (cited here as "the cap ruling"),
whole; this feature's request.md is a copy of 499's, so its title and opening paragraph still speak of 499 and 497. Three things
here are not the GM's words and are written as choices: 501 as 499's successor at the cap, rather than a feature of its own scope
(the session's dispatch of 2026-12-21); the tasks filed here worked as they would have been in 499, this spec adding none (the same
dispatch; the simpler route, as 499 FR-001 adds none to its own); and that 499 at its cap closes when its own tasks are done,
nothing moved (the session's reading of the cap ruling, its last paragraph, as 499's spec makes it). The overflow line above rests
on the GM's standing words of 2026-12-18, quoted in `overflow.rs`: his approval "should not apply to "overflow" features, i.e. when
we exceed 99 tasks in a feature and a new one is filed".

## Why

499 holds 99 task ids (observed 2026-12-21, method: the distinct ids in its `tasks.md`, the parts that lists and its archive's
`index.json` and `tasks-done` parts, 88, together with those the reservation file `task-ids.txt` in the git common directory holds
for it, which adds T51, T61, T70, T90, T91 and T94 to T99), so `make task-add` refuses its 100th (489 FR-001): it refused 499's
100th, a promotion repair, on 2026-12-21 at about 12:40Z (the session's dispatch of 2026-12-21). The GM, on a feature at the
limit: "I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features
there" (the cap ruling). 501 is where 499's overflow is filed.

## Scope

In: the lane and builder follow-up tasks 499 can no longer file under its cap, each worked as a task of 499 would be (FR-001).

Out: 499's own tasks, which stay in 499; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 499's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 499 at its cap and its Successors line naming 501, **When** a task is filed in 499, **Then** `make task-add` refuses it
   and names 501 (489 FR-002), and the task is filed here.
2. **Given** 499 at its cap, **When** 501 takes the new tasks, **Then** 499 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- 501 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 499 is, and a successor takes the rest.

## Requirements

- **FR-001**: 501 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 499; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 499 to 501. 499 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 501 closes when every task in it is ticked or withdrawn (the session's trigger, as 499 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=499` is refused and names 501; `make task-add F=501` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 499 to 501.
- **SC-003** (FR-003): at its close, 501 holds no open task box.

## Review history

- 2026-12-21, round 1: FAITHFUL.
- 2026-12-22, round 1 (the Successors line, 489 D3, 55c8ec84aa): FAITHFUL.
