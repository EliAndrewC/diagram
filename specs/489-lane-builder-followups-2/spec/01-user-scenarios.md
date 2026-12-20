# 489 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - A feature's 100th task is filed in its successor (Priority: P1)

`make task-add` refuses a feature's 100th task and names the successor features the task belongs in. The GM: "once it hits its
99th task, then by the time it files the 100th task, it does so in a new feature, either by closing out that feature and moving
things over or by filing a new one and leaving the old one" (the request); since the ruling of 2026-12-19, the second (FR-013).
The number is a single setting, 100, the GM's ("100 tasks or something"), held until the process reviewer rules on it (RN-199).

**Acceptance Scenarios**:

1. **Given** a feature that holds 99 tasks, **When** `make task-add` files another in it, **Then** it refuses, files nothing,
   and names the feature's successors where any are recorded (477's 489 and the further ones claimed at its move, 485's 490
   and its further ones); naming every one, and leaving the choice among them to the filer, is this spec's choice. Where the
   feature is not Closed, the refusal says too that the feature stays open, takes no more tasks and closes when its own are
   done (FR-013).
2. **Given** a feature at the cap with no successor recorded, **When** `make task-add` is refused, **Then** the refusal says
   that a successor feature must be claimed and recorded first and the task filed there, and that the feature stays open, takes
   no more tasks and closes when its own are done; it names no close-and-move route (FR-013).
3. **Given** a feature holding 98 tasks, **When** `make task-add` files one, **Then** it is filed as today.
4. **Given** the setting changed to another number, **When** `make task-add` runs, **Then** the cap is the new number, with no
   other change.

### User Story 2 - A closing feature's open tasks are moved, and no reference breaks (Priority: P1)

A move tool carries a closing feature's open tasks into its successors and writes a task map, old to new (`477 T<n>` to its task
in 489 or a further successor), which every reader of a task reference reads: make's targets, the guards, the lane's run list,
holds and queue entries, the plan gate, the tick and file-staged. Whether a moved task keeps its number or takes a new one is the
plan's; the map records each pair either way.

Moved-in tasks count toward the cap, counted as FR-001 counts. The move fills a successor to at most 50 tasks, its own among them,
leaving it room to grow; while open tasks remain it claims a further successor - a new feature, its number taken at the move, its
spec drafted as 490's is - and fills that one the same way. The move never carries a feature to the cap. All of this is the
session's (Input); 50 is its number, a single setting, a GUESS held until the process reviewer rules (RN-199). Which open tasks go
to which successor (in run-list order, by plan section, or otherwise), and whether a further successor's spec is drafted before
or after its tasks arrive, are the plan's.

**Acceptance Scenarios**:

1. **Given** a feature with open tasks and a successor, **When** the move runs, **Then** each open task is in a successor with
   what it carries: its task line, its plan section, its plan-review record, its queue entry, its place in the run list and its
   holds; done tasks are not moved; a task whose box stands in more than one part file is moved once.
2. **Given** a moved task, **When** any reader is handed its old reference (`477 T<n>`) - a make target's argument, a guard, a
   run-list line, a hold, a queue entry, a citation in code or docs - **Then** it acts on the task in the successor exactly as on
   the new reference.
3. **Given** a moved task that had passed its plan review, **When** its builder ticks or pushes it, **Then** the plan gate finds
   its review; the move does not send it back through review.
4. **Given** a task in flight at the move, **When** its builder later names it by its old reference (hand-in, tick, push),
   **Then** the command acts on the moved task.
5. **Given** the move done, **When** live work resolves an old reference, **Then** it reads nothing in the closed feature's
   directory.
6. **Given** a closing feature with more open tasks than its successor has room for under 50, **When** the move runs, **Then**
   the successor holds 50 tasks, a further successor is claimed and filled the same way while open tasks remain, every moved task
   is in the map, and the move carries no successor past 50.
7. **Given** a successor already holding 50 tasks or more, **When** the move runs, **Then** it receives none and the open tasks go
   to a further successor.
8. **Given** the fill setting raised to the cap or above, **When** the move runs, **Then** no successor is carried to the cap;
   each stops at 99 and the rest go to a further successor.

### User Story 3 - 477 and 485 closed (Priority: P1)

477's open tasks are moved into 489 and 485's into 490 by the US2 tool, each filled to at most 50 tasks, the rest into further
successors the move claims, and both features are closed: their directories frozen history, no live work pointing into them. At
the counts observed 2026-12-16 (distinct open task boxes in tasks.md and the parts its index lists: 101 in 477, which still files
tasks, and 65 in 485, whose three unlisted stale parts are not counted; 489 and 490 holding no tasks yet) that is 489 and two more
for 477 (50, 50 and 1), and 490 and one more for 485 (50 and 15); the counts at the move decide, 489's own tasks among them. The
GM: "I think that we should close out the feature entirely as a preference" (the request).

**Acceptance Scenarios**:

1. **Given** the moves done, **When** the run list, the holds, the queue files and the guards are read, **Then** none names a
   477 or 485 task that is open, and none reads a file in either directory.
2. **Given** 477 or 485 closed, **When** `make task-add` files a task in it, **Then** it refuses whatever the feature's count
   and names its successors (489 or 490 and the further ones, FR-010).
3. **Given** 477 and 485 closed, **When** their spec.md is read, **Then** its Status is Closed and names its successors.

### Edge Cases

- A feature at the cap whose open tasks are not all in flight or on the lane's run list is left open as any other is (FR-013):
  the condition the request put on leaving a feature open ("if the remaining tasks are in progress in the sense of all either
  being worked or still being, like, scheduled ... then there's no need to preemptively close it out and move the tasks because we
  can instead just let the feature close on its own") was the exception to a close-out the ruling of 2026-12-19 no longer makes the
  route, and is dropped with it. 477's and 485's open tasks were moved on 2026-12-18 (`specs/task-map.tsv`), before that ruling:
  477's on the GM's preference of 2026-12-16, 485's on the session's dispatch (Input). Of 477's close-out the GM: "We did have a
  step where we manually closed out one very large feature that had over 700 tasks in it, but that was meant to be a one-time
  thing, not the general process going forward" (the ruling of 2026-12-19).
- 489 itself, after the move, holds its own tasks and the ones moved in - at most 50 unless its own already exceed that, when it
  receives none - and files new tasks until its 99th; its 100th is refused as any feature's is (US1), and it stays open until its
  own tasks are done (FR-013). A further successor claimed
  at the move holds no more than the fill and grows the same way.
- A bare reference or a wait in moved material whose task went to a different successor than the one holding it resolves through
  the map to where that task is (FR-005). How is the plan's.
- A task moved twice (closed into a successor that is itself later closed): its oldest reference resolves through both maps to
  where it is now.
- A bare reference in moved material (`waits=T<n>` in a queue entry, "(T569)" in a task line) meant the closing feature's
  task; once in the successor it resolves to the task it meant, not to the successor's own task of that number (FR-005). How is
  the plan's.
- A task whose box stands in more than one part file (485's three unlisted stale parts repeat ids its listed parts hold, 485
  T177, T179) is counted and moved once, from the part its index lists.
- A moved task waiting on a done task left behind in the closed feature: the wait is satisfied without live work reading the
  closed directory (FR-008). How is the plan's.
- A done task of a closed feature cited later (`477 T390` in a code comment) needs no map entry: it stays where it is, history
  in the closed directory, and a reader of the citation that only names it reads nothing there.
