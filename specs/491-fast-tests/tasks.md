# Tasks - feature 491, fast tests: the slowest modules first, decided from a description of the repository

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-16 round 3, 09eb550aeb); `plan.md` (CLEAR, 63182d7f48), its decisions D1 to D12 and its parts `plan/m1-runner-run.md` to `plan/m4-snapshot.md`.

**What is filed now** (plan D12, D10, D11): the feature form that ranks this feature's tasks (D12, filed first), the first
census with the tier's baseline split (D2, D3), and lane `runner::run`'s tasks, the module the record puts first (D6), each
split along its part's group order, slowest group first (D2). Land `hand_in`, land `file_staged`, lane `snapshot` and the
suites get their tasks when a census picks them ("a module's tasks are filed when the census picks it", D12; a suite's plan
section first, D10). No compile-lever task yet: 477 T655 has not reported, and a lever is filed with FR-009's amendment once
its saving is measured (D11).

**The order**: T01 first (D12, "the form's task is filed first"); T02 after T01; T03 after T02 (the census picks the module);
T04 to T08 one after another, in the part's group order (snapshot's review, the rest of snapshot, fixup, stream, then
halving, flaky and the rest), each extending the one decider; T09 after T08; T10 after T09, its after-window `WINDOW_D` days
past the landing. Each line carries its wait as its `(waits: ...)` clause after its `[kind: ...]` tag.

**Each task's queue line** (`make queue-add F=491 T=<id> ...`, written by the session): T01 `KIND=fix CRATE="rust/guard/shared"`;
T02 `KIND=measurement MEASURES=1 WAITS="T01"`; T03 `KIND=fix CRATE="rust/gate/crates/lane" WAITS="T02"`; T04 to T08 each `KIND=fix
CRATE="rust/gate/crates/lane" WAITS="T<n-1>"`; T09 `KIND=fix CRATE="rust/gate/crates/lane" WAITS="T08"`; T10
`KIND=measurement MEASURES=1 WAITS="T09"`.

**Benefit and effort** (plan D12): each `[benefit: <n> min/day, ...]` is the group's serial seconds in 477 T624's record
(`docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`) times 15.25 tier runs a day that held the lane crate
(122 runs 2026-12-09..16, 477 T642's line), provisional until T02's census; each `[effort: <n> builder-hours, GUESS]` is the
drafter's guess, written ahead of 477 T659 (open), which will read it.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file
(`rust/guard/shared/src/**` but its tests, `scripts/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T09 [perf] [effort: 5 builder-hours, GUESS] [kind: local/tooling] (waits: T13-T16 land) after T11 lands, [benefit: unknown, GUESS] lane runner::run closed (plan D4, D5, SC-001, SC-002): (1) its kept real-git tests settled, at most KEPT_E2E (5), in runner::run::tests::e2e:: each with its reason, the part's candidates and tests/end_to_end.rs's two read first; (2) its map completed in plan/m1-runner-run.md 'Its map' (past the md-size bar plan/map-runner-run.tsv), every removed test against the test now checking its decision; (3) cargo llvm-cov --branch over the lane crate with RUSTC_BOOTSTRAP=1, the decider's branch figure, and the unit tests run once with git and make absent from PATH, both in the module's record
      research: rendering
- [ ] T10 [perf] [measurement] [effort: 2 builder-hours, GUESS] [kind: local/tooling] (waits: T09 lands) [benefit: unknown, GUESS] lane runner::run's after (plan D3, US2): the census's serial seconds again, the tier's test-side minutes over WINDOW_D days after the landing beside before, over every run and over the runs holding the lane crate, and the tier's step split with its load, in the module's record directory beside its before; a compile lever landed inside its windows named (D11); reported for the GM's next check-in (US3 scenario 1); the next census picks the next module (D2)
      research: rendering
- [ ] T13 [kind: structural/tooling] lane runner::run tests::snapshot::review's 11 tests left real-git after T04 (specs/491-fast-tests/plan/map-runner-run.tsv's 'left' rows; 1 more kept end to end, 28 removed): 3 reach an actor arm of rust/gate/crates/lane_batch/src/run/snapshot/review.rs or spent.rs that no description reaches (a refused gated attempt, one with no exit code, the spent end's kept carry), 2 are the stream's reading of main beside a gate (stream::overtaken; T07), 5 decide in the run itself (what main already holds, the resume on the frozen snapshot, the hold-out's dropped fix-up, review_only at the forming; T05) and 1 in fixup::refused (T06) - each to its decider before rewritten, so D4's KEPT_E2E 5 holds
      research: rendering
- [ ] T14 [kind: structural/tooling] lane runner::run tests::snapshot's 12 tests left real-git after T05 (specs/491-fast-tests/plan/map-runner-run.tsv's T05 'left' rows: 8 in tests/snapshot.rs, 3 in held_out.rs, 1 in asked.rs; 11.7 s serial in T02's census): each decides in rust/gate/crates/lane_batch/src/run/snapshot.rs's run loop (the order of an attempt's outcomes, what main already holds) or over the candidate out::hold_out or asked::eject rebuilds - a decider for the loop, then each rewritten on descriptions or folded into a kept test
      research: rendering
- [ ] T18 [kind: structural/tooling] the lane_batch crate's snapshot red and its spent step, their 25 unit tests that need git (491 T16's left, found 2026-12-20: the test binary run with no git or make on PATH, --skip run::tests:: --skip e2e::): rust/gate/crates/lane_batch/src/run/snapshot/ red/tests.rs 20, red/tests/whole.rs 2, red/bisect 2 (bisect::tests 1, bisect::chains::tests 1), spent/tests.rs 1 - the candidate's reverts, hold-outs, picks and merges of main; each decision split from its git reading and acting, onto values already read, the git kept in at most KEPT_E2E kept tests; lands before T09
      research: rendering
- [ ] T19 [kind: structural/tooling] the lane_batch crate's snapshot re-check and three run steps, their 9 unit tests that need git (491 T16's left, found 2026-12-20: the test binary run with no git or make on PATH, --skip run::tests:: --skip e2e::): rust/gate/crates/lane_batch/src/run/ snapshot/recheck/tests.rs 6 (a checkout of staging's tip and a cover re-check run by make), fixup/head/tests.rs 1 (fixes_that_changed_nothing_are_no_commit), flaky/tests.rs 1 (the tree's own make run again), form/tests.rs 1 (a hand-in waiting on an ejection) - each decision split from its git or make call, onto values already read; lands before T09
      research: rendering
- [ ] T20 [kind: structural/tooling] the lane_batch crate's 2 unit tests that need git added since 491 T16's census (found 2026-12-20 by T17's census: the test binary run with no git or make on PATH, --skip run::tests:: --skip e2e::): rust/gate/crates/lane_batch/src/run/repeat/tests.rs a_refusal_writes_its_line_and_content_is_none_outside_a_repository (git log of the batch's tree) and run/snapshot/out/tests.rs git_reads_a_pick_as_its_commit (a scratch repository's pick), both added by fix-up r675 (c81ae3f61f) - each decision onto values already read, or the test moved to its module's e2e with its reason; lands before T09
      research: rendering
- [ ] T21 [kind: local/tooling] D5's branch figure for the lane_batch crate's new deciders (491 T17's plan review r2 condition, 2026-12-20: T09's item (3) runs cargo llvm-cov --branch over the lane crate alone): cargo llvm-cov --branch with RUSTC_BOOTSTRAP=1 over rust/gate/crates/lane_batch, the branch figures of fixup_carry/onto.rs next and conflicts.rs next (and T16, T18-T20's deciders once landed) written in the module's record, every arm missed given a test on outcomes; lands with T09
      research: rendering
