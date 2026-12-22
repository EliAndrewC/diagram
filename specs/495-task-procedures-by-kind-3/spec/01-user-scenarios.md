# 495 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - The moved tasks, not handed out until this spec is settled (Priority: P1)

495 holds the 15 tasks of 485 that 489's move carried past 490's fill, each with its line, plan section, plan-review record, queue
entry and holds (489 FR-004). No task of 495 is handed out before this spec's review is FAITHFUL (489 plan D9, D11 (e)): the queue
puts forward a feature with no queue lines only when its spec's last verdict is FAITHFUL (`builder_queue/unqueued.rs` `ready`), and
`make builder-next` offered none of 495's tasks (observed 2026-12-18, uncut `make builder-next`). The move placed no hold on 495's
tasks: T01 to T14 carry holds from 485's pool runs, which the move carried over (489 FR-004), and T15 none (observed 2026-12-18,
`pool-hold.json`). Those holds are not this feature's to lift; once the spec is FAITHFUL, T15 can be handed out and T01 to T14 stay
held until their own holds are lifted.

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`485 T<n>`), **Then** it acts
   on the task in 495 (489 FR-005).
2. **Given** this spec not yet FAITHFUL, **When** the session hands out work, **Then** no task of 495 is handed out (489 plan D11
   (e)).
3. A moved task's plan review stands; the move asked none again (489 FR-006).

### User Story 2 - Each task under its kind's procedure (Priority: P1)

Each task of 495 runs the procedure its kind names, as 490 sets the kinds; a task of no named kind, or of a kind with no procedure
yet, runs the default, today's procedure unchanged (490 FR-002). This spec adds no kind and changes no procedure (this spec's
choice); a task of 495 that changes one does so under 490's requirements (US3).

**Acceptance Scenarios**:

1. A task of 495 is worked as its own line and plan section say; this spec adds no condition to it but US4's (FR-005 to FR-008)
   (the moved tasks' lines and plan sections carry their own detail, 489 FR-004).
2. A task whose fix reaches a process decision's directory runs the process-decision conversion kind only where 490's opening check
   for that kind admits it (490 FR-006); otherwise the default.

### User Story 3 - 490's work past its cap, and 495 under its own (Priority: P2)

A task in 490's scope that 490 can no longer file is filed in 495, which 490's Successors line names: the GM's "by the time it
files the 100th task, it does so in a new feature" (the request); that the feature is 495 is the session's choice (Input). Two
sorts of task come this way. The conversion trials from trial 6 on are tasks of the process-decision conversion kind, run under
490 US2 and FR-008 and the trials' words: one at a time "with possible fixes in between", ending at "2-3 conversions in a row
where afterward there were no obvious problems or improvements afterwards" or at the twentieth, the GM having raised the most
from ten to fifteen and then to twenty: "we almost certainly won't have 3 in a row with no process changes needed unless we extend
the number from 15 to 20" (2026-12-20, the twenty words); the rollout then waits for the GM's go-ahead. The findings in 490's
scope are the fixes between trials and whatever else its work turns up there.

490 at its cap is left open, not closed: it takes no more tasks, 495 takes the new ones, and 490's own tasks stay in 490 and are
worked there. The GM, 2026-12-19: "When we reach a 100 task limit, I didn't think that we had to close the previous task. I
thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there. But it
sounds like we actually close out the existing task. That seems unnecessarily complicated." (the cap ruling). That 490 closes when
its own tasks are done, and that none of them moves to 495, is the session's reading of those words (Input). The close-and-move
route, which 489 FR-013 ranked first until its amendment of 2026-12-20 on the GM's "I think that we should close out the feature
entirely as a preference" (the request), is set aside: the close-out of "one very large feature that had over 700 tasks in it" was
"meant to be a one-time thing, not the general process going forward" (the GM, 2026-12-19, the cap ruling); `make task-move`
stays for a feature the GM asks to close (494 T99). No task moves by this spec.

495 held 15 tasks at 485's move and files on until its 99th, those filed in 490's place counted; its 100th is refused as any
feature's is (489 FR-001) and is filed in 495's successor, 495 then left open as 490 is, taking no more tasks and closing when its
own are done (the cap ruling). This feature builds none of the cap.

**Acceptance Scenarios**:

1. **Given** 495 at 99 tasks, **When** a 100th is filed, **Then** `make task-add` refuses it, naming 495's successor or the claim
   of one (489 FR-001; 494 T99).
2. **Given** 490 at 99 tasks, as the cap counts them, and its Successors line naming 495, **When** a task is filed in 490,
   **Then** `make task-add` refuses it and names 495 (489 FR-002), and the task is filed here.
3. **Given** a sixth or later conversion trial, **When** it is filed, **Then** it is a task of 495 carrying the conversion kind, and
   its place among the trials, at most twenty, and in any run of successful conversions, is counted on from 490's trials, not
   begun again.
4. **Given** 490 at its cap with tasks of its own open, **When** they are worked, **Then** each is ticked in 490, none moves to
   495, and 490 closes when the last is done (the cap ruling).

### User Story 4 - A question list for each type of work, drafted for the GM's review (Priority: P2)

The GM asks for a checklist for each type of work, "totally separate from" a task's own itemized list: "when we're doing a type of
work, then there are a set of questions that we need to make sure have been considered" (the opening words). Of the steps the
session then proposed he takes the first three now and keeps the rest behind his review: the work types settled "sooner rather than
later"; the sets of questions collected, where "we don't actually put things in place"; the lists for hooks and measurements
written, "but then before we actually put those lists into effect, then that would be a thing where you would be waiting for my
review"; and "only after I give my sign-off there would we proceed with steps four through six" (the review words).

The session's design, not his words: the name "question list", and its being kept apart from a procedure. A procedure is the steps
of work already known, in 485's three parts, one kind a task (490 FR-001); a question list is what must be considered, and a task
may be of several types, so several lists may apply to it. How the types stand to the kinds is T37's to settle; US4 adds no kind
and changes no procedure. The session's too: the six steps, the sources the questions are collected from, the folder
`specs/495-task-procedures-by-kind-3/question-lists/` (cited here as "the drafts' folder"), one page for the whole review, and
request.md as the record of each round and of his sign-off.

The tasks, each task's detail on its own line: T37 the types; T38 and T39 the questions; T40 the hooks' list; T41 the measurements'
list; T42 the review page; T43 his review, held for him; T44 the filing of what follows his sign-off, held for it. T37 to T42 are
not held, and run while the conversion trials go on (the review words). He signed off on 2026-12-22 (the sign-off), so T44 is due;
what it files is FR-008's.

**Acceptance Scenarios**:

1. **Given** the types and the collected questions, **When** the hooks' and the measurements' lists are drafted, **Then** the hooks'
   list asks what the GM named - whether a hook "is still serving its purpose", "how long it takes", whether "there's a better way
   to do it" - and the measurements' list asks "what we are measuring" (the opening words).
2. **Given** the review page ready, **When** T42 lands, **Then** the session tells the GM so (his "let me know when that is ready")
   and the page shows him the drafts and, for his "review our other checklists as well", every checklist in use ("every" is the
   session's reading), so that he can judge that "the general framework is good" (the review words).
3. **Given** his comments, **When** a round of review ends without his sign-off, **Then** the drafts are revised and put to him
   again, for "however many revisions they need" (the review words).
4. **Given** no sign-off yet, **When** any task is filed, briefed, built or reviewed, **Then** no draft is attached to it, asked of
   it or read for it, but for T37 to T43, whose work the drafts are, and this spec's own reviews.
5. **Given** his sign-off in request.md, **When** T44 is worked, **Then** what he signed off is filed in 502 as FR-008 gives it, step
   5 waiting for the lists' attaching and check (B and C), step 6 for step 5, and the other types coming one at a time, and
   T44 itself changes no list and no checklist.

### Edge Cases

- A moved task citing another of 485's tasks by number in prose (495 T04 cites 485 T66): 489's to resolve (489's Edge Cases).
