## A flow test that every lane change extends (2026-12-13, 486 T01, 486 T02, 486 D1)

- **Weighed**: builders going on with the tests of the crates they change, or a test of the steps together as well. The GM's words are
  in `specs/486-one-writer-one-home/request.md`.
- **Rejected**: unit tests alone: of 112 tooling tasks filed since 2026-12-12, 34 were for a missing test and 31 for a seam between
  steps.
- **Weighed**: a case that is red on the code as it stands landing under `#[ignore]`, or as an assertion of today's defect, which the fix
  inverts.
- **Rejected**: the assertion, kept only for where a check refuses an ignored case (486 D1). None did: `make builder-checks` passed over two
  (486 T01's plan section).
- **Taken**: `steps_run_for_real` and `red_case_names_its_fix`, the first cases being the failures of that night: the hand-in, the
  promotion, the landing, `main` merged back and the ejection.
- **Reopens**: a fault that a flow case passes because a stand-in answered otherwise than the real step.

## Asked by a line, not by a check (2026-12-15, 486 D1, 486 T17)

- **Weighed**: a line in the builders' rules, or a check on what a commit changes.
- **Rejected**: the check: the line was the simpler route.
- **Taken**: `lane_change_extends_flow`.
- **Reopens**: a fault between two steps on `develop`, brought in by a change to a step that added no case. Set here, no source giving a
  trigger.

## An ident of its own (2026-12-25, 528 T26)

- **Weighed**: which decision owns the flow test: `COVERAGE_FLOOR_FULL`, `GATE_RUNS_WHOLE_SUITE`, `NO_KNOWN_REGRESSION_LANDS`,
  `BUILDER_BRIEF_FROM_TOOLING`, or an ident of its own. The survey's `TESTS_WRITTEN_WITH_CODE` and `TESTS_DECIDE_ON_VALUES`, which have no
  files yet, were weighed on their findings.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it asks that each line be run by its own crate's tests, which a fault between two crates passes.
- **Rejected**: `GATE_RUNS_WHOLE_SUITE`: it says which tests are run before a landing, not which are written.
- **Rejected**: `NO_KNOWN_REGRESSION_LANDS`: it holds work that broke something known, where this finds what nobody knew was broken.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: it says how a builder is dispatched, not what the work owes.
- **Rejected**: `TESTS_WRITTEN_WITH_CODE`: it says when a test is written and first run, for all code.
- **Rejected**: `TESTS_DECIDE_ON_VALUES`: it takes git and programs out of unit tests, and would stand unchanged without this test.
- **Taken**: this ident; no behavior changed.
- **Reopens**: another decision that comes to own tests of several steps together. Set here, no source giving a trigger.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-33-05Z/` - commits of a task that changed the code of the lane's steps, and those that changed the
    flow test too: 9 of 31 before the line was written, 136 of 320 after it, to 2026-12-25.

## What may be stood in for (from 2026-12-13, 486 T01; written down 2026-12-25, standalone S49)

- **Weighed**: the gate's long runs as the only stand-ins, as 486 D1 has it, or the gate's tools, the push to `main` and the programs a
  runner starts too. No source weighs the two; the wider set came with the cases that use it.
- **Taken**: the wider set, as `steps_run_for_real` has it. 486 T01 stood in for the gate's tools and 486 T02 for the push script, each
  counting them among D1's long runs. 477 T693 stood in for a builder's program, and later cases for the
  others a runner starts, a brief's among them (511 T23). No reason is recorded.
- **Reopens**: the first entry's trigger, a fault that a stand-in hid.

## Told by the builder's checks, to whom it concerns (2026-12-28, S2533)

- **Weighed**: a further attempt after 486 D1 and T17, not enough because nothing enforced the rule: 136 of 320 commits that changed the steps had a case.
  **The cause**: a line that every builder reads before its work, most of them on nothing of the lane.
- **Taken**: `make builder-checks` tells it where a step changed and no case did, by `lane_change_extends_flow`, reworded.
- **Rejected**: a refusal. A rename or a crate split owes no case, and only its builder can say so.
- **Reopens**: under 1 in 3 of such commits with a case.
