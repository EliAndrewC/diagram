# The engine guidance, sorted: part 2 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `gate.md`, `diagnostics.md`.

## `docs/guidance/engine/gate.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-10 | Title, when to load, the note that the Python engine is gone | dead | - |  |
| 12-21 | Nothing audits a finished map: a check that fires names a fault in the placer, mended there | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 23-33 | Where a rule goes: the placer's unit test, the finished map's check, a static test, a recorded drop | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 35-37 | A found defect becomes the placer's unit test first; a finished-map check only where a later stage can undo the placer | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 39-40 | A kept check is shown to fire on a map broken in one place | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 42-45 | The ledger of the 142 retired rules | reference | `MAP_RULE_KEPT_BY_ITS_PLACER`, its history |  |
| 47-52 | Why a finished-map rule became its placer's guarantee | reference | `MAP_RULE_KEPT_BY_ITS_PLACER`, its reasons |  |
| 54-58 | A map is built once; no second roll | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 59-62 | One predicate a rule, asked by the placer and by the check | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 62-68 | Where the Python engine kept those predicates | dead | - |  |
| 69-71 | Every footprint goes through one registry, which refuses what may not overlap | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 72-73 | The Python engine's last pass over the lanes | dead | - | the text calls it no model |
| 74-78 | The 84 finished-map tests retired, and why one is kept | reference | `MAP_RULE_KEPT_BY_ITS_PLACER`, its history |  |
| 79-82 | The acceptance sweep of feature 287 | dead | - | its harness and target are gone |
| 84-85 | A new rule about how a thing is placed goes to its placer, with a unit test | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 87-91 | A hand-drawn plan is different: a person places it, so checks of the finished sheet stay | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` | **mode**: lines 87, 89 and 92 |
| 91-93 | Its review by `building-review` and `size-audit` | decision, joins | `REVIEW_OWED_ON_OCCASION` | **ruling**: "before any plan ships"; owed on occasion alone |
| 93-95 | The frozen bad sheets are kept, each a defect the review must catch | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 95-96 | A building type that gains a generator moves its rules to that generator's tests | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` | two compounds have one now |
| 98-102 | Lead-in to the lessons | dead | - |  |
| 104-111 | A rule that never runs looks like one that passes | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 112-118 | A test whose list of subjects is empty passes; assert what was found first | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 119-123 | A threshold set against the generator goes blind with it | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 125-127 | Where a rule needs a declaration, assert the declaration | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 129-141 | An absolute path in a test's filter switched the test off; a census asserts it found something | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 143-156 | The placer and its test read one source; a rule that must be restated is restated exactly | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 158-163 | Measure what the rule measures: gaps from footprints, never centers or an average | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 165-170 | Units and signs are measured and recorded where they are needed, never guessed | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` | one section with 158-163, "measure what the rule measures" |
| 172-178 | A rule about direction is tested at several falls, or it passes at one alone | decision, new | `CHECK_PROVEN_TO_FIRE` |  |
| 180-185 | Search the record for a placer caught out before saying it guarantees something | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 187-195 | The pinned cohort failure that had been mended | dead | - | `COHORT_BASELINE` went with the Python engine |
| 197-202 | Waivers of a map's rules are gone | dead | - |  |
| 204-209 | An exception is written with its reason and its cost | decision, joins | `GM_REVIEW_AFTER_LANDING` | waits |
| 211-224 | What `make done` ran then and runs now | dead | - | the Makefile's `done` line says it; the rest is the Python gate |
| 226-228 | A crate's last green result stands until what it reads moves | decision, joins | `COVERAGE_FLOOR_FULL.clean_result_stands` |  |
| 230-236 | The Python gate's incremental form | dead | - |  |

## `docs/guidance/engine/diagnostics.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-6 | Title and when to load | dead | - |  |
| 7-21 | Ask the engine for a seat, `open_seat` | dead | - | the function went with the Python engine; `l7r/diagram/tools/CLAUDE.md` 38, 42 and 46-47 still send the reader to it: corrected in the same move |
| 23-39 | Ask who placed a thing, `why_placed.py` | dead | - | the tool is gone; the same lines of `l7r/diagram/tools/CLAUDE.md` name it: corrected in the same move |
| 41-44 | A diagnostic reads the real predicate's answer and never states the rule again | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 46-48 | Two notes on reading `why-placed` | dead | - | the tool is gone |
| 50-60 | Siting under many rules: ask the checker; a cheap pass may rank and never refuse | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` | its example tool is gone |
| 62-65 | A difference from a baseline cannot see a rule the baseline already breaks | reference | `docs/process/when-a-fix-fails.md` |  |
| 67-75 | Read geometry from the drawn map's file, not by running generators again | dead | - | `docs/process/iteration-loop.md` has it; the figures are Python's |
| 77-86 | Crop every region in one call and look at them together | decision, joins | `TOOL_CALLS_BATCHED` | waits |
| 88-105 | Three probes that stated the rule again and were wrong | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 107-124 | Print a value and its source from one expression, or leave out the source | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 126-135 | The caption measured by PIL that moved after a rebuild | dead | - | PIL and `_text_width` are gone |
| 137-143 | Compare two records key by key, never as text; pin what git does not carry | reference | `docs/process/when-a-fix-fails.md` |  |
| 145-171 | The same numbers from different code say the change did not run | reference | `docs/process/when-a-fix-fails.md` |  |
