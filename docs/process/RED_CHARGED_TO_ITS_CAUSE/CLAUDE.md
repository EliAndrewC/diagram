A red puts out the changes that caused it and no others, and nothing where the cause is elsewhere or already mended

Promotion checks a snapshot of `staging` before `develop` moves to it; validation checks a batch before `main` does. Either may search a red
set by running prefixes of it.

- `develop_asked_first`: before a change is put out, `develop` is asked for the red. One it has is owed as one repair of `develop`, and
  promotion searches for the rest of the red alone, by its own crates' and suites' runs. A test that failed twice is said in the lane's
  log at once, and `develop` is asked it by name while the batch's run goes on, in a tree of its own.
  Validation asks `origin/main` the same of a crate's or a hook suite's red.
- `develop_red_promoted`: promotion asks that before anything else of the red. Where every failed test fails on `develop` by name and says
  the same there, but for what each run words anew, and every finding of a quick check is there, figures aside, the batch is promoted, and `develop`'s one repair is filed or
  joined. Not where a crate failed to build on either side, nor where one failure is the batch's alone.
- `known_red_not_run_again`: promotion runs no snapshot while a red with an open repair, `develop`'s own or the hand-ins', stands on
  `staging`'s tip, but for one of `develop`'s that `develop_red_promoted` lets through. Its tests are run there again when `staging` moves in more than specs, while a builder works on the repair too, and a
  pass lets the snapshots go on. A red that no short run answers holds nothing.
  - Nor is one run while a crate or suite of a red is unanswered because the search ended on others. It passes on the tip, or is searched
    for by its own runs. An open `[blocking]` `[bugfix]` task whose title names it is its repair, and holds until it passes or the task is
    closed.
- `prefix_before_asked`: promotion and validation run a red the record places on a change just before that change too. Red there, the change
  is spared it, and the search finds which earlier change brought it. Validation asks a refusal's row the same.
  - Both then run it, a refusal's row included, at that change too. Not red there, the change is spared it as well, and the later
    changes are searched, in promotion those to what the red crate is built on first.
- `asked_afresh`: a run that asks whether a red is there without the changes charged stands on no kept green.
- `absence_not_charged`: a prefix that lacks a revert, a repair or a `[blocking]` fix of the set runs with it applied, and a red owed to
  what it lacks charges no change. Where no run tells which change brought a red, one repair is filed that names those it lies among, none is
  put out, and `develop` stays until a snapshot that holds the repair passes.
- `cured_red_passed_over`: a prefix red only in tests, or in checks, that the whole set is not red in is no hit, and the search goes on.
- `moving_suite_red_run_again`: where a prefix fails other cases of a hook suite than the snapshot did, the search stops and the red checks
  run once more on the snapshot: held if a case fails twice or anything else is red, else promoted.
- `failed_test_run_again_alone`: in promotion a Rust test that fails is run once more at once, by name and alone, in the program already
  built. Where every failed test of a program passes, the program counts as passed, its crate keeps no green, and each test is filed as a
  task or noted in its open one, put first if it was reported within 7 days (a GUESS). One that fails again is a red like any other.
  - The task names the commit each failed run was at and the changes that run held. Where a change the run did not hold has closed the
    test's own task since, and not withdrawn it, none is filed, and the lane's row says so.
- `asked_again_after_develop`: a test that failed twice and that `develop` holds and passes is run once more on the batch, alone, after its
  run. It passes: no change is charged with it, it is reported as a test that failed and passed, and the batch is promoted unless something
  else holds it. A test `develop` does not hold is not run again so.
- `unrun_check_is_no_red`: a check of promotion's, or of `make develop-fix`, that another live run's lock refuses judged nothing: once that run has ended it is asked
  again. Promotion's runner first ends what a killed runner's check left running, before it moves the tree. A refusal naming no live run
  three times in a row (a GUESS) is the check's own red.
- `known_red_charged_once`: a case that a red change still on `staging` already failed is charged to no other. Snapshots are cut short of
  that change until its repair is on `staging`.
- `failing_line_names_change`: a refusal naming a failing line blames the change that last wrote that file, never one holding a document it
  cites.
- `refused_changes_ejected_together`: every change that validation's refusals name is put out in the one attempt, and what is left is asked
  the same checks again, but for the review gate, until they name none.
- `mended_red_ends_search`: promotion's search ends, with nothing put out, once `staging` holds a hand-in naming the red or passes the red's
  own failed tests or quick checks. Both are asked from the search's start, the tests by name and beside it in the second tree, and nothing
  is put out before `staging`'s tip has answered.
- `mend_tried_before_ejection`: before promotion puts out the change at fault, a later commit on `staging` that touches its files is tried
  with it, over the change's own red. Where that passes, both stay.
- `mended_red_starts_no_builder`: before a red costs a builder, its tests are run on `staging`'s tip, where such a run can answer it; where
  they pass, the repair is closed or never filed. In promotion a repair still open for a red left on `staging` is asked again when
  `staging` moves in those tests' crates or suites, while no builder works on it.
- `no_test_red_filed`: a promotion check that judges a rule and runs no test says by itself which findings hold `develop`; each other is a line of
  its green run, filed as one task, and `develop` moves. Today: the steps of a builder (`BUILDER_STEP_WEIGHED.asked_at_promotion`) and the tests on
  the real git. A failing test, a crate that does not build and wrong work on `develop` hold as ever.
- `limits_read_from_tree`: a list or number of its own file that a promotion check judges by is read from the tree it judges, never compiled
  in: `develop`'s build judges, so a mended list inside it would not count until it was on `develop`.
- `standing_red_told_with_fix`: promotion tells the session at once, with the `make develop-fix` command filled in, of a red that the
  next snapshot cannot end by itself. That is a red of `rust-changed` with no failed test or build, or one of `builder-steps` that is
  nobody's verdict, while the snapshot changes the program that judged, which the command then leaves out by `SKIP_CHECK=`; or one in a
  crate or check that was red in the last snapshot asked of it too. Not where a change was put out for that red, a repair of
  `develop`'s is open for it, or the session was told of a change that could not be put out.
- `hand_eject_on_ruling_alone`: `make lane-eject` puts one change out of an open batch of validation's, never of a snapshot of promotion's,
  and only where a round arbiter's ruling names the batch and asks that task ejected.

The lane applies the rules itself, and none has an escape. A charge thought wrong goes to the round arbiter, `make arbiter-ask`.

Work built on an ejected change is `DEPENDENT_WAITS_FOR_REPAIR`'s; a refusal naming no change, `FOREIGN_RED_EJECTS_NOTHING`'s; a red
naming no unit, `RED_BATCH_SEARCH.unnamed_red_not_split`'s.
