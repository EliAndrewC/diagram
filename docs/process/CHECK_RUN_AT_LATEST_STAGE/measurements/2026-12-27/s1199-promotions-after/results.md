# The promotions turned red in the three days after the builder's steps were taken out (S1199)

2026-12-27. Question: did more staging-to-develop promotions turn red over a crate that does not compile, or over a stale `refs.json`, once
five steps left the builder (516 T19, `docs/process/audits/builder-steps-taken-out.md`)?

**Answer.** Over a crate that does not compile, yes: 7 of 464 promotions, from 4 faults, against 1 of 327, from 1 fault. Over a stale
`refs.json`: none, before or after. The 7 pass the audit's limit of 3 (a guess). They cost far less than the steps did.

## The two windows

- **After**: 2026-12-23T22:07Z to 2026-12-26T22:07Z. 516 T19 (dbf2cac65d) moved to `develop` with check-3749 at 22:06:59Z, and the
  coordinator's tool was rebuilt on it at 22:07:11Z (`rebuilt` in `lane.jsonl`).
- **Before**: 2026-12-20T15:30Z to 2026-12-23T15:30Z, the first record's
  (`F516/measurements/2026-12-23/516-t19-builder-steps/results.md`). The 6 h 37 min between the two are in neither.

## The count

Method: `promotions.py <from> <to>` of the first record for the totals, and `python3 -I causes.py <from> <to>`, beside this file, for each
red's cause, from the logs of its whole run and its prefix runs. No log was missing.

| | before | after |
|---|---|---|
| promotions (snapshots) | 327 | 464 |
| red at a whole run | 25 (7.6%) | 80 (17.2%) |
| of these, a crate that does not compile | 1 | 7 |
| a stale or missing `refs.json` | 0 | 0 |
| a failing test or hook suite, with no compile error | 24 | 60 |
| another step's red (`builder-steps`, `taken-ids`, `reverts-develop`, a run refused beside another) | 0 | 13 |

`causes.py` prints 5 compile reds, 19 tests and 1 other before; the other (check-3436) is a hook suite. Four of those 5 (check-3475, 3477, 3478, 3479) are the text of a hook suite's own test of an
uncompiling file (`/abs/rust/gate/crates/owed/src/lib.rs`), so they stand with the tests here. The 7 after were each read: all real.

## The compile faults

| promotions | crate | what met | the step that looked for such a fault |
|---|---|---|---|
| check-3432 (before) | `lane_batch` | 491 T16 (97a2283abc) and repair r674 (d261d1567f) both changed `out/tests.rs` | none yet: the hand-in's compile came 21 h later (501 T42, ef54edbce3) |
| check-3781, 3782 | `plan_procedure` | 501 T96 moved the tests, whose `feature_at` takes 3 arguments; 500 T35, 13 min later, called it with 4 | the hand-in's compile of two changes |
| check-4180, 4181 | `land_carry` | 503 T108 and 503 T68, 4 min apart, each took a row out of one array; its length went down once | the hand-in's compile of two changes |
| check-4183, its prefix runs | `task_add` | 529 T06 gave `Filing` two fields; `task_add` builds one | `check --dependents` |
| check-4203, 4204 | `lane` | S1948 changed what `file_tasks` hands over; S163, 55 min later, used the old form | the hand-in's compile of two changes |

Whether each step would have caught its fault is read from what it did, not tried. check-4183's whole run was red in `builder-steps`; its
compile error shows only in its prefix runs, so a count of whole runs alone gives 6.

## What they cost, beside what the steps cost

- **The machine's runs**: the 7 promotions' whole and prefix runs took 105 minutes (`minutes` of their `run` lines). Part of that would
  have been run anyway.
- **`develop` waited**: 14:27Z to 16:19Z on 2026-12-26 (112 min, check-4180 to 4183, a `builder-steps` red among them) and 18:35Z to 19:32Z
  (57 min, check-4203 and 4204). At check-3781 it moved after 22 min. The builders went on meanwhile; what they lost was not measured.
- **The steps taken out**: `check --dependents` and the hand-in's compile held builders 166 and 184 minutes a day, waits included, so about
  1,050 minutes in three days at that rate. These are minutes a builder waited, another kind than the two above, so nothing is netted.

## What the figures do not show

- **Not all of the rise is these steps'.** Reds of every kind rose from 7.6% to 17.2%, and 73 of the 80 are not compile faults. `builder-steps` is a
  check the window before did not have red once. What raised the failing tests was not looked for here.
- **Small numbers.** 1 against 7 promotions is 0.3% against 1.5% (Fisher, one-sided, on promotions: p = 0.09; on faults, 1 against 4: p = 0.31). The faults' rise
  could be chance.
- **Not alike.** 464 promotions against 327; and 516 T01 and T03 took other steps out of the builder and the hand-in on the same day.
- **Outside the count.** 503 T61 (e98760029d) left `land_hand_in` not compiling. No promotion was red for it: the coordinator's tool build met it on
  `develop` (repair r731, 2026-12-26T10:14Z). It is a fifth compile fault, of the `check --dependents` kind.
