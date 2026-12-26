# 491 plan, D6 - lane `runner::run`

Part of [`../plan.md`](../plan.md) (D6), split out by topic under the md-size bar. D1's reader, decider and actor, D4's kept
tests and map, D5's coverage hold here as for every module.

## Where it stands

`rust/gate/crates/lane/src/runner/run.rs` and `runner/run/` (the lane's batch run: forming, carrying, `make land`, a red's
attribution, ejection, halving, the fix-up, the snapshot batch onto main): 11,178 lines outside its tests, 415 `#[test]`
(observed 2026-12-16, `wc -l` and `grep -c '#\[test\]'`). In the record, 358 of its tests at 100 ms or more take 473.5 s serial;
by group (`serial_s` of `tests-over-100ms.tsv` summed by the path's next segment): `tests::snapshot` 163 tests 272.8 s,
`tests::fixup` 38 56.5 s, `tests::stream` 35 51.7 s, `tests::halving` 6 14.7 s, `tests::flaky` 11 10.3 s, the rest under 9 s
each. Its git calls outside its tests are mostly `rev-parse` (29), `checkout` (18), `update-ref` (16), `reset` (11), `diff` (10),
`merge-base` (8), `cherry-pick` (6), `revert` (5) (observed 2026-12-16, method: `R=rust/gate/crates/lane/src/runner/run;
F=$(find $R.rs $R -name '*.rs' | grep -v -e /tests/ -e '/tests\.rs$'); grep -ohE '\bgit\(.*&\["[a-z-]+"' $F |
grep -oE '"[a-z-]+"$' | sort | uniq -c | sort -rn` - a call written on one line; one split over lines is not
counted).
Its tests run a scratch world (`tests/world.rs`): a bare origin, the clone, the lane's tree and a stand-in Makefile whose `land`,
`carry` and `arbiter-ask` write what the case asks.

## The seam

- **Reader** - the batch's changes (sha, feature, tasks, the files of each delta, `built_on`), from the pool's log and `git
  diff`; which of them `origin/main` holds (by ancestry and by patch) and which tasks it ticks; the done refs; the lane's log
  lines and its batches (`log::Batch`); the snapshot's frozen tip and `develop`'s chain where the batch is a snapshot; the fix-up
  ref and its parent; the gate lock's holder and whether it lives.
- **Decider** - forming (which hand-ins, cut where, `LANE_MAX`), then after each outcome: carry the next change; a carry in
  conflict or refused; run `make land` for a set; a green push, a failed push (again once, then one `integrate` entry); a red read
  by `attribute` (its inputs, the attempt's Phase lines and the deltas, read beside it today in `runner/run/attempt.rs`'s `land`
  and handed in; `attribute` itself makes 1 file call, a path made canonical (observed 2026-12-16, method:
  `A=rust/gate/crates/lane/src/attribute; for f in $A.rs $A/preflight.rs; do awk '/^mod tests \{/{exit} {print}' $f; done |
  grep -cE 'fs::|Command::|File::|\bgit\('`): split as D1 splits the rest, that reading the reader's) - a placed change ejected,
  a one-pass red's fix-up, a halving (`halve`, no file, process or git call today), a first-pass hold or refusal, a stop; which
  done refs to delete; each log line and repair entry the step writes.
- **Actor** - the tree brought to `origin/main`, `make carry`, `make land` with its environment (`in_tree`, `STRIPPED`), the
  attempt file, `update-ref -d`, the revert and the eject's entry, `make arbiter-ask`, a line appended to the lane's or pool's log.
- **Outcomes** - each `make`'s exit and output, the Phase lines of the attempt's span, the unmerged paths of a stopped carry,
  `origin/main` once fetched after a push.

## The order inside it

`tests::snapshot` first (the runner's snapshot batch, `runner/run/snapshot/`: its `red`, `review`, `recheck`, `spent` and
`stalled` steps), then `tests::fixup`, `tests::stream`, `tests::halving`, `tests::flaky`, the rest. `tests::stream`'s paced
stand-in gate is real time: its stream readings become outcomes stamped by a clock the description holds. The 25.2 s test
`tests::fixup::a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end` (observed 2026-12-16, method:
`grep -F a_gate_slower_than_the_stream_s_first docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv | cut -f3`)
costs the stand-in gate's real `sleep 6`, 477 T642's; it is mapped as any other test, and whether T642 is then moot is T642's to
say.

## Candidate kept tests (its task settles them, at most `KEPT_E2E`)

A green batch of two changes carried and landed, its done refs deleted; a red placed on one change, ejected, the rest landed; a
carry stopped in conflict with the tree put back; a snapshot batch landed from `develop`'s candidate; a fix-up commit on
`refs/l7r/batch/<id>` taken as the next attempt. `tests/end_to_end.rs`'s two tests (the new shape, the task branch) are read
against these first.

## Its map

Written here by its task (D4): past the md-size bar, [`map-runner-run.tsv`](map-runner-run.tsv), one row a test (T03: the
`tests::snapshot::red` group; T04: `tests::snapshot::review`, its 40 tests 28 removed, 1 kept, 11 left to T13;
T13: those 11 and one written since, all 12 removed; T14: the 12 that T05 left, all removed;
T06: `tests::fixup`, its 42 tests 41 removed, 4 of them moved whole, and 1 kept; T07: `tests::stream`, its 44 tests 43 removed, 4 of
them moved whole, and 1 kept; T08: the rest of `runner::run::tests`, its 115 tests 108 removed and 7 left, 5 of them to T15 and 2 to
T09).
