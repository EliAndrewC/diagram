# Performance work - how time and counted work are weighed

Load this file when: you plan, build or review a change whose goal is speed - any performance task, at any tier.

**The questions a speed task answers are in [question-lists/speed-ups.md](question-lists/speed-ups.md)**, which `make task-add ... PERF=1`
or `TYPE="Speed-up"` writes into the task (S1528). The seven that stood on this page are gone; it keeps what they rest on: how time and
counted work are weighed, the shapes of slow code, and the commands. A task filed before 2026-12-25 answers those seven alone. Where each
went in the list: 1 is 1, 2 and 3 there; 2 is 6; 3 is 5; 4 is 10; 5 is 8; 6 is 11; 7 is 9.

**The tools this page first named counted and timed the Python engine and are gone** (`make perf`, `perf-profile`,
`perf-fanout`, `phase-calls`, `perf-ab`; feature 444 T39, the names left the Makefile with feature 449 T223). The
measure for the Rust stages is their counted operations - `make work-budget` (a hamlet stage, 10/20/40/80
households) and `make budget-sheets` (a stage of the building and compound maps, per pool sheet) against their budgets (feature 443) - and a timing is
any before-and-after wall time, read with the host's load beside it. The Tools table below says what is live.

## The sensibility (the GM, 2026-10-27; feature 435)

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.time_is_the_goal -->
- **Time is the goal of every performance change, and never a gate.** Nothing refuses on a timing - not a push, not a task's
  close. A speed-up that says itself that it stands ten times above what it should take is closed as a part, naming the task that goes on
  (`TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next`): what is refused there is the missing name, whatever the figure. A timing depends on the host's load and on which core runs it (not every core here runs at one speed), and waiting
  for a quiet host to measure costs the time the work is meant to save.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.count_refuses -->
- **Counted work is the deterministic measure.** It does not move with load, so it finds where work multiplies (`make
  work-budget`), and `make work-budget-review`, which refuses a push past a stage's accepted count, catches work creeping back.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.timing_two_sided -->
- **Time is evidence, read with judgment.** Compare under similar conditions where it is convenient - before and after
  alternated, best of a few, the spread shown - and read the totality of what was done. Time falling with
  calls confirms the work. Calls falling while time does not, across several comparisons, is a finding: it changes what you
  try next. It is never a failed check, and a single run proves nothing either way. A change under ten lines of code whose count shows
  whole pieces of work gone owes no such comparison (`TIME_THE_GOAL_COUNT_THE_GATE.small_change_counted`; question 8 of
  [speed-ups.md](question-lists/speed-ups.md)).
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.three_times_weighed -->
- **A step has three times: on the busy machine, on a quiet one, and what it should take.** Busy less quiet is the load's, quiet less
  should is the step's own, and what a task is said to save names which of the two it draws on ([quiet-times.md](quiet-times.md)).
- **The GM's words**: better timings are the goal of every performance ticket and never a gate (2026-10-27, `F435/request.md`,
  "Feature 435 - the GM's request, verbatim"); timings are still recorded, and the call counts are what is gated (2026-10-26,
  `F427/request.md`, "4. Decisions on the session's suggestions (2026-10-26)"); no perf review at a landing on main, a slowdown
  flagged with its caveats (`F375/request.md`, "Amendment 5 (2026-10-11, the same later session)"). His separate ruling of
  2026-08-30 stands beside them: a make target's run past its ceiling fails (`TARGET_TIME_RATCHETED`).
- **A feature that touches a generator records the counted work of each stage it changes twice**: before it changes anything, and again
  before it ships (the GM, 2026-08-23; `make work-budget`, `make budget-sheets`). The plan template's table asks it; no check does.
- **The questions keep the steps; they are not the goal.** Answer each honestly; never tick one to have ticked it, and never let one make
  fewer calls a goal in itself.

## The trap this exists to avoid

Fewer calls is not less time. Feature 417's speed lane cut a 40-household roll's calls 38-44% and its time 0-6%, inside a
run spread of up to 1.2 s (an alternating best-of-3 A/B, measured 2026-10-27): much of it inlined helpers and replaced
`min`, `max`, `abs`, `len`, `hypot` and `dict.get` with inline code. That lowers what a profiler counts and barely touches
the time, and it costs readability. Combining functions to lower the count is pointless.

## A cause is tested, not read off a profile

A profile says where the time went, never why. Before you write that a change or a rule is the cause of a slowdown, run the same subject
with that cause removed or disabled, and compare. Feature 230 first wrote that a map's own shape had slowed its web stage, because none of
the new passes showed in the profile; with the suspected rule switched off, the stage fell from 4.70 s to 2.56 s against 1.34 s before, so
most of the growth was the code (`F240/research.md`, R2). Run both legs in worktrees: one lacks the caches and rendered maps the
coordinator's tree holds, so a leg there and a leg here are not alike.

**Use a profile to find where the time is, and two timed runs to see what was saved.** A profiler charges its cost to whatever is called most:
it valued one grid at 3 to 4 s where the runs showed 1.1.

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
- **The same scan run again over ground that has not changed.** One map tried 511,519 seats, 64.6% of them already refused. A memory of
  refusals took it from 21.0 to 14.5 s. Count the share of repeats first: on two maps with 3.1% and none, the same memory ran slower, and
  below about a third it is a loss. It checks that nothing was taken away since, and forgets all when something was.
- **A cache's key made of lengths, counts or an object's identity is a guess about what it holds**, and two such were wrong within a day.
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

**Two versions compared.** No command compares two versions' times for you: alternate the two by hand on the same spec or seeds, take the
best of a few, and give the spread of each and the host's load. Time the old code against itself once: a difference no larger than that
spread shows nothing. Run `make work-budget` on the code before and after; give each version's counts to `make budget-sheets`, which
counts nothing itself. Iterate on one hamlet or a few seeds, and time the wider set once before landing.

(Retired with the Python engine, feature 444 T39: `make phase-calls`, `perf-fanout`, `perf-profile`, `perf-ab` and the
bookends `make perf LABEL=<NNN>-start` / `-end`.)
