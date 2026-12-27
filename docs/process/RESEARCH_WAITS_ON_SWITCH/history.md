## 2026-11-25: research waits on a switch (451 T244)

- **Weighed**: the GM's wish to put all queued research off, and his question whether the project's procedures would start it anyway
  (451 T244; his words in 451's `request.md`, "2026-11-25: the task time breakdown (451 T243)"). For the switch: which state a
  broken file reads as. For the exception by which a foundational or likely wrong decision is searched first: whether it stands
  while research is deferred.
- **Taken**: a `research` entry beside the claims and port switches, with `starts_refused`, `open_is_silent`, `thrown_with_reason` and
  `escape_with_reason`. The exception does not stand while research is deferred (why.md, `escape_with_reason`). What a physical task's
  boxes answer and what a port stage's end does while research is deferred came in the same task, and were placed here later (S1402,
  below). The guard as first landed (b3c3b90400) also had a session with a tree of its own read that tree's record, which
  451 T244's line does not mention; since 463 T003 (2026-12-01, below) that stands in the older layout alone.
- **Rejected**: a broken file that reads `deferred`: it would put research off with nobody told (`docs/process/switches.md`).
- **Reopens**: more than 1 in 5 of the decisions drawn `UNRESEARCHED` in the last deferral changing a map visibly once searched (a
  GUESS); or `RESEARCH_OK` used more than 2 times over the span of the last 100 tasks landed while research was deferred (2%, a
  GUESS; a bound from above, each use taken as a task of its own). 524 T77 set the second in place of 451 T244's 1 in 3 of the
  guard's refusals; `docs/process/audits/research-switch.md` holds both.
- **Measurements**: none was taken when it was made.
  - `2026-12-24T16-31-44Z`: research was deferred once, for 11.5 hours, and the guard log holds no firing.

## 2026-12-01: which tree's record is read (463 T003, 463 T022)

- **Weighed**: for a session with a tree of its own, the tree its claim or its name gives, as before, against the coordinator's
  tree wherever the tree registry names one (463 T003). For a session that names no tree of its own, reading the main checkout's
  record as before, against asking the layout resolver for the switch's home (463 T022).
- **Taken**: `coordinator_record`, for the develop branch layout alone: every session there reads the coordinator's record. 463
  T003 made the registry's coordinator tree the answer for any session, ahead of its claim and its name; 463 T022 sent the fallback
  to the main checkout to the same tree. Any other layout reads the file it did.
- **Rejected**: in that layout, the main checkout's record: after the move to it, the common directory's parent is not the
  coordinator's tree, so the reader would read the wrong file, against 463 FR-006 (463 T003's line).
- **Rejected**: in that layout, the record of a session's own tree. No source records a reason.
- **Reopens**: the switch thrown in another tree than the coordinator's.

## 2026-12-08: a record that is missing (477 T179)

- **Weighed**: a missing file read as never set, so `open`, against refusing.
- **Taken**: `missing_record_refused` (its reason in why.md), with the same escape. The reader itself still answers `open` and says
  the file is missing; 477 T179's line records no reason for that.
- **Rejected**: silence on a missing record in a tree of this project: research read `open` while the GM had deferred it (477 T179's
  line).
- **Reopens**: a move of `switches.json` that leaves working trees refused.

## 2026-12-25: a throw in another tree (S63)

- **Weighed**: a throw left to whichever tree it is run in, against one held to the coordinator's tree, whose record every session
  reads.
- **Taken**: `thrown_with_reason` says where to run the commands. Until the code refuses another tree (S91) nothing holds a session to
  it.
- **Reopens**: a session that has to throw the switch from a tree of its own.

## 2026-12-25: the research boxes and a port stage's end placed here (S1402)

- **Weighed**: which decision owns two behaviors 451 T244 built with the switch and no card named (524 T48 found them), by
  `docs/process/placement-checklist.md`: this one, `TASK_TICK_BRANCH`, `PLAN_REVIEWED_BEFORE_TICK`, `MAPS_FOLLOW_RESEARCH_UNASKED`, or an ident
  of its own for either.
- **Taken**: this one for both, as `boxes_answered` and `stage_end_lists`, neither behavior changed. The stage's end is the same rule at
  another moment: no search starts unasked while research is off. The boxes are weighed together with it: were searches not held
  back, no box would need the answer. The summary now says that work lands without a search.
- **Rejected**: `TASK_TICK_BRANCH`: it rules where a task counts as done and which step ticks it, not what its boxes must say.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK`: it holds a tick to its plan's review; the boxes share only the command.
- **Rejected**: `MAPS_FOLLOW_RESEARCH_UNASKED`: it rules what a map does with a finding, and here no search has run.
- **Rejected**: an ident of its own for either: one decision fits both.
- **Reopens**: a state of the switch beside `open` and `deferred`; or research boxes asked of a task that is not `research: physical`.

## 2026-12-25: each decision drawn UNRESEARCHED has a task (S1579)

- **Weighed**: the backlog alone, a list that nobody is sent to, against a task for its entries; the task at the hand-in, against the close.
- **Taken**: `follow_up_filed`, at the hand-in, one task a file. The GM the same day: such decisions become "standalone
  tasks instead of blockers for closing out the feature".
- **Rejected**: the close: a file's label can land long before its feature closes, and by then nobody has the call in mind.
- **Rejected**: a task for each decision: 13 entries stood that day, several to a file.
- **Reopens**: an entry of the backlog with no task a day after its hand-in; or such a task closed with its label still `UNRESEARCHED`.

## 2026-12-25: the switch holds the tasks too (S1565)

- **Weighed**: the GM's wish to put off all research without holding tasks one by one (S1565's line). A hold a task, as 64 of the 109
  then standing were, written because research or map work was off, against one category judged as each task is picked.
- **Taken**: the category. `tasks_passed_over`, by a new word of the `research:` field, `sources`;
  `asked_at_filing`; `work_ends_at_its_page`.
- **Weighed**: whether work that reads sources, the record's own upkeep, is research. The GM ruled the same day that it is not: research is
  new research, an internet search. So `starts_refused` lets a page session through that says `WORK=documentation`.
- **Rejected**: the kind `docs/map` as a mark: it is the record's documentation.
- **Rejected**: the type Research as the mark: it takes in fixes of the research tools, which the GM wants to go on.
- **Rejected**: a new word for the tasks that say `rendering`: some 740 files rewritten under every tree at work.
- **Reopens**: single holds written again for a category in force.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 2 of the last 500 landed tasks.
- **Rejected**: 2%, the line of the busier guards: this one logged nothing in the two weeks to 2026-12-25, so 10 cases in 500 would
  never come.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - no escape and no refusal in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks.
- **Reopens**: research begun under a deferral often enough that 2 is a small share of the starts.

## 2026-12-25: a search pass is asked which task waits on it (S1720)

- **Weighed**: a guard of its own, or this one, which already reads each `research-pass` dispatch.
- **Taken**: `waiter_asked`, here, after the switch's own answer.
- **Rejected**: a guard of its own: a second program started at every Agent call, for one line.
- **Reopens**: a dispatch refused though its prompt named the task that waits on it.

## 2026-12-26: a throw outside the coordinator's tree is refused (S91)

- **Weighed**: the card's word alone on where to run the commands, as S63 left it, against a refusal by the code.
- **Taken**: the refusal, in `thrown_with_reason`, for the research, claims and port switches alike, since one function writes all three.
- **Rejected**: writing the coordinator's record from whichever tree the command is run in: `make tiers SET=`, which sets the same file,
  refuses such a tree.
- **Rejected**: a refusal in the older layout too: each tree with a session of its own reads its own record there.
- **Measurements**: none of how often it happened. S63 read the fault in the code, and S91's test showed the throw accepted there.
- **Reopens**: a session that has to throw a switch from a tree of its own.

## 2026-12-26: the stop of a page queue is let through (S1267)

- **Weighed**: `make page-session STOP=` refused as every start is, or let through in `starts_refused`.
- **Taken**: let through, where every `make page-session` of the command has it: it starts nothing, and a queue is most likely stopped
  just after research is put off.
- **Measurements**: none.
- **Reopens**: a session started by a command that held `STOP=`.

## 2026-12-27: the hand-in looks where the building documents stand (503 T74)

- **Weighed**: a further attempt after S1579, not enough because of a plain bug: the hand-in looked for the building documents' decisions in
  `docs/guidance/`, which 503 T65 had emptied, and a changed part of a split document was not taken for its head, whose name its claims have.
- **Taken**: `follow_up_filed` holds for them again, with a flow test; no rule's words change. The backlog held 13 entries that day, each with a task.
- **Reopens**: a claim in a document that the hand-in does not look in.
