A performance change carried a measurement from before it and one from after it (RETIRED)

RETIRED 2026-11-07: nothing refuses on this any more, and no ident replaced it.

- `both_bookends`: a performance change carried one measurement taken before its first edit and one taken after its last.
  `make perf-gate`, run by `make done FULL=1`, held it: with no measurement from before, the run failed; the one from after
  it took itself. How much slower the pair showed the change to be refused nothing; it was flagged. It had no escape. A missing
  first measurement was taken late, in a worktree at the commit before the change.

**Now**: record the counted work before and after, as `docs/process/performance-checklist.md` asks. What a push is refused on is
`TIME_THE_GOAL_COUNT_THE_GATE`'s.
