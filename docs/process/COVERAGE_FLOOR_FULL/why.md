The floor sits in the gate a landing batch must pass, not in a fuller run beside it, so that passing the lesser run is no way under
it. It is the whole of the lines, because any lower bar, or a list of what is measured, lets code stand outside it that nobody
decided to let off.

## `whole_gate_full`

- Covers every Rust crate that `every_crate_owes` holds, on each run of `make static`, `make done` or the landing gate. Its step runs beside
  the others and every red is reported together, so a red of the floor hides no other failure of the run. It prints `cover FAILED on
  <crate>` and each file's `lines no test reaches`. Instead of an escape: a test that runs the line, or the line deleted.
- It is the value 100 (a ruling), of lines, not of branches. Why it stops at lines is unexplained: no source weighs it.
- `make quick` is outside it, by the same ruling: a quick run tests what iterating most needs, so it cannot reach 100%.
- The push's stamp check has its own escape, `GATE_STAMP_OK`, which is `docs/process/PUSH_NEEDS_GREEN_GATE/`'s and lets a push by
  with no green gate of any kind; it was kept because it is logged with a reason and is not about coverage
  (`history/01.md`'s first entry).

## `own_lines_own_tests`

- A crate nested in another's directory owns its own lines, so neither answers for the other. Why another crate's test does not count
  is unexplained: no source weighs it.
- A fault of the code, its task in `history.md`: the run builds the crate's library tests alone, so a binary's own lines stand in no report, and a
  test in a binary or under a crate's `tests/` directory runs no line for the count. Until it is mended, keep a binary's logic in
  its crate's library.
- What fires, and what to do, is `whole_gate_full`'s; it has no escape. A line only another crate's test runs needs a test in its
  own.
- A closure or function no test calls is listed at its first line even where the line itself runs, as `llvm-cov`'s summary counts
  it.

## `every_crate_owes`

- The crates are found by walking `rust/` for a manifest with a package, so a new one owes it with nobody adding it to a list.
- The two crates left out are `rust/building_maps` and `rust/phases`, which draw maps and serve nothing else. They are out only while the switch
  `map-work` stands at `off`, because the map work is on hold and compiling and testing them slowed every process change. The switch set
  to `on` ends it; `MAP_CHECKS_WAIT_ON_SWITCH` holds the reasons for the line.
- It covers Rust alone: shell, the Makefile and the documents hold no line the run measures. It has no escape; a crate not worth
  testing is not shipped.

## `nothing_marked_out`

- A marker moves the number and not the coverage. A closure lifted out into its own function is called by its test with simple inputs, with
  no long setup.
- The Rust build's one such form, `#[cfg(not(coverage))]`, is for a test too slow or too time-bound when instrumented, whose lines
  other tests run. There are 2 such uses, both on tests: `make rust-test` runs one, and the other, a time bar, is run by hand.
- `check coverage-marks`, a step of `make static`, refuses the form on any other code, naming its file and line. It has no escape: the
  attribute comes off and the lines are tested, or they are deleted. A left-out test's helper says `#[cfg(all(test, not(coverage)))]`.
- It works out which builds the code is in, whatever the spelling of the condition.
- It does not read `#[cfg(not(test))]`, which leaves code out of the same build under another name: the author holds that one. The check
  stops there because the uses of that form, 43 on 2026-12-23, have not been ruled on.

## `every_file_named`

- The floor counts the lines a build holds. A file that no line names is in no build, so the count is whole without it and nothing else
  says so: its tests look written and are never run.
- The whole crate is walked, not the changed files alone: the line that named a file can be deleted while the file stays.
- It is asked in the test run itself, so it is no step of its own: about 40 ms of processor time a crate. It stands in a builder's run
  because the same run is promotion's, and the mend, one line, belongs to whoever has the file in hand; the tests it brings in may fail.
- A file read as text by `include_str!` counts as named, and so does a `mod` under any `cfg`. A file that only a `build.rs` or another
  crate's `#[path]` names is refused though it is compiled: none stood when the rule was made.

## `older_standard_refused`

- The stamp's key is salted with a name for the gate's standard, `GATE_RECIPE`, changed when what the gate demands changes, never
  for a change in the code it runs over: otherwise a green run from before the floor would satisfy a push under it.
- What fires is the push's refusal for want of a stamp; run `make done` again. Its escape is the push's, named above.

## `clean_result_stands`

- A crate none of whose inputs changed is not even built. Where one did, the crate is built, and what is asked is the instrumented
  binary with the files its tests declare they read, because the count can only change with those.
- It stands on any of the crate's last 8 clean results (a GUESS), so an edit tried and taken back finds its earlier one. A red
  result is never kept.
- What the attempt after a red batch's fix-up keeps, coverage among it, is `CHECKS_RERUN_ONLY_WHAT_CHANGED`'s.
- `make static FRESH=1 REASON="<why>"` is for a result doubted; it runs every crate again and is recorded.

## `cut_profile_rerun`

- Only where every test passed and the report names a profile it refused: a busy disk can cut one (the browser crate's
  report, 2 of 8 runs, measured 2026-11-28; 0 of 16 once its test browser was waited for). Any other failure is said as its step,
  build, tests, report or what the tests left behind, and not run again.
- Once is a GUESS. A second cut is red with no escape: its line names the kept output; free the disk and run the step again.

## `landing_tier_only`

- An uncovered line is a standard not yet met, not a wrong result, so it need not hold work others can build on. The run costs each
  builder time on its own path, while a red at the landing goes to the batch's fix-up and blocks no builder.
- A builder still writes tests aiming at 100%. `make builder-checks CRATE="<dir>" BUILDER_COVER=1` measures it, an opt-in that no brief
  names; no source gives the case it is for, and it lifts nothing from the refusal below. A builder sent to mend a coverage red runs `make
  crate-checks CRATE="<dir>"`, since coverage is what it mends.
- A session's note with a builder's brief that asks for a coverage run is refused: drop the line. `COVERAGE_ASK_OK: <reason>` on a
  line of the notes passes the ask, and is recorded; a reason under the floor of `GUARD_ESCAPE_STATES_REASON.reason_floor`, two words,
  does not. The one case the guard's tests give for it is a run the
  GM asked for; which others it is for is unexplained. A coverage repair needs no token: the guard passes any note where the
  brief's block has a `REPAIR` line naming a coverage red, or a `CHECKS:` line that opens with `make crate-checks`. A lint
  repair's note is held as any other. The guard reads the notes above and below the brief's own block and not the block, which
  names coverage in telling the builder what not to run. An ask in words outside its verb list (a GUESS) passes.
  A note that only declines a run passes, since a negation (no, not, never, without, skip) excuses the words it governs. It excuses
  no others: an ask beside a negation of something else is refused. It reaches to the end of its clause, and over each later clause that
  has no ask verb of its own or stands in a list closed by `or` (a GUESS).

## `direct_route_unasked`

- That route runs the tests of the crates the change edits, and the changed guards' suites, before main moves. It was accepted
  that a later run catches a failure, because what it carries is blocking all other work.
- It covers a hand-in tagged `[blocking]` alone: an ordinary change beside it is left for the batch, since carried along it would
  reach main with no gate and no review. Where it cannot be taken without that other change, it is passed over, the batch lands
  both, and the other blocking changes go to main all the same. Nothing fires on an uncovered line until the next batch's gate, which names it as the base's own and owes one
  repair. No escape is needed.

## `unrun_message_named`

- The formatter splits an assert too long for one line, and its message then stands on a line that runs only when the assert fails.
  A builder's checks measure no coverage, so without this the landing would be the first to refuse the line.
- `make format` names only a message the pass itself put there, `make builder-checks` any that the last commit did not have, written
  by hand too. The file is formatted all the same. A message of words alone goes into a `// fails with:` comment above the assert, and
  the run says so and stays green: a failing run loses nothing, since it names the assert's line. For an `assert!` whose message
  formats a value the run writes `let held = <condition>;` above it (`held_2` where the function has the word), says so and stays green.
- Any other is red with the file, the line and the rewrite: bind the values to locals first so that the assert fits one line. Such are an
  `assert_eq!`'s, whose values a `let` could move or drop too soon; a match arm's, where no `let` can stand; one too long for a line
  even so; one with a comment among its arguments. There is no escape.
- Only shapes seen unrun on a test crate are named (16 cases, measured 2026-11-21). Outside it: a file under a `tests/` directory,
  which the coverage report leaves out; code behind a feature, which the coverage build leaves out; the `debug_` asserts, never
  measured; and a closure no test calls, which no format pass causes.

## `documents_tell_floor`

- A session acts on what these documents say: one told that the floor is a key of the coverage configuration, or a flag of a
  `coverage report` command, would look for it or set it where nothing reads it, and one told that a plain `make done` defers the floor
  would take its green for less than it is.
- It reads eight documents, listed in the test, and the parts each was split into; any other may be a historical record. A listed
  file that is gone fails too: point the list at its new place. Why these eight is unexplained beyond their being read before acting.
- What fires names the document and the line; correct the line. There is no escape, but a line that says the thing is not so, or no
  longer so, passes: for the key or the flag, those words may stand up to two lines away (a GUESS), since a sentence wraps.
- It knows only the two false accounts above, by their wording, so another false account passes.
- The refusal of the key or the flag names the floor's one place, `make static`'s `rust cover` step: describe that.
