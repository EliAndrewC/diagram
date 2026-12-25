# Feature 526: lane and builder follow-ups, sixteenth feature - 524's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Successors**: 527

**Affects**: tooling

**Approved**: overflow of 524 (the GM, 2026-12-18)

**Predecessors**: 524 (lane and builder follow-ups, fifteenth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Four things here are not the GM's words
and are written as choices: 526 as 524's successor at the cap, rather than a feature of its own scope (the session's dispatch of
2026-12-24, received by 17:43Z); the tasks filed here worked as they would have been in 524, this spec adding none (the same
dispatch, "exactly what 524 was to 523 and no more", and 524 FR-001's precedent); that 524 at its cap closes when its own tasks are
done, nothing moved (the session's reading of the cap ruling, its last paragraph, as 524's spec makes it); and that 523, whose
Successors line names 524, goes on naming it alone (524's precedent, whose spec leaves 522's line naming 523 alone). The overflow
line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18: overflow features need no new approval"):
his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed".

## Why

524 holds 99 task ids (observed 2026-12-24 at 17:43Z, method: the distinct ids of the task lines in its `tasks.md`, the parts under
`tasks/` and its archive, `tasks-done.md`, as commit 5ff39574e0 holds them, 92, together with those the reservation file
`task-ids.txt` in the git common directory holds for it, which adds T31, T92, T93, T95, T96, T98 and T99), so `make task-add` refuses
its 100th (489 FR-001). Three such refusals are reported, each in its report's first line (`l7r-reports/` in the git common
directory). `524-T59.md` and `524-T53.md` each say the hand-in is refused and quote `make task-add` refusing that task's
close-out, "this would be its 100th", and saying that 524's spec "names no **Successors**:". `524-T39.md` says that its closing
arbiter's ruling asks one task filed before the hand-in, and that 523 and 524 both refuse it at the cap. The GM, on a feature at
the limit: "I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features
there" (the cap ruling). 526 is where 524's overflow is filed.

## Scope

In: the tasks 524 can no longer file under its cap, each worked as a task of 524 would be (FR-001).

Out: 524's own tasks, which stay in 524; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 524's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 524 at its cap and its Successors line naming 526, **When** a task is filed in 524, **Then** `make task-add` refuses it
   and names 526 (489 FR-002), and the task is filed here.
2. **Given** 524 at its cap, **When** 526 takes the new tasks, **Then** 524 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 523, at its cap: `make task-add` refuses it and names 524, whose own refusal names 526, and the task is filed here.
- 526 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 524 is, and a successor takes the rest.

## Requirements

- **FR-001**: 526 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 524; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 524 to 526. 524 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 526 closes when every task in it is ticked or withdrawn (the session's trigger, as 524 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=524` is refused and names 526; `make task-add F=526` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 524 to 526.
- **SC-003** (FR-003): at its close, 526 holds no open task box.

## Review history

- 2026-12-24, round 1: FAITHFUL.
