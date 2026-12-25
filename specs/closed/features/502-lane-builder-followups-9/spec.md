# Feature 502: lane and builder follow-ups, ninth feature - 500's and 501's overflow at their task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Open

**Successors**: 511

**Affects**: tooling

**Approved**: overflow of 501 (the GM, 2026-12-18)

**Predecessors**: 500 (task procedures by kind, fourth feature) and 501 (lane and builder follow-ups, eighth feature), each at its
task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` does not copy it, and holds the GM's words the first tasks here rest on. Four things here are not the
GM's words and are written as choices: 502 as 501's successor at the cap, rather than a feature of its own scope (the session's
dispatch of 2026-12-22); one feature succeeding both 500 and 501, rather than one for each (the same dispatch); the tasks filed
here worked as they would have been in the feature they overflowed from, this spec adding none (the same dispatch; the simpler
route, as 501 FR-001 adds none to its own); and that 500 and 501 at their cap each close when their own tasks are done, nothing
moved (the session's reading of the cap ruling, its last paragraph, as 501's spec makes it). The overflow line above names 501
alone, since its form takes one number; 502 takes 500's overflow too. That line rests on the GM's standing words of 2026-12-18,
quoted in `overflow.rs`: his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new
one is filed".

## Why

500 and 501 hold 99 task ids each (observed 2026-12-22, method: the distinct ids in the feature's `tasks.md`, the parts that lists
and its archive's `index.json` and `tasks-done` parts, together with those the reservation file `task-ids.txt` in the git common
directory holds for it): 500 has 93 in its files, and the reservations add T05, T55 to T57, T67 and T71; 501 has 90, and the
reservations add T47, T53 to T55, T57, T82, T83, T98 and T99. So `make task-add` refuses the 100th of either (489 FR-001): it
refused 501's on 2026-12-22 at about 14:43Z (the session's dispatch of 2026-12-22). The GM, on a feature at the limit: "I thought
that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there" (the cap
ruling). 502 is where the overflow of both is filed.

## Scope

In: the tasks 500 and 501 can no longer file under their cap, each worked as a task of the one it overflowed from would be
(FR-001).

Out: 500's and 501's own tasks, which stay where they are; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 500's and 501's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 500 and 501 at their cap and the Successors line of each naming 502, **When** a task is filed in either, **Then**
   `make task-add` refuses it and names 502 (489 FR-002), and the task is filed here.
2. **Given** 500 and 501 at their cap, **When** 502 takes the new tasks, **Then** each of the two stays open with every task it
   has, and closes when those are done.

### Edge Cases

- 502 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 500 and 501 are, and a successor takes
  the rest.

## Requirements

- **FR-001**: 502 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 500 or 501,
  whichever it overflowed from (for 500, under the requirements its FR-001 carries on from 495); this spec adds no requirement to
  any of them (US1).
- **FR-002**: No task is moved from 500 or 501 to 502. Each of the two takes no more tasks and closes when its own are done (US1
  scenario 2).
- **FR-003**: 502 closes when every task in it is ticked or withdrawn (the session's trigger, as 501 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=500` and `make task-add F=501` are each refused and name 502; `make task-add F=502` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 500 or 501 to 502.
- **SC-003** (FR-003): at its close, 502 holds no open task box.

## Review history

- 2026-12-22, round 1: FAITHFUL.
- 2026-12-22, round 1 (the Successors line, 489 D3, 43b99c1a9f): FAITHFUL.
