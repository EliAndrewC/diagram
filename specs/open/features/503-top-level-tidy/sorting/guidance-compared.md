# The guidance folder compared before it went

Every line of the four guidance sortings (`guidance-engine.md`, `guidance-buildings.md`, `guidance-programs.md`, `guidance-research.md`)
compared with the tree on 2026-12-27 (503 T74; FR-003, FR-020, SC-003). The folder's 71 files had gone, but for the index, by T44, T45, T46,
T65, T66, T80 and S1901. No passage is missing, so the index is deleted and `docs/guidance/` with it.

## The passages

| source | files | lines of the sorting | dead | live |
|---|---|---|---|---|
| `engine/` | 24 | 313 | 86 | 227 |
| `maps/` | 34 | 553 | 72 | 481 |
| `research/` | 12 | 286 | 36 | 250 |
| the folder's index | 1 | 4 | 4 | 0 |

- **How**: a script read each line's place, took the later names the sortings record (`CITATION_QUOTES_PUBLIC_PAGE` is
  `CITATION_QUOTES_ITS_SOURCE`, and so on), and asked that the decision's folder or the file stand. Then it took the passage's own words from
  commit `ff944482cf` and counted how many stand in that place.
- **The place stands** for 950 of the 958 live lines. The other eight name theirs in words, and were found by hand: `feature-work.md`,
  "Subagent-check TDD" (two); `docs/process/when-a-fix-fails.md`; `pool/CONVERSION.md`, its village and provincial city; the sheet conventions of
  `map-data/buildings/drawing/part-1.md`; `map-data/buildings/programs/magistracies.md`; row 59 of `research/citation-rules/part-2.md`.
- **The words**: 82 lines had under 35 in 100 of the passage's words in their place. Each was held against the rules of its decision or
  the text of its file, read by hand: the rule is there, said in fewer words, or the source line held several passages, each gone to a place
  of its own.
- **The two that were held**: `decisions.md` 8-35 is `TASK_APPROACH_ANSWERED.property_traced`; `diagnostics.md` 77-86 is
  `TOOL_CALLS_BATCHED.regions_together`.

## The GM's words

A script took every quoted passage of four words or more from each version of the 71 files since the sortings, and looked for it in every
`request.md` and rulings file under `specs/`, letter for letter, case, spacing and punctuation aside. What it did not find near a mention of
him was read by hand. Most are a heading, a tool's message or a page's title. His, or given to him:

| passage | where it was | now in |
|---|---|---|
| "the things that your sources most safely support" | `maps/building-programs/part-3.md` 10 | `rulings-2026-09-28.md`, his whole sentence |
| "you can remove that hook that blocks you" | `research/research-doctrine/part-3.md` 20 | `rulings-2026-11-07.md` |
| "I have to say which part I am working on" | `maps/package-boundary.md` 45-46 | `rulings-2026-08-27.md`, with what is not known of it |
| "if anything in our project guidelines says that maps can't change ..." | `engine/performance/part-1.md` 10-11 | `F297/request.md` 41, with his two slips of the keys, which the page had mended |
| "reducing the size of the test fixture settlement" | `engine/lessons/part-2.md` 101 | `F158/request.md`, as `guidance-engine.md` says |

Two more have no speaker in any record, and are not given to him: `guidance-engine.md`, "The GM's words with no record".

## What still names the folder

`git grep docs/guidance`: records of what was (finished specs, the sortings, measurements, audits, ledgers, histories that name a commit),
and made-up paths in tests. Nothing that a tool or a session follows.
