# Feature 500: task procedures by kind, fourth feature - 495's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-20

**Status**: Open

**Successors**: 502

**Affects**: tooling

**Approved**: overflow of 495 (the GM, 2026-12-18)

**Predecessors**: 495 (task procedures by kind, third feature), at its task cap.

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole; this feature's request.md is a copy of 495's, itself a copy of 490's, so its title still reads "Feature
490". Its quotation speaks of "this feature" (477). For a feature at its task cap, 494's request.md, "2026-12-19: a feature at its
task cap is left open, not closed" (in its part `request/03-2026-12-17-a-hook-never-compiles-the.md`; cited here as "the cap
ruling"); this feature's request.md does not hold it. Three things here are not the GM's words and are written as choices: 500 as
495's successor at the cap, rather than a feature of its own scope (the session's dispatch of 2026-12-20); the tasks filed here
worked under 495's requirements, as they would have been in 495, this spec adding none (the same dispatch; the simpler route, as
495 FR-003 is for the tasks it takes in 490's place); and that 495 at its cap closes when its own tasks are done, nothing moved
(the session's reading of the cap ruling, as 495's spec makes it). The overflow line above rests on the GM's standing words of
2026-12-18, quoted in `overflow.rs`, not on this request.md's section of that date, which approves 492 to 495 only.

## Why

495 holds 99 task ids (observed 2026-12-20, method: the distinct ids in its `tasks.md`, the parts that lists and its archive's
`index.json`, 98, together with those the reservation file `task-ids.txt` in the git common directory holds for it, which adds
T76), so `make task-add` refuses its 100th (489 FR-001): it refused 495 T97's close-out finding (the session's dispatch of
2026-12-20). The GM: "by the time it files the 100th task, it does so in a new feature, either by closing out that feature and
moving things over or by filing a new one and leaving the old one" (the request), and, on a feature at the limit, "I thought that
we just had to stop adding tasks to it and then open a new task in order to file the overflow features there" (the cap ruling).
500 is where 495's overflow is filed.

## Scope

In: the tasks 495 can no longer file under its cap, each worked under 495's spec as a task of 495 would be (FR-001).

Out: 495's own tasks, which stay in 495; the requirements themselves, which stay 495's spec's (and, where 495 defers to it,
490's); the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 495's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 495 at its cap and its Successors line naming 500, **When** a task is filed in 495, **Then** `make task-add` refuses it
   and names 500 (489 FR-002), and the task is filed here.
2. **Given** 495 at its cap, **When** 500 takes the new tasks, **Then** 495 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- 500 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 495 is, and a successor takes the rest.

## Requirements

- **FR-001**: 500 holds the tasks filed in it, each worked as its own line and plan section say, under the requirements of 495's
  spec that it carries on, as it would be in 495; this spec adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 495 to 500. 495 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 500 closes when every task in it is ticked or withdrawn (the session's trigger, as 499 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=495` is refused and names 500; `make task-add F=500` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 495 to 500.
- **SC-003** (FR-003): at its close, 500 holds no open task box.

## Review history

- 2026-12-20, round 1: FAITHFUL.
- 2026-12-22, round 1 (the Successors line, 489 D3, 55c8ec84aa): FAITHFUL.
