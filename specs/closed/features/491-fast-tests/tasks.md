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
