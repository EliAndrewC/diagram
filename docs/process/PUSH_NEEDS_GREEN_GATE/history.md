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
- **Reopens**: `GATE_STAMP_OK` on more than 1% of the last 1,000 landed tasks, each escape counted as a task of its own, which makes the
  share an upper bound; or one use with no green gate and no expedite behind it.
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
- **Reopens**: 524 T32 and 524 T33, the two faults found at the conversion: `make page-check` runs nothing since its tests were deleted
  (449 FR-001b, 449 T78), and nothing reads the browser stamp.

## The landing runs the gates named (2026-10-20, 405 T33)

- **Weighed**: a landing was several commands, and a refusal at its end was answered by hand.
- **Taken**: `landing_runs_named`, a part of the one command that lands a task.
- **Reopens**: a landing that runs a gate the push would not have asked for.

## The engine is Rust, and the pool counts (2026-10-31 to 2026-12-17, 444 T19, 449 T224, 477 T697)

- **Weighed**: the engine's area named Python alone while the engine moved to Rust; a change to the pool alone passed `make land` with
  no gate and was refused at the push; and at the end no Python was left under `l7r/` for the pattern to match.
- **Taken**: `unstamped_refused` reads Rust, the building types and the pool's files, and no `.py`. The old rule's "engine Python" is
  engine code of any kind.
- **Reopens**: engine code in a language or a place that the area does not name.

## More than one green content (2026-11-27, 451 T304)

- **Weighed**: whether trees at work together cost each other gates. Measured first, `make hooks-test` ran again in 32 of 37 gates that
  followed another tree's, against 72 of 134 that followed the same tree's.
- **Taken**: `green_keys_kept`, `STAMP_KEEP` at 6.
- **Reopens**: more than 6 trees gating at once, or a stamp that passes content no gate went green on.

## The guards' Rust, and one stamp for all trees (2026-11-29, 464 T65, 464 T75)

- **Weighed**: the guards' area held no Rust, so a guard's module edited alone landed with no suite run: 279 of 1,236 commits in four
  days were of that kind. And the correctness tier's green was worth nothing to the next tree.
- **Taken**: the Rust of the guard and the gate in the area, the 33 to 100 s of a run accepted for it; `one_hooks_stamp`, written by the
  correctness tier under the conditions `stamped_on_green` gives.
- **Rejected**: leaving out Rust files that hold only tests, as a path does not say which the binary compiles; tree-relative names for the
  other areas, a change to landings beyond the task.
- **Reopens**: a tree passed on another's stamp although its content differs.

## The hook tests skipped (2026-12-05, 468 T208, 468 T210)

- **Weighed**: the GM's ruling of that day (`docs/gm-rulings.md`, "Validation skips the hook tests when no hook changed") against 461
  FR-008, by which nothing the gate checks was dropped.
- **Taken**: `hooks_test_skipped`. 468 T208 left the gate's Rust out of the hook paths; 468 T210 put it back the same day with all of
  `scripts/`.
- **Rejected**: a mark at the last green commit in place of the stamp, since `make land` would still have run the suites on a stale one.
- **Reopens**: a red hook suite caused by a change outside the hook paths.
