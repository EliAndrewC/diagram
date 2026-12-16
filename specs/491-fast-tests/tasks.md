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

- [ ] T01 [perf] [effort: 4 builder-hours, GUESS] [kind: mechanism/tooling] [benefit: unknown, GUESS] the scheduling policy's feature form '<key> first' (plan D12): a feature with 'first' ranks every one of its tasks after the showstoppers (owed lane repairs, [detection], [blocking]) and class measurement and ahead of class perf, class bugfix and every other feature's form, its own tasks in class perf's order - rust/guard/shared/src/builder_queue/policy.rs (HELD); tested on a task of this feature whose benefit is under PERF_OVER_BUGFIX_MIN ranking above another feature's larger-benefit [perf] task and its [bugfix] task, and below a [blocking] task and a measurement task; docs/settings/builder-policy.txt gains the line D12 gives verbatim (491 first note=the GM 2026-12-16: ...); BUILDER_SCHEDULING_POLICY's card, why and history updated in the same change (RN-204); red-first
      research: rendering
- [ ] T02 [perf] [measurement] [effort: 3 builder-hours, GUESS] [kind: local/tooling] (waits: T01 lands) [benefit: unknown, GUESS] the first census and the tier's baseline split (plan D2, D3): the record's method (run-binaries.sh, tests-tsv.sh, suite-cases.sh) over every Rust test binary and every tests/hooks/test-*.sh suite, the host's load beside it, taken, not read from the record; the tier's test-side minutes over WINDOW_D days and its step split, test-side beside build-side, each with its load; all under docs/records/measurements/<date>/491-<module>/ for the module it picks (expected lane runner::run, plan D6), the event-log scripts beside them; the slowest not yet refactored named, and the plan's provisional order (D2) confirmed or the session told it moved; reported for the GM's next check-in (US3)
      research: rendering
- [ ] T03 [perf] [effort: 8 builder-hours, GUESS] [kind: structural/tooling] (waits: T02 lands) [benefit: 34.5 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's seam (plan D1, D6; plan/m1-runner-run.md 'The seam'): (1) its description, Action and Outcome types, the reader and the actor loop ending at Action::End, the actor holding no if over the repository's state; (2) the decider fn next(&Desc, &[Outcome]) -> Action for the snapshot batch's red step (runner/run/snapshot/red*, attribute's inputs read by the reader); (3) tests::snapshot::red (59 tests, 135.8 s serial in the record) rewritten as unit tests on in-memory descriptions, each removed test's row in the module's map (D4), behavior unchanged; make rust-test CRATE=rust/gate/crates/lane green; red-first where a test is new
      research: rendering
- [ ] T04 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T03 lands) [benefit: 17.6 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the snapshot batch's review, recheck and spent steps (plan D1, D6), and tests::snapshot::review (38 tests, 69.4 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T05 [perf] [effort: 7 builder-hours, GUESS] [kind: structural/tooling] (waits: T04 lands) [benefit: 17.2 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the rest of the snapshot batch (alone, held out, unowned, spec taken, develop, stale, stalled, filings, asked) (plan D1, D6), and the rest of tests::snapshot (about 66 tests, 67.6 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T06 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T05 lands) [benefit: 14.4 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the one-pass red's fix-up (plan D1, D6), and tests::fixup (38 tests, 56.5 s serial in the record) rewritten on descriptions, each removed test mapped (D4) - its 25.2 s a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end mapped as any other, whether 477 T642 is then moot T642's to say
      research: rendering
- [ ] T07 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T06 lands) [benefit: 13.1 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the stream's readings (plan D1, D6; plan/m1-runner-run.md 'The order inside it'): the paced stand-in gate's readings become outcomes stamped by a clock the description holds, no real time; tests::stream (35 tests, 51.7 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T08 [perf] [effort: 7 builder-hours, GUESS] [kind: structural/tooling] (waits: T07 lands) [benefit: 23.5 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over halving, the flaky rerun and the remaining steps (forming, carrying, a push, a hold, ejection) (plan D1, D6), and tests::halving (6, 14.7 s), tests::flaky (11, 10.3 s) and the rest of runner::run's tests (about 67.5 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T09 [perf] [effort: 5 builder-hours, GUESS] [kind: local/tooling] (waits: T08 lands) [benefit: unknown, GUESS] lane runner::run closed (plan D4, D5, SC-001, SC-002): (1) its kept real-git tests settled, at most KEPT_E2E (5), in runner::run::tests::e2e:: each with its reason, the part's candidates and tests/end_to_end.rs's two read first; (2) its map completed in plan/m1-runner-run.md 'Its map' (past the md-size bar plan/map-runner-run.tsv), every removed test against the test now checking its decision; (3) cargo llvm-cov --branch over the lane crate with RUSTC_BOOTSTRAP=1, the decider's branch figure, and the unit tests run once with git and make absent from PATH, both in the module's record
      research: rendering
- [ ] T10 [perf] [measurement] [effort: 2 builder-hours, GUESS] [kind: local/tooling] (waits: T09 lands) [benefit: unknown, GUESS] lane runner::run's after (plan D3, US2): the census's serial seconds again, the tier's test-side minutes over WINDOW_D days after the landing beside before, over every run and over the runs holding the lane crate, and the tier's step split with its load, in the module's record directory beside its before; a compile lever landed inside its windows named (D11); reported for the GM's next check-in (US3 scenario 1); the next census picks the next module (D2)
      research: rendering
