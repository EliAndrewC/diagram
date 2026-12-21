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
- [ ] T23 [kind: structural/tooling] the lane_batch crate's snapshot red, its 5 older bare-lane unit tests that still start a failing git (491 T18's plan review, observed 2026-12-21, method: /tmp/491-t18-spy.sh, git and make stand-ins logging each call): rust/gate/crates/lane_batch/src/run/snapshot/red/bisect/tests.rs 3 (a_candidate_git_cannot_list..., a_commit_the_tier_cannot_eject..., a_gate_the_disk_floor_refused...: the bisection's act and judged_as over a directory with no repository) and red/tests/ejection.rs 2 (a_change_fixed_on_top..., a_change_pinned_red_before...: eject_twice's spec and tripwire readings) - they pass with git off PATH (SC-001) but each starts git (FR-001), about 3 ms a failing call; each reading handed in as a value; lands before T09
      research: rendering
- [ ] T24 [kind: speed/tooling] the crates whose test runs take minutes (a measure-reader over the Phase events 12-18 to 12-21, step=test alone, compile apart): measure_time 450 s (rust-test, b3), checks 256 s (the correctness tier; its 573 tests 'finished in 117.29s' in check-3476's log, with tests past the 30 s alive bound - documents::item_labels, md_links, regex_scans, research_pointers each read the whole repository), land 185 s, lane 183 s - time each test (cargo test -- -Z unstable-options --report-time or the alive log), and move EVERY test that is not a unit test out of the unit tests, in all four crates and any other crate's test that does the same, not only the slowest (the GM, 2026-12-21: 'I wouldn't limit it to the slowest 20 because if the 21st slowest test was scanning the entire repo we want to optimize that too!'); the bar (the GM, 2026-12-21: 'any test over 100ms probably needs to be rewritten and TBH any test above 10ms probably does too ... Why would a Rust unit test need to be more than 1ms in most cases, without extremely special circumstances?'): every unit test over 100 ms is rewritten, every one over 10 ms too unless it stands on a named exceptions list with its reason, the code under test taking its file contents, git output or clock as values (the GM's bars as RN-201 and RN-223 give them, a measure for this task's rewrites; the write-time check of a test's time stays the process reviewer's, 491 spec Scope): a scan of the real tree becomes a check (or reads a fixture), a git or process start runs on values (as T18 did), a sleep becomes an injected clock (the GM, 2026-12-21: 'multiple minutes for Rust unit tests sounds kind of crazy'); scope (the GM, 2026-12-21: 'you're looking at all the low hanging fruit of slow tests, definitely fixing anything over 100ms and probably anything over 10ms if that seems doable?'): first a fresh census of every Rust test's own time across all crates (477 T624's method, docs/records/measurements/2026-12-16/test-speed/: 2,969 tests at 100 ms or more then, 5,619 at 10 ms or more), then the work filed as sized follow-up tasks a module or two each, every test over 100 ms in them, those over 10 ms where the module is being rewritten anyway or the fix is mechanical, ranked by serial seconds saved per builder-hour, beside 491's open T13, T14 and T23 (no module twice)
      research: rendering
