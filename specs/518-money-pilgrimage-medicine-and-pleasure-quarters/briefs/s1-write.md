<!-- page-load: kind=assertions -->
# Brief - feature 518, pilgrimage and travel budgets (diagram#56 Q1 and Q2). Session S1: write

You are a FRESH session for the record edits of one queue. Work in this tree (`/diagram/.worktrees/pages`). The research record's `CLAUDE.md` applies to you above all, along with `research/money-requests.md`.

**FIRST, read `specs/518-money-pilgrimage-medicine-and-pleasure-quarters/briefs/shared.md` whole**: the machine, the other queues, the rules of a figure and the procedure (its section 3) bind you and are not repeated here. Then `request.md` beside `briefs/`, section "diagram#56, verbatim", its opening and its parts 1 and 2. With those and this brief you need not read the spec or plan. Your queue's letter is `a`; your handoff is `specs/518-money-pilgrimage-medicine-and-pleasure-quarters/briefs/qa-handoff.md`.

**What is asked.** Each part and each figure gets its verdict, in the region order given, by period, place, grade and kind. Every question names what is empty:

- **Q1**: "A commoner pilgrim's ordinary day on the road: lodging, meals, sandals, ferries, tolls and tips, from surviving account books." Figure: "sen per day, itemized where the sources allow." Region order: "Japan first, then China (pilgrimages to Mount Tai and Putuo)."
- **Q2**: "A whole pilgrimage: what did a month-long trip (Edo to Ise and back, the usual detours included) cost one person, and how did people pay for it?" Figure: "sen per trip; days taken." Region order: "Japan first, then China."

**Canon beside the history** (for the HANDOFF ONLY; no fragment quotes it). The issue's: Q1 "the ledger's inn and lodging rows"; Q2 "the laborer's year". In `/host-l7r-repo/gm-assistant/webapp/l7r/money/data/ledger.jsonl` and `estimates.jsonl` beside it, and in `/host-l7r-repo/setting/`, read only:

- Q1: the ledger's `lodging-cheap-night` (2-5 sen), `inn-road-night` (8-20), `inn-town-night` (8-13), `inn-city-night` (9-17); estimate E0415, a commoner pilgrim's day, 15-35. The setting: `budgets.md` l. 888, 950, 1029, no tolls on the Imperial roads; l. 946, ferry stations.
- Q2: the ledger's `wage-unskilled-year` (3,120); estimate E0416, Edo to Ise and back, 1,000-2,500. The setting: `l7r.md` l. 2312, l. 4329, l. 4527; pilgrim lodgings, l. 7351, 7355, 7361, 7387, 7433.

Say how the history stands to each. Read each line before quoting it, and search again with a bounded `grep -nIiE`.

**Your pass** (leads, not citations), in `specs/518-money-pilgrimage-medicine-and-pleasure-quarters/passes/`, saved by session P1 in this tree: `a-road-1-day-on-the-road.md`, `a-road-2-whole-pilgrimage.md` (with their `b` parts), and `a-road-5-searches-and-leads.md`: its "Traps" above all, and its ranked sources, which are the order you take them in. Where one of these files is missing, say so in the handoff and run its question's pass yourself, by shared.md's section 5.

**What other questions hold**, by file, never repeated:

- Q1: 0259 (a night at an inn: about 200 mon on the Tokaido by the mid-1800s, a lunch 70 to 80; 130 at Tsu, 1790), 0386 (ferries; Miya to Kuwana 24 to 68 mon), 0403 (a slip at a barrier, two pilgrims of 1859, 32 mon; no toll beyond a bridge's 2), 0260 and 0383 (horses, porters). Not landed on 2026-12-23: 0523 (`pages6`: *waraji* on the road to Ise, 1803 to 1864, and 40 to 50 km a pair), 0497 (`pages10`: a massage at 48 mon on the road, 1858, beside inns of 172 to 272).
- Q2: 0385 (a letter to Ise), 0308 (nothing on a trip). No question holds a trip's total.
- Wages 0250, 0275, 0288; coin 0287, 0277.

A question not landed is named if your tree has it, else it goes under `WAITS ON:`.

**Two archive searches are owed: KEY=518a-1 (Q1), 518a-2 (Q2)**; `briefs/launch.md` has the commands and says whether the hold is ON: while it is, run neither. While one is owed, the SILENT and NOT ATTESTED of its question are PROVISIONAL.

**Keys other trees held on 2026-12-23**: `tanigama-2009-waraji`, `oakura-1840-travel-diary`, `ukiyo-no-arisama-ndl-948828` (`pages6`, feature 517's queue B). Look first whether your tree has each. If so, cite it, adding your addresses if shared.md's section 1 finds no holder, else `FOR THE MERGE:`. If not, reserve no second key: put its lines under `WAITS ON:` with the passages, and call nothing SILENT that one of them answers.

**Watch for**: a hundred that was 96 mon and one that was 100; gold, silver and copper in one diary; a companion's share; a night given as alms; a sum that holds souvenirs or a club's money; the old calendar's months.

**How each is answered.** Q1: Open with a day on the road in days of work, then its parts, then by period and road, then China. Q2: Open with a whole trip in days of work and the days it took, one traveler at a time, then how it was paid for, then China.

**The searches' hits**, sorted in your handoff (shared.md, section 3, step 6), on 2026-12-23, by a script over the visible text of every page tree's questions. Q1, 15: 0029 0035 0044 0160 0185 0233 0234 0383 0386 0394 0403 0428 0511 0522 0523; terms `pilgrim|道中記|巡礼|参詣|travel(er|ler)s?.{0,12}diar`. Q2, 28: 0015 0088 0176 0210 0223 0233 0249 0259 0261 0271 0274 0295 0308 0318 0353 0382 0383 0385 0386 0388 0391 0403 0428 0440 0467 0476 0522 0523; terms `\bise\b|伊勢|zenko-?ji|善光寺|konpira|kompira|金毘羅|saigoku|parting gift|餞別`. New questions written since are sorted too.

## Your items

1. **Q1** (diagram#56), a NEW money question, its title asking what a reader would ask.
2. **Q2** (diagram#56), a NEW money question.

Either, if over the cap, splits into Japan and China, or along the things it names; both splits fit your four. A comparative question, if a pass read a European pilgrimage's cost, is one for the queue and goes to your continuation or to S2.

**New registry keys**: ten at most, in the pass's order, shared between your two questions so that neither waits whole for the continuation; every source left goes to it with its passages. No finding is dropped for the cap.

Implementation-check terms: Q1 `pilgrim|travel cost`, Q2 `pilgrimage`.

Then follow shared.md's section 3 from step 1 to its end.
