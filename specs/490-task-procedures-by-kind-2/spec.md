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
session's design under the GM's approval, not his words; each is marked where it stands ("485's choice").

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

### User Story 1 - A kind of task and its procedure (Priority: P1)

A kind of task defines its own procedure of three parts: an opening check, a working checklist with the pitfall each step avoids,
and a close-out. A task of no named kind runs today's procedure. The GM's proposal of 2026-12-12 (485's request.md, its first
quotation, cited here as "the proposal"): each kind its own check at the beginning, "which by default is the plan review", and its
own close-out, "instead of the validation at the end, we have different categories of tasks having their own way of being closed
out".

**Acceptance Scenarios**:

1. Each kind's procedure is written in one place, one file a kind (485's choice; where is the plan's), in three parts: the opening
   check; the working checklist, its steps in order, each with the pitfall it avoids beside it; and the close-out, naming what
   runs and what result closes the task.
2. A task of no named kind, or of a kind with no procedure yet, runs the default, today's procedure unchanged: the plan section and
   its Approach block, `make decide`, the plan review, the tick's and the push's hold (`PLAN_REVIEWED_BEFORE_TICK`) and today's
   close, the claims triage among it.
3. A task carries its kind on its task line and its queue entry (485's choice; how is the plan's), and its builder's brief carries
   its kind's procedure in place of the default's opening steps.
4. EXCEPTION (485's, the session's design under the GM's approval, ruled legitimate by `spec-fidelity` in 485's round 1 of
   2026-12-12; carried here for `spec-fidelity` to rule on again): a kind replaces the default's opening - the plan section,
   `make decide` and the plan review (the GM: "I would be a little surprised if the task itself needs our normal planning and plan
   review and validation", the proposal) - only when its procedure names the close-out that replaces the plan review's judgment.
   Every gate that asks the plan review stops asking it for that kind's tasks, and each but the builder-stop hold asks the named
   close-out instead, recorded as the plan review's verdict is. The gates are found by every caller of `grep -rln
   "plan_verdict\|plan-verdict\|plan_review\|plan_reviewed\|plan decided\|plan_decided" rust scripts Makefile`; whether the
   builder-stop hold asks the close-out (a hold at the hand-in) or the close-out is held at the tick and the push alone is the
   plan's.
5. A kind's close-out replaces the default's close-out, its claims triage included; the lane's mechanical checks (`make quick`, the
   gate) stand for every kind (485's choice, ruled legitimate in 485's round 1).

### User Story 2 - The process-decision conversion kind and its close-out (Priority: P1)

A task rewriting one process decision's directory into the format `docs/process/process-format.md` sets is of the conversion kind
and runs its procedure (the GM, 2026-12-12: "Starting with the process decision conversion kind", 485's request.md, "Approval and
order (2026-12-12)").

**Acceptance Scenarios**:

1. **The opening check**: the task names exactly one decision, and the files it declares are that decision's directory and the
   comment lines citing it, or the check refuses and the task runs the default (485's choice); the builder reads
   `process-format.md` before its first edit. No plan section, `make decide` or plan review is asked.
2. **The working checklist** (its first two steps the session's design under the GM's approval of 2026-12-12, 477 T409 and T410):
   each source read once, with source notes for the fix rounds; the cheap checks (`check process-idents`, md-size) run before
   `make quick`; every reason taken from the source it names, never restated from memory (process-format.md's `reasons_sourced`);
   and the format review's top content rules as pitfalls (the GM, 2026-12-16 ~05:20Z, on the session's proposals, among them that
   one: "Okay sure let's try doing all of that", 485's request.md, "2026-12-16: the format review's rounds, measured; the changes
   and the next five").
3. **The close-out**: the `process-format` agent judges the decision's directory under process-format.md's stopping rule, its
   rulings carried forward between runs and its three-run cap kept (the same proposals, the same words); then the process claims
   triage, kept as 485's choice because the format review never checks that each `PROCESS:` citation in the code still matches
   the rewritten text, which the triage does. No decision quiz is asked: "So presumably we don't need the quiz going forward" (the
   GM, 2026-12-16, 485's request.md, "2026-12-16: the close-out's decision quiz (485 T130)").
4. A task whose change reaches past the decision's directory and its citing comments is not of the conversion kind: it runs the
   default, or is split into a conversion and a default task (485's choice).
5. Conversions run one at a time until the process is nailed down, as the GM judges: "should go 1 at a time until we have the
   process nailed down" (the GM, 2026-12-16 ~12:4xZ, 485's request.md, "2026-12-16: conversions one at a time until the process
   holds"). They are the conversion trials, at most ten, "one at a time with possible fixes in between": "instead of the five that
   we had set aside for this one, it will basically be extended to 10" (the GM, 2026-12-19 ~04:27Z, `request.md`, "2026-12-19: ten
   trials, not five, and two or three good ones in a row before a rollout", cited here as "the trials' words"). His bar: "we
   should achieve 2-3 conversions in a row where afterward there were no obvious problems or improvements afterwards" (~04:45Z,
   the trials' words); the session aims for three, its choice within his two or three. A trial's cost is read against its
   decision's own size, with no fixed bar: "some process decision conversions might be inherently more work" (the same). The
   trials end at that run or at the tenth; the session then presents their numbers to the GM, "in terms of, like, what it spent
   its time and tokens on and turns, and then I'll decide whether to proceed" (the GM, 2026-12-18, request.md, "2026-12-18: the
   conversion trials go first, and the rollout waits for his go"), and he looks at them before he gives or withholds the rollout's
   go-ahead: "I will look at the final thing before giving the go-ahead" (the same). The rollout waits for that: "I still want you
   to stop and wait for my go-ahead before running, like, a big rollout" (the same). Between trials the session may report but
   does not stop for him: "if you do see improvements, then go ahead and make the improvements and then do trial four and so on"
   (the same), his later word than the stop he asked for after the first (485 T138, now 490 T01). While the trials run, a
   conversion trial has the highest priority for a builder: "I want you to prioritize the trial", since "if you give them the
   highest priority, then that will make sure that the trial can proceed without really significantly impacting our other work"
   (the GM, 2026-12-18, the same section); how is the plan's. Trials 1 to 5 are 490's tasks and those from 6 on are filed in 495
   (US6); this scenario and FR-008 hold them all, whichever feature files them.

### User Story 3 - The kinds named, and how they relate to the categories a task carries (Priority: P2)

485's US3, carried: the GM asked whether the existing task categories map onto these procedures, and put working that out inside
the feature (485's request.md, "The GM on the existing task categories (2026-12-12)").

**Acceptance Scenarios**:

1. An initial list of kinds is written beside the procedures: process-decision conversion (US2), verdict-apply (US4), and research,
   implementation, tooling and documentation, the GM's examples ("one way for an implementation task, one way for a tooling task,
   one way for a documentation task, one way for a research task", the proposal), each without a procedure named with "runs the
   default until its amendment".
2. Beside it, a reading of how the kinds relate to the change kind a task line carries (`[kind: local/tooling]`) and the builder
   brief's KIND, with the case behind each answer. The GM's answer of 2026-12-12 on nesting (485's request.md, "The GM on nesting
   procedures under categories"): "I think that one should probably be a subset of the other".
3. The list and the reading go to the GM as a question, his answer filed in request.md; his final grouping is not a condition of
   this feature's close ("even if we don't have to nail down the final list or groupings right away", 485's request.md, "The GM on
   the existing task categories (2026-12-12)").

### User Story 4 - The verdict-apply kind (Priority: P2)

The format fix round's apply step - applying a `process-format` verdict's findings to the decision's directory - is a kind of its
own under US1 (485 T132, the session's filing; the GM, 2026-12-16 05:04Z, asking of it: "the format fix thing you're filing fits
into our general approach for different types of tasks getting different processes, right?", 485's request.md, "2026-12-16: the
format fix round as a task kind (485 T132)"). The kind's step is run by the `verdict-apply` agent, which the saved close-out
workflow dispatches on a format verdict, and nothing is filed or briefed (485 T132); the moved tasks that change it (485 T146 among
them) amend it.

**Acceptance Scenarios**:

1. The verdict-apply kind's procedure is written as US1 scenario 1 sets, in one file, three parts.
2. A conversion's format fix round is applied under this kind by the `verdict-apply` agent the close-out dispatches; no
   verdict-apply task is filed (485 T132).

### User Story 5 - The scripted close-out (Priority: P2)

The conversion's close-out sequence runs as a script, not as an agent's turns: the GM, answering the session's offer to script it
in place of the close-out-cycle agent, "scripting the close-out sequence since making things mechanical is almost always a win"
(2026-12-16, 485's request.md, "2026-12-16, the GM (on the close-out cost measurement)").

**Acceptance Scenarios**:

1. The script runs US2 scenario 3's close-out in its order, in place of the close-out-cycle agent's turns; the `process-format`
   agent still judges (US2 scenario 3).

### User Story 6 - 490 under the cap (Priority: P1)

490 receives 485's open tasks at 489's move, filled to at most 50 tasks (489 FR-011; 50 is 489's GUESS), the rest going to a
further successor 489's move claims, whose spec is drafted as this one is. 490 then files its own tasks until its 99th; its 100th
is refused as any feature's is (489 FR-001), and new work in its scope goes to 495, its successor. 490 is closed by the first and
preferred of 489 FR-013's routes, its open tasks moved into 495 and, past 489's fill, a further successor ("I think that we should
close out the feature entirely as a preference", the request), once 490 T92 (trial 5) is ticked and the 490 tasks in builders'
trees have landed, so that no task is renumbered under a running builder or a resumable workflow; until then 490 stays Open and
files nothing more. That route and its time are the session's choice on the GM's stated preference. This feature builds none of
the move or the cap.

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`485 T<n>`), **Then** it acts
   on the task in 490 (489 FR-005).

### Edge Cases

- A moved task line citing 485's spec by id (485's T05: "spec US3, FR-007, SC-005"): the id names the same requirement here.
- A moved task waiting on one of 485's done tasks, or citing one by number in prose (485 T130): 489's to resolve (489's Edge Cases).
- A task filed with a kind that has no procedure yet runs the default (US1 scenario 2).
- A conversion whose `process-format` third run still finds old text goes to the round arbiter as the stopping rule says; the
  arbiter's ruling binds, and no plan review is asked in its place.
- 490 at 99 tasks with tasks still open: closed by the move, at the time US6 gives.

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

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries the requirements they rest on.
- The `process-format` agent and process-format.md stay as 485 left them; this feature changes when and how they run, not what
  they judge.
- A conversion's declared scope is readable well enough for the opening check to check it (FR-006); the check never falls back to
  the filer's word.
