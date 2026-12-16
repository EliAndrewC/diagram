# 491 plan, D9 - lane `snapshot`

Part of [`../plan.md`](../plan.md) (D9), split out by topic under the md-size bar. D1's reader, decider and actor, D4's kept
tests and map, D5's coverage hold here as for every module. This is `rust/gate/crates/lane/src/snapshot`, the correctness tier's
step, not `runner/run/snapshot` (D6's).

## Where it stands

`rust/gate/crates/lane/src/snapshot.rs` and `snapshot/` (the tier's step: main taken into `staging`, a snapshot frozen, the
checks run, `develop` moved or the red placed, bisected and ejected by revert, the `[blocking]` prefix and the direct route, the
waits, the review): 3,237 lines outside its tests, 113 `#[test]` (observed 2026-12-16, as D6's part counts). In the record, 103
of its tests at 100 ms or more take 92 s serial (102 of them under `snapshot::tests`, 91.6 s): `tests::waits` 12 tests 35.9 s,
the top-level `tests` 13 12.9 s, `tests::edges` 11 6.4 s, `tests::first` 6 5.9 s, `tests::direct` 14 5.8 s, `tests::review` 9
4.7 s, the rest under 4 s each. Its git calls outside its tests are mostly `cherry-pick` (8), `reset` (6), `merge-base` (3)
(observed 2026-12-16, as D6's part counts); `take_main`, `branches::advance` and the revert are the land crate's.

## The seam

- **Reader** - `staging`'s and `develop`'s tips and `origin/main`; the first-parent chain `develop..S`, each commit's hand-in
  (its `done` line: tasks, `[blocking]`, `built_on`); the changes ejected and whether each repair is on `staging`; when S was
  first seen and `check-tier-wait-s`; the lane's log lines with `"tier": "check"`; the review's verdict where one is owed.
- **Decider** - freeze S or wait; the `[blocking]` prefix first; the cut short of a change built on an ejected one (`waits`);
  after the checks' outcomes: green moves `develop`, a reported check no red, a taken id red with nothing ejected; a red placed
  from the record, else the next prefix to bisect, and the change to eject; `develop`'s own red; the direct fast-forward of main
  where it is an ancestor; held for the review; each line and owed line written.
- **Actor** - the fetch, `take_main`, the tree brought to S, each `make check-tier <target>` into the attempt file, the swap of
  `develop`, the revert on `staging`, the fast-forward of main, the tools' refresh, the lines appended.
- **Outcomes** - each target's exit and the Phase lines of its span, the take's result, the swap's and the revert's results.

## The order inside it

`tests::waits` first (35.9 s over 12 tests, a dependent's wait on its dependency's repair: each test builds an ejection and its
repair in git), then the top-level `tests` (the six-change bisection's 5.2 s among them, observed 2026-12-16, method:
`grep -F one_bad_change_among_six docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv | cut -f3`),
`tests::edges`, `tests::first`, `tests::direct`, the rest.

## Candidate kept tests (its task settles them, at most `KEPT_E2E`)

A green snapshot moving `develop`; one bad change among several bisected by prefix and reverted on `staging`, the snapshot run
again; a `[blocking]` hand-in's direct fast-forward of main; a take of main whose merge no rule finishes, filed as an `integrate`
entry. The lane's flow case `flow/tests/promotion.rs` is not counted (D4).

## Its map

Written here by its task (D4).
