# Feature 490: task procedures by kind, second feature - 485's successor, receiving its open tasks at 489's move and carrying on its scope under the 100-task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-16

**Status**: Open

**Successors**: 495

**Affects**: tooling

**Approved**: the GM, 2026-12-16, "I think that we should close out the feature entirely as a preference"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. Its quotation speaks of "this feature" (477). Four things here are the coordinating session's, not the
GM's words, and are written as its choices: closing 485 with 477 (the session's dispatch of 2026-12-16, which reviewer note RN-199
records as "The GM closed both as a precaution", as 489's spec quotes it); 490 as 485's successor; 490's scope, 485's carried on -
the procedure framework, the process-decision conversion kind and its close-out, the verdict-apply kind and the scripted close-out
(the session's dispatch of 2026-12-16); and this spec standing alone, restating 485's requirements that are still open rather than
pointing to 485's spec.md, with 485's FR and SC ids kept (FR-001-FR-007, SC-001-SC-005) so a moved task line citing one still
names the same requirement (this spec's choice, on the GM's concern with work "still part of the feature that our sub-agents
might end up loading in", the request). The GM's words on 485's scope are in 485's request.md; this spec quotes the short phrases
a requirement rests on, each with its heading and date. Several specifics carried from 485 are 485's spec's choices or the
session's design under the GM's approval, not his words; each is marked where it stands ("485's choice"). What 490 does at its own
cap rests on the GM's words of 2026-12-19 in 494's request.md, not 490's, cited in US6 as "the cap ruling".

## Why

485 has filed 179 tasks; the request's preface counts 87 open, and 489's round 1 measured 65 (observed 2026-12-16, method:
distinct open task boxes in tasks.md and the parts its index lists, its three stale unlisted parts not counted). The GM: "no feature growing beyond 100 tasks or something", and "I
think that we should close out the feature entirely as a preference" (the request). Feature 489 closes 485 and moves its open
tasks into 490 and, past 490's fill, into further successors (489 FR-007, FR-011). 490 is where 485's work goes on: each kind of
task its own opening check, working checklist and close-out.

## Scope

In: 485's open tasks as 489's move fills 490 with them (US6); 485's scope carried on - the procedure framework (US1), the
process-decision conversion kind and its close-out (US2), the kinds listed and read against the categories a task carries (US3),
the verdict-apply kind (US4) and the scripted close-out (US5); 490's own tasks under the 100-task cap (US6).

Out: the move tool, the task map, both moves and the cap's tooling (489's); which of 485's open tasks reach 490 and which a further
successor (the move's, 489 US2); the research, implementation, tooling and documentation kinds' procedures, each a later amendment
(each runs the default until then, as in 485); a final list or grouping of kinds; any change to `docs/process/process-format.md`'s
rules or the `process-format` agent's judging; 483's trials of the process-decision format themselves (483's; their measurement is
SC-004's); 485's withdrawn decision quiz; tasks.md's size and tasks as individual files (477 T589's, moved by 489); the megabyte
files and round histories left in 485's directory; the general question of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

In its own part: [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md) (split under the md-size bar, 2026-12-19).

## Requirements

- **FR-001**: A kind of task has one written procedure of three parts - opening check, working checklist with each step's pitfall,
  close-out (US1 scenario 1).
- **FR-002**: A task of no named kind, or of a kind with no procedure, runs today's procedure unchanged, its opening check the plan
  review (US1 scenario 2).
- **FR-003**: A task carries its kind on its task line and queue entry, and its brief carries its kind's procedure (US1 scenario 3).
- **FR-004**: A kind replaces the plan section, `make decide` and the plan review only where its procedure names the close-out that
  replaces the plan review; each gate US1 scenario 4's search finds stops asking it for that kind's tasks, and each but the
  builder-stop hold asks that close-out instead; a kind's close-out replaces the default's, claims triage included; the lane's
  mechanical checks stand for every kind (US1 scenarios 4-5).
- **FR-005**: The process-decision conversion kind: opening check, working checklist and close-out as US2 scenarios 1-3 state
  them; no decision quiz in the close-out.
- **FR-006**: A task reaching past one decision's directory and its citing comments is not of the conversion kind; the opening check
  refuses its declared scope (US2 scenarios 1 and 4).
- **FR-007**: An initial list of kinds and a reading of how they relate to the change kind and the brief's KIND are written and put
  to the GM; the final grouping is not required (US3).
- **FR-008**: Conversions run one at a time until the process is nailed down, as the GM judges: at most ten trials, with fixes
  between, ending at a run of successful ones - the GM's two or three in a row, the session aiming for three (its choice) - each
  leaving "no obvious problems or improvements afterwards"; a trial's cost is read against its decision's own size, with no fixed
  bar. When the trials end, at that run or at the tenth, the session presents their numbers to the GM - what their time, turns and
  tokens were spent on - and he looks at them before giving or withholding the rollout's go-ahead, which the rollout waits for.
  While the trials run, a conversion trial has the highest priority for a builder. This holds every trial, 490's 1 to 5 and those
  from 6 on, which 495 files (495 FR-004) (US2 scenario 5).
- **FR-009**: The verdict-apply kind has its procedure under FR-001; a conversion's format fix round is applied under it by the
  `verdict-apply` agent the close-out dispatches, and no verdict-apply task is filed (485 T132; US4).
- **FR-010**: The conversion's close-out sequence runs as a script in place of the close-out-cycle agent; the `process-format`
  agent still judges (US5).

## Success Criteria

- **SC-001** (FR-004, FR-005, FR-006): a conversion task is ticked and pushed with no plan section, `make decide` or plan review
  asked, and its builder's stop not held for one, once its `process-format` verdicts and process claims triage are recorded; one
  with its close-out unrecorded is held at the tick and the push; one declaring files past one decision is refused at its opening
  check.
- **SC-002** (FR-002, FR-004): a test task of no kind, and one of a kind naming no replacing close-out, are held for the plan
  review exactly as today, at the builder's stop, the tick and the push.
- **SC-003** (FR-001, FR-003): the brief of a conversion task carries the conversion procedure's three parts and not the default's
  opening steps; a default task's brief is unchanged.
- **SC-004** (FR-005): 483's next single-decision trial runs under the kind, its wall clock and phase breakdown measured as 483
  T33's were (50.5 min, observed 2026-12-12, method: transcripts and the event log; reading sources 15.0, make quick, process-refs and builder-checks 8.6, idle after a reply 7.2, three plan
  reviews 6.6, the quiz 6.0, process-format 2.6; 485's request.md, the measurement), set beside them and reported to the GM; no
  target is set.
- **SC-005** (FR-007): the GM has the list and the reading as a question, and his answer, when given, is in request.md.
- **SC-006** (FR-005, FR-008, FR-010): each conversion trial after the format review's changes, at most ten counting those filed
  in 495, is measured for its time, turns and token spend as the first five were (the GM: "do 5 more process conversions with the
  new system and measure its token spend", 2026-12-16 ~05:20Z, 485's request.md; the five "extended to 10", the trials' words),
  its figures set beside its decision's size; when the trials end as FR-008 says, the figures, with what the time, turns and
  tokens were spent on, are presented to the GM, and no conversion past the trials runs before his go-ahead; no target is set.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 3 items (FR-008 keeps GM's limits; verdict-apply runs as agent, untasked; open count 65, measured), applied.
- 2026-12-16, round 2: FAITHFUL.
- 2026-12-19, round 1 (of the amendment): CHANGES REQUIRED, 2 items (trials' numbers presented to GM; trials' highest builder priority), applied.
- 2026-12-19, round 2 (of the amendment): FAITHFUL.
- 2026-12-20, round 1 (of the cap amendment): FAITHFUL.

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries the requirements they rest on.
- The `process-format` agent and process-format.md stay as 485 left them; this feature changes when and how they run, not what
  they judge.
- A conversion's declared scope is readable well enough for the opening check to check it (FR-006); the check never falls back to
  the filer's word.
