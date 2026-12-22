# 495 - What T44 files (FR-008)

Part of [`../spec.md`](../spec.md). The GM signed the question lists off on 2026-12-22: "With that rename I approve it to move
forward", and, asked about the questions he had not answered, "And yeah I accept your recommendations on 495 including whatever you
think is best on the unanswered questions" (request.md, "2026-12-22: T43 round 4 - SIGNED OFF, with one rename"; cited here as "the
sign-off"). So what each filing carries is the signed-off text it names, in `question-lists/`, read with the coordinator's list of
what stands (the sign-off).

**Not his words, and written as choices**: the split into these filings; their kinds; their waits, but for the order steps 4, 5, 6 and
the other types "one at a time" (step 6 of the session's answer he was replying to in the review words); the order of the nine types,
by the counts in `types.md`; and what is marked "choice" below. A choice may be made otherwise by the task's own plan review.

**How they are filed**: each is one box in 502, by `make task-add F=502 KIND=<kind> TITLE="<title>"`, its title as written here with
each letter turned into the id its filing got. A wait on a task of 502 is written `(waits: T<n> lands)` at the head of the title; A's
and G's wait on 500 T93 goes on the filing's queue entry, `make queue-add F=502 ... WAITS=500:T93`, since `make task-add` refuses a
wait clause naming another feature's task. A filing that lands no code also answers the filing checklist (`FIGURES=`, `POPULATION=`,
`BEFORE=`), which H replaces for measurements alone. `QL/` in a title is
`specs/495-task-procedures-by-kind-3/question-lists/`, written out. The ten letters are the drafts'; E is nine boxes, so they are
eighteen.

## Before step 4

- **A** - `docs/tooling`, waits: 500 T93. Title: "the signed-off question lists take their agreed changes and a home outside specs/:
  hooks.md gains the tenth question, 'Does it leave correct work alone?', its evidence the hook run over a week of real commands with
  everything it stopped or changed read, and says that a small change to a hook answers question 1 and those it touches;
  measurements.md says that question 3, does the name still say what was counted, is asked as well of a figure the session tells the GM
  in a message, that a new or changed measuring tool is run on a small case whose answer is known, and that a quick count answers 1,
  3, 4 and 10 alone; the four rules for answering (QL/review.md, 'How much care an answer gets') stand with them; overhaul.md,
  changeover.md, types.md, shapes.md and the collected questions (questions-1.md, questions-2.md, questions-2-again.md) move with them,
  nothing else in them changed".
  Choices: the new home, since tools and later tasks will read the lists and 495 will close; and the collected questions moving too,
  since E1 to E9 draw on them. `review.md` and `checklists-in-use.md` stay, as the record of what he signed.

## Step 4: attaching a list, and checking its answers

- **B** - `mechanism/tooling`, waits: A. Title: "step 4, attaching: when a task is filed a tool suggests its types from the files,
  commands and words its line names, by the signs in types.md, and whoever files it settles them (over 140 tasks the signs found 176 of
  215 types and added 37 wrongly: good enough to suggest, not to settle); the questions of each of its types go into the task, those
  its list's own table and lighter ways ask of such work; the Hook and Measurement lists alone at first; a task filed as a file has a
  type field already (make task-add TYPE=, 498 T06), and no second one is made".
  Choice: that whoever files the task settles its types.
- **C** - `mechanism/tooling`, waits: B. Title: "step 4, the check: a tool refuses a task whose attached questions are not each
  answered, each when its list asks it, and an answer that names nothing that can be looked up; 'not settled' with what is missing is
  an answer; where the task has a plan review, its reviewer judges the answers, opens what one or two of them name and checks that it
  says what the answer claims; no agent is started for it but where a question says so; and each of the first twenty tasks (GUESS)
  that carry a list notes, beside each answer, whether the cheap look settled it and whether it changed what was done, and what the
  whole list cost".
- **F** - `mechanism/tooling`, waits: B. Title: "step 4, the feature's shape: a feature names its shape, one of the four, and the phase
  it is in, or says it has none, and a successor that takes over the work takes both over; the Overhaul and the Changeover questions
  are answered once for the feature at the gate where each phase ends, Target and Research request being labels only; a task inherits
  the shape and the phase, with the question or two the phase adds after those of its types, or says it has nothing to do with the
  shape; a standalone task has none (shapes.md, 'How a task gets its feature's shape')".
  Choices: the wait on B, whose tool puts the questions into a task; and that the trial of step 5 does not wait for F, since it
  covers the Hook and Measurement lists alone.

## Step 5: the trial

- **D** - `docs/tooling`, waits: C. Title, opening with the tag `[measurement]`: "step 5, the trial, begun once twenty tasks (GUESS)
  that carry the Hook or the Measurement list are done: for each answer whether the cheap look settled it and whether it changed what
  was done, and for each list what it cost in tokens and minutes; the two lighter ways, a small change to a hook and a quick count,
  watched among them; then a question always settled the same way that never changes anything is dropped or made a tool's check, and one
  that often goes deeper and finds nothing gets a stricter line". The notes are made by the twenty tasks as they answer, which C
  has them do; D reads them.

## Step 6: the other types, one at a time

- **E1 to E9** - one box a type, in this order: **E1** Lane, **E2** Task handling, **E3** Move, **E4** Rule text, **E5** Check, **E6**
  Review, **E7** Speed-up, **E8** Research, **E9** Map. E1 waits for D, each later one for the one before it. `docs/tooling`, but E7
  `mechanism/tooling`, since a tool writes the performance checklist's questions into a task. Title: "step 6, the <type> list: written
  from the questions collected under <type> and under every type, short, in the form of the Hook list (settled by, deeper when) and by
  what the trial of step 5 showed, then attached and checked as the Hook and Measurement lists are; a question that never catches
  anything is dropped". Nine boxes rather than one are a choice, to keep "one at a time".
  - E7's title adds: "it starts from the performance checklist's five questions other than 'how does the work grow with the
    settlement?' and 'did any map move?', which are kept for work that is both Map and Speed-up, and it takes that checklist's place".
  - E8's title adds: "no question was collected under it alone, so it draws on those under other types that name it too and those of
    every type, and none is invented"; E9's: "only two questions were collected under it, and none is invented".

## The checklists in use, by the table's last column

- **G** - `mechanism/tooling`, waits: 500 T93. Title: "the approach checklist is cut for tooling work to the goal, where each
  constraint comes from, how we will know it is done, and what is actually wrong, the types' own lists asking the rest; all twelve
  questions are kept for map work; and its part B, 'Repeated failure to achieve a goal', is kept for map work and no longer owed by
  tooling work (QL/checklists-in-use.md, Approach and the section after it)".
  Choice: the cut does not wait for the other types' lists, since the signed-off text sets no such wait. The wait on 500 T93 is a
  choice too: it changes the same files.
- **H** - `mechanism/tooling`, waits: C. Title: "the measurement list takes the filing checklist's place for a measurement, so that
  nobody is asked both; a measurement that changes code keeps its plan review and answers the list as well; the filing checklist stays
  for documents and other work without code (QL/checklists-in-use.md, Filing; measurements.md, 'What becomes of the filing
  checklist')".
- **I** - `docs/tooling`, no wait. Title: "the trial checklist is dropped, the measurement list already asking its best question, 'what
  result decides it?', and the three trials left open, 456, 457 and 458, are closed (QL/checklists-in-use.md, Trial)".
- **J** - `docs/tooling`, no wait. Title: "the plan template's rules check is cut to what a tool cannot judge: historical grounding, the
  GM's setting, and placing things right the first time (QL/checklists-in-use.md, Plan template's rules check)".

## Not filed

- Filed already: the rename and the lists' opening lines (500 T93); the four gaps in standalone tasks' move (498 T20).
- The table keeps them as they are: Phase, Budget and New building plan, asleep until map work resumes; Converting a process decision;
  Applying a format verdict.
- Procedures go by how far a change reaches, as they do now (the sign-off): nothing to build.
