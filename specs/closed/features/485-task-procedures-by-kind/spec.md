# Feature 485: task procedures by kind - each kind of task its own opening check, working checklist and close-out; the first kind, process-decision conversion

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-12

**Status**: Done 2026-12-18 - closed at the GM's asking (489's `request.md`, 2026-12-16: "I think that we should close out the feature entirely as a preference"); its 65 open tasks moved to 490 and 495 (489 T07, `specs/task-map.tsv`). Was: Open

**Successors**: 490, 495

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-12, "Yes, you should please file a new feature. Starting with the process decision conversion kind"

**Input**: `request.md`, whole: the GM's proposal of 2026-12-12 (its first quotation, cited here as "the proposal"), the measurement
below it, "Approval and order (2026-12-12)" and "The GM on the existing task categories (2026-12-12)". This spec points to them and
quotes only a short phrase a requirement rests on. Four specifics are the coordinating session's design under the GM's approval,
not his words, and the session's answer itself is in neither 485's nor 483's request.md. Two of them, the source notes and cheap
checks first, are among his four cuts (477 T410 and T409), which he approved ("all four of your suggestions for cutting time, in
particular, seem good. So I do think that we should probably do those", the proposal). The other two, the quiz on a sample (withdrawn 2026-12-16, FR-005) and the
rule that a kind skips the plan review only where it names the close-out replacing it, rest on his approval of this feature and of
the session's suggestions in general ("your suggestions also seem good", the proposal) alone. The scope - the framework and one
kind, the other kinds later amendments - is the session's dispatch of 2026-12-12, following his order ("Starting with the process
decision conversion kind ... And then we will want to do other types of tasks").

## Why

Every task, whatever its kind, runs the same opening - a plan section with its Approach block, `make decide`, a `spec-fidelity`
plan review, which `PLAN_REVIEWED_BEFORE_TICK` holds the tick and the push to - and the same close: the claims triage and the
lane's gate (reviewer note RN-189, the session's). The GM asks whether that "one-size-fits-all thing" fits a task whose procedure
is already known, such as a process-decision conversion, whose validation "is the specialized process that we've put in place"
(the proposal), and proposes that each category of task define its own check at the beginning, "which by default is the plan
review", its own close-out, and "its own checklist ... with specific instructions for avoiding some of the pitfalls" (the proposal).

The measurement he answered (request.md, 483 T33's trial, 50.5 min of wall clock; the phases overlapped, so each share below is of
the 50.5 and the minutes are not summed): reading sources 15.0 min (30%); make quick, process-refs and builder-checks 8.6 (17%);
idle after a reply had come 7.2 (14%); three plan reviews with decide, claims-triage and hand-in 6.6 (13%); the quiz 6.0 (12%);
process-format 2.6 (5%).

## Scope

In: the framework (a kind of task and its procedure of three parts; the default; how a task carries its kind; the rule for
replacing the plan review); the process-decision conversion kind (US2); and an initial list of kinds with how they relate to the
categories the project already has (US3).

What it touches: the builder brief generator and builder rules (rust/gate/crates/task builder_brief, scripts/container/builder/*.md),
the plan gates a kind would skip or replace (rust/gate/crates/plan: make decide, plan-delta, the tick's and push's plan review;
scripts/gates/plan-gate.sh), the task kinds (477 T343's change_kind and make task-add KIND=), and the process-decision standards
(docs/process/process-format.md, the process-format agent, make decision-quiz).

Out: the research, implementation, tooling and documentation kinds' procedures, each a later amendment (each runs the default until
then); 477 T407-T410, the GM's four cuts, built in parallel in 477 (request.md, "Approval and order"), whose tools the conversion
kind's checklist names once they land; 483's next single-decision trial and its batches of five, which follow this kind's landing
and are 483's; a final list or grouping of kinds (the GM: "even if we don't have to nail down the final list or groupings right
away", "The GM on the existing task categories"); any change to process-format.md's rules, the process-format agent's judging, or
the decision quiz itself.

## User Scenarios & Testing

### User Story 1 - A kind of task and its procedure (Priority: P1)

A kind of task defines its own procedure of three parts: an opening check, a working checklist with the pitfalls each step avoids,
and a close-out. A task of no named kind runs today's procedure.

**Acceptance Scenarios**:

1. Each kind's procedure is written in one place, one file a kind (this spec's choice; where is the plan's), in three parts: the opening check; the
   working checklist, its steps in order, each with the pitfall it avoids beside it; and the close-out, naming what runs and what
   result closes the task.
2. A task of no named kind - every task filed before this feature, and any task filed without one - runs the default, today's
   procedure unchanged: the plan section, its Approach block, `make decide`, the plan review, the tick's and the push's hold
   (`PLAN_REVIEWED_BEFORE_TICK`), and today's close. The default opening check is the plan review (the GM: "which by default is the
   plan review", the proposal).
3. A task carries its kind where it is filed (its task line and its queue entry, this spec's choice; how is the plan's), and its builder's brief
   carries its kind's procedure in place of the default's opening steps.
4. EXCEPTION (the session's design under the GM's approval; ruled legitimate by `spec-fidelity` in round 1): a kind's procedure replaces the
   default's opening - the plan section and its Approach block, `make decide` and the plan review (the GM: "I would be a little
   surprised if the task itself needs our normal planning and plan review and validation", the proposal) - only when it names the
   close-out that replaces the plan review's judgment. A kind naming none keeps the plan review as its opening check, whatever else
   its procedure says. Where a kind replaces it, every gate that asks the plan review today stops asking it for that kind's tasks;
   each gate but the builder-stop hold asks that kind's named close-out instead, recorded as the plan review's verdict is. The gates are found from the verdict store and `plan decided`, by every
   caller of `grep -rln "plan_verdict\|plan-verdict\|plan_review\|plan_reviewed\|plan decided\|plan_decided" rust scripts
   Makefile`; at 6c91b811aa that search names, among others, `make decide` and `plan-delta` (rust/gate/crates/plan), the tick's and
   the push's hold (rust/guard/shared/src/checks/planhold.rs), the landing's first pass (rust/gate/crates/land/src/land/ready.rs)
   and the builder-stop hold (rust/guard/src/guards/builder_stop_hooks.rs), which holds a briefed builder's stop while its task has
   no current CLEAR verdict and already lets one class of task, those past review tier `builder`, skip the plan section, `make
   decide` and the plan review (461 T171). Whether the builder-stop hold asks the kind's close-out instead (a hold at the
   hand-in) or the close-out is held at the tick and the push alone, since the close-out may be run by the session after the builder hands in (as
   483 T33's process-format and quiz were) - is the plan's.
5. A kind's close-out replaces the default's close-out too (the GM: "instead of the validation at the end, we have different
   categories of tasks having their own way of being closed out", the proposal): what runs at a kind's close is what its close-out
   names. The default's close-out names the claims triage. The lane's mechanical checks (`make quick`, the gate) stand for every
   kind, as no subagent's validation (this spec's choice, ruled legitimate in round 1).

### User Story 2 - The process-decision conversion kind (Priority: P1)

A task rewriting one process decision's directory into the format `docs/process/process-format.md` sets - as 483 T33 rewrote
`NO_POLLING` - is of the conversion kind, and runs its procedure.

**Acceptance Scenarios**:

1. **The opening check** checks the task's scope against the kind before the first edit: the task names exactly one decision, and
   the files it declares are that decision's directory and the comment lines citing it (scenario 5), or the check refuses and
   the task runs the default (this spec's choice, the check scenario 5's scope wants). Beyond it, the written standards: the
   builder reads `docs/process/process-format.md` (its checked, judged and capture rules) before its first edit, its brief naming
   the file. No plan section, Approach block, `make decide` or plan review is asked (US1 scenario 4: the close-out below names
   what replaces the plan review).
2. **The working checklist** has three steps, each with its pitfall:
   - Each source is read once, and the builder leaves source notes - which source holds which reason (a feature and task, a commit,
     a ruling) - for the fix rounds to read in place of the sources. Pitfall: reading sources took 15.0 min of the trial (30%), and
     a fix round reread every source its conversion read (477 T410's line: 6 of fix round 1's 14.7 min).
   - The cheap checks run first: the ident and text checks a conversion trips on (`check process-idents`, md-size) run alone, in
     seconds, before `make quick`. Pitfall: `make quick` went red on cheap text checks after about 100 s, twice in the trial's
     conversion and once in its fix round 1 (477 T409's line).
   - Every reason is taken from the source it names, never restated from memory (process-format.md's `reasons_sourced`). Pitfall:
     the pilot's quiz answered confidently wrong from a reason restated from memory (process-format.md, "The capture rules").
   Where 477 T409 or T410 lands a tool doing a step, the step names it.
3. **The close-out**: the `process-format` agent judges the decision's directory under process-format.md's stopping rule
   (`fix_rounds`, `third_run_classed`, `new_ground_fixed`, `old_text_to_arbiter`); then the process claims triage
   (`make claims-triage KIND=process`), kept as the kind's own choice because process-format judges the decision's directory
   against its sources, never whether each
   `PROCESS:` citation in the code still matches the rewritten text, which the triage does. The close-out is what replaces the
   plan review and the default's close-out (US1 scenarios 4 and 5).
4. Withdrawn 2026-12-16 (FR-005, 485 T130): the quiz's sample. No conversion is quizzed at its close-out: "So presumably we
   don't need the quiz going forward" (the GM, 2026-12-16, request.md, "2026-12-16: the close-out's decision quiz (485 T130)").
5. A task whose change reaches past the decision's directory and the comment lines that cite it (a guard's behavior, a check's
   code) is not of the conversion kind: it runs the default, or is split into a conversion and a default task (this spec's
   choice).

### User Story 3 - The kinds named, and how they relate to the categories the project has (Priority: P2)

The GM asks whether the existing task categories map onto these procedures or need grouping differently, and puts working that
out inside this feature (request.md, "The GM on the existing task categories"). An initial list is enough; the final grouping is
not settled here.

**Acceptance Scenarios**:

1. An initial list of kinds is written beside the procedures: process-decision conversion (US2), and research, implementation,
   tooling and documentation, the GM's examples ("one way for an implementation task, one way for a tooling task, one way for a
   documentation task, one way for a research task", the proposal), each named with "runs the default until its amendment".
2. Beside it, an initial reading of how the kinds relate to the two categories a task already carries: 477 T343's change kind
   (structural, mechanism, local, speed, docs, each over tooling or map; a size-of-change axis setting a change's expected
   follow-ups, their limits and the thresholds the post-hoc figures read), and the builder brief's KIND (fix, measurement,
   build-half, closing-half, fixup; how a builder's work is cut and sized). For each existing category, the reading says whether
   the procedure kinds map onto it, cut across it, or would regroup it, with the case behind each answer.
3. The list and the reading go to the GM as a question, his answer filed in request.md. His final grouping is not a condition of
   this feature's close (his "even if we don't have to nail down the final list or groupings right away").

### Edge Cases

- A task filed with a kind that has no procedure yet (research before its amendment) runs the default (US1 scenario 2).
- A conversion whose process-format third run still finds old text goes to the round arbiter as the stopping rule says; the
  arbiter's ruling binds, and no plan review is asked in its place.
- A conversion task's declared scope is wider than one decision (US2 scenario 5): the opening check refuses it and the task runs
  the default (US2 scenario 1). How a diff that grows past the declared scope after the opening is caught is the plan's.
- Every conversion closes on process-format's verdicts and the process claims triage; none is quizzed (FR-005, US2 scenario 3).

## Requirements

- **FR-001**: A kind of task has one written procedure of three parts - opening check, working checklist with each step's
  pitfall, close-out (US1 scenario 1).
- **FR-002**: A task of no named kind, or of a kind with no procedure, runs today's procedure unchanged, its opening check the plan
  review (US1 scenario 2).
- **FR-003**: A task carries its kind on its task line and queue entry, and its brief carries its kind's procedure (US1 scenario 3).
- **FR-004**: A kind replaces the plan section, `make decide` and the plan review only where its procedure names the close-out
  that replaces the plan review; every gate asking the plan review, found by US1 scenario 4's search, stops asking it for that
  kind's tasks, and each but the builder-stop hold asks that close-out instead; whether the builder-stop hold asks the close-out
  (a hold at the hand-in) or the close-out is held at the tick and the push alone is the plan's (US1 scenario 4, ruled legitimate
  in round 1). A kind's close-out replaces the default's
  close-out too, its claims triage included; the lane's mechanical checks stand for every kind (US1 scenario 5).
- **FR-005**: The process-decision conversion kind: opening check, the task's declared scope checked to be one decision's
  directory and its citing comments, and process-format.md read, before the first edit; working checklist, the three steps of US2
  scenario 2; close-out, process-format under its stopping rule and the process claims triage (US2 scenario 3). The close-out
  asks no decision quiz, on any sample (485 T130): "So presumably we don't need the quiz going forward" (the GM, 2026-12-16,
  request.md, "2026-12-16: the close-out's decision quiz (485 T130)"). `make decision-quiz` stays, for a hand run outside the
  close-out (T130's choice, not the GM's).
- **FR-006**: A task reaching past a decision's directory and its citing comments is not of the conversion kind; the opening
  check refuses its declared scope (US2 scenarios 1 and 5).
- **FR-007**: An initial list of kinds and a reading of how they relate to 477 T343's change kinds and the brief's KIND are written
  and put to the GM; the final grouping is not required (US3).

## Success Criteria

- **SC-001** (FR-004, FR-005, FR-006): a conversion task is ticked and pushed with no plan section, `make decide` or plan review asked,
  and its builder's stop not held for one, once its process-format verdicts under the stopping rule and its process claims
  triage are recorded, no quiz summary asked (FR-005); a test task of the same kind with its close-out unrecorded is held at the
  tick and the push; a test conversion task declaring files past one decision is refused at its opening check.
- **SC-002** (FR-002, FR-004): a test task of no kind, and one of a kind whose procedure names no replacing close-out, are held
  for the plan review exactly as today, at the builder's stop, the tick and the push.
- **SC-003** (FR-001, FR-003): the brief of a conversion task carries the conversion procedure's three parts and not the default's opening steps; a
  default task's brief is unchanged.
- **SC-004** (FR-005): 483's next single-decision trial runs under the kind, and its wall clock and phase breakdown are measured
  as 483 T33's were, read beside T33's wall clock and breakdown as request.md's measurement gives them, and reported to the GM; no target is set (the trial is 483's, the measurement this
  feature's).
- **SC-005** (FR-007): the GM has the list and the reading as a question, and his answer, when given, is in request.md.

## Review history

- 2026-12-12, round 1: CHANGES REQUIRED, 3 items (claims triage the kind's choice; builder-stop hold among gates; opening check checks the scope), applied.
- 2026-12-12, round 2: CHANGES REQUIRED, 2 items (unsampled conversion still triaged; builder-stop hold stops asking review), applied.
- 2026-12-12, round 3: FAITHFUL.
- 2026-12-16, round 1: CHANGES REQUIRED, 5 items (US2 scenarios 3-4 drop quiz; edge case: none quizzed; Input notes quiz withdrawn; D5 reason drops quiz; T05 T11 T40 lines match), applied.
- 2026-12-16, round 2: FAITHFUL.
- 2026-12-17, round 1 (the Successors line, 489 D3, 8daf326e76): FAITHFUL.

## Assumptions

- A conversion's declared scope - its task line's decision and its declared files (the decision's directory under
  `docs/process/` and the comment lines citing it) - is readable well enough for the opening check to check it (FR-006); the
  opening check never falls back to the filer's word. A diff that grows past the declared scope after the opening is the plan's
  to catch (Edge Cases).
- The process-format agent and `make decision-quiz` stay as 483 left them; this feature changes when they run, not what they judge.
