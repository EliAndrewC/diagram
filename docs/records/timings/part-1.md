# `/diagram` iteration timings - part 1 of 3

Part 1 of [timings.md](../timings.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T38).

## How to read it

- **Wall clock, on this container.** The context line records cpus / python / resvg / commit,
  because a container rebuild moves all of these and the timings with them. Compare rows measured on
  the same context; across a rebuild, treat a jump as unexplained until proven otherwise.
- **`full_gate` drifts upward for honest reasons.** It carries every unit test in the project (2,863
  at last count) and grows as rules are added. A rise there is not automatically a regression - but
  it IS a budget, and when it stops fitting in the pause between turns it needs work regardless of
  whose fault it is.
- **Score a performance change on the ONE benchmark it targets**, not on `full_gate`.
- A benchmark that FAILED is recorded and marked. A timing measured off a broken tree is worse than
  no timing.

## What the first breakdown showed (2026-08-15)

The point of recording parts rather than totals, immediately borne out - three of these four are
things nobody would have guessed from the totals alone.

- **The gate is not the cost; generation is.** On the inner loop, all 189 checks run in **0.7 s (5%)**
  while composing and drawing the map takes **11.6 s (82%)**. Optimizing the validator cannot help.
  This also means checks are nearly free to ADD, which is the opposite of the assumption that has
  been quietly shaping how carefully we ration them.
- **`full_gate` is 99% pytest.** Lint, format and typecheck together are **1.8 s** of a 4 min 15 s
  gate. Any work on gate speed is work on the test suite, full stop - and conversely, after a
  change that touches no covered module, the three cheap phases can be run alone for 1.8 s instead
  of re-running the whole gate.
- **Cohorts run serially, and that is the biggest available win.** 24 maps at 12.4 s each is 5
  minutes of wall clock on a 22-cpu box that sits idle for all of it. The same work fanned out
  should land near 40 s. This is the verification loop of every future conversion, so it gets slower
  and more central as the migration proceeds. NOT DONE - flagged here as the first thing to reach for
  when we turn to efficiency. **(DONE same day: `cohort_audit.py` and `regen.py` now fan out across
  worker processes - cpus minus 2 by default, `--jobs 1` for serial. Safe because a map is a pure
  function of its spec, verified by diffing parallel against serial output. Measured in the next
  ledger block; a fanned-out loop's floor is its single slowest map.)**
- **The gen cache is earning its keep**: the heaviest hand-authored map costs **15.5 s** cold and
  **1.3 s** warm, a 12x saving on every regeneration that did not need to happen.

## What we are watching

- **`hamlet_gen_gate` must stay in the tens of seconds.** The whole scripted-generation migration is
  premised on it. If it reaches minutes, the central claim is gone.
- **`full_gate` grows for honest reasons** - it carries every unit test in the project and grows as
  rules are added. Treat it as a budget, not a score. It reached 4 min 15 s while the engine's
  CLAUDE.md still described it as "~2 to 2.5 minutes" (2026-08-08); nobody was wrong, nobody
  re-measured, and that drift is why this ledger exists.
- **Every conversion adds maps to sweep and checks to run.** These numbers only go up as the
  migration proceeds, so the budget has to be watched on the way rather than rediscovered at the top.

---

