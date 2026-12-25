# The engine guidance, sorted: part 5 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `rust-tooling.md`, `rust-tooling/proven.md`, `performance.md`, `performance/part-1.md`, `performance/part-2.md`, `performance/part-3.md`.

## `docs/guidance/engine/rust-tooling.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-5 | Title and when to load | reference | `rust/gate/crates/checks/rust-tooling.md` |  |
| 6-10 | The shape assumed: Rust phases inside a Python program | dead | - | the Python is gone |
| 12-15 | What `make rust-tooling` lists and refuses | reference | `rust/gate/crates/checks/rust-tooling.md` |  |
| 15-17 | What was proven before the first Rust phase landed | dead | - | landed |
| 19-50 | The table: 30 checks, what each was and became | reference | `rust/gate/crates/checks/rust-tooling.md` | data its check reads; many keys name files that are gone; **mode**: line 45 |
| 52-54 | Where the proven rows are | reference | `rust/gate/crates/checks/rust-tooling.md` |  |

## `docs/guidance/engine/rust-tooling/proven.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-5 | Title and when to load | reference | `rust/gate/crates/checks/rust-tooling.md` |  |
| 6-9 | How a row was proven | dead | - | its test file is gone |
| 11-33 | The table of proven rows | reference | `rust/gate/crates/checks/rust-tooling.md` | data its check reads |
| 35-44 | What was not proven yet | dead | - | nothing is left in it |

## `docs/guidance/engine/performance.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-15 | Title and the list of parts | dead | - |  |

## `docs/guidance/engine/performance/part-1.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-20 | Maps may change for speed; output is held to the rules, never to being identical | decision, joins | `DEFECT_IS_WRONG_OUTCOME.difference_stands` | question 6 of `docs/process/performance-checklist.md` asks it too |
| 20-22 | A check is not made coarser | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` |  |
| 24-28 | Memory was bought with time on purpose; undoing it is put to the GM | decision, new | `RENDER_TIME_TRADED_FOR_MEMORY` |  |
| 30-36 | The table of trades | decision, new | `RENDER_TIME_TRADED_FOR_MEMORY` | rows 33, 34 and 36 describe what is gone |
| 38-44 | What was measured, and the levers not taken | reference | `RENDER_TIME_TRADED_FOR_MEMORY`, its reasons |  |
| 46-50 | The cap on renderers at once | decision, new | `RENDER_TIME_TRADED_FOR_MEMORY` |  |
| 50-52 | The stitch's encoding and the site's pages | dead | - | both rebuilt in Rust since |
| 54-69 | The first shape: a scan, for each candidate, of what does not change | reference | `docs/process/performance-checklist.md` | **ruling**: "Never coarsen" is over for a placer since 2026-09-30 |
| 71-81 | An overlap check is done in its efficient form: one index, asked for each candidate; no check or agent holds it, as the GM chose | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` |  |
| 82-84 | The windbreak's case | reference | `OVERLAP_SCAN_INDEXED_ONCE`, its reasons |  |
| 86-106 | The second shape: the same scan run again over ground that has not changed | reference | `docs/process/performance-checklist.md` | **ruling**: lines 99 to 101 call any drift a fault; that ended on 2026-11-18 |
| 108-111 | Two levers not taken in the Python engine | dead | - |  |
| 113-117 | Trust the two timed runs, not the profile's seconds | reference | `docs/process/performance-checklist.md` | **ruling**: it says `git stash`; the baseline is a detached tree |
| 119-121 | A run that hangs is probably slow: profile before bisecting | reference | `docs/process/when-a-fix-fails.md` |  |
| 123-129 | A cache's key is a guess about content; prefer a registry that counts its versions | reference | `docs/process/performance-checklist.md` |  |
| 131-163 | The time budgets of the Python generators | dead | - | marked retired in the text |
| 164-169 | An override set in the environment never silences the guard's own test, which clears it for itself | decision, new | `CHECK_PROVEN_TO_FIRE` | the budgets are gone; guards with overrides are not |
| 171-194 | The lane router's case | reference | `rust/parked/CLAUDE.md` | ported and parked: `rust/parked/src/ways/route.rs`; for whoever takes the stage up |

## `docs/guidance/engine/performance/part-2.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-15 | The Python checks that were slow | dead | - |  |
| 17-24 | The index prunes and never decides, in a check | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` |  |
| 26-27 | A check made faster gives the same verdict on every input | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` | a check alone; a placer may draw another map |
| 29-37 | A box far off the canvas filled the memory | reference | `OVERLAP_SCAN_INDEXED_ONCE`, its reasons |  |
| 39-47 | Clamp the box when a thing is entered and when it is asked | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` |  |
| 49-51 | The Python test that held it | dead | - |  |
| 53-57 | Time is the goal and calls the measure | decision, new | `TIME_THE_GOAL_COUNT_THE_GATE` |  |
| 59-76 | The call counts at the push | dead | - | marked retired in the text; **mode**: line 66 |
| 78-115 | The timing bands and the `perf-audit` agent | dead | - | the targets are gone |
| 117-128 | The ring itself scanned: index its edges | reference | `docs/process/performance-checklist.md` |  |
| 130-134 | A solver that repeats: predict, probe the end once, stop when narrow | reference | `docs/process/performance-checklist.md` |  |
| 136-147 | The third shape: an index beside the scan that does not use it | reference | `docs/process/performance-checklist.md` |  |
| 149-157 | The table of what each change bought | dead | - | Python stages |
| 159-168 | An index built and not asked is none; one grid a scatter | reference | `docs/process/performance-checklist.md` |  |
| 169-178 | Exactness kept there, and what was left | dead | - | the first is said in `DEFECT_IS_WRONG_OUTCOME.difference_stands`; the rest is Python's |

## `docs/guidance/engine/performance/part-3.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-13 | Answer from the free ground; compute nothing twice | reference | `docs/process/performance-checklist.md` |  |
| 14-15 | Parse the engine once a process | dead | - | Python tests |
| 16-24 | A check called too often may be a wrong answer; a memo's key costs; share by content; count beneath the entry | reference | `docs/process/performance-checklist.md` |  |
| 25-31 | Pricing numpy, sampling Python's stack, painting with PIL | dead | - |  |
| 32-36 | Cheapest question first, the route last; an index is not free | reference | `docs/process/performance-checklist.md` |  |
| 37-38 | A lever is kept after the whole pool passes | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 38-40 | Judge one lever at a time; "whatever is left" passes when the thing is deleted | reference | `docs/process/when-a-fix-fails.md` |  |
| 41-42 | The cost of a finished-map test is its roll | dead | - | the Python roll's |
| 42 | No wall-clock seconds in a map's record, or every drawing rewrites every map | decision, new | `COMMITTED_MAP_FILES_STEADY` |  |
| 43-45 | The live instruments | dead | - | the instruments are gone |
| 47-53 | How feature 387 was measured | dead | - |  |
| 55-71 | Judge the addition; build once; order a search by a lower bound | reference | `docs/process/performance-checklist.md` |  |
| 72-81 | What did not move, and what amendment 1 bought | dead | - | the Python ways and wells |
| 82-86 | Counts fell and the seconds did not | reference | `TIME_THE_GOAL_COUNT_THE_GATE`, its reasons |  |
| 88-101 | What the Python gate's memory was | dead | - |  |
| 103-111 | Levers withdrawn from the Python memos and scatters | dead | - |  |
| 112-126 | Levers withdrawn from the seating, the routes and the lanes | reference | `rust/parked/CLAUDE.md` | for whoever takes up a parked stage |
| 127-128 | The render levers | dead | - | `RENDER_TIME_TRADED_FOR_MEMORY`'s table holds them |
| 129-131 | Lanes before the houses, declined by the GM | decision, new | `PLACEMENT_STAGE_ORDER` |  |
