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

- [ ] T04 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T03 lands) [benefit: 17.6 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the snapshot batch's review, recheck and spent steps (plan D1, D6), and tests::snapshot::review (38 tests, 69.4 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T05 [perf] [effort: 7 builder-hours, GUESS] [kind: structural/tooling] (waits: T07 lands) [benefit: 17.2 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the rest of the snapshot batch (alone, held out, unowned, spec taken, develop, stale, stalled, filings, asked) (plan D1, D6), and the rest of tests::snapshot (about 66 tests, 67.6 s serial in the record) rewritten on descriptions, each removed test mapped (D4) - REORDERED after T07 by the session (2026-12-17, 491 T02's census: by D2's slowest-group-first rule T05 52.2 s against T06 64.8 s and T07 62.0 s; refresh this benefit from the census record)
      research: rendering
- [ ] T06 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T04 lands) [benefit: 14.4 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the one-pass red's fix-up (plan D1, D6), and tests::fixup (38 tests, 56.5 s serial in the record) rewritten on descriptions, each removed test mapped (D4) - its 25.2 s a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end mapped as any other, whether 477 T642 is then moot T642's to say
      research: rendering
- [ ] T07 [perf] [effort: 6 builder-hours, GUESS] [kind: structural/tooling] (waits: T06 lands) [benefit: 13.1 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over the stream's readings (plan D1, D6; plan/m1-runner-run.md 'The order inside it'): the paced stand-in gate's readings become outcomes stamped by a clock the description holds, no real time; tests::stream (35 tests, 51.7 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T08 [perf] [effort: 7 builder-hours, GUESS] [kind: structural/tooling] (waits: T05 lands) [benefit: 23.5 min/day, 477 T624 record serial s x 15.25 tier runs/day, provisional until T02] lane runner::run's decider over halving, the flaky rerun and the remaining steps (forming, carrying, a push, a hold, ejection) (plan D1, D6), and tests::halving (6, 14.7 s), tests::flaky (11, 10.3 s) and the rest of runner::run's tests (about 67.5 s serial in the record) rewritten on descriptions, each removed test mapped (D4)
      research: rendering
- [ ] T09 [perf] [effort: 5 builder-hours, GUESS] [kind: local/tooling] (waits: T08 lands) [benefit: unknown, GUESS] lane runner::run closed (plan D4, D5, SC-001, SC-002): (1) its kept real-git tests settled, at most KEPT_E2E (5), in runner::run::tests::e2e:: each with its reason, the part's candidates and tests/end_to_end.rs's two read first; (2) its map completed in plan/m1-runner-run.md 'Its map' (past the md-size bar plan/map-runner-run.tsv), every removed test against the test now checking its decision; (3) cargo llvm-cov --branch over the lane crate with RUSTC_BOOTSTRAP=1, the decider's branch figure, and the unit tests run once with git and make absent from PATH, both in the module's record
      research: rendering
- [ ] T10 [perf] [measurement] [effort: 2 builder-hours, GUESS] [kind: local/tooling] (waits: T09 lands) [benefit: unknown, GUESS] lane runner::run's after (plan D3, US2): the census's serial seconds again, the tier's test-side minutes over WINDOW_D days after the landing beside before, over every run and over the runs holding the lane crate, and the tier's step split with its load, in the module's record directory beside its before; a compile lever landed inside its windows named (D11); reported for the GM's next check-in (US3 scenario 1); the next census picks the next module (D2)
      research: rendering
- [ ] T11 [kind: structural/tooling] lane runner::run tests::snapshot::red's 40 tests left real-git after T03 (specs/491-fast-tests/plan/map-runner-run.tsv's 'left' rows; 2 more kept end to end, 10 removed for 18.9 s of the group's 129.9 s in T02's census): 11 reach an actor arm of runner/run/snapshot/red.rs's bisection, recheck, spec_taken, gm_later or candidate::reform that no description reaches (make builder-checks' lane cover red at 61 lines without them, 2026-12-17), so D4's KEPT_E2E 5 needs those arms reached by fewer cases or their reading moved to the reader; 29 decide outside the red step's decider - the step's forming (quiet, main_in_flight), the run's hold-out and push count, eject_twice's arms, base_red, gate's disk floor and the batch end's fix-up carry (end/carry) - each to a decider of its own (T05's rest of snapshot, or here) before rewritten
      research: rendering
- [ ] T12 [kind: structural/tooling] lane attribute.rs's one file call (canon, std::fs::canonicalize of each event's clone path in ours) moved to the reader (plan D1, plan/m1-runner-run.md's Decider item: attribute itself makes 1 file call, observed 2026-12-16), every attribute::reds and static_reds caller handing in the canonical paths; left by T03, which split the red step only
      research: rendering
