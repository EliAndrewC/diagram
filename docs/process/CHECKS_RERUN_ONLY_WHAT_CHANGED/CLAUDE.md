A check that passed is not run again for a change that could hardly alter its answer

- `selected_by_change`: what a change calls for is worked out by a tool from the code it changed. A session does not
  pick by hand what stands for a crate, at the builder's end or at the gate. While iterating it may filter `make rust-test` by `ONLY=`.

At a lane's fix-up:

- `lint_fix_keeps_tests`: after a fix-up that answers lint or format reds alone, the tests, the coverage and the guard suites that
  passed beside the red stay passed.
- `test_fix_keeps_untouched`: after one that answers a test, a coverage gap or a review's finding of an edge case, a redo, scope or
  prose, they stay passed in the crates the fix does not touch.
- `other_red_keeps_nothing`: a red of any other kind, a build's among them, keeps nothing by its kind.
- `partial_rerun`: whatever the fix-up's commit cannot reach is not run again either, lint included and whatever the red. What the
  rules above keep stays kept: a lint fix's own crate keeps its tests, and after a build red only what is out of reach is kept. No
  setting turns this off.
- `own_attempt_only`: all this holds for the fix-up's own attempt, over the same batch and the same main. Any other attempt runs
  everything.
- `no_green_kept`: a result kept at a fix-up is not recorded as a pass of the fixed code. The next landing's gate runs it again.

In any run of a crate's tests:

- `builder_runs_reached_tests`: `make builder-checks` runs, in each crate it is given, the tests that reach the change and those its
  `readers` name. It runs the whole crate where the change cannot be followed: a manifest, `build.rs`, `tests/`, a data file, a line
  that names nothing. A crate with no test to run is compiled. For every test: `make rust-test CRATE=<dir>`. A crate only built on a given
  one is left out, by `CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation`.
- `filtered_green_kept`: a green run of chosen tests is kept for that code and those filter words, never as the crate's green. The same
  words on the same code build and run nothing. `make builder-checks` asks before it picks: a crate green on this code, for a change from
  the same commit, is not picked for. `make rust-test ... FRESH=1 REASON="<why>"` runs despite any kept green, for one thought to
  rest on the machine's state.
- `whole_left_to_coverage`: where a coverage run of the crate follows, any such green on this code leaves the crate's whole run to it,
  if its tests are all unit tests. That is `make crate-checks`, and `make builder-checks` at `BUILDER_COVER=1`.
- `tree_readers_apart`: a crate may name, as `readers` in its `Cargo.toml`, its tests that read the repository's files. Where all its
  tests passed and only files it declares it reads have moved, those tests alone run, and their green stands for the crate. A test
  seen to name the tree but not listed refuses the run. Instead: add it to `readers`. No escape. Promotion does not compile a crate
  picked only for such a file: its readers, or all its tests where it names none, run on the test program they last passed whole on.
  It is built, and they run again, only where no such program stands or they go red. That green is not kept.
- `specs_pick_no_test`: a changed file under `specs/` runs no crate's tests, whatever the crate declares it reads. A `Cargo.toml` whose
  `reads` name a file there is refused. Instead: give the test a fixture, or make what it asks a check of the filing. No escape.
- `fresh_red_drops_greens`: a crate whose tests go red on a fresh run (`FRESH=1`) loses every kept green of its tests, so its next run
  really runs. A fresh red of another check takes none.

Which stage runs a check is `CHECK_RUN_AT_LATEST_STAGE`'s, a change of comments alone among them. A kept coverage result is
`COVERAGE_FLOOR_FULL.clean_result_stands`.
