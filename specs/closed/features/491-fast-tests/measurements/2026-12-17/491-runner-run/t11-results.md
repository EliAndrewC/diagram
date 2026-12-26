# 491 T11: the snapshot's reds behind the seam (measured 2026-12-19)

T11 put what T03 left of `run::tests::snapshot::red` behind T03's seam (reader, decider, actor) in
`rust/gate/crates/lane_batch/src/run/`: the bisection (`snapshot/red/bisect/step.rs`, its actor `snapshot/red/bisect.rs`) and the hold-out
(`snapshot/out/step.rs`, its actor `snapshot/out.rs`), with `snapshot.rs`, `snapshot/red.rs`, `snapshot/recheck.rs`, `gm_later.rs`,
`spec_taken.rs` and `fixup_carry.rs` split where `git` has been read. All 44 tests left are removed, 4 of them in no row of the map until
now; the 2 kept stay. The map, one row a test, is `specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) holds 39 of
  the 44 removed tests, 108.9 s, the slowest 7.5 s. The 5 not in it: the two of `disk_floor` and `recheck`'s three of 489 T77. Method: the
  map's rows `removed` now and not at the base commit ffdb38b355, joined to the census by test name, its fifth column summed. These are
  the old tests' seconds, not a saving measured after the change: the census after the landing is T10's.
- **No `git` or `make` (SC-001).** 39 unit tests, 37 of them new - `run::snapshot::{out::step, red::bisect, red::tests::ejection, tests}::`,
  `run::fixup::fixed::`, and the new ones of `recheck`, `gm_later`, `spec_taken` and `fixup_carry` - run from the test binary under
  `env -i HOME=$HOME PATH=<a directory holding cat, flock, install and sh alone>`: 39 passed, 0 failed, 0.04 s by libtest's report in
  each of three runs (2026-12-19T11:49Z, 1-minute load 31). Some drive an actor whose `git` call fails at once.
- **The crate's older unit tests that still need `git`.** The same way, every test of the crate outside `run::tests::`: 327 passed, 60
  failed (2026-12-19T12:04Z). Each of the 60 is in the base commit ffdb38b355, none T11's: `run::snapshot::red::tests` 16,
  `run::snapshot::recheck::tests` 6, `run::snapshot::{out, spent}::tests` 1 each, `run::stream::tests` 2, `run::fixup` 2, `fixup_carry` 24,
  `eject_ask::tests` 8. T16 takes them, before T09's run.
- **Both kept tests got slower.** By libtest's report, three runs each one after another, no other work of this task running, 1-minute
  load 31 falling to 27 from other work on the host's 22 processors (2026-12-19T12:03Z): `a_placed_red_holds_its_change_out_...` took
  5.94, 5.93 and 4.66 s, 4.0 to 4.6 s of each in processor time; `a_red_only_in_what_one_pass_fixes_...` took 2.30, 3.15 and 2.51 s, 1.8
  to 2.0 s in processor time. T02's census has the first one's first form at 1.03 s and T05's record its second at 1.50 to 1.71 s at load
  10; the loads differ, so the rise is not all the added batches'. The second was not timed before its added batch.
- **Behavior.** Before any old test was cut, old and new ran together: 240 ran, 0 failed (`make rust-test`, ONLY
  `run::tests::snapshot::red run::snapshot run::gm_later run::spec_taken run::fixup::fixed fixup_carry`, 2026-12-19).
- **After the cut.** `make builder-checks` over `lane_batch` ran the tests that reach the change, 437 of 531, and those of the crates built
  on it, 12 of `rust/gate`, 82 of `lane` and 20 of `lane_runner`: 0 failed (2026-12-19).

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The removed tests
were chosen by reading, so a coverage red at the landing is possible here. The module's branch figure is T09's.

## What the kept tests took over

`a_red_only_in_what_one_pass_fixes_...` runs a second batch in its world: a fix-up red only in its own file dropped, the candidate formed
again without it, the change it was asked for ejected and the rest landed. `a_placed_red_holds_its_change_out_...` runs three parts after
T05's, each in the same world: a bisection end to end (a prefix refused on a spec row a later commit fixed and a GM question a later one
settled, gated alone and never pushed; that gate refused by the tree's lock with no live holder, the runner stopped and its batch
resumed; the green prefix past it pushed, the bad change ejected); the two ends that eject nothing (a push failed twice, a red
its re-check finds green on `staging`'s tip); and the step's forming on a main in conflict (a taking in flight waited on, else one
`integrate` entry filed and the next step quiet).
