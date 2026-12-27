## Two declarations, not one (2026-12-07, 479 request.md amendment 1; 479 FR-018, FR-019, 479 D16)

- **Weighed**: a checklist owed by every decision; one declaration of how a decision is enforced; or two, its enforcement and its
  self-assessment.
- **Rejected**: a checklist for every decision: a tool, a checklist step or a reviewer may each carry one, whichever fits.
- **Rejected**: the enforcement alone: the GM held that how a decision is itself evaluated is a separate thing.
- **Taken**: `declared_apart`, each declaration required, either then allowed to be `none` with its why. That `none` was the session's
  choice. Answers RN-098 with `declared_apart`.
- **Reopens**: a decision that needs a kind outside the three.

## A checklist filled in by two hands (2026-12-07, 479 request.md amendment 2; 479 D18, 479 D19, 479 D20)

- **Weighed**: a reviewer given a checklist as its brief, or as the form it answers on; one agent that measures and judges, or two;
  and whether the reviewer sees the answers of whoever evaluates the decision.
- **Rejected**: the checklist as a brief: its items could be considered with nothing decided.
- **Rejected**: one agent for both: the GM thought two could avoid both a rubber stamp and a reviewer that always finds fault.
- **Rejected**: the standing `measure-reader` as the measurer: it reads whatever its prompt names, where this one is given recorded
  commands and no expected answer.
- **Taken**: `checklist_is_answer_form`, `measurer_apart_from_assessor` and `author_first_assessor_blind`. The last was the session's
  proposal, approved by the GM with the rest. Answers RN-037 with `measurer_apart_from_assessor`. Answers RN-099 with `checklist_is_answer_form`.
  Answers RN-099 with `author_first_assessor_blind`. Answers RN-100 with `measurer_apart_from_assessor`.
  Answers RN-184 with `measurer_apart_from_assessor`.
- **Reopens**: over the last 10 runs, an assessor that returns more than half its items `NEEDS-MEASUREMENT`, or that differs from
  the author on none (GUESSES, `docs/process/audits/process-self-assessment-agents.md`, which says the first 10; the last 10 is
  set here, so that the trigger can fire more than once).

## The first copy held by git's history (2026-12-07, 479 T27, 479 T28)

- **Weighed**: the first copy compared with the record in the run's directory, or the run's history in git read as well; and the record
  committed by hand or by the tool.
- **Rejected**: the comparison alone: the author could rewrite the copy and the record together, and the close still passed.
- **Rejected**: the record committed by hand: both could be changed before its first commit, and the history would look honest.
- **Taken**: the refusal of `author_first_assessor_blind` as it stands.
- **Reopens**: a run closed on a first copy changed after the assessor's bundle. Set here, no source giving a trigger.

## The seeded flaw built before its use (2026-12-07, 479 request.md amendment 3; 479 D25, 479 T14, 479 T36)

- **Weighed**: the test left as an open task, or built now; where the flaw goes; how a seeded run is told from a real one; and whether
  `make reviewer-calibration` reads the outcome.
- **Rejected**: leaving it open, the GM's first word: he then asked for it to be built.
- **Rejected**: a run named `<date>-seeded`: the name stood in the run's path and the assessor's bundle, so the test was not blind.
- **Rejected**: the key alone to tell it: in another copy of the repository the run read as a real one, and its close would have
  written findings about the decision from a planted figure.
- **Rejected**: the outcome read into the calibration figures: a use of the test the GM had not asked for.
- **Taken**: `assessor_tested_by_seeded_flaw`, run by hand. Answers RN-040 with `assessor_tested_by_seeded_flaw`.
  Answers RN-100 with `assessor_tested_by_seeded_flaw`. Answers RN-184 with `assessor_tested_by_seeded_flaw`.
- **Reopens**: the first real run by the checklist, which gives the test something to copy. Set here, no source giving a trigger.

## No self-assessment of none in the new layout (2026-12-09, 483 FR-018)

- **Weighed**: `none` still allowed with its why, or a measure and one kept run asked of every decision in the new layout.
- **Rejected**: `none`: 55 of 105 decisions had taken it, mostly those carried over with no figure.
- **Taken**: the new layout's part of `declared_apart`; the old layout's rule was left as it was, refusing
  its `none` being left to the rollout (`specs/483-process-ident-format/spec.md`, the amendment of 2026-12-09).
- **Reopens**: a decision that nothing can measure. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T74)

- **Weighed**: which decision owns these rules, kept until now in the format's document and the code: `DECISION_FILES_HELD_TO_FORMAT`,
  `REVIEWER_CALIBRATION`, `DECISION_TESTED_BY_BLIND_QUIZ`, or an ident of its own.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it says how the files are written and who reads them, not whether the decision works.
- **Rejected**: `REVIEWER_CALIBRATION` for the seeded flaw: it reads every reviewer by one measure from the records reviews leave, and a
  change to a run's bundles would change the seeded test and not that measure.
- **Rejected**: `DECISION_TESTED_BY_BLIND_QUIZ`: it asks whether a decision's files can be misunderstood, by readers of the files alone.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-06-43Z/` - all 194 decisions declare a tool as their self-assessment. None has a checklist: the two there were
    went on 2026-12-16, when their decisions took the new layout. No run by the checklist and no seeded run was ever committed, and
    neither agent is among 20,834 launches since 2026-12-12. So four of the five rules have been used on test fixtures alone.
- **Reopens**: a decision that declares a checklist, the first case for those four rules.

## The run by checklist: for every decision, for some, or for none (2026-12-25, S1646)

- **Weighed**: after the first real run, on `NO_POLLING`, making one for each live decision, for those a cheap count points to, or
  for no other.
- **Rejected**: every decision: at this run's cost, 237 of them come to about 90 hours one after another; how many keep
  a log that would give an item its figure was not counted.
- **Rejected**: none: the run found the decision's own reopening case met and nobody told, and the two hands disagreed on it: the
  author's count gave 8% and called it met, the measurer's gave 236%.
- **Taken**: those a count finds past their trigger, one run each; the count comes first because it is what found the worst fault here,
  and needs no agent.
- **Measurements**: the cost of that run.
  - `measurements/results/2026-12-25T21-33-05Z/` - 23 minutes from the written checklist to the close, 16 of them the two agents'; 40,113
    output tokens and 1.63 million read from the cache between them, the author's own not counted. Seven items, two on which the
    author and the assessor differed, nine more proposed. 233 of the 237 live decisions have event triggers alone, which are
    never listed as due; 36 of those name an escape.
- **Reopens**: a second run that finds nothing the count had not.

## Which decisions the count points to (2026-12-25, S1719)

- **Weighed**: a run by checklist for each decision the count finds past its trigger, or for those alone whose line is a share.
- **Rejected**: each one past: for four of the eight one case passes the line, and 23, 6 and 1 escapes and 1 false refusal in seven days
  say more of the line than of the decision.
- **Taken**: a run for the three whose escapes are many, `COORDINATOR_ONLY_ORCHESTRATES`, `BUILDER_TREES_FROM_POOL` and
  `BUILDER_BRIEF_FROM_TOOLING`; for the four, and `BUILDER_BRIEF_FROM_TOOLING` with them, a line that is a share. `NO_POLLING` has had its run.
- **Measurements**: every live decision whose only triggers are events and name an escape.
  - `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/` - 36 decisions read; 8 past their line now, 7 more past it at some time
    in the seven days, 18 within it all week, 3 with no line an escape count can pass. An escape is taken as a task of its own, so each share is a
    bound from above.
- **Reopens**: a run of the three that finds nothing the count had not.
