## Two runs take turns in a target directory (2026-11-20, 451 T23)

- **Weighed**: two builders' checks left to run at once in one tree's target directory, or one lock a directory, the second run waiting.
- **Rejected**: left at once: a `make static` beside another builder's cargo failed on corrupt or missing coverage profiles in seven
  crates, and 2 of 12 pairs run together on purpose failed so (commit 5e01eae1ef).
- **Taken**: `checks_take_turns`, `run_is_outermost_make` and `wait_bounded`: 0 of 12 pairs failed under it (the same commit), at 2.2 ms a
  call, the median of 60 alternating runs (451 T23's plan section, in
  `specs/451-time-retro-and-efficiency/archive/plan-done/031-T23-T247.md`).
- **Reopens**: a check red on a coverage profile that another run wrote or removed. Set here, no source giving a trigger.

## A second copy of a run is refused (2026-12-12, 477 T402)

- **Weighed**: the lock held for a whole run, or a second run of the same command refused, naming the first.
- **Rejected**: the lock held for a whole run: it would keep the directory for as long as a long `make` lives that ran one check, and a run
  that waits on a child it set apart, a run of its own, would deadlock on it (`l7r-reports/477-T402.md` in the shared git directory).
- **Taken**: `second_same_run_refused`. Two `make builder-checks` of one tree had crept through each other for over 8 minutes and were
  both killed as a deadlock, as the task's line still calls it; the builder's transcript showed the two taking turns (the same report).
- **Reopens**: two runs of one tree killed as a deadlock again. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T34)

- **Weighed**: which decision owns the run lock, cited by none until now: a standing one, or one of its own.
- **Rejected**: `COMPILER_PLACES_SHARED`: it shares compilers out over the machine, and this lock keeps one tree's files whole, whatever
  compiles. Its `no_place_held_idle` waits on cargo's own lock of the directory, a different one.
- **Rejected**: `CHECK_OUTLIVES_ITS_CALL`: it joins a builder's repeated call to the run under way, for a few targets, before any `make`
  starts; this one stands under every run, and refuses.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it says what a coverage run must show, not when it may write.
- **Rejected**: `COMMITS_TAKE_TURNS_IN_A_TREE`: its turn is on a tree's commits, so that none is lost.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-56-21Z/` - 97 waits on another run's check, 36 second copies refused, 19 of them
    `make builder-checks`, and 1 check refused at the ceiling, in the transcripts of 2026-12-12 to 2026-12-25.
- **Reopens**: a rule on who may write a target directory found in the code that this card does not hold.
