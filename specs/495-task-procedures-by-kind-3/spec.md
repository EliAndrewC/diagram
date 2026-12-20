# Feature 495: task procedures by kind, third feature - a further successor of 485, holding the open tasks 489's move carried past 490's fill, and 490's successor at the task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "yes I approve the creation of these new features"

**Predecessors**: 485 (task procedures by kind), by 489's move; 490 (task procedures by kind, second feature), at its task cap.
490 is also 495's sibling, both being 485's successors.

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole; this feature's request.md is a copy of 490's, written by the move (489 plan D9). Its quotation speaks of
"this feature" (477). For the conversion trials, 490's request.md, "2026-12-19: ten trials, not five, and two or three good ones in
a row before a rollout" (cited here as "the trials' words"); this feature's request.md holds none of them. For the question lists
(US4), this feature's request.md, "2026-12-19: a question list for every type of work" (cited here as "the opening words") and
"2026-12-19: the first three steps now, nothing in force before his review" (cited here as "the review words"); what in US4 is the
session's design is marked there. Four more things here are not the GM's words and are written as choices: 495 as a further
successor of 485, claimed by 489's move when 485's open tasks outran 490's fill (489 FR-011, plan D9; the fill of 50 is 489's
GUESS); 495, rather than a new feature, as 490's successor at the cap, taking the conversion trials from trial 6 on and the findings
in 490's scope (the session's dispatch and ruling of 2026-12-19; that the 100th task goes
"in a new feature" is the GM's, the request); 495 as a container for the tasks moved into it and filed in it, carrying no
requirement of its own past them but US4's (this spec's choice, the simpler route: 485's scope carried on - the procedure framework
and its kinds - stays 490's, US1 to US5 of 490's spec, until 490 is closed, whichever of the two features holds the task); and this
spec standing alone for the moved tasks, naming 485 and 490 by number but needing neither's files to be read (this spec's choice, on
the GM's concern with work "still part of the feature that our sub-agents might end up loading in", the request), while a task 495
takes in 490's place rests on the part of 490's spec, and for a trial on the trials' words, that its line names (this spec's
choice). For a feature at its task cap, 494's request.md, "2026-12-19: a feature at its task cap is left open, not closed" (in its
part `request/03-2026-12-17-a-hook-never-compiles-the.md`; cited here as "the cap ruling"); this feature's request.md does not hold
it. That a feature at its cap closes when its own tasks are done, and that nothing is moved, is the session's reading of his words
there, not his words.

## Why

485 had 65 open tasks at the move (489's round 1 measure, observed 2026-12-16, as 490's spec records it). The GM: "no feature
growing beyond 100 tasks or something", and "I think that we should close out the feature entirely as a preference" (the request).
489's move, `make task-move F=485 TO=490`, filled 490 to 50 and claimed 495 for the rest: 15 tasks, 485 T88, T96 to T101, T103 to
T105, T107 to T110 and T112, now 495 T01 to T15 (observed 2026-12-18, method: the `485 T<n>` to `495 T<n>` rows of
`specs/task-map.tsv` and the open boxes of 495's tasks.md, 15 each; the move's commit 460a76dde3).

490 now holds 99 task ids as the cap counts them (observed 2026-12-19, method: 95 with a box, in 490's tasks.md, the four parts it
lists and its archive's `index.json`, and 4 more, T63, T64, T97 and T98, reserved in `.git/task-ids.txt` alone), so its next task
is refused (489 FR-001) while its work goes on: the GM has extended the one-at-a-time conversions, "instead of the five that we
had set aside for this one, it will basically be extended to 10" (the trials' words), and 490 holds trials 1 to 5 of the ten, the
fifth as 490 T92. What 490 can no longer file is filed here (US3). On 2026-12-19 the GM ruled that a feature at its cap is not
closed: "I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features
there" (the cap ruling); 490 is left open, its own tasks staying in it (US3).

On 2026-12-19 the GM asked for "a different specialized checklist for every type of work that we are doing" (the opening words),
and for the parts of it that can be done before anything changes to be done now (the review words). The hooks' and the
measurements' lists are not written yet (observed 2026-12-19, method: no `question-lists/` folder in the tree, T40 and T41 open).

## Scope

In: the 15 tasks the move placed in 495 (US1), each worked as its own line and plan section say, under the procedure its kind
names (US2); the work in 490's scope that 490 can no longer file under its cap - the conversion trials from trial 6 on, and the
findings in that scope, the fixes between trials among them (US3); 495's own
tasks under the 100-task cap (US3); the question lists by type of work as drafts, and the GM's review of them (US4).

Out: what follows the GM's sign-off on the question lists - attaching a list to a task and checking its answers are complete, the
trials, the other types' lists - which comes as a later amendment (US4); the requirements on the procedure framework, the kinds and
their procedures, the verdict-apply kind and the scripted close-out (490's, US1 to US5 of its spec, also where a task of 495 carries
one on); 490's own tasks, which stay in 490 until it closes, and its close (490 US6); the rollout of the conversions past the trials,
which waits for the GM's go-ahead (490's request.md, "2026-12-18: the conversion trials go first, and the rollout waits for his
go"); the move tool, the task map, the moves, the holds and the cap's tooling (489's); which of 485's tasks reached 490 and which
495 (the move's, 489 FR-011); 485's and 490's Status and Successors lines (their own amendments, 489 US3); tasks.md's size and tasks
as individual files (477 T589's, moved by 489); the general question of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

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

1. A task of 495 is worked as its own line and plan section say; this spec adds no condition to it but US4's (FR-005 to FR-007)
   (the moved tasks' lines and plan sections carry their own detail, 489 FR-004).
2. A task whose fix reaches a process decision's directory runs the process-decision conversion kind only where 490's opening check
   for that kind admits it (490 FR-006); otherwise the default.

### User Story 3 - 490's work past its cap, and 495 under its own (Priority: P2)

A task in 490's scope that 490 can no longer file is filed in 495, which 490's Successors line names: the GM's "by the time it
files the 100th task, it does so in a new feature" (the request); that the feature is 495 is the session's choice (Input). Two
sorts of task come this way. The conversion trials from trial 6 on are tasks of the process-decision conversion kind, run under
490 US2 and FR-008 and the trials' words: one at a time "with possible fixes in between", ending at "2-3 conversions in a row
where afterward there were no obvious problems or improvements afterwards" or at the tenth, the rollout then waiting for the GM's
go-ahead. The findings in 490's scope are the fixes between trials and whatever else its work turns up there.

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
   its place in the ten, and in any run of successful conversions, is counted on from 490's trials, not begun again.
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
not held, and run while the conversion trials go on (the review words).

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

### Edge Cases

- A moved task citing another of 485's tasks by number in prose (495 T04 cites 485 T66): 489's to resolve (489's Edge Cases).

## Requirements

- **FR-001**: 495 holds the 15 tasks 489's move placed in it, each with what the move carried (489 FR-004); an old reference
  resolves to the task here (489 FR-005) (US1 scenarios 1, 3). Beside them it holds the tasks filed in it, FR-004's among them.
- **FR-002**: No task of 495 is handed out before this spec's review is FAITHFUL; the queue puts forward a feature with no queue
  lines only when its spec's last verdict is FAITHFUL (`builder_queue/unqueued.rs` `ready`), and `make builder-next` offered none of
  495's tasks (observed 2026-12-18, uncut `make builder-next`). The move placed no hold on 495's tasks: T01 to T14 carry holds from
  485's pool runs, which the move carried over (489 FR-004), and T15 none (observed 2026-12-18, `pool-hold.json`). Those holds are
  not this feature's to lift; once the spec is FAITHFUL, T15 can be handed out and T01 to T14 stay held until their own holds are
  lifted (489 plan D9, D11 (e); US1 scenario 2).
- **FR-003**: Each task of 495 runs the procedure its kind names under 490's kinds, or the default where none applies (490 FR-002,
  FR-006); this spec adds no kind and no requirement past its tasks' own lines and plan sections but FR-005 to FR-007's and, for a
  task taken in 490's place, the requirements of 490's and the trials' words that task carries on (US2, US3, US4).
- **FR-004**: A task in 490's scope that 490 can no longer file under its cap - a conversion trial from trial 6 on, a finding in
  that scope - is filed in 495, the trials' count carried on from 490's; 490 at its cap is left open, its own tasks staying in
  it, none moved to 495, and it closes when they are done (the cap ruling); and 495 is itself bound by the cap as any feature is
  (489 FR-001), left open at it as 490 is (US3).
- **FR-005**: The drafts' folder holds, as drafts, the types of work settled from the tasks done, with how they stand to the kinds
  and to the categories a task carries (T37, which takes over 490 T26 and with it 490 FR-007); the questions collected under each
  type, each with the note or the mistake on record it comes from, none invented (T38, T39); and the question lists for hooks and
  for measurements, built from them (T40, T41) (US4 scenario 1).
- **FR-006**: One review page shows the GM the types, the two lists whole, where the collected questions stand, and every checklist
  in use; the session tells him when it is ready, and the review takes as many rounds as he wants, each round's words copied to
  request.md (T42, T43) (US4 scenarios 2-3).
- **FR-007**: Until the GM's sign-off is in request.md, nothing in the drafts' folder is in force: no draft is attached to a task,
  and no tool, brief or review reads one, T37 to T43's own work and this spec's reviews excepted; no checklist in use is changed
  on the review page's account; and nothing of steps 4 to 6 is built or filed. After it, T44 files them under a later amendment of
  this spec (US4 scenario 4).

## Success Criteria

- **SC-001** (FR-001): every `485 T<n>` to `495 T<n>` row of `specs/task-map.tsv` names an open or done box of 495's tasks.md, and
  `make` targets given `485 T<n>` act on that box. This measures the 15 tasks 489's move placed; of the tasks beside them,
  those filed in 490's place are SC-003's, the trials among them SC-004's.
- **SC-002** (FR-002): before this spec's FAITHFUL, `make builder-next` offers no task of 495; after it, the holds on 495's tasks
  are exactly those that stood before.
- **SC-003** (FR-003): each task of 495, moved into it or filed in it, closes under its kind's close-out, or the default's, its
  record readable where that close-out records it; and one filed in 490's place names on its line the requirement of 490's, or the
  trials' words, that it carries on. What FR-005 to FR-007 add is measured by SC-005 to SC-007.
- **SC-004** (FR-004): 489's SC-001 test, a feature of 99 tasks refused its 100th, passes; the cap is one setting for every
  feature (489 FR-003), so it holds for 495 unchanged, and 495 builds no test of its own. 490's spec names 495 on its Successors
  line, the line that test's refusal reads; and every conversion trial past the fifth is a task of 495, its line giving its number
  of the ten. `specs/task-map.tsv` holds no `490 T<n>` to `495 T<n>` row: no task of 490 moves to 495 (this spec's
  measure).
- **SC-005** (FR-005): every type in the drafts' folder names done tasks that are of it, every question names its source, and every
  question of the two lists traces to a collected one or to the GM's words.
- **SC-006** (FR-006): the review page names every checklist in use, checked against a search of the tree whose method the page
  states; request.md holds his words for each round and, at the end, his sign-off.
- **SC-007** (FR-007): until that sign-off, `git grep -l question-lists/` names no file outside this
  feature's directory, and T43 and T44 are held.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 1 item (no move hold on 495), applied.
- 2026-12-18, round 2: FAITHFUL.
- 2026-12-19, round 1 (of the amendment): CHANGES REQUIRED, 1 item (US3 quotes GM's later bar), applied.
- 2026-12-19, round 2 (of the amendment): FAITHFUL.
- 2026-12-19, round 1 (of the question lists' amendment): CHANGES REQUIRED, 3 items (T37 names 490 FR-007; T40 covers standing
  hooks; US2 scenario 1 excepts US4), applied.
- 2026-12-19, round 2 (of the question lists' amendment): FAITHFUL.
- 2026-12-20, round 1 (of the cap amendment): CHANGES REQUIRED, 1 item (FR-013 ranked close-move first until), applied.
- 2026-12-20, round 2 (of the cap amendment): FAITHFUL.

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries only what they rest on. The same
  holds for T37 to T44: a number on one of their lines is that line's, not a requirement here.
- 490's kinds and procedures, as built, apply to 495's tasks as to any task; a change to them is made under 490's requirements,
  whichever of the two features holds its task, and reaches 495 unasked.
- Until 490 is closed, when its own tasks are done (US3), its spec stands to be read by the tasks 495 takes in its place. When it
  closes, the requirements those tasks still rest on, 490 FR-008 among them, are carried into this spec by an amendment (this
  spec's choice, since no live work reads a closed feature's directory, 489 FR-008).
