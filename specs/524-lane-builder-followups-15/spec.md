# Feature 524: lane and builder follow-ups, fifteenth feature - 523's overflow, opened ahead of its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Affects**: tooling

**Approved**: overflow of 523 (the GM, 2026-12-18)

**Predecessors**: 523 (lane and builder follow-ups, fourteenth feature), not yet at its task cap.

**Input**: 501's request, "2026-12-19: a feature at its task cap is left open, not closed" (in its part
`specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`; cited here as "the cap ruling"), whole;
this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. Five things here are not the GM's words
and are written as choices: 524 as 523's successor, rather than a feature of its own scope (the session's dispatch of 2026-12-24);
its opening before 523 is full (the same dispatch); the tasks filed here worked as they would have been in 523, this spec adding none
(the same dispatch, "exactly what 523 was to 522 and no more", and 523 FR-001's precedent); that 523 once at its cap closes when its
own tasks are done, nothing moved (the session's reading of the cap ruling, its last paragraph, as 523's spec makes it); and that 522,
whose Successors line names 523, goes on naming it alone (523's precedent, whose spec leaves 519's line naming 522 alone). The
overflow line above rests on the GM's standing words of 2026-12-18, in 489's request ("2026-12-18: overflow features need no new
approval"): his approval "should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed".
Those words speak of a feature that is full, which 523 is not yet: they do not say that one opened ahead of the cap is approved.

## Why

523 holds 76 task ids of the 99 its cap allows (observed 2026-12-24 at 12:10Z, method: the distinct ids of the task lines in its
`tasks.md`, the parts under `tasks/` and its archive, `tasks-done.md`, as commit 321b7bb961 holds them, 66, together with those the
reservation file `task-ids.txt` in the git common directory holds for it, which adds T02, T03, T29, T55, T68, T69, T72, T73, T75 and
T76). So `make task-add` still files there. It is being filled by the process-decision rewrites, each of which files a close-out task
and its findings. The GM approved that rollout in full on 2026-12-22 (500's request, "2026-12-22: close-outs their own type of task;
the full rollout approved"); the conversions' task lines (523 T05's, for one) add that on 2026-12-23 at night he asked that it go on
to the end, and no request holds those words. At its 100th task 523 is refused (489 FR-001), and with no successor named the refusal
says to claim one first. The GM, on a feature at the limit: "I thought that we just had to stop adding tasks to it and then open a new
task in order to file the overflow features there" (the cap ruling). 524 is where 523's overflow will be filed.

## Scope

In: the tasks 523 can no longer file once it is at its cap, each worked as a task of 523 would be (FR-001).

Out: 523's own tasks, those still to be filed in it below its cap among them, which stay in 523; the cap and its refusal (489's).

## User Scenarios & Testing

### User Story 1 - 523's overflow is filed here (Priority: P1)

**Acceptance Scenarios**:

1. **Given** 523 below its cap and its Successors line naming 524, **When** a task is filed in 523, **Then** `make task-add` files it
   in 523, as it would without the line (`rust/gate/crates/task_add/src/task_add/cap.rs` reads the line only for a refusal).
2. **Given** 523 at its cap and its Successors line naming 524, **When** a task is filed in 523, **Then** `make task-add` refuses it
   and names 524 (489 FR-002), and the task is filed here.
3. **Given** 523 at its cap, **When** 524 takes the new tasks, **Then** 523 stays open with every task it has, and closes when those
   are done.

### Edge Cases

- A task filed in 522, at its cap: `make task-add` refuses it and names 523, which files it while below its cap; once 523 is full its
  own refusal names 524, and the task is filed here.
- `make task-add F=524` while 523 is below its cap: nothing refuses it, since the command asks only the count of the feature it is
  given. Filing in 523 until it is full is the session's to keep (FR-002).
- 524 reaching the cap itself: its 100th task is refused (489 FR-001); it is left open, as 523 will be, and a successor takes the rest.

## Requirements

- **FR-001**: 524 holds the tasks filed in it, each worked as its own line and plan section say, as it would be in 523; this spec
  adds no requirement to any of them (US1).
- **FR-002**: Tasks go on being filed in 523 until it is at its cap, and in 524 only from then. No task is moved from 523 to 524; at
  its cap 523 takes no more tasks and closes when its own are done (US1 scenarios 1 to 3).
- **FR-003**: 524 closes when 523 is at its cap or closed and every task in 524 is ticked or withdrawn (the session's trigger, as 523
  FR-003's; its first half is added because 524 opens with no task and may wait for its first).

## Success Criteria

- **SC-001** (FR-001, FR-002): while 523 is below its cap `make task-add F=523` files; once it is at the cap the command is refused
  and names 524, and `make task-add F=524` files.
- **SC-002** (FR-002): no row of `specs/task-map.tsv` moves a task from 523 to 524.
- **SC-003** (FR-003): at its close, 524 holds no open task box.

## Review history
