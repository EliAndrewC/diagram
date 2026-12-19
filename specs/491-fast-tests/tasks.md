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
- [ ] T11 [kind: structural/tooling] lane runner::run tests::snapshot::red's 40 tests left real-git after T03 (specs/491-fast-tests/plan/map-runner-run.tsv's 'left' rows; 2 more kept end to end, 10 removed for 18.9 s of the group's 129.9 s in T02's census): 11 reach an actor arm of runner/run/snapshot/red.rs's bisection, recheck, spec_taken, gm_later or candidate::reform that no description reaches (make builder-checks' lane cover red at 61 lines without them, 2026-12-17), so D4's KEPT_E2E 5 needs those arms reached by fewer cases or their reading moved to the reader; 29 decide outside the red step's decider - the step's forming (quiet, main_in_flight), the run's hold-out and push count, eject_twice's arms, base_red, gate's disk floor and the batch end's fix-up carry (end/carry) - each to a decider of its own (T05's rest of snapshot, or here) before rewritten Also (491 T05, 2026-12-19): plan/map-runner-run.tsv has 42 kept or left rows for the group where the code at c2ac489725 has 46 tests; give a row each to a_base_s_gate_the_disk_floor_refused_drops_the_free_tree_past_the_count_and_gates_again, a_placed_red_mended_on_staging_since_its_re_check_is_not_ejected, a_red_mended_on_staging_during_its_bisection_is_not_ejected_and_the_green_prefix_lands and a_red_staging_s_moved_tip_still_has_is_ejected.
      research: rendering
- [ ] T13 [kind: structural/tooling] lane runner::run tests::snapshot::review's 11 tests left real-git after T04 (specs/491-fast-tests/plan/map-runner-run.tsv's 'left' rows; 1 more kept end to end, 28 removed): 3 reach an actor arm of rust/gate/crates/lane_batch/src/run/snapshot/review.rs or spent.rs that no description reaches (a refused gated attempt, one with no exit code, the spent end's kept carry), 2 are the stream's reading of main beside a gate (stream::overtaken; T07), 5 decide in the run itself (what main already holds, the resume on the frozen snapshot, the hold-out's dropped fix-up, review_only at the forming; T05) and 1 in fixup::refused (T06) - each to its decider before rewritten, so D4's KEPT_E2E 5 holds
      research: rendering
- [ ] T14 [kind: structural/tooling] lane runner::run tests::snapshot's 12 tests left real-git after T05 (specs/491-fast-tests/plan/map-runner-run.tsv's T05 'left' rows: 8 in tests/snapshot.rs, 3 in held_out.rs, 1 in asked.rs; 11.7 s serial in T02's census): each decides in rust/gate/crates/lane_batch/src/run/snapshot.rs's run loop (the order of an attempt's outcomes, what main already holds) or over the candidate out::hold_out or asked::eject rebuilds - a decider for the loop, then each rewritten on descriptions or folded into a kept test
      research: rendering
- [ ] T15 [kind: structural/tooling] lane runner::run's 5 tests left real-git after T08 beside end_to_end.rs's 2, which T09 reads (specs/491-fast-tests/plan/map-runner-run.tsv's T08 'left' rows): in rust/gate/crates/lane_batch/src/run/ tests.rs's a_check_s_phase_line_in_the_lane_s_tree_is_filed_where_the_attribution_reads_it and a_reset_with_nothing_to_carry_leaves_the_lane_tree_s_launcher_built_so_the_next_start_builds_nothing, tests/outrun.rs's a_runner_whose_tree_s_tool_moved_resumes_no_batch_and_leaves_it_open and tests/switch.rs's two - each rewritten on descriptions once its actor call is given to it, or folded into a kept test
      research: rendering
