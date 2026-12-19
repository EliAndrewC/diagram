# Principle XII, "Historical Grounding Bookends": the rows on grounding and labels

Load this file when: you need the ruling on a rule of constitution Principle XII, lines 1515-1750: the two bookends, when research
comes first, the knob, the labels. The citation rules are in [citations.md](citations.md). How a rule was ruled, and the clauses
holding none: [the unit's head file](../c-research-and-placement.md).

In this table "the doctrine" is `docs/guidance/research/research-doctrine.md` and "its part n" is
`docs/guidance/research/research-doctrine/part-<n>.md`.

## The two bookends

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XII-01 | 1517-1521 | a feature that changes what a generator asserts about the world is grounded before it is built and its artifact verified after | wanted | Home: the doctrine. No owner found; only the plan template asks it. XII-02 to XII-05 are its parts. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-02a | 1523-1528 | before any design, the feature's `research.md` states for each element what the historical reality was, in detail that can be checked | wanted | Home: the doctrine, which lacks it. Only the plan template says it. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-02b | 1526-1527 | the reality is read China first, with Japan corroborating | wanted | Home: the doctrine's part 1, "China first, then Japan"; stands there. T10, 2026-12-19: stands in the home named, and in the doctrine's part 1, "The historical grounding bookends". |
| XII-03 | 1529-1531 | a design that does not match the reality is changed or dropped then, not built and revisited | wanted | Home: the doctrine, which lacks it. `RESEARCH_CLAIMS_CHECKED` compares the code with the research after it is written, not the design before, and its switch now stands at `report` (`make switches`). T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-04 | 1532-1534 | the feature names what determines the element in reality (topography, season, tenure, economy), since a generator gets the thing right and its governing variable wrong | wanted | Home: the doctrine, which lacks it. `docs/process/approach-checklist.md`, item A1, asks "what real process produces that thing", which is near it. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-05 | 1536-1541 | before "done", the rendered picture is examined, not the code or the intent, and each element confirmed against the findings; passing the checks proves no historical truth | wanted | Home: the doctrine, which lacks it. No check found: the `settlement-review` judges a map as a place, and `impl-drift` reads code, not the picture. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-06 | 1565-1568 | a grounding claim already recorded is an input to research, never a substitute for it | wanted | Home: the doctrine, which lacks it. It stands beside XII-21c: an existing finding may answer a task, a claim written into a rule may not. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |

## When research comes first, and who decides

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XII-07a | 1570-1580 | one reading is chosen within a range only where the thing is plausibly true, its degree is unclear or varies by region, and the reading serves the project, all three together (GM 2026-07-19) | wanted | Home: the doctrine, which names "the calibrated liberty clause" and not its three conditions. T10, 2026-12-19: stands in the doctrine's part 1, "Calibrated liberty". |
| XII-07b | 1580-1583 | the choice, its range and the reason, where that is not historical, are written in `research.md` and beside the rule in the code | wanted | Home: the same. The doctrine's "Record the why" is near it and does not name the range. T10, 2026-12-19: stands in the doctrine's part 1, "Calibrated liberty". |
| XII-07c | 1583-1587 | it never invents a range the research does not support, or calls a clear finding unclear | wanted | Home: the same, which lacks it. T10, 2026-12-19: stands in the doctrine's part 1, "Calibrated liberty". |
| XII-08a | 1589-1596 | a question of how a place was built, farmed or lived in is researched before it is put to the GM (GM 2026-08-18) | enforced | `GM_ESCALATIONS_FILTERED`: questions "reach the GM only after an `escalation-check` has filtered them", and that check's test 2 is "Has the research pass actually run, and is the record genuinely silent?". The GM's words stand nowhere else: see below T10, 2026-12-19: the GM's words now stand in `research-doctrine.md`, "RESEARCH BEFORE YOU ASK FOR A RULING". |
| XII-08b | 1597-1599 | a reviewer who writes "this wants a ruling" has described a question to research, not delegated it | wanted | Home: the doctrine, "RESEARCH BEFORE YOU ASK FOR A RULING"; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-08c | 1600-1604 | an ask says what was searched, what was found and why it does not settle the matter | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named; an ask that reaches the GM is now one of taste or canon (XII-09d). |
| XII-09a | 1606-1620 | where the record shows a thing done more than one way, the forms become a knob that varies by settlement, never a choice (GM 2026-08-18) | wanted | Home: the doctrine, "MULTIPLE SUPPORTABLE ANSWERS BECOME A KNOB"; stands there. `impl-drift` calls "a form fixed where the question attests several" DRIFTED, and at the switch's `report` that refuses no landing. The doctrine quotes the GM's reason in other words than the constitution does: see below. T10, 2026-12-19: stands in the home named, the GM's own words put in place of the reworded ones. |
| XII-09b | 1624-1626 | where the record is decisive, what it says is built, with no knob and no ruling | wanted | Home: the doctrine's part 1, its ladder's step 2; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-09c | 1627-1630 | the knob is rolled from the map's own seed, its value depending on the seed and the knob's name alone, its range and evidence recorded where it lives | wanted | Home: the doctrine's part 1, step 3, which names `_knobs.py`, a file that is gone (`git ls-files`, 2026-12-18); T10 corrects it. T10, 2026-12-19: stands in the doctrine's part 1, the ladder, step 3, corrected to `roll` in `rust/phases/src/pyrand.rs`. |
| XII-09d | 1631-1632 | where the record is silent or contradicts itself, the GM rules | dropped | replaced by the GM's words of 2026-10-25, held by `escalation-check`'s test 5: on a choice the record is silent on, the session "takes a knob rolled per settlement, or the algorithmically easier route, and says which - never the GM". The doctrine still states the old rule ("only if it is silent does the GM rule", and its part 1, step 4): T10 corrects both if this stays dropped after T08. What XII-08a asks of a question that does reach him stands. T08, 2026-12-19: stays dropped: the GM's later words (2026-10-25) win over the older text; T10 corrects the doctrine's two places. T10, 2026-12-19: both places corrected, his words of 2026-10-25 quoted in the doctrine's part 1, the ladder. |
| XII-09e | 1634-1637 | a degree along a continuum is calibrated liberty; a choice between distinct forms is a knob | wanted | Home: the doctrine, the same bullet; stands there. T10, 2026-12-19: stands in the home named, and in the doctrine's part 1, "Calibrated liberty". |
| XII-10a | 1639-1646 | any decision of how a place was built, farmed, planted or lived in is searched before it is made, however small and whoever raised it (GM 2026-08-26) | wanted | Home: the doctrine, "A GUESS IS THE LAST RESORT"; stands there, narrowed by XII-11a. Its words stand nowhere else: see below. T10, 2026-12-19: stands in the home named, the GM's words given whole. |
| XII-10b | 1646-1648 | "guess" is kept for a record searched and found silent | enforced | on the record's pages: the `quote-check` agent lists a labeled GUESS with neither a citation nor an absence note as `GUESS-UNNOTED`, and `RECORD_CHECKS_OWED_BY_WORDS` has the push refuse a unit whose check has no answer |
| XII-11a | 1658-1660 | a new rendering decision may be drawn as a best guess labeled UNRESEARCHED, with no search and no absence note (GM 2026-11-25) | wanted | Home: the doctrine, "a RESEARCH BACKLOG"; stands there. `make research-backlog` lists them. T10, 2026-12-19: stands in the home named, the GM's words added. |
| XII-11b | 1661-1662 | each port stage's end works the backlog items it touched | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-11c | 1665-1666 | the search still comes first where other code builds on the decision, where a guess is likely visibly wrong, and before the GM is asked | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named, unchanged. |

## The decision recorded for its reader

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XII-12a | 1693-1696 | every decision about how a map is rendered is recorded and says which class it is: in the engine and the Mode A procedures | enforced | `RESEARCH_CLAIMS_CHECKED`: each unit "carries a research claim for each decision it makes; the claims' coverage gates"; `claims coverage --rust` in `scripts/gates/static-run.sh` |
| XII-12b | 1668-1696 | the same, in a form the reader who clicks on the map can be shown (GM 2026-08-26) | wanted | Home: the doctrine, "WHAT THE RECORD IS FOR"; stands there. The GM's words stand nowhere else: see below. T10, 2026-12-19: stands in the home named, the GM's words in the doctrine's part 1, "What the record is for, in the GM's words". |
| XII-12c | 1698-1712, 1720-1724 | what each class means: accurate; deviation, the setting differing from its history; convention, a glyph's scale or color changed to be read; guess. A fifth, unresearched, came with XII-11a | wanted | Home: `docs/guidance/research/research-record-rules/part-1.md`, "Five labels"; stands there. T10, 2026-12-19: stands in the home named, the GM's words given whole. |
| XII-12d | 1713-1719 | a convention's note is written in the GM's form and ends with the real size or color, or says it was searched for and not found | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named, the GM's words given whole. |
| XII-12e | 1721-1723 | an unlabeled guess is the one failure: the reader is never told a guess is a finding | wanted | Home: the doctrine; stands there, and in the root `CLAUDE.md`. Where an item is tagged, the tag and its words must agree (`rust/gate/crates/research/src/record/items.rs`); nothing finds an item with no tag. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-13a | 1728-1731 | the finding and its class live in `research/`, the rule in the operative document, a pointer at the point of change in the code | wanted | Home: the doctrine; stands there. The `settlements/` documents named here were retired into the record (feature 229). T10, 2026-12-19: stands in the home named, unchanged. |
| XII-13b | 1731-1732 | the spec's "Decisions Recorded" lists every rendering decision and where each landed | wanted | Home: the doctrine, which says it. Otherwise only the spec template. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-13c | 1732-1733 | the spec review checks that section against the diff | wanted | Home: `.claude/agents/spec-fidelity.md`, which does not name the section (searched 2026-12-18). No check found. T10, 2026-12-19: stands in `.claude/agents/spec-fidelity.md`, MODE 2, item 9. |
| XII-14a | 1742-1743 | `/speckit-plan` records both gates in its Constitution Check | dropped | the command and the constitution both go with this feature (spec FR-004, FR-006). What the gates ask is XII-01 to XII-05. T08, 2026-12-19: stays dropped, on this ground. |
| XII-14b | 1743 | a feature that cannot state its grounding is not ready to build | wanted | Home: the doctrine, with XII-02a, which lacks it. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-14c | 1743-1746 | a finding is written where its rule lives, one that led to rejecting a design included | wanted | Home: the doctrine, "Record the why"; stands there but for the rejected design. T10, 2026-12-19: stands in the home named, the rejected design added. |

## The words these rows quote

A search on 2026-12-18 of `docs/`, `specs/`, `.claude/`, `scripts/`, `rust/`, the root and engine `CLAUDE.md` and the rule files of
`research/` found the first five in no file but the constitution, so T10 carries them whatever the row's ruling is.

**XII-08a**, the GM 2026-08-18 (lines 1592-1595):

> This is a category of question which should ALWAYS be based on historical research when possible, so I should only be asked for a ruling on this kind of question when a research pass has already been done and has turned out to be inconclusive.

**XII-09a**, the GM 2026-08-18 (lines 1614-1617):

> One of our goals in this map generation project is to be able to produce settlements which are within historical norms while being as different from one another as is justifiable by our historical research.

**XII-10a**, the GM 2026-08-26 (lines 1648-1651):

> if a question came up where we had to make this kind of a decision and we didn't know what the research would show, we should just always do the research. because that is the kind of project that this is.

**XII-12b**, the GM 2026-08-26 (lines 1673-1685), and the same day (lines 1736-1740):

> one of my goals is to be able to create HTML versions of these maps. After all, the maps themselves begin as coordinates, which get rendered into SVG, which get converted to png image files, but that could easily also be extended to render an HTML version ... a player might hover over a brush land and then see it highlighted and then be able to click on it to learn more about it. This would allow us to do things like explain why is there a brush land here, what is meant by these glyphs that are being rendered, and so forth. And then, of course, this would be most useful when rendering city maps where players might highlight a type of building and then see every building of that type highlighted and then be able to click on it to learn more about that type of building ... a tannery or a dojo or a Samurai country estate ... Why are they placed where they are on the map? What are some interesting historical facts about them?

> it is very important that all decisions that we make about how maps are rendered be captured so that we can communicate both what is historically accurate and what deviates as well as the things that we had to make guesses about because there simply are not firm numbers about such things.

**XII-11a**, the GM 2026-11-25 (lines 1662-1665), which stands whole in `specs/451-time-retro-and-efficiency/request.md`:

> maybe the procedural change here is to not stop and kick off research. In all of these situations right away, but rather to have some kind of research backlog. Where we make a best guess about what to render, and then note it as being something that is unresearched ... unresearched would mean that we know we have not yet checked

**XII-12c and XII-12d**, the GM 2026-09-05 (lines 1700-1719), which stand in
`specs/183-deviation-versus-drawing-convention/request.md`:

> our fictional setting being different from the actual history and historical places it is based on

> rendering glyphs on a map which are differently scaled or differently colored than what the features would be in order to make the map more readable and legible to human eyes

> Note: we have rendered the bund beans as larger and darker in color than they actually are, in order to make them visible on the map at this scale

> this is not a 'deviation', This is a map rendering convention, and we should distinguish in our write up between these.
