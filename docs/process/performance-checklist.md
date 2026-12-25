# Performance work - the checklist
<!-- PROCESS: GUESS -->

Load this file when: you plan, build or review a change whose goal is speed - any performance task, at any tier.

**The tools this checklist first named counted and timed the Python engine and are gone** (`make perf`, `perf-profile`,
`perf-fanout`, `phase-calls`, `perf-ab`; feature 444 T39, the names left the Makefile with feature 449 T223). The questions
stand; the measure for the Rust stages is their counted operations - `make work-budget` (a hamlet stage, 10/20/40/80
households) and `make budget-sheets` (a stage of the building and compound maps, per pool sheet) against their budgets (feature 443) - and a timing is
any before-and-after wall time, read with the host's load beside it. The Tools table below says what is live.

## The sensibility (the GM, 2026-10-27; feature 435)

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.time_is_the_goal -->
- **Time is the goal of every performance change, and never a gate.** Nothing refuses on a timing - not a push, not a task's
  close. A timing depends on the host's load and on which core runs it (not every core here runs at one speed), and waiting
  for a quiet host to measure costs the time the work is meant to save.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.count_refuses -->
- **Counted work is the deterministic measure.** It does not move with load, so it finds where work multiplies (`make
  work-budget`), and `make work-budget-review`, which refuses a push past a stage's accepted count, catches work creeping back.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.timing_two_sided -->
- **Time is evidence, read with judgment.** Compare under similar conditions where it is convenient - before and after
  alternated, best of a few, the spread shown - and read the totality of what was done. Time falling with
  calls confirms the work. Calls falling while time does not, across several comparisons, is a finding: it changes what you
  try next. It is never a failed check, and a single run proves nothing either way.
- **The GM's words**: "timings are not a gate, but improving timings is the goal of any performance improvement ticket" (2026-10-27,
  feature 435); "keep recording the timings, but completely stop using timings as a gate on anything ... the call counts themselves
  are the thing that we are gating on, because as you say, that is consistent" (2026-10-26, feature 427 T03); "we don't actually do the
  perf review as part of our normal process for landing on main. We flag it if it looks like it is getting slower with the usual
  caveats about maybe it's just under load ... it doesn't need to be a gate anymore" (2026-10-11, feature 375 amendment 5). His
  separate ruling of 2026-08-30 stands beside them: a make target's run past its ceiling fails (`TARGET_TIME_RATCHETED`).
- **A feature that touches a generator records the counted work of each stage it changes twice**: before it changes anything, and again
  before it ships (the GM, 2026-08-23; `make work-budget`, `make budget-sheets`). The plan template's table asks it; no check does.
- **This checklist keeps the steps; it is not the goal.** Each item is a question a good performance change answers. Answer
  it honestly; never tick it to have ticked it, and never let an item make fewer calls a goal in itself.

## The trap this exists to avoid

Fewer calls is not less time. Feature 417's speed lane cut a 40-household roll's calls 38-44% and its time 0-6%, inside a
run spread of up to 1.2 s (an alternating best-of-3 A/B, measured 2026-10-27): much of it inlined helpers and replaced
`min`, `max`, `abs`, `len`, `hypot` and `dict.get` with inline code. That lowers what a profiler counts and barely touches
the time, and it costs readability. Combining functions to lower the count is pointless.

## The questions (answer each in the task's plan, in a sentence or two)

1. **Where does the time go, and does anything wait on it?** (the GM, 2026-12-23, RN-243) Say of each figure whether the work
   waits on it, it runs beside the work, or that was not measured; rank by the first and never add the kinds. Minutes cut from what
   runs beside the work save no time, though they may save memory, CPU or tokens. Then, not only the calls: the wall time of the
   roll (`make hamlet`, `make cohort`) beside each hamlet stage's counted operations and their growth (`make work-budget`), or a map
   sheet's counts, which you give, against its budget (`make budget-sheets`). Name the stage and the loop.
2. **Does the change remove work, or only move it?**
   - Removes work: fewer candidates tried, a cheap screen before an expensive test, a result kept instead of computed again, an
     index asked instead of a scan, an early stop, a better algorithm.
   - Only moves work: a helper inlined, functions merged, a builtin replaced by inline code, a `.get` replaced by a subscript.
     Never the goal. Do it only where the time evidence shows a gain worth its cost in readability.
3. **What do you expect it to save, and why?** In time, before building: a share of the stage's profiled time, not a count.
4. **How does the work grow with the settlement?** The stage's exponent in `make work-budget` (10 to 80 households now;
   hundreds and thousands of buildings in a walled city later). Work that grows faster than what is placed is what will hurt
   at city scale - say whether this change bends that curve.
5. **What did the before and after show, and under what conditions?** Counted operations (exact: `make work-budget` for a hamlet
   stage, run on the code before and after; for a stage of the building and compound maps, each version's counts given to
   `make budget-sheets`, which compares them with the budget and counts nothing itself) and wall time
   (`make hamlet SPEC=<spec>` or `make cohort N=<n> SEED=<first>`, the same spec or seeds on both), stated as evidence, not as a
   pass. No command compares two versions' times for you: alternate the two by hand, take the best of a few, and give the spread
   of each and the host's load. Time the old code against itself once: a difference no larger than that spread shows nothing.
   Iterate on one hamlet or a few seeds, and time the wider set once before landing.
6. **Did any map move, and does it still keep the research?** Speed work may move maps (the GM, 2026-10-18); hold them to the
   rules and the research claims, never to identical output.
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.declined_recorded -->
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.same_landing -->
7. **What was decided, and where is it recorded?** (the GM, 2026-11-26, `specs/503-top-level-tidy/rulings-2026-11-26/part-2.md`, "A decision is recorded where it is made (2026-11-26)".) Whichever way it went - adopted, declined, or left for more data - the decision has its entry
   in `docs/process/process-decisions.md` (the question, the GM's words if he decided it, the measurement with its date and command,
   the alternatives weighed, and its falsifier: what would reopen it) or a `docs/process/audits/` entry (`kind: adopted` or
   `declined`), written in the same landing as the measurement. An option DECLINED is recorded the same way as one adopted;
   a measurement saved under `docs/records/measurements/` with no entry naming it is unfinished work, and the push refuses it
   (451 T320: the `audit-register` row). The plan template asks it of every task (`**Decided by a measurement?**`), and of a
   `[perf]` task as its checklist's question 7.
   This holds for a tooling or process tweak as for engine speed work.

## Shapes to look for

Each cost a pass over a slow stage to learn. What a check or a placer owes its scans is `docs/process/OVERLAP_SCAN_INDEXED_ONCE/`.

- **The scan inside a chosen shape.** An index picks the outline, and then every edge of it is walked for each candidate. Put the edges of
  a long outline in a grid too.
- **An index standing unused beside the scan.** Look at every caller for the one that passes none, and search a file for distance and
  crossing tests inside a loop over candidates. Use one grid for a scatter, not one for each kind of obstacle, and share an index by what
  it holds.
- **A search with a shape you can predict.** Work out the answer from the curve, try the far end once, and stop when what is left is
  narrower than what is being placed.
- **A generate-and-test search for a seat.** Start from the ground that is free, ask the cheapest exact question first and the dearest, a
  route, last, and settle a seat when it is offered.
- **A search that seldom succeeds.** The lever is the room it searches in, not its order (`docs/process/ROOM_GIVEN_BEFORE_PACKING/`). A bar
  above what the ground offers makes it try everything.
- **A cheap test whose refusals each cost another search.** It shows as nothing in a profile. Time the stage with the test forced true.
- **A check called far too often may be a wrong answer**, not a slow one.
- **The same result worked out twice.** Judge what was added against a kept account of what stands, and build once what does not change.
- **A memo whose key reads everything is the scan it was meant to save.** Key it on a version the registry counts up at each write, and
  have the tests work the full key out again at each hit, so a write that forgot to count is caught. An index keyed by a value the caller
  varies is an index for each value.
- **A search for the nearest.** Take the candidates in widening bands and stop when no nearer one can win.
- **An index is not free.** Measure it against the scan, and count the work beneath a function's entry as well as its calls: a named count
  that falls while the total stands is work that moved.

## Tools

| question | command |
|---|---|
| a hamlet stage's counted operations at 10/20/40/80 households, against its budget | `make work-budget` (`WRITE=1` replaces `docs/generated/work-budget.md`) |
| the counted operations, per pool sheet, of a stage of the building and compound maps, against its per-sheet budget | `make budget-sheets PHASE=<stage> COUNTS="<sheet>=<ops> ..."` |
| one hamlet rolled, its wall time printed | `make hamlet SPEC=pool/hamlets/<name>/<name>.spec.json` |
| N seeds through the Rust driver, the time taken | `make cohort N=<n> SEED=<first>` |

(Retired with the Python engine, feature 444 T39: `make phase-calls`, `perf-fanout`, `perf-profile`, `perf-ab` and the
bookends `make perf LABEL=<NNN>-start` / `-end`.)
