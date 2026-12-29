## The map code switched off (2026-12-16, 477 T651, 477 T697; the GM in 489 request.md, "the map code switched off ...", copied into 477's)

- **Weighed**: keeping the maps' checks up with every process change; switching them off for a while; or moving the process tools out
  to a project of their own now. The 98% is from 477 T651 (`docs/process/MAP_CHECKS_WAIT_ON_SWITCH/measurements/2026-12-16/477-t651-map-split/results.md`).
- **Rejected**: keeping them up: the GM judged one pass of repairs, when the maps are taken up, easier than the upkeep.
- **Rejected**: moving the tools out now: the GM would rather have the process working first.
- **Taken**: `map_crates_left_out`, `map_paths_skipped`, `shared_crates_kept`, `map_text_still_checked` and `skip_named`, as 477 T651's
  inventory of what is map-only drew the line; and `no_record_is_on`, as 477 T697 built it.
- **Reopens**: the GM taking up the maps; a process command that fails because a map crate was skipped; or a check that builds or tests
  a map crate while the switch is off.

## An ident of its own (2026-12-25, 528 T33)

- **Weighed**: which decision owns the switch: `RESEARCH_WAITS_ON_SWITCH`, `CHECK_RUN_AT_LATEST_STAGE`, or an ident of its own. The task's line
  names `VALIDATION_STOPS_APART` alone; its plan section holds this decision beside that one, with the reasons below.
- **Rejected**: `RESEARCH_WAITS_ON_SWITCH`: it refuses a session's start of research, where this leaves crates out of a check; either
  switch may be thrown without weighing the other.
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE`: it says at which stage a check runs, and these run at none for a while.
- **Taken**: this ident, each rule as it was decided. The launcher's suite, which breaks `map_paths_skipped`, is filed as 528 T101.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - since the switch reached the lane, 9 builds of `l7r-mode-a` named in its logs, which
    `map_paths_skipped` says should not run.
- **Reopens**: a rule of the switch found in the code that this card does not hold.

## The launcher's suite asks the switch (2026-12-26, S1691)

- **Weighed**: a further attempt after 477 T697, 528 T33, not enough because the first had make's steps alone ask the switch and the second
  recorded the gap and changed no behavior. For the two cases of `tests/hooks/test-l7r-gate.1.sh` that ran the real `l7r-building-maps`:
  ask the switch before both, run both on a stand-in program, or one of each.
- **Rejected**: the switch before both: the launcher's own choice of program needs no engine, and would go untested while the switch is off.
- **Rejected**: a stand-in for both: the second case reads the real building programs' page, which a stand-in cannot.
- **Taken**: `map_paths_skipped`: the launcher's case on a stand-in, always; the page's case only while the switch
  is on. Run by hand, outside `make`, the switch answers no one, and the page's case is left out with a line saying so.
- **Reopens**: a build of a map program named in the lane's attempt logs after this landed, while the switch is off.

## What holds for any work on hold goes to a decision of the tooling's (2026-12-28, F532.T16)

- **Weighed**: the whole card kept here, or its general rules moved and the names of the maps' crates and steps kept.
- **Rejected**: the whole kept: checks of the tooling cite it, and it stays with the maps when the tooling moves out.
- **Taken**: `no_record_is_on`, `map_text_still_checked` and `skip_named` moved to `HELD_CODE_LEFT_UNCHECKED`, the second as its
  `text_still_checked`; the switch, its state, and the crates and steps it is thrown for stay.
- **Reopens**: a rule here that would hold for another project's work on hold.
