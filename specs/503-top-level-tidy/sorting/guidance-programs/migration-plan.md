# The migration plan sorted

Load this file when: you need the line for a passage of `docs/guidance/maps/migration-plan.md` or one of its two parts.
[`guidance-programs.md`](../guidance-programs.md) says how to read a line and answers the three questions for each letter.

New places:

- **STATUS**: `pool/CONVERSION.md`, new: which kinds of map have a generator, and what each tier's must learn. It stands beside the
  maps and is brought up to date as part of a conversion
- **TIERS**: the placeholder of the tier concerned - `specs/380-village-tier-scripted/`, `specs/381-town-tier-scripted/`,
  `specs/382-provincial-city-tier-scripted/`

## `migration-plan.md` (37 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-7 | a standing plan, its status table updated by every conversion | reference | STATUS, its opening. The duty to update it is a rule of decision E |
| 8-11 | when to load it | reference | STATUS |
| 12-15 | the hamlet is converted, the rest drawn by hand and frozen | reference | STATUS. `STALE`: "one archetype of five", where three generate |
| 16-23 | the freeze is visible: two trees | reference | `pool/CLAUDE.md`, one passage with `usage/part-2.md` lines 5-12. `MODE` |
| 24-29 | a conversion moves the map's folder to the live tree | decision D | the decision. The three folders "no longer exist" is dead |
| 30-37 | the list of parts | dead | - |

## `migration-plan/part-1.md` (209 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-10 | heading: three layers, one of them changing | reference | STATUS, one sentence. `MODE` |
| 11 | the engine: which stages run, which are parked | dead | `l7r/diagram/CLAUDE.md` and `rust/parked/CLAUDE.md` say it; the line count is of 2026-12-08 |
| 12 | the validator is retired | dead | feature 166's own record tells it |
| 13-19 | the arrangement of a map is what a generator takes over | reference | STATUS. Its account of the Python `hamletgen/` is dead |
| 20-28 | a spec holds only what a person knows, with an example | decision E | the decision, with line 160 |
| 29-33 | building maps are not converting | reference | STATUS. `MODE`. `STALE`: "if they ever get scripted" - `rust/mode_a/src/compound/` generates two manor sheets |
| 34-47 | why: drawing by hand against a script, in five rows | decision D | the decision's `why.md`. The 14.7 s is the Python's figure |
| 48-52 | an old map's defect is not repaired by hand, and is written in the map's notes so that nobody finds it again as a bug | decision D | the decision. His words are in `docs/gm-rulings/part-3.md` |
| 53-61, to "byte-identity criterion below is retired" | the full freeze, and what it buys | decision D | the decision. `MODE` |
| 61-65 | what the freeze cost: how the tiers above were covered, and the Python gate's floor | dead | the package and its gate are deleted; `COVERAGE_FLOOR_FULL` holds today's floor |
| 66-73 | a frozen map's defects are expected; its pictures are written once and never made again; a hand edit to an exhibit is made to the copies on disk and to the tracked manifest together | decision D | the decision |
| 74-85 | progress is a tier crossed with a kind of field | reference | STATUS |
| 86-89 | the engine already builds all five fields | dead | the Python's builders. `STALE`: the Rust builds three |
| 90-92 | a kind of field is cheaper than a tier | reference | STATUS |
| 93-97 | heading and legend of the status table | reference | STATUS |
| 98-112 | the hamlet's kinds of field, each with its state | reference | STATUS. The Python's figures are dead |
| 113-117 | the five maps generated and the eight drawn by hand | reference | STATUS |
| 118-126 | the four tiers above, their state and what each adds | reference | STATUS, a pointer in TIERS |
| 127-131 | the old maps hold forms known only from modern times; do not copy them | decision `PREMODERN_FORMS_ONLY` (T32's) | the decision. The list of forms owed is in `specs/357-owed-conversion-knob-candidates/` and TIERS |
| 132-135 | what a town's and a city's generator owes, since no review judges it | decision G | the decision. His words are in `specs/294-settlement-review-rethink/request.md` |
| 136-137 | outcast quarters and trades on marginal ground | decision G | the decision |
| 138 | who sits near the seat of authority | decision G | the decision |
| 139-140 | a building stays on its own side of a border | decision G | the decision |
| 141-143 | only an Imperial road is named, and one drawn is named | decision G | the decision; what is named is B's |
| 144-147 | a tier's first map owes the whole review | reference | joins `REVIEW_OWED_ON_OCCASION` (`occasion_declared`), which holds it already |
| 148-152 | building maps are out of scope | dead | says lines 29-33 again. `MODE`. `STALE` in the same way |
| 153-157 | one conversion is one feature; this plan outlives them | reference | STATUS |
| 158-160 | done, 1: the spec asks only what a person knows | decision E | the decision |
| 161-164 | done, 2: a run of consecutive seeds passes, not chosen cases | decision E | the decision |
| 165-167 | done, 3: a second run, on seeds nobody tuned on, passes | decision E | the decision |
| 168-176 | done, 4: no frozen map is touched; a converted one moves | decision D | the decision. The retired half, on identical bytes, is dead |
| 177 | done, 5: `make done` is green | dead | `PUSH_NEEDS_GREEN_GATE` and `COVERAGE_FLOOR_FULL` hold it of every feature |
| 178-180 | done, 6: a `settlement-review` of one generated map | reference | joins `REVIEW_OWED_ON_OCCASION`, as lines 144-147 |
| 181-182 | done, 7: the reason for every new number is written where it stands | reference | joins the labels of a number, sorted by T32. `WAITS` for `RESEARCH_CLAIMS_CHECKED` if it goes there |
| 183-184 | done, 8: the status table is updated | decision E | the decision |
| 185-188 | heading: rules each paid for | dead | - |
| 189-193 | never copy a check into the code it governs; use a flag | decision `MAP_RULE_KEPT_BY_ITS_PLACER` (T29's) | the decision, its rule that one predicate serves both |
| 194-196 | the placer and the check read the same shapes: a center passes where a footprint fails | decision `GAPS_MEASURED_FROM_FOOTPRINTS` (T29's) | the decision |
| 197-199 | compute a place from what it follows, never pin it | decision L | the decision |
| 200-202 | a check that never runs looks like one that passes; prove it fires | decision `CHECK_PROVEN_TO_FIRE` (T29's) | the decision |
| 203-204 | a defect becomes a test of the placer that made it | decision K | the decision, one rule with `usage/part-1.md` line 59 |
| 205-207 | list what binds a thing before moving it | reference | the method lessons of `docs/guidance/engine/lessons.md`, sorted by T29: advice, and nothing could show it broken |
| 208-209 | a green gate is not a good map; compare the counts of what is drawn | reference | the same lessons |

## `migration-plan/part-2.md` (118 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-9 | the difference between a loop of 5 minutes and one of 50 | reference | joins `TARGET_TIME_RATCHETED`, its reason. `WAITS` |
| 10-14 | the numbers live in the record, not here | dead | `docs/records/timings.md` is frozen and T40 sorts it; `make help` names `make audit` |
| 15-21 | a measurement of time gives its parts, not its total alone | decision | joins `GATE_TIME_ATTRIBUTED`, a rule of it. `WAITS`. Otherwise: yes, a total is cheaper. Broken: the wrong part is tuned. Held: `make where-time` books each piece |
| 22-23 | "Three rules follow" | dead | - |
| 24-26 | test on the smallest thing that can show the defect, then widen | decision | joins `ONE_MAP_PROVEN_BEFORE_MANY` (T29's). Otherwise: yes, the whole pool first. Broken: a failure known in 6 s takes 17 minutes, as that file records. Held: a checklist question |
| 27-28 | measure again after work on speed or a new tier | dead | the work budget's counters are asked of each engine change (`make work-budget-review`) |
| 29-31 | the costs grow with the pool | reference | joins `TARGET_TIME_RATCHETED`, its reason. `WAITS` |
| 32-33, to "Batch independent work into one turn" | turns cost more than tools, so work is batched | decision | joins `TOOL_CALLS_BATCHED`, a guard. `WAITS`. Otherwise: yes, one call a turn. Broken: each needless turn costs a round trip. Held: the guard refuses a run of single reads |
| 33-35 | run the last gate in the background | dead | `NO_POLLING` and `WAIT_BOUNDED_BY_PRODUCER` hold how a run is waited on |
| 36-39 | heading: order by value, not by tier | reference | STATUS. `RULING`: as an order to start, it is held until the session has talked with the GM |
| 40-43 | polder grid, then the overlays | reference | STATUS. `STALE`: the overlays' "engine work is done" was the Python's, and Kuwabata, which they were to unlock, is built |
| 44-45 | the dike-pond, which completes Kuwabata | dead | built by feature 150, as part 1, line 110 says |
| 46-47 | the terraces and the ribbon valley close the hamlet tier | reference | STATUS |
| 48-60 | the village tier, and what its generator owes: burial and cremation grounds, the shrine's wood, the headman's gate | reference | `specs/380-village-tier-scripted/`. `STALE`: points at `specs/350-village-funerary-grounds-headman-gate/`, which 380 superseded |
| 61 | the town, then the provincial city | reference | STATUS |
| 62-65 | the capital last, scripted like the rest | reference | STATUS. `STALE`: points at `specs/344-fabric-first-generation-research-direction/`, which 382 superseded |
| 66-72 | the tiers share a library; the ruling stands for the Rust | decision F | the decision |
| 73-75 | the hamlet's generator does not grow into the village's | decision F | the decision |
| 76-79 | where the Python engine lived | dead | - |
| 80-88 | what may join the shared library: logic that assumes no scale and no tier | decision F | the decision, without its Python examples |
| 89-90 | tiers call the library, never the reverse | decision F | the decision |
| 91-94 | move a stage, never copy it | decision F | the decision |
| 95-102 | why the first extraction was small | decision F | the decision's `why.md`: a stage moves when a second tier needs it. The Python's names are dead |
| 103-105 | "Mode A / Mode B" | dead | `RULING`: FR-017 ends both names. `MODE` |
| 106-108 | tier, field archetype, overlay | reference | STATUS |
| 109-110 | fitted and held-out cohort | decision E | the decision, which uses both terms |
| 111-112 | the roll | reference | STATUS |
| 113-115 | `meta.generated_by` | dead | the freeze ended its use; the Rust writes `generated_by` as a note |
| 116-117 | frozen | decision D | the decision |
| 118 | `make done` | dead | `make help` says it |
