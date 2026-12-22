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

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t09-to-t29.md`
- `tasks/02-t30-to-t40.md`
- `tasks/03-t41-to-t52.md`
- `tasks/04-t53-to-t64.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T65 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 9 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] the builder queue and its policy (rust/guard/shared/queue): 114 tests of 100 ms or more, 31 s run one at a time, and 101 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T66 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 8 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] process_checks' other tests, archive and author (rust/gate/crates/archive, rust/gate/crates/author, rust/gate/crates/process_checks): 92 tests of 100 ms or more, 22 s run one at a time, and 66 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv; process_coverage reads the real notes and ledger (13 s) - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T67 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 7 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] the measure crates (rust/gate/crates/measure, rust/gate/crates/measure_lane, rust/gate/crates/measure_session, rust/gate/crates/measure_time): 94 tests of 100 ms or more, 35 s run one at a time, and 187 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T68 [perf] [effort: 4 builder-hours, GUESS] [kind: speed/tooling] [benefit: 6 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] cohort, arbiter, uncited, pages, research, downloads and semantic (rust/gate/crates/arbiter, rust/gate/crates/cohort, rust/gate/crates/downloads, rust/gate/crates/pages, rust/gate/crates/research, rust/gate/crates/semantic, rust/gate/crates/uncited): 124 tests of 100 ms or more, 28 s run one at a time, and 161 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T69 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] owed (rust/gate/crates/owed): 97 tests of 100 ms or more, 40 s run one at a time, and 15 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T70 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] trials, tree and diffrun (rust/gate/crates/diffrun, rust/gate/crates/tree, rust/gate/crates/trials): 110 tests of 100 ms or more, 40 s run one at a time, and 55 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T71 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] bundle and record (rust/gate/crates/bundle, rust/gate/crates/record): 111 tests of 100 ms or more, 33 s run one at a time, and 48 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T72 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] claims (rust/gate/crates/claims): 103 tests of 100 ms or more, 26 s run one at a time, and 79 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T73 [perf] [measurement] [kind: speed/tooling] [benefit: unknown, GUESS] (waits: T09 lands) not before the map-work switch of make tiers is on again: the tests of rust/mode_a and rust/phases timed as 491 T24 timed the rest (docs/records/measurements/2026-12-21/test-census/results.md, its scripts), and every one of 100 ms or more filed as T24's follow-ups are: the Rust checks skip both crates while map-work is off (477 T697), so T24's census of 2026-12-21 holds neither; 491 T02's of 2026-12-17 has mode_a's pool_sweep at 16.5 s and parse::check_fixtures at 11.4 s
      research: rendering
- [x] T74 [bugfix] [kind: mechanism/tooling] three tests read the session's own L7R_BUILDERS (8 since 2026-12-22T03:09Z, tiers builders=8) and fail in every builder's tree that exports it, passing with it unset: dispatch::run::tests::dry::trees_past_the_count_no_tree_free_a_pause_or_a_landed_list_say_nothing and offer::tests::at_a_full_count_a_free_tree_is_offered_only_what_passes_it (rust/gate/crates/lane_dispatch), measure::task_time::cross_tests::the_window_s_table_is_in_two_parts_each_its_own_denominator (rust/gate/crates/measure_time) - each world takes its count from an environment handed in, and git grep the other readers of L7R_BUILDERS and L7R_BUILDER_POOL whose tests do not Withdrawn 2026-12-22: the same fault as 501 T74, filed twice on 2026-12-22 (498 T06's report); 501 T74 mends it in the test runner, for every test at once, the measure_time one among them
      research: rendering
- [ ] T75 [kind: local/tooling] A repair's brief block passes the prefix guard's 2,000 characters for the longest REPAIR lines: rust/gate/crates/task_brief/src/builder_brief/tests/cap.rs measures the three cases builder_done's repair tests did, all under it; a two-change integrate repair whose carry stands in conflict, its rest still to apply and its log at the lane's real path runs 2,068 characters on the fixtures' names, 2,096 on 462 T600 r686's, and a two-change arbiter repair 2,036 on the longest, all at review-tier develop-to-main (491 T35, 2026-12-21) - shorten the REPAIR line or drop a standing line for a repair, and measure at real lengths
      research: rendering
- [ ] T80 [kind: local/tooling] Three tests fail under make builder-checks where the session exports L7R_BUILDERS=8 and L7R_BUILDERS_LIGHT=4, and pass with both unset: trees_past_the_count_no_tree_free_a_pause_or_a_landed_list_say_nothing (rust/gate/crates/lane_dispatch/src/dispatch/run/tests/dry.rs), at_a_full_count_a_free_tree_is_offered_only_what_passes_it (lane_dispatch/src/offer/tests.rs) and the_window_s_table_is_in_two_parts_each_its_own_denominator (rust/gate/crates/measure_time/src/measure/task_time/cross_tests.rs). Seen 2026-12-21/22 in runs of features 491, 500 and 501. Which variable each test reads, and why the same tests passed in a make rust-test ONLY= run with L7R_BUILDERS=8, are not settled; gathered.rs:88 reads L7R_BUILDERS by std::env::var. The tests are to set their own count
      research: rendering
- [ ] T82 [kind: docs/tooling] the per-module record FR-006, FR-002 and SC-003 ask, taken once for the census follow-ups T27 to T72 after they land, as T10 takes it for lane runner::run: the check tier's test-side minutes and its split by the steps its Phase lines carry, before and after with each run's load, and the branch figure of each module's decision code (plan D5, RUSTC_BOOTSTRAP=1 cargo llvm-cov --branch), builder_queue, pool_hold and tree_tests of rust/gate/crates/task_brief first (491 T36's plan review, 2026-12-22): a builder's first tier runs no coverage (489 T69) and a tier's minutes exist only after the landing
      research: rendering
