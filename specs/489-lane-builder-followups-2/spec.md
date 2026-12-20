# Feature 489: lane and builder follow-ups, second feature - a 100-task cap on a feature, a tool that moves a closing feature's open tasks into its successors, and 477 and 485 closed by it

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-16

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-16, "I think that we should close out the feature entirely as a preference"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. Three things here are the coordinating session's, not the GM's words, and are written as its choices:
the old-to-new task map (its design for his "closing out that feature and moving things over"); closing 485 with 477 (the session's
dispatch of 2026-12-16, which reviewer note RN-199 records as "The GM closed both as a precaution"; the request's quotation speaks
of "this feature"); and the move's fill (the session's ruling of 2026-12-16, resting on his "no feature growing beyond 100 tasks"; his words do not address
moved tasks): moved-in tasks count toward the cap, the move fills a successor to at most 50 tasks, leaving it room to grow, and
claims a further successor while open tasks remain, and the cap holds at the move as at `make task-add`. 489 owns the move tool
and both moves; 490 and the further successors only receive open tasks, and each one's own spec is a separate dispatch, drafted
as 490's is. FR-013, amended 2026-12-20, rests as well on 494's request, `specs/494-lane-builder-followups-5/request.md` (an
index; the section stands in its part `request/03-2026-12-17-a-hook-never-compiles-the.md`), "2026-12-19: a feature at its task
cap is left open, not closed" (cited here as "the ruling of 2026-12-19"), whole.

## Why

477 has filed 600+ tasks and 485 179, and some files in their directories are megabytes that tools read whole (477's
plan-review.json 1.6 MB, its archive/ 2.6 MB at the request's count). The GM: "it sounds like we might want to close out this
feature just as a precaution, and then hand this general question off to the process reviewer for later", and in the meantime
"no feature growing beyond 100 tasks or something" (the request). His concern with any fix that keeps the history inside the
feature: "if we end up splitting up the large files or archiving things off, but it's still part of the feature that our
sub-agents might end up loading in, then it's just kind of a rake to step on or a pit to fall in" (the request). The general
question is handed to the process reviewer as RN-199 (already filed).

## Scope

In: the cap in `make task-add` and at the move (US1, US2); the move tool, its fill of at most 50 a successor and the further
successors it claims, and the task map it writes, read by every reader of task references (US2); 477's open tasks moved into 489
and further successors and 485's into 490 and further successors, and both closed (US3); a feature at the cap left open, taking
no more tasks and closing when its own are done, stated in the refusal (FR-013).

Out: the process reviewer's ruling on the number and on the general question (RN-199's); the megabyte files, round histories and
archives themselves (they stay in the closed directories, read by no live work, FR-008); tasks.md's size and tasks as individual
files with a directory for completed ones (the GM asked "Does that sound right to you?"; 477 T589's per-task files, already
accepted in 477's request.md, carry that question; T589 is open and moves as filed, into 489 or a further successor, and this
feature neither builds nor changes it beyond carrying it); 490's and the further successors' own specs and any work of 477's or
485's tasks beyond moving them; whether anything else an agent reads, request.md among it, grows with a feature's age (RN-199's
question for the process reviewer).

## User Scenarios & Testing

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

## Requirements

- **FR-001**: `make task-add` refuses a feature's 100th task, counting every task the feature holds - filed in it or moved into
  it, open, done or withdrawn; a task moved out no longer counts - so 477, with 600+, is past the cap. That moved-in tasks count is
  the session's (Input); counting done and withdrawn ones is this spec's choice; neither is the GM's (US1).
- **FR-002**: The refusal names the successors recorded for the feature, or, with none, that one must be claimed and recorded
  first, and, for a feature whose Status is not Closed, says the feature stays open as FR-013 has it; a Closed feature's refusal
  is FR-010's (US1 scenarios 1-2).
- **FR-003**: The cap's number is one setting, 100, changed in one place when the process reviewer rules (US1 scenario 4).
- **FR-004**: The move tool carries a closing feature's open tasks into its successors with each task's line, plan section,
  plan-review record, queue entry, run-list place and holds, each task once however many part files hold its box, and writes the
  task map, old to new (US2 scenario 1).
- **FR-005**: Every reader of a task reference - make's targets, the guards in rust/guard and rust/guard/shared, the run list,
  holds and queue entries, the plan gate, the tick, file-staged, and every other reader the Assumptions' search finds - resolves an
  old reference through the map to the moved task (US2 scenarios 2-4).
- **FR-006**: A moved task's plan review stands; the move asks none again (US2 scenario 3).
- **FR-007**: 477's open tasks are moved into 489 and 485's into 490 by the FR-004 tool, the rest into further successors it
  claims (FR-011); both features' Status is Closed and names their successors (US3).
- **FR-008**: After the moves no live work reads a file in 477's or 485's directory: the map lives outside them, and no run-list
  line, hold, queue entry or guard points into them (US2 scenario 5, US3 scenario 1). The readers are derived from the code that
  turns a feature number into its directory - `rust/guard/shared/src/speckit.rs` (`feature_dirs`, `feature`, `features`) and
  `rust/guard/shared/src/builder_queue/policy/spec_reads.rs` - walked outward through their callers, asking of each what would
  fail if the directory were gone, not which files mention a token.
- **FR-009**: withdrawn (round 1: request.md handed to reviewers in part was not the GM's ask; the question is RN-199's).
- **FR-010**: `make task-add` refuses a task in a Closed feature whatever its count, and names its successors (US3 scenario 2).
- **FR-011**: The move fills a successor to at most 50 tasks, counted as FR-001 counts, its own tasks among them; while open tasks
  remain it claims a further successor, a new feature whose spec is drafted as 490's is, and fills it the same way. The fill's
  number is one setting, 50, the session's, a GUESS, changed in one place (US2 scenarios 6-7; Input).
- **FR-012**: The cap holds at the move as at `make task-add`: the move stops filling a successor short of FR-001's cap whatever
  the fill setting says, and carries the rest to a further successor (US2 scenario 8; Input).
- **FR-013** (amended 2026-12-20): A feature at the cap is left open, not closed: it takes no more tasks, its successor takes the
  new ones, it closes when its own tasks are done, and nothing is moved. The GM: "When we reach a 100 task limit, I didn't think
  that we had to close the previous task. I thought that we just had to stop adding tasks to it and then open a new task in order
  to file the overflow features there. But it sounds like we actually close out the existing task. That seems unnecessarily
  complicated", and minutes later: "We did have a step where we manually closed out one very large feature that had over 700 tasks
  in it, but that was meant to be a one-time thing, not the general process going forward" (the ruling of 2026-12-19). Where he
  says "task" of what is closed or opened, this spec reads the feature, and his "overflow features" as its tasks - a reading, not
  his words. That it closes when its own tasks are done rests on his "filing a new one and leaving the old one" and "let the
  feature close on its own" (the request); that nothing is moved, on his "unnecessarily complicated" and "not the general process
  going forward" - a reading, not his words. This sets aside the route this requirement ranked first until 2026-12-20 - closing the
  feature and moving its open tasks (US2), on his "I think that we should close out the feature entirely as a preference" (the
  request) - and the condition, every open task being worked or scheduled, under which leaving it open applied. **Exception (for
  `spec-fidelity` to rule on)**: the move tool (US2) stays, for a feature the GM asks to close; that is this spec's choice, as 494
  T99 wrote it in `make task-move`'s help, not his words. The refusal at the cap says the feature stays open (FR-002, US1
  scenarios 1-2).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-003, FR-013): a test feature of 99 tasks is refused its 100th by `make task-add` with its
  successors named, one of 98 files its 99th, and one at the cap with no successor is refused with the claim of a successor named;
  each refusal at the cap says the feature stays open, takes no more tasks and closes when its own are done, and none names
  `make task-move` or a close-out.
- **SC-002** (FR-004, FR-005, FR-006): in a test feature moved into a test successor, a task named by its old reference is started,
  handed in, ticked and pushed by its make targets with its plan review found and no hold or guard refusing it for the reference.
- **SC-003** (FR-007, FR-008, FR-010): `make task-add` in 477 or 485 is refused with its successors named; after the moves, the
  Assumptions' search finds no open 477 or 485 task in live use and no path into either directory; in a scratch clone with both
  directories removed, the lane's scheduling, `make task-add` in the successors and the moved tasks' make targets run as before;
  the tasks open in 477 and 485 at the move (101 and 65 observed 2026-12-16, distinct open boxes in tasks.md and its listed
  parts) are each in 489, 490 or a further successor, once, in the map, and the move carried none of those past 50 tasks.
- **SC-004**: withdrawn with FR-009 (round 1).
- **SC-005** (FR-011, FR-012): a test feature with 120 open tasks moved into a test successor holding 10 leaves the successor at
  50 and claims further successors holding 50 and 30, every task in the map; a successor holding 50 receives none; with the
  fill setting at 150, the same move leaves the successor at 99 and a further one at 31.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 4 items (US4 unrequested, removed whole; preferred route and exception made FR-013; 485 count 65, moved once; reference search forms and resolvers named), applied.
- 2026-12-16, round 2: CHANGES REQUIRED, 1 item (search misses hyphen-form records), applied.
- 2026-12-16, round 3: FAITHFUL.
- 2026-12-20, round 1: CHANGES REQUIRED, 2 items (plan line 12, D3 in line; stays-open said of open features only), applied.
- 2026-12-20, round 2: FAITHFUL.

## Assumptions

- Every reader of a task reference can be found by a search for the forms a reference is held in: `<feature> T<n>` in prose and
  code; a bare `T<n>` in moved material; `F=<feature> T=T<n>` make arguments; `<feature>-T<n>` in trigger ids (`ask:lane-477-T241`),
  run markers (`run-477-T513`) and close-out file names; `<feature>-<slug>#T<n>` plan triggers
  (`plan:477-lane-builder-followups#T295@3`); `task/<feature>-<tasks>` branches and done refs; `specs/<feature>-` paths; and every
  state file in the shared git directory - the pool registry (`builder-pool.json`), `arbiter-ruled.jsonl` (read by
  `rust/guard/shared/src/checks/arbiter.rs` and `rust/gate/crates/arbiter/src/arbiter/commands.rs`), `dropped-dispatches.jsonl`, the
  `l7r-*` state (`l7r-cache/pool-idle-ranking.json`, `l7r-close-out/`) - and the arbiter.jsonl, gm-review.jsonl and plan-review
  records keyed by feature and task. The search starts as a content search,
  `rg -n --hidden --no-ignore -e '\b(477|485) T[0-9]+' -e 'F=(477|485)\b' -e '\b(477|485)-T[0-9]+' -e '(477|485)-[a-z0-9-]+#T[0-9]+' -e 'task/(477|485)-' -e 'specs/(477|485)-' -e '"feature": *"?(477|485)\b' <tree> /diagram/.git/*.json /diagram/.git/*.jsonl /diagram/.git/l7r-*`
  (`--no-ignore` so a gitignored run list, hold or queue file is read), a file-name search,
  `find <tree> /diagram/.git/l7r-* \( -name '*477-T*' -o -name '*485-T*' \)`, and `git for-each-ref | grep -E 'task/(477|485)-'`
  for the refs; the plan records its result and widens it where a reader holds a reference in another form, so FR-005's list can
  be made complete.
