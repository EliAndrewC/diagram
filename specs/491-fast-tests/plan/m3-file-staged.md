# 491 plan, D8 - land `file_staged`

Part of [`../plan.md`](../plan.md) (D8), split out by topic under the md-size bar. D1's reader, decider and actor, D4's kept
tests and map, D5's coverage hold here as for every module.

## Where it stands

`rust/gate/crates/land/src/land/file_staged.rs` and `file_staged/` (the coordinator's filing onto `staging`: its doors, the
held-back directories, the fast-track, the replay, the swap, the clone moved or left, the roll-overs and the checks before the
swap): 3,004 lines outside its tests, 116 `#[test]` (observed 2026-12-16, as D6's part counts). In the record, 104 of its tests
at 100 ms or more take 130.1 s serial: the top-level `tests` 15 tests 27.2 s, `tests::coverage` 4 20.4 s, `tests::refs` 3 9.5 s,
`tests::committed` 3 9.0 s, `tests::replay` 7 7.6 s, `tests::verified` 6 6.6 s, `held` (its `tests::held` and `held::tests`) 15
12.2 s, the rest under 6 s each. Its git calls outside its tests are mostly `diff` (9), `merge-base` (6), `rev-parse` (5),
`show` (4) (observed 2026-12-16, as D6's part counts), and it runs `checks`' coverage judge and md-size in process.

## The seam

- **Reader** - the knob `hand-in-base` and `start-base`; which tree the filing runs in; `unfinished::refusals_sparing`'s
  reading; the changed paths and which are the coordinator's own (`coordinator`, `sections`, `report_path`, `done_rows`); HEAD,
  `staging`'s tip, the kept ref, whether the tip is on HEAD's first-parent line; the commits `staging` lacks by content
  (`task`'s `lacked`); each feature directory's verdict the first pass would give on `staging`; the second task lines
  (`taken_ids`); the coverage judge's and md-size's verdicts.
- **Decider** - refuse with nothing done; which paths are committed and which named and left; which directories are held back;
  the fast-track onto `develop` for a spec-only filing; the route - a fast-forward, a merge keeping the tip first, or a replay of
  HEAD's own commits; a lost swap tried again to `TAKE_TRIES`; a stop on taken ids, a coverage refusal or md-size; the clone moved
  by one plain checkout, or left with the checkout to run named; the kept ref written or dropped; the roll-overs owed.
- **Actor** - the commit of the chosen paths, the scratch tree, the replay's pick (`carry/pick.rs`), the swap
  (`branches::advance`), the held-back commit, the kept ref, the checkout, the roll-over writers.
- **Outcomes** - each call's exit and output, the replay's verified end or its stop, the swap's won or lost tip, whether the
  clone's HEAD moved under the filing.

## The order inside it

The top-level `tests` first, then `tests::coverage` (its two slowest, 10.2 s and 7.1 s, observed 2026-12-16, method:
`grep -F file_staged::tests::coverage:: docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv | cut -f3 | sort -rn | head -2`,
judge the notes and ledger on the commit `staging` would take - the judge's verdict an input on the description), `tests::refs`,
`tests::committed`, `tests::replay`, `held`, the rest.

## Candidate kept tests (its task settles them, at most `KEPT_E2E`)

A plain filing fast-forwarding `staging` with the clone moved onto it; a replay of the clone's commits onto a tip a hand-in
moved; a held-back directory kept by ref and filed by a later filing; a lost swap done again on the tip that stands. The lane's
flow cases `flow/tests/filing.rs` and `replay.rs` are not counted (D4).

## Its map

Written here by its task (D4).
