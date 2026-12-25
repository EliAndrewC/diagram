# Feature 511: lane and builder follow-ups, tenth feature - 502's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Open

**Successors**: 516

**Affects**: tooling

**Approved**: overflow of 502 (the GM, 2026-12-18)

**Predecessors**: 502 (lane and builder follow-ups, ninth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it. Five of that file's sections are the GM's words: RN-239 (2026-12-22, the named
critical work went unworked), on which T22 and T23 rest, RN-240 (2026-12-23, changes breeding more faults over time), RN-241
(2026-12-23, throughput is the goal, not fewer stalls), on which T23's memory figures rest, RN-247 (2026-12-23, builders started as
part of promotion, not validation), on which T23's step 4 rests, and those the plan of T22 and T23 quotes, carried from where they stand. Four things here are not the GM's words
and are written as choices: 511 as 502's successor at the cap, rather than a feature of its own scope (the session's dispatch of
2026-12-23, 02:09Z); the tasks filed here worked as they would have been in 502, this spec adding none (the same dispatch; the
simpler route, as 502 FR-001 adds none to its own); that 502 at its cap closes when its own tasks are done, nothing moved (the
session's reading of the cap ruling, its last paragraph, as 502's spec makes it); and that 500 and 501, whose Successors lines name
502, go on naming it alone (the same dispatch). The overflow line above rests on the GM's standing words of 2026-12-18, quoted in
`overflow.rs`: his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is
filed".

## Why

502 holds 99 task ids (observed 2026-12-23 at about 02:15Z, method: the distinct ids in its `tasks.md`, the parts that lists and its
archive's `index.json` and `tasks-done` parts, 74, together with those the reservation file `task-ids.txt` in the git common
directory holds for it, which adds T33, T37, T48 to T50, T52, T53, T65, T74, T77 to T80, T82, T84, T89 to T93 and T95 to T99), so
`make task-add` refuses its 100th (489 FR-001): it refused it on 2026-12-23 at about 02:07Z (the session's dispatch of 2026-12-23).
The GM, on a feature at the limit: "I thought that we just had to stop adding tasks to it and then open a new task in order to file
the overflow features there" (the cap ruling). 511 is where 502's overflow is filed.

## Scope

In: the tasks 502 can no longer file under its cap, each worked as a task of 502 would be (FR-001).

Out: 502's own tasks, which stay in 502; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 502's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 502 at its cap and its Successors line naming 511, **When** a task is filed in 502, **Then** `make task-add` refuses it
   and names 511 (489 FR-002), and the task is filed here.
2. **Given** 502 at its cap, **When** 511 takes the new tasks, **Then** 502 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 500 or 501, each at its cap: `make task-add` refuses it and names 502, whose own refusal names 511, and the task
  is filed here.
- 511 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 502 is, and a successor takes the rest.

## Requirements

- **FR-001**: 511 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 502; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 502 to 511. 502 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 511 closes when every task in it is ticked or withdrawn (the session's trigger, as 502 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=502` is refused and names 511; `make task-add F=511` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 502 to 511.
- **SC-003** (FR-003): at its close, 511 holds no open task box.

## Review history

- 2026-12-22, round 1: FAITHFUL.
- 2026-12-23, the plan of T22 and T23, round 1: CHANGES REQUIRED, 7 items (the memory figure; the fourth wrapper; repairs outside the
  count; a filing silent on priority; page filings against T06; T19's condition; the Input's words of his), applied.
- 2026-12-23, the plan of T22 and T23, round 2: FAITHFUL.
- 2026-12-23, the plan of T22 and T23, round 3 (the keys' place, the memory settings, the quotes carried): FAITHFUL.
- 2026-12-23, the plan of T22 and T23, round 4 (the plan review's two items, T23's clarifications): FAITHFUL; the plan review CLEAR.
- 2026-12-23, the plan of T23, step 4 in promotion's runner, round 1: CHANGES REQUIRED, 2 items (the interim launcher's own escapes; the
  Input's count of his words), applied, with the runner's memory baseline corrected.
- 2026-12-23, the plan of T23, step 4 in promotion's runner, round 2: FAITHFUL.
