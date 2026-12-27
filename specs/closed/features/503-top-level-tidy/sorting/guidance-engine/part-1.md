# The engine guidance, sorted: part 1 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `CLAUDE.md`, `loop.md`, `decisions.md`, `cache.md`.

## `docs/guidance/engine/CLAUDE.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-17 | The folder's index: which file to open before which work | dead | - | an index of files that go |

## `docs/guidance/engine/loop.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-9 | Title, when to load, pointers | dead | - | `scripts/measure/gatecost.py` is gone |
| 10-18 | Run against the one map that shows the defect; the three commands | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 19-24 | What `make map` draws and prints; a whole-pool run is never a step before the gate | reference | `rust/gate/crates/pool/cache.md` |  |
| 26-27 | Score a speed change by timing one map against HEAD, never by the gate's total | decision, new | `TIME_THE_GOAL_COUNT_THE_GATE` | **ruling**: a timing refuses nothing (the GM, 2026-10-26 and 27, features 427 and 435); it stays as evidence, time being the goal |
| 27-28 | Never the whole suite as the first check of an engine change: 17 minutes for what one map shows in about 6 s | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 30-45 | A generator feature: the reference settlement, then the pool; a reference map a tier; one command; one artifact a knob value; one verification a batch | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 47-50 | Never run again what a green gate just ran | decision, joins | `EXPENSIVE_RUN_NOT_REPEATED` |  |
| 51-54 | No test beside the running gate, and the false red it gave | decision, joins | `GATE_PREFLIGHT_FIRST.tree_still` |  |
| 56-62 | Never poll a background command; keep its exit code real | decision, joins | `NO_POLLING` |  |
| 64-68 | Before the gate, the whole affected test file, not a `-k` subset | decision, joins | `GATE_RUNS_WHOLE_SUITE` | waits; the guard's `-k` half went with pytest |
| 70-74 | The ladder: quick, the touched files, the gate once | decision, joins | `EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence` | `make test-file` is gone |
| 76-88 | A probe fails fast, a survey reports every failure; the gate reports all | decision, joins | `GATE_RUNS_WHOLE_SUITE` | waits |
| 90-95 | Tests that a change surely breaks are updated in the same edit | dead | - | its case is Python's `settlement/`; `l7r/diagram/CLAUDE.md` holds the rule |
| 97-103 | A new placement rule: one dry run over every map, each candidate rule printed beside the others | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 103-104 | Every overlap question is asked in both directions, by one shared function | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 106-111 | The paired gate: the gate and the map review start together | decision, joins | `REVIEW_ON_GREEN_GATE` | waits; **ruling**: "refuses either alone" is over; the gate runs as typed since 2026-10-12 |
| 113-121 | The push: the staged tiers and the gated route | dead | - | a second copy of `docs/process/worktrees.md` |

## `docs/guidance/engine/decisions.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-7 | Title, when to load, where it was split from | dead | - |  |
| 8-27 | The marsh that spanned the canvas: a width nobody decided, a reason nobody found | reference | `TASK_APPROACH_ANSWERED`, its reasons | waits |
| 29-35 | Before building on a property of the engine, ask whether anyone decided it; suspect an extent taken from the canvas | decision, joins | `TASK_APPROACH_ANSWERED` | waits |
| 37-48 | A decision left open carries a sketch: where, what holds it, what is left out | decision, joins | `PLAN_LINTED_BEFORE_REVIEW`, a new rule of it, `open_decision_sketched` | nothing asks for the sketch today: `deferral_formed` asks why and where filed; the question is written with the rule |
| 50-55 | Do not ask the GM what the record answers | dead | - | a pointer; the rule stands in the research doctrine |
| 57-72 | Parallel lanes never meet: a knob one of whose forms could not work | reference | `ONE_MAP_PROVEN_BEFORE_MANY`, its reasons |  |
| 74-79 | Each value of a knob is shown to do the job | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 80-82 | Read the source's sentence again, whole, when a form taken from it misbehaves | reference | `docs/process/when-a-fix-fails.md` |  |

## `docs/guidance/engine/cache.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-11 | Title, and the cache's one driver, `make map` | reference | `rust/gate/crates/pool/cache.md` |  |
| 11-15 | The Python files it replaced | dead | - | a list of deleted files |
| 15-21 | Which engine draws which kind of map; the three commands | reference | `rust/gate/crates/pool/cache.md` |  |
| 23-31 | Ask the one pool walk; no reader globs the pool for itself | decision, new | `POOL_SHAPE_ASKED_OF_WALK` |  |
| 31-32 | `pool/index.html` is written from the walk | reference | `rust/gate/crates/pool/cache.md` |  |
| 34-41 | `make render-sync`: where it runs and its three steps | reference | `rust/gate/crates/pool/cache.md` |  |
| 41-43 | A map that fails stops neither the index nor the site | decision, new | `FAILED_MAP_STOPS_NO_OTHER` |  |
| 43-47 | What the Python render cache did that nothing does now | dead | - |  |
| 49-58 | What draws a map again: its spec, every file read or missed, the engine's binary, the fonts, the picture switch | decision, new | `MAP_CACHE_SERVES_NO_STALE_MAP` | **mode**: lines 54 and 57 |
| 60-76 | How no stale map is served: one read table, reads held against the engine's start, published whole, one run at a time | decision, new | `MAP_CACHE_SERVES_NO_STALE_MAP` |  |
| 78-81 | What the cache cannot see: a file put back with its old times, a library loaded at run time | reference | `rust/gate/crates/pool/cache.md` |  |
| 82-84 | Every read an engine makes is reported through `reads::note`; one that is not serves a stale map; the audit for it | decision, new | `MAP_CACHE_SERVES_NO_STALE_MAP`, held by a question for a new read | **mode**: line 82; the audit, `strace`, cannot be run in this container (`PTRACE_TRACEME: Operation not permitted`, 2026-12-23) |
| 86-91 | The trap: a miss rebuilds the entry, so a trial starts from `CACHED` | reference | `rust/gate/crates/pool/cache.md` |  |
| 93-96 | Its counted work and what holds it | reference | `rust/gate/crates/pool/cache.md` |  |
