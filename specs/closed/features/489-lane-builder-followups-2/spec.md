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
as 490's is. FR-013, amended 2026-12-20, rests as well on 494's request, `F494/request.md` (an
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

In its own part: [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md) (split under the md-size bar, 2026-12-20).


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
  (`plan:477-lane-builder-followups#T295@3`); `task/<feature>-<tasks>` branches and done refs; `specs/open/features/<feature>-` paths; and every
  state file in the shared git directory - the pool registry (`builder-pool.json`), `arbiter-ruled.jsonl` (read by
  `rust/guard/shared/src/checks/arbiter.rs` and `rust/gate/crates/arbiter/src/arbiter/commands.rs`), `dropped-dispatches.jsonl`, the
  `l7r-*` state (`l7r-cache/pool-idle-ranking.json`, `l7r-close-out/`) - and the arbiter.jsonl, gm-review.jsonl and plan-review
  records keyed by feature and task. The search starts as a content search,
  `rg -n --hidden --no-ignore -e '\b(477|485) T[0-9]+' -e 'F=(477|485)\b' -e '\b(477|485)-T[0-9]+' -e '(477|485)-[a-z0-9-]+#T[0-9]+' -e 'task/(477|485)-' -e 'specs/.{4,6}/features/(477|485)-' -e '"feature": *"?(477|485)\b' <tree> /diagram/.git/*.json /diagram/.git/*.jsonl /diagram/.git/l7r-*`
  (`--no-ignore` so a gitignored run list, hold or queue file is read), a file-name search,
  `find <tree> /diagram/.git/l7r-* \( -name '*477-T*' -o -name '*485-T*' \)`, and `git for-each-ref | grep -E 'task/(477|485)-'`
  for the refs; the plan records its result and widens it where a reader holds a reference in another form, so FR-005's list can
  be made complete.
