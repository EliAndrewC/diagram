# The usage guide sorted

Load this file when: you need the line for a passage of `docs/guidance/maps/usage.md` or one of its two parts.
[`guidance-programs.md`](../guidance-programs.md) says how to read a line and answers the three questions for each letter.

New places:

- **POOL**: `pool/CLAUDE.md`, beside the maps it describes. Today it only imports the engine's index
- **ENGINE**: `l7r/diagram/CLAUDE.md`, the engine's index (`map-data/CLAUDE.md` after T57)
- **0001**: `research/questions/0001-the-five-sizes-of-settlement-hamlet-village-town-provincial-city-and-capital.drawing.html`, which
  gives each kind of map its scale already

## `usage.md` (14 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | what the maps are; where the vocabulary, the programs and the research are; what a map shows is settled with the GM | reference | ENGINE, one sentence and the pointers. The last clause is decision J. `MODE` |
| 5-6 | the Ochiba sheet is the template to copy, but not its house | reference | the manor's program (MANOR in [`programs.md`](programs.md)), which says it too. `MODE` |
| 7-8 | why the record is kept: every map becomes a page, so each decision carries a label | reference | joins the five labels of `docs/guidance/research/research-record-rules/part-1.md`, sorted by T32. `STALE`: says four labels, then names a fifth. `WAITS` for `RESEARCH_CLAIMS_CHECKED` if T32 joins the labels to it |
| 9-14 | the list of parts | dead | - |

## `usage/part-1.md` (103 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-6 | heading "Core principle: roughly to scale" | dead | `RULING`: the decision's own title replaces it |
| 7-10 | every map declares its scale | decision A | the decision. `MODE` |
| 11-15 | the scale of each kind of map, and why | reference | 0001 gives the scales. The reasons for them move there where it lacks them. `MODE` |
| 16-17, first two sentences | round numbers, so a reader can measure; a building sheet carries a scale bar | decision A | the decision. `MODE` |
| 16-17, the rest | `s.meta`, `bscale`, `s.px`, `s.lw` and the 4 px floor | dead | the Python drawing calls, deleted 2026-11-07; the one use of `bscale` left is in parked stages. The floor itself is line 20's. `MODE` |
| 18-19 | everything is drawn at its true size; "it would be small" is a reason to ask the GM | decision A | the decision |
| 20 | first exception: thin lines have a least width | decision A | the decision, without `s.lw()` |
| 21-22 | second exception: a marker for what is too small to see, the well and the notice board | decision A | the decision. The well's figure is on 0196's drawing page. 0190's says the board becomes a larger marker and gives no figure: 11 px on the long axis, the proportions kept, goes there as the passage moves |
| 23-24 | the exceptions are the strokes of a brush, never a license on size | decision A | the decision's `why.md`. `RULING`: its last two sentences speak of proportion |
| 25-27 | ask how big a new thing is beside its neighbors in the world | decision A | the reviewers' question that T28 writes. Its `s.bscale` clause is dead |
| 28 | "Not literally 1px = 1 shaku" settles ties | dead | `RULING`. Its last sentence, that a thing which looks too large is an error to fix, goes to decision A |
| 29-30 | relative sizes are on the research page that carries the rule | reference | ENGINE, one pointer. `MODE` |
| 31-32 | China first, then Japan | dead | a pointer to the rule in the research doctrine, which T32 sorts |
| 33-36 | heading: the two kinds of map share labels and self-review | reference | ENGINE, one sentence. `MODE` |
| 37 | building and compound maps: drawn by hand from the template | reference | ENGINE. `MODE`. `STALE`: two of the five manor sheets are generated (`county-magistracy-example`, `ochiba-roundtrip-test`) by `rust/mode_a/src/compound/` |
| 38-39 | settlement maps: only the hamlet has a generator, through its `waterward` stage; which maps to read | reference | ENGINE. `MODE` |
| 40-42 | talk with the GM about what is there, its size, its people and surroundings | decision J | the decision |
| 43-45 | settle the flow of the water first, apart from the land's fall; water never climbs; vary it | decision C | the decision. The river along a mountain's foot and the reasons are on `research/questions/0054-which-way-water-flows-and-how-channels-bend-and-join.drawing.html`; what it lacks goes there |
| 46-50 | what to ask before a provincial city: an Imperial road, water, how strongly its wall is defended | reference | `specs/382-provincial-city-tier-scripted/`, the questions its generator must ask. The tower spacings are on 0148's drawing page. `STALE`: the `meta(...)` and `s.` calls are deleted Python |
| 51-52 | offer three to five ideas; name each departure from history | decision J | the decision |
| 53-54 | draw it: north at the top, a compound's gate to the south | reference | the sheet conventions in `buildings/part-1.md`, sorted by T30, which say both. `MODE`. `STALE`: a settlement map is a spec, not a `.gen.py` |
| 55-56 | "Render (below)" | dead | - |
| 57-58 | look at the picture yourself before the GM does | decision J | the decision |
| 59-60 | every defect becomes a test: of the placer, or a check of the finished map or sheet; judgment goes to the reviewer | decision K | the decision. `RULING`: the test-first order. `MODE`. His words of 2026-08-30 are in `specs/166-retire-the-check-battery/gm-request.md` |
| 61-62 | tell the GM what changed, what is left out and where it departs from history | decision J | the decision |
| 63-73 | English for common nouns; Japanese for titles, gods, relics and names | decision B | the decision |
| 74-75 | kanji in a label must pass the triangle | decision B | the decision |
| 76-82 | the triangle's three sides | decision B | the decision, as what its question asks |
| 83-89 | compounds, unusual readings, kana; a kept entry that fails is a bug | decision B | the same |
| 90-92 | name Imperial roads, leave the rest unnamed | decision B | the decision. G names it as a duty of the town and city generators |
| 93 | notes explain the unusual, not the universal | decision `SHEET_LABELS_SAY_UNSEEN` (T30's) | the decision, one rule with its note box for what is unique; it covers a settlement map's notes too |
| 94-95 | a term means what it says: "tax grain", never "tithe" | decision B | the decision |
| 96-99 | the renderer is `resvg` | reference | ENGINE, the pointer to `docs/process/container.md` |
| 100 | a settlement map renders itself; use `make map`, never `resvg` by hand | reference | POOL. `MODE`. `STALE`: `s.finish()` is deleted Python |
| 101 | a building sheet is rendered by `make sheet-render`; 2400 px keeps small labels readable | reference | POOL. `MODE` |
| 102 | where the drawing order is told | dead | a pointer to `docs/guidance/engine/placement.md`, sorted by T29 |
| 103 | read the picture back before calling it done | decision J | the decision, one rule with lines 57-58. Who reviews is `REVIEW_OWED_ON_OCCASION` |

## `usage/part-2.md` (57 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-10 | two trees, a folder a map; the live one | reference | POOL. T54 moves the legacy tree to `pool/legacy/`. `MODE` |
| 11 | the manors and shrines are drawn by hand by design | reference | POOL. `MODE`. `STALE`: as part 1, line 37 |
| 12 | the legacy maps are frozen, and leave only by conversion | decision D | the decision. `MODE` |
| 13-14 | scratch output never goes into the repository | reference | POOL. Its clause on `wip/` is dead |
| 15-16 | the pool's index page; a map's files share its name | reference | POOL |
| 17-22 | what each of a map's files is; every map has design notes | reference | POOL. `MODE` |
| 23-24 | where what git tracks is told | dead | a pointer to `docs/guidance/engine/pool.md`, sorted by T29 |
| 25-26 | how a map is named | reference | POOL |
| 27-30 | the two example manors | reference | the manor's program, which names both. `MODE` |
| 31-33 | pointers to the tiers, the programs and the research | dead | the root `CLAUDE.md` and ENGINE point there. `MODE` |
| 34 | the hamlet's generator and its parked stages | reference | ENGINE. Its account of the deleted Python is dead |
| 35 | `make pack-audit` before a compound is shown | reference | the checklist of `buildings/part-9.md`, sorted by T30, which asks it. `MODE` |
| 36 | the finished map's checks | reference | ENGINE |
| 37-46 | nine legacy maps, one for each form | reference | the legacy tree's own `CLAUDE.md`, new, in `pool/legacy/` once T54 lands. `MODE` |
| 47-53 | which of the GM's setting notes answers which question | reference | ENGINE. `MODE` |
| 54-55 | gm-assistant's temple and relic skills | reference | ENGINE; the relic skill also in decision B |
| 56 | the author is not the only reviewer | dead | `REVIEW_OWED_ON_OCCASION` and `docs/process/reviews/part-1.md` say it |
| 57 | a pointer to the labeling rule | dead | - |
