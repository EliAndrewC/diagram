# Feature 527: lane and builder follow-ups, seventeenth feature - 526's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Affects**: tooling

**Approved**: overflow of 526 (the GM, 2026-12-18)

**Predecessors**: 526 (lane and builder follow-ups, sixteenth feature), at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Four things here are not the GM's words
and are written as choices: 527 as 526's successor at the cap, rather than a feature of its own scope (the session's dispatch,
received by 2026-12-25 00:46Z); the tasks filed here worked as they would have been in 526, this spec adding none (the same
dispatch, "exactly what 526 was to 524 and no more", and 526 FR-001's precedent); that 526 at its cap closes when its own tasks are
done, nothing moved (the session's reading of the cap ruling, its last paragraph, as 526's spec makes it); and that 524, whose
Successors line names 526, goes on naming it alone (526's precedent, whose spec leaves 523's line naming 524 alone). The overflow
line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18: overflow features need no new approval"):
his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed".

## Why

526 holds 99 task ids (observed 2026-12-25 at 00:46Z, method: the distinct ids of the task lines in its `tasks.md`, the parts under
`tasks/` and its archive, the parts under `archive/tasks-done/`, as commit 7c7693c0a3 holds them, 98, together with those the
reservation file `task-ids.txt` in the git common directory holds for it, which adds T99), so `make task-add` refuses its 100th (489
FR-001). Two such refusals are on record, in the logs of the session's two filings under `/home/agent/.claude/jobs/dee7e504/tmp/`
(`t33.log`, written 2026-12-25 at 00:43Z, and `t33b.log`, at 00:45Z): each quotes `make task-add` saying "this would be its 100th"
and that 526's spec "names no **Successors**:". The tasks refused are on a guard build that `make guard-messages` leaves behind it
in a builder's tree, and on a hook suite that starts a real build of develop's tools. The session's dispatch names a third to be
filed here, on a closed feature lacking its report found only at promotion. The GM, on a feature at the limit: "I thought that we
just had to stop adding tasks to it and then open a new task in order to file the overflow features there" (the cap ruling). 527 is
where 526's overflow is filed.

## Scope

In: the tasks 526 can no longer file under its cap, each worked as a task of 526 would be (FR-001).

Out: 526's own tasks, which stay in 526; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 526's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 526 at its cap and its Successors line naming 527, **When** a task is filed in 526, **Then** `make task-add` refuses it
   and names 527 (489 FR-002), and the task is filed here.
2. **Given** 526 at its cap, **When** 527 takes the new tasks, **Then** 526 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 524, at its cap: `make task-add` refuses it and names 526, whose own refusal names 527, and the task is filed here.
- 527 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open as 526 is, and a successor takes the rest.

## Requirements

- **FR-001**: 527 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 526; this spec
  adds no requirement to any of them (US1).
- **FR-002**: No task is moved from 526 to 527. 526 takes no more tasks and closes when its own are done (US1 scenario 2).
- **FR-003**: 527 closes when every task in it is ticked or withdrawn (the session's trigger, as 526 FR-003's).

## Success Criteria

- **SC-001** (FR-001): `make task-add F=526` is refused and names 527; `make task-add F=527` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 526 to 527.
- **SC-003** (FR-003): at its close, 527 holds no open task box.

## Review history

- 2026-12-24, round 1: FAITHFUL.
