# Feature 490: task procedures by kind, second feature - 485's successor, receiving its open tasks at 489's move and carrying on its scope under the 100-task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-16

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-16, "I think that we should close out the feature entirely as a preference"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. Its quotation speaks of "this feature" (477). Four things here are the coordinating session's, not the
GM's words, and are written as its choices: closing 485 with 477 (the session's dispatch of 2026-12-16, which reviewer note RN-199
records as "The GM closed both as a precaution"); 490 as 485's successor; 490's scope, 485's carried on - the procedure framework,
the process-decision conversion kind and its close-out, the verdict-apply kind and the scripted close-out (the session's dispatch
of 2026-12-16); and this spec standing alone, restating the requirements of 485's that still bind rather than pointing to 485's
spec.md (this spec's choice, on the GM's concern with work "still part of the feature that our sub-agents might end up loading
in", the request, and 489 FR-008). The GM's words on 485's scope are in 485's request.md; this spec quotes the short phrases a
requirement rests on, each with its heading and date, so no 490 work reads that directory for them.

## Why

485 has filed 179 tasks, 87 of them open (the request's count). The GM: "no feature growing beyond 100 tasks or something", and "I
think that we should close out the feature entirely as a preference" (the request). Feature 489 closes 485 and moves its open
tasks into 490 and, past 490's fill, into further successors (489 FR-007, FR-011). 490 is where 485's work goes on: each kind of
task its own opening check, working checklist and close-out.

## Scope

In: 485's open tasks as 489's move fills 490 with them (US5); 485's scope carried on - the procedure framework (US1), the
process-decision conversion kind and its close-out (US2), the verdict-apply kind (US3) and the scripted close-out (US4); 490's own
tasks under the 100-task cap (US5).

Out: the move tool, the task map, both moves and the cap's tooling (489's); which of 485's open tasks reach 490 and which a further
successor (the move's, 489 US2); the research, implementation, tooling and documentation kinds' procedures, each a later amendment
(each runs the default until then, as in 485); a final list or grouping of kinds; any change to `docs/process/process-format.md`'s
rules or the `process-format` agent's judging; 483's trials of the process-decision format (483's); tasks.md's size and tasks as
individual files (477 T589's, moved by 489); the megabyte files and round histories left in 485's directory; the general question
of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

### User Story 1 - A kind of task and its procedure (Priority: P1)

A kind of task defines its own procedure of three parts: an opening check, a working checklist with the pitfall each step avoids,
and a close-out. A task of no named kind runs today's procedure. The GM's proposal of 2026-12-12 (485's request.md, its first
quotation): each kind its own check at the beginning, "which by default is the plan review", and its own close-out, "instead of
the validation at the end, we have different categories of tasks having their own way of being closed out".

**Acceptance Scenarios**:

1. Each kind's procedure is written in one file, in three parts: the opening check; the working checklist, its steps in order,
   each with the pitfall it avoids beside it; and the close-out, naming what runs and what result closes the task.
2. A task of no named kind, or of a kind with no procedure yet, runs the default, today's procedure: the plan section and its
   Approach block, `make decide`, the plan review, the tick's and the push's hold (`PLAN_REVIEWED_BEFORE_TICK`) and today's close,
   the claims triage among it.
3. A task carries its kind on its task line and its queue entry, and its builder's brief carries its kind's procedure in place of
   the default's opening steps.
4. EXCEPTION (485's, ruled legitimate by `spec-fidelity` in 485's round 1 of 2026-12-12; carried here for `spec-fidelity` to
   rule on again): a kind replaces the default's opening - the plan section, `make decide` and the plan review (the GM: "I would
   be a little surprised if the task itself needs our normal planning and plan review and validation", the proposal) - only when
   its procedure names the close-out that replaces the plan review's judgment. Every gate that asks the plan review stops asking
   it for that kind's tasks, and each but the builder-stop hold asks the named close-out instead, recorded as the plan review's
   verdict is.
5. A kind's close-out replaces the default's close-out, its claims triage included; the lane's mechanical checks (`make quick`,
   the gate) stand for every kind.
6. The kinds and the categories a task already carries: a task line carries both (`[procedure: process-decision-conversion]
   [kind: local/tooling]`); the GM's answer of 2026-12-12 on how they relate (485's request.md, "The GM on nesting procedures under
   categories"): "I think that one should probably be a subset of the other". Which is the subset is not settled here (485 FR-007's
   final grouping, not required).

### User Story 2 - The process-decision conversion kind and its close-out (Priority: P1)

A task rewriting one process decision's directory into the format `docs/process/process-format.md` sets is of the conversion kind
and runs its procedure (the GM, 2026-12-12: "Starting with the process decision conversion kind", 485's request.md, "Approval and
order (2026-12-12)").

**Acceptance Scenarios**:

1. **The opening check**: the task names exactly one decision, and the files it declares are that decision's directory and the
   comment lines citing it, or the check refuses and the task runs the default; the builder reads `process-format.md` before its
   first edit. No plan section, `make decide` or plan review is asked.
2. **The working checklist**: each source read once, with source notes for the fix rounds; the cheap checks (`check
   process-idents`, md-size) run before `make quick`; every reason taken from the source it names, never restated from memory;
   and the format review's top content rules as pitfalls (the GM, 2026-12-16 ~05:20Z, on the session's proposals, among them that
   one: "Okay sure let's try doing all of that", 485's request.md, "2026-12-16: the format review's rounds, measured; the changes
   and the next five").
3. **The close-out**: the `process-format` agent judges the decision's directory under process-format.md's stopping rule, its
   rulings carried forward between runs and its three-run cap kept (the same proposals, the same words); then the process claims
   triage. No decision quiz is asked: "So presumably we don't need the quiz going forward" (the GM, 2026-12-16, 485's request.md,
   "2026-12-16: the close-out's decision quiz (485 T130)").
4. A task whose change reaches past the decision's directory and its citing comments is not of the conversion kind: it runs the
   default, or is split into a conversion and a default task.
5. Conversions run one at a time: "should go 1 at a time until we have the process nailed down" (the GM, 2026-12-16 ~12:4xZ,
   485's request.md, "2026-12-16: conversions one at a time until the process holds"). After the one trial close-out on the fixed
   system (485 T138), the session stops and reports to the GM before the next close-out: "I want you to stop and talk to me about
   how it went" (the GM, 2026-12-16 ~14:0xZ, 485's request.md, "2026-12-16: finish the fix-ups, one trial close-out, then stop and
   talk").

### User Story 3 - The verdict-apply kind (Priority: P2)

The format fix round's apply step - applying a `process-format` verdict's findings to the decision's directory - is a kind of its
own under US1 (485 T132; the GM, 2026-12-16 05:04Z, on the session's filing of it: "the format fix thing you're filing fits into
our general approach for different types of tasks getting different processes, right?", 485's request.md, "2026-12-16: the format
fix round as a task kind (485 T132)"). Its procedure's steps are its tasks', as they arrive in 490.

**Acceptance Scenarios**:

1. The verdict-apply kind's procedure is written as US1 scenario 1 sets, in one file, three parts.
2. A conversion's fix round runs as a task of this kind.

### User Story 4 - The scripted close-out (Priority: P2)

The conversion's close-out sequence runs as a script, not as an agent's turns: the GM, answering the session's offer to script it
in place of the close-out-cycle agent, "scripting the close-out sequence since making things mechanical is almost always a win"
(2026-12-16, 485's request.md, "2026-12-16, the GM (on the close-out cost measurement)").

**Acceptance Scenarios**:

1. The script runs US2 scenario 3's close-out in its order, in place of the close-out-cycle agent's turns; the `process-format`
   agent still judges (US2 scenario 3), dispatched by the script (how is the plan's).

### User Story 5 - 490 under the cap (Priority: P1)

490 receives 485's open tasks at 489's move, filled to at most 50 tasks (489 FR-011; 50 is 489's GUESS), the rest going to a
further successor 489's move claims, whose spec is drafted as this one is. 490 then files its own tasks until its 99th; its 100th
is refused as any feature's is (489 FR-001), and goes to 490's successor by the GM's routes (489 FR-013).

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`485 T<n>`), **Then** it acts
   on the task in 490 (489 FR-005); this feature builds none of that.
2. **Given** a builder of a 490 task, **When** it reads its feature's spec, plan and request, **Then** it reads 490's directory
   alone; nothing in this spec sends it into 485's.

### Edge Cases

- A moved task whose line or plan section cites 485's spec.md by requirement (485 FR-005): the requirement stands here under the
  user story restating it (US1-US2); a reader is pointed to this spec, not 485's.
- A moved task waiting on one of 485's done tasks, or one cited by number in prose (485 T130): 489's to resolve (489's Edge Cases).
- 490 reaching 99 tasks while every open task is being worked or scheduled: the GM's exception, 489 FR-013, applies as to any
  feature.

## Requirements

- **FR-001**: A kind of task has one written procedure of three parts - opening check, working checklist with each step's pitfall,
  close-out (US1 scenario 1).
- **FR-002**: A task of no named kind, or of a kind with no procedure, runs today's procedure unchanged, its opening check the plan
  review (US1 scenario 2).
- **FR-003**: A task carries its kind on its task line and queue entry, and its brief carries its kind's procedure (US1 scenario 3).
- **FR-004**: A kind replaces the plan section, `make decide` and the plan review only where its procedure names the close-out that
  replaces the plan review; each gate asking the plan review stops asking it for that kind's tasks, and each but the builder-stop
  hold asks that close-out instead; a kind's close-out replaces the default's, claims triage included; the lane's mechanical checks
  stand for every kind (US1 scenarios 4-5).
- **FR-005**: The process-decision conversion kind: opening check, working checklist and close-out as US2 scenarios 1-3 state
  them; no decision quiz in the close-out.
- **FR-006**: A task reaching past one decision's directory and its citing comments is not of the conversion kind; the opening check
  refuses its declared scope (US2 scenarios 1 and 4).
- **FR-007**: Conversions run one at a time, and after 485 T138's trial close-out the session reports to the GM before the next
  (US2 scenario 5).
- **FR-008**: The verdict-apply kind has its procedure under FR-001, and a conversion's fix round runs as a task of it (US3).
- **FR-009**: The conversion's close-out sequence runs as a script in place of the close-out-cycle agent; the `process-format`
  agent still judges (US4).
- **FR-010**: This spec, 490's plan and its request.md carry what 490's tasks need; no 490 task's line, plan section or brief points
  into 485's directory (US5 scenario 2; 489 FR-008).

## Success Criteria

- **SC-001** (FR-004, FR-005, FR-006): a conversion task is ticked and pushed with no plan section, `make decide` or plan review
  asked once its `process-format` verdicts and process claims triage are recorded; one with its close-out unrecorded is held at the
  tick and the push; one declaring files past one decision is refused at its opening check.
- **SC-002** (FR-002, FR-004): a test task of no kind, and one of a kind naming no replacing close-out, are held for the plan
  review exactly as today.
- **SC-003** (FR-001, FR-003, FR-008): the briefs of a conversion task and a verdict-apply task carry their procedures' three parts;
  a default task's brief is unchanged.
- **SC-004** (FR-005, FR-007, FR-009): the five conversions after the changes are measured for their token spend as the first five
  were (the GM: "do 5 more process conversions with the new system and measure its token spend", 2026-12-16 ~05:20Z, 485's
  request.md), each run one at a time, the trial's report to the GM first; no target is set.
- **SC-005** (FR-010): a search of 490's spec, plan, tasks and queue entries finds no path into `specs/485-`.

## Review history

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries the requirements they rest on.
- The `process-format` agent and process-format.md stay as 485 left them; this feature changes when and how they run, not what
  they judge.
