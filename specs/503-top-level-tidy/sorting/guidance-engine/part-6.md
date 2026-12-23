# The engine guidance, sorted: part 6 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `lessons.md`, `lessons/part-1.md`, `lessons/part-2.md`, `lessons/part-3.md`.

## `docs/guidance/engine/lessons.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-10 | Before another try at a fix, read the shapes failures take | reference | `docs/process/when-a-fix-fails.md` |  |
| 11-17 | The list of parts | dead | - |  |

## `docs/guidance/engine/lessons/part-1.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-13 | Title; the pace of moving coordinates by hand | dead | - |  |
| 15-40 | Two repairs of the field's seams, tried and withdrawn | dead | - | **ruling**: both are repairs of a placed map, which the GM ended on 2026-10-24 |
| 42-68 | Two shapes of a wrong finding: the instrument cannot tell, or the cause is misnamed; name the commit measured | reference | `docs/process/when-a-fix-fails.md` |  |
| 70-83 | Seven tries at the caption's seat | dead | - | Python code |
| 84-86 | A measurement taken on an uncommitted edit is worth nothing: commit, then measure | reference | `docs/process/when-a-fix-fails.md` |  |
| 87-114 | What landed, and the third wrong claim | dead | - | Python code |
| 116-119 | After an edit, see the string in the file, the commit, and the file in its diffstat | reference | `docs/process/when-a-fix-fails.md` |  |
| 121-125 | Log the real list of candidates before pulling another lever | reference | `docs/process/when-a-fix-fails.md` |  |
| 127-145 | The caption's cause and its result | dead | - | Python code |
| 147-180 | A true narrow fact raised to a broad claim: five cases and the remedies | reference | `docs/process/when-a-fix-fails.md` |  |
| 182-200 | Build the smaller set from the larger; do not assert it | reference | `docs/process/when-a-fix-fails.md` |  |
| 202-209 | Try an instrument on cases whose answer is known | decision, new | `CHECK_PROVEN_TO_FIRE` |  |

## `docs/guidance/engine/lessons/part-2.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-18 | Title; the serial roll behind a gate that seemed to hang | dead | - | the pytest suite |
| 20-26 | How the harness ends a long gate, and `setsid` | dead | - | **ruling**: `setsid` is refused by `NO_POLLING.untracked_runs` |
| 26-27 | An empty record after a run means it never finished | reference | `docs/process/when-a-fix-fails.md` |  |
| 29-33 | Expected failures pinned so the gate ends | dead | - | **ruling**: failures excused by a pin; no known regression stands |
| 35-49 | A pass tuned on one map is a guess until the cohort has run | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 52-67 | A repair's threshold and its check's | dead | - | **ruling**: advice on a repair, which the GM ended on 2026-10-24 |
| 69-73 | A rule asked once, before later passes change the thing | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 75-87 | The router's real clearance is wider than the one it was given; sample along a way | reference | `rust/parked/CLAUDE.md` |  |
| 89-92 | When a placer refuses, probe the geometry it was given | reference | `docs/process/when-a-fix-fails.md` |  |
| 94-114 | Two levers on the Python tests | dead | - |  |
| 117-142 | A new top folder: search for lists of folder names first | reference | the root `CLAUDE.md`, "Folders", one line | whoever adds a folder reads there; the two lists it tells of were Python |
| 144-158 | A check's own message was wrong about what it saw; count what it reads | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 160-164 | Lead-in to the twelve lessons | dead | - |  |
| 165-168 | A clearance from a house's center counts its own parts | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 169-172 | A density on a shrinking extent hides a collapse; measure what survived | reference | `docs/process/when-a-fix-fails.md` |  |
| 173-175 | A check looser than the clearance joins what the ink does not | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 176-178 | Clearance does not fall steadily: list every candidate | reference | `docs/process/when-a-fix-fails.md` |  |
| 180-185 | A placer judges by the gate's own measure, where the geometry is final | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 186-187 | Patch the name the caller resolves | dead | - | Python's imports |
| 188-189 | When a reconstruction disagrees with the engine, print from inside it | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 191-194 | A bar above what the ground offers; a cheap test whose refusals cost a search | reference | `docs/process/performance-checklist.md` |  |
| 195-197 | A hash of the place suits a thing's look, not a rate | reference | `rust/parked/CLAUDE.md` |  |
| 199-203 | Water, fields, houses, then every lane | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 205-214 | What the change of order taught the stages | reference | `rust/parked/CLAUDE.md` |  |
| 215-218 | Nearness, not crossing, is the question about a house; measure from both shapes | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 219-220 | The track comes before the wells | decision, new | `PLACEMENT_STAGE_ORDER` |  |

## `docs/guidance/engine/lessons/part-3.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-6 | Title and lead-in | dead | - |  |
| 7-10 | A probe measures what will be drawn | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 11-14 | A fallback keeps the least bad candidate | dead | - | **ruling**: "least bad" is over; nothing fits means more room (2026-10-12) |
| 15-21 | A filter that refuses everything decides nothing; assert that it accepts something | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 22-25 | The number that is wrong is rarely the one that fails | reference | `docs/process/when-a-fix-fails.md` |  |
