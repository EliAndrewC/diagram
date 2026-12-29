## The push asks for a stamp (2026-08-17, commit 38fffa224b)

- **Weighed**: the rule that no work lands on a red gate was kept by sessions choosing to keep it. The GM's words of that date on this
  are recorded in the commit alone, in its new file's opening, and by no feature or ruling entry.
- **Taken**: `stamped_on_green`, `unstamped_refused`, `ungated_owes_nothing` and `hash_tested_first`, by area, for the reasons `why.md` gives.
- **Rejected**: one hash over the whole repository, which would refuse a doc edit after a green gate and hold a change to a gate that
  never covers it; a stamp for `specs/` and `scripts/`, which had no gate that could write one.
- **Reopens**: code that no green gate saw reaches main with no escape in the log.

## The guard scripts get an area (2026-08-25, commit d33bab4339)

- **Weighed**: `scripts/` was left out because it had no gate. `make hooks-test` had since become one, and a red run of it followed by a
  push landed. No feature or ruling records it; the commit does.
- **Taken**: the guards' area, under `unstamped_refused`.
- **Reopens**: a guard change lands on a red `make hooks-test`.

## What owes no `make done` (2026-08-25, 132 FR-020, 132 FR-024, 132 FR-025)

- **Weighed**: whether a change to hooks, scripts or the `Makefile`, to tests alone, or to the gate's own Python under `l7r/diagram/ci/`
  should owe the full gate. A draft of the first widened the stamp to them; the GM overruled it. He was asked about the tests and ruled
  for the local gate and the paid one alike. The cost, a test landing unrun, was stated to him.
- **Taken**: `ungated_owes_nothing` for `tests/` and `l7r/diagram/ci/`. The guard scripts went on owing `make hooks-test`.
- **Rejected**: the wider stamp, by his words in 132 FR-020.
- **Reopens**: a ruling of his that a test-only change owes a gate.

## Comments stop counting (2026-08-26, commit 7680be1021)

- **Weighed**: a comment added after a green gate counted as different code. The commit names the GM's word of that day; no feature
  or ruling entry holds it.
- **Taken**: `comments_move_nothing`, by the parsed code of the Python engine, and of Rust since the port.
- **Reopens**: a change that alters what the code does and leaves the hash as it was.

## The escape gives a reason (2026-08-30, 170 FR-003)

- **Weighed**: `GATE_STAMP_OK` printed its bypass and logged nothing, so no audit could see the use of the escape from the rule that
  nothing lands ungated.
- **Taken**: `stamp_escape` with a reason that must pass the floor and a line in the log.
- **Rejected**: its removal, weighed three days later when the coverage floor joined the gate (174 FR-003a): it is audited, and it is
  not about coverage.
- **Reopens**: `GATE_STAMP_OK` on more than 1% of the last 1,000 landed tasks (both a GUESS), each escape counted as a task of its own,
  which makes the share an upper bound; or one use with no green gate and no expedite behind it.
- **Measurements**:
  - `measurements/results/2026-12-24T15-01-02Z/`: how often the escape was used and how often a landing owed a gate. 46 uses in all, 45 of
    them on 2026-11-28 and 2026-11-29, about the time of the GM's expedite, and none since; the stamp sent 99 of the last 200 landing
    attempts to a gate.

## The page's assets, and stamps that only skip (2026-09-05, 188 FR-002, 188 FR-004, 188 FR-005, 188 FR-006, 206 FR-004)

- **Weighed**: a style sheet edit owed the full gate, though it changes no engine code. The GM wanted the pages drawn again on landing
  and the tests not all run again (188 `spec.md`).
- **Taken**: an area of its own under `unstamped_refused`, owing `make page-check`, which ran the page's tests. Feature 189 added the
  words of the page's pop-ups (189 FR-007). Feature 206 kept a stamp for the browser tests alone, `skip_key_never_owed`.
- **Rejected**: a page stamp from a `make done` that ran nothing (188 FR-005); a push that asks for the browser stamp, which would
  refuse an edit of a research page (206 FR-004).
- **Reopens**: 524 T32's choice between giving `make page-check` its tests and dropping the area, and 524 T33's between deleting the
  browser stamp and giving it a reader. `why.md` tells the faults, under `stamped_on_green` and `skip_key_never_owed`.

## A gate too fast to have worked (2026-09-05, commit 584243a492; 449 T070)

- **Weighed**: a dry run of `make done` had recorded itself green, which was all a push then asked. How to tell a run that did no work:
  the flag, the time, or both; and against what the time is held.
- **Taken**: `too_fast_refused`, by flag and time, and `floor_tried_on_record`. Once every gate reused results, 449 T070 held `make done`
  to `ABSOLUTE_MIN` alone: the 40 s floor had refused true green runs of 13 to 22 s.
- **Rejected**: one fixed floor for a full run, wrong in both directions as the gate's time moves; a search for `n` anywhere in make's
  flags, which would refuse a run for a letter in its `REASON=`.
- **Reopens**: a run that did no work recorded green, or a true one refused.

## The landing runs the gates named (2026-10-20, 405 T33)

- **Weighed**: one command for one task or several, with every cheap refusal first and together, then the gates whose records do not
  cover the content.
- **Taken**: `landing_runs_named`, a part of the one command that lands a task. The lane's stop with its batch open is 468 T218's.
- **Reopens**: a landing that runs a gate the push would not have asked for.

## The engine is Rust (2026-10-31 to 2026-12-17, 444 T19, 477 T697)

- **Weighed**: the engine's area named Python alone while the engine moved to Rust, and at the end no Python was left under `l7r/` for
  the pattern to match. The move from Python to Rust is the GM's ruling of 2026-11-07 (449 `request.md`).
- **Taken**: `unstamped_refused` asks a green `make done` of the engine's Rust, as it did of its Python, and names no `.py`. The code
  asks it of the pool's files and the building types too. 449 T218, 449 T223, 449 T224 and 449 T231 added those as defects found, with no
  ruling, and 130 FR-008 lists a pool map's `.notes.md` as no engine code. So the rule stays at engine code, and 524 T93 asks for
  the ruling.
- **Reopens**: engine code in a language or a place that the area does not name; or a ruling, under 524 T93, that the pool's files and
  the building types owe the gate.

## More than one green content (2026-11-27, 451 T304)

- **Weighed**: whether trees at work together cost each other gates. Measured first, `make hooks-test` ran again in 32 of 37 gates that
  followed another tree's, against 72 of 134 that followed the same tree's.
- **Taken**: `green_keys_kept`, `STAMP_KEEP` at 6.
- **Reopens**: more than 6 trees gating at once, or a stamp that passes content no gate went green on.

## The guards' Rust, and one stamp for all trees (2026-11-29, 464 T65, 464 T75)

- **Weighed**: the guards' area held no Rust, so a guard's module edited alone landed with no suite run: 279 of the 1,236 commits
  of 2026-11-26 to 2026-11-29 changed the guard's or the gate's Rust and no path the area then held (464 T75's commit 58337c55ab). And
  the correctness tier's green was worth nothing to the next tree.
- **Taken**: the Rust of the guard and the gate in the area, the 33 to 100 s of a full run accepted for it, correctness
  over a skip (commit 58337c55ab); `one_hooks_stamp`, written by the correctness tier under the conditions `stamped_on_green` gives.
- **Rejected**: leaving out Rust files that hold only tests, since naming them by path risks leaving out a test-kit module that the
  binary compiles (commit 58337c55ab); tree-relative names for the other areas, a change to landings beyond the task (464 T65's commit
  aad65dc09c).
- **Reopens**: a tree passed on another's stamp although its content differs.

## The hook tests skipped (2026-12-05, 468 T208, 468 T210)

- **Weighed**: the GM's ruling of that day ("Validation skips the hook tests when no hook changed", in
  `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`) against 461 FR-008, by which nothing the gate checks was dropped.
- **Taken**: `hooks_test_skipped`. 468 T208 left the gate's Rust out of the hook paths; 468 T210 put it back the same day with all of
  `scripts/`.
- **Rejected**: a mark at the last green commit, which 468 T208's line had asked for. `make land` runs the suites itself wherever the
  guards' stamp is stale, so a skip by commit inside `make done` alone would have been undone there (468 T208's commit 98a16cd01c).
- **Reopens**: a red hook suite caused by a change outside the hook paths.

## Where the code and the text disagreed at the close-out (523 T83, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found:
  for the page's stamp (524 T32) and the guards' (524 T92), the faults `why.md` tells under `stamped_on_green`.
- **Taken**: the text stands, decided before the conversion ("each gate stamps what it ran over on success"), and the code is to follow, filed as 524 T32, 524 T92.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a broken page asset lands once someone types make page-check, which cannot go red; a wrong write passes, a hook script edited after its suite ran and before the stamp is written is stamped green and pushed untested.
- **Reopens**: a page asset edit is shown to have no failure any test could catch, so that typing make page-check is all the gate such an edit can have (524 T32); a hooks-test run whose hook paths moved between its first suite and its stamp is shown to have run every affected suite on the final content (524 T92).

## A run whose files moved stamps nothing (2026-12-25, 524 T92)

- **Weighed**: how `make hooks-test` should treat a hook edited while its suites run, which it stamped green unrun.
- **Taken**: in `stamped_on_green`, the key taken as the run starts and asked again at the stamp, for the full run and the correctness
  tier's alike. The suites' own greens are `HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content`'s.
- **Rejected**: a red run, since no suite failed and the push refuses the unstamped area by itself; the starting key stamped whatever the
  tree holds at the end, since a suite that started after the edit ran on other content.
- **Reopens**: a hook reaches main with no suite run on it, through an edit put back before the suites ended.

## A stamp beside kept suites is its attempt's own (2026-12-25, 526 T03)

- **Weighed**: a full `make hooks-test` stamped the guards' area for every tree, though suites kept across a fix-up had not run on the
  fixed code. With no stamp at all, the landing had refused the push it had just gated (repair r259).
- **Taken**: `stamped_on_green` and `unstamped_refused`: such a stamp names the lane's attempt
  that wrote it, and only a run told of that attempt reads it.
- **Rejected**: every kept suite run again before the push, which undoes the keep; the push let by on the kept suites' own marks, a
  second reading of what a stamp says.
- **Reopens**: a landing refused beside kept suites, its gate and its push told of different attempts.

## Where the floor under a gate's time belongs (2026-12-25, S14)

- **Weighed**: `PUSH_NEEDS_GREEN_GATE`, `CHECK_PROVEN_TO_FIRE`, `TARGET_TIME_RATCHETED`, `GATE_PREFLIGHT_FIRST`,
  `EXPENSIVE_RUN_NOT_REPEATED` and an ident of its own, for the floor and for the scan that tries it on the runs on record. And whether
  `SHARE` and `ABSOLUTE_MIN`, both a GUESS, stand where the runs on record would put them.
- **Taken**: this decision, for both. The floor is the same rule: a green that no work stands behind is no green. The scan is weighed
  together with it: move the floor, and what the scan must catch moves. Both numbers stay, `SHARE` in the gap between 1.0% and 9.0%,
  `ABSOLUTE_MIN` in the one between 4 s and 7 s, as measured on that day (`measurements.jsonl`).
- **Rejected**: `CHECK_PROVEN_TO_FIRE`, whose rule of known cases the scan applies, but for a reason that says nothing of how fast a gate
  may be; it keeps the scan's count of runs. `TARGET_TIME_RATCHETED`, which lends the baseline and asks whether a gate got slower, not
  whether it ran. `GATE_PREFLIGHT_FIRST`, on the order of the checks and a tree that moved. `EXPENSIVE_RUN_NOT_REPEATED`, on when a gate
  may be skipped. An ident of its own, since this one fits.
- **Reopens**: a true green gate under 5 s, or a run that reused nothing between 1% and 9% of its day's median.

## So is a gate's green beside kept crate checks (2026-12-25, S9)

- **Weighed**: `make done` stamped its areas and recorded its green for every reader, though crate checks kept across a fix-up had not
  run on the fixed code. The next gate over the same code was then skipped as already verified, and the kept checks never ran on it.
- **Taken**: `stamped_on_green`: a run told to keep checks writes both for its own attempt of the lane, and a gated push reads the
  record by the same rule.
- **Rejected**: a mark left by each kept crate for the gate to count, a second record that can be lost or left over.
- **Reopens**: the gate after a fix-up's landing takes long though no crate was kept.

## The page's stamp has tests behind it again (2026-12-26, S1389)

- **Weighed**: a further attempt after 206, 524 T92, 526 T03 and S9, not enough because each mended another gate, or was undone here:
  `make page-check` wrote its stamp having run nothing since 449 T78 deleted its Python tests. Either it runs the page's
  Rust tests first, or the page's area goes.
- **Taken**: `stamped_on_green`: it runs `rust/building_maps` and stamps the key taken before the run, on a green one alone. It writes the
  browser tests' stamp no more, since it runs none.
  While the map work is off the switch leaves the tests out and the stamp is written all the same, as `make done`'s is.
- **Rejected**: the area dropped. The page's tests do read the assets, and an asset edit owes no `make done`, so nothing would
  run them before the push. A list of test names in place of the crate: it goes stale as tests move, and leaves no kept green to reuse.
- **Reopens**: a page asset that breaks the page reaches main through a green `make page-check` while the map work is on.

## The browser tests' stamp is dropped (2026-12-26, S1390)

- **Weighed**: a further attempt after 206 and S1389, not enough because the reader of 206's stamp went with the Python tests (449 T78) while
  its writers stayed, and S1389 stopped `make page-check` alone writing it. 206 meant it to let a gate skip the browser tests.
  To give it a reader again, or to delete it.
- **Taken**: deleted, and `skip_key_never_owed` with it, the rule for a stamp the push never asks for: no other area was one.
  `unstamped_refused` now says that the push asks for every area. The keys of the areas that stay are unmoved.
- **Rejected**: a reader, since `make done` has no browser step left for it to skip.
- **Reopens**: a gate step is slow enough to want a skip of its own over files the push owes nothing for.

## The project's own guards are hook paths (2026-12-29, S2825)

- **Weighed**: a first attempt at this trouble. The hooks area named `rust/guard/` by hand, so from F532.T63, which moved the map project's
  guards to `rust/maps/guards`, a landing that changed them alone skipped `make hooks-test`; F532.T81 added their libraries to the gap.
  70 files were left out on 2026-12-29. In the week before it 10 commits touched them, each beside a hook path the area did hold.
- **Taken**: `hooks_test_skipped`: the area reads the folders from `guards` and `guard-libraries` of `.settings/project/names.toml`.
- **Rejected**: the three folders written into the area's list, which goes stale at the next move as this one did; all of `rust/maps/`,
  most of which is reports and page sessions that no guard is built on.
- **Reopens**: a hook suite red for a change to a crate that a guard is built on and neither key names.
