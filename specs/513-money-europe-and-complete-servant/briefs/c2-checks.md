# Checks of queue B - feature 513, session C2 (2026-12-23), Tuscany and Provence in the 1300s, ten European cities at four dates (diagram#48, Q2 and Q3)

Load this file when: you merge queue B's tree, or write the reply on diagram#48. The verdicts stand in `qb-handoff.md` and `qb-handoff-2.md`; the lines under "WHAT C2 CHANGED" correct them.

Units: questions 0508, 0509 and 0510, and the twenty registry write-ups of sessions S2 and S2b.

**WHAT C2 CHANGED** (no verdict of the handoffs is lifted or lowered; no figure of a grid moved)
- **Florence and Milan, 0510: "after about 1605 Allen's Florence is Milan" was wrong.** Florence's own goods run in his file to 1620 and its wage to 1623; a straight line follows to 1701, and Milan's prices carry the index from there. The same file has Milanese bread, rice and wine prices for every year from 1621 to 1700, which the index does not use: Milan's 518 g about 1650 is still filled in, not worked from them.
- **A florin before the plague, 0508: sixteen days' pay or more holds for the ten years before 1348.** In 1326-1332 it was about fourteen (7.0 florins against 97 days).
- **Najemy's cost of living, 0508: a little over 41 lire, so a little over 820 soldi**, not 820.
- **The dyeworks paid part of its wages in goods, 0508**, mostly cloth and sometimes wheat, salt and wine (Harsch, p. 529). For the builders the food question stays SILENT.
- **Strasbourg about 1650, 0509: the mean of 3.84 g counts 1650's 7.56 g and five years filled in at 3.00 g.** The 119 days rest on both: use it with care.
- **Wages filled in between recorded years now say so, 0509**: Amsterdam (each five-yearly record carried on), Paris, Strasbourg. Paris's sums in sous average the recorded years, its grams all eleven.
- **Amsterdam's money of 1500 is Utrecht's**, 20 stuivers to the guilder; the Dutch guilder of 1650 held about half as much silver.
- **Antwerp's laborer is an estimate from 1603 on**, 1603 among them.
- **Vienna's 6 kreuzer of 1498** may be one of the early wages from which board was taken out by estimate.
- **Madrid's vellon and silver maravedi** were equal in 1503 and apart by 1650; Allen heads his price index "for Madrid" from 1551 on, and only his wage columns leave the name to the later ones.
- **Sources that lean on one another** now say so in their write-ups: the three reckonings of the soldo's silver share Cipolla's and Malanima's books, and Ridolfi's Paris shares a wage series and a bread formula with Allen's, so their agreement is no second proof.
- **Not taken**: a checker proposed that Krakow's wage before 1601 is a sixth of a week's. The file says so of its carpenter's and mason's columns, not of the helper's, which is the one used.

**Checks**
- The spreadsheets: all 261 quoted cells of the three questions matched by script against the archived files' sheets, twice, and what a checker could not see was read there by C2.
- quote-check: round 1, 0508 58 notes, 39 SUPPORTS and 5 PARTIAL of 44 citations; 0509 25 notes, 15 and 6 of 21; 0510 41 notes, 26 and 9 of 35; no DOES-NOT-SUPPORT, no NOT-READABLE; every finding answered. Round 2: 0508 all SUPPORTS; 0509 the one note that moved, PARTIAL, one phrase narrowed; 0510 34 SUPPORTS and 1 PARTIAL, the cells it asked for added.
- source-reader: seven bundles on what the write sessions left unread, 22 notes: one heading CONTRADICTED by two readers (Florence and Milan) and one sentence in part (Madrid's name), one registry sentence CONTRADICTED (which column of the Florence file is extrapolated); all mended.
- source-applicability: 20 write-ups, 0 NOT-APPLICABLE; 10 amended and 2 tags mended (Germany's central bank is `institutional`, Zegarra `premodern` alone); round 2 on three, two amended.
- record-format: 0508 96 words, 0509 41, 0510 112, all ruled on, 41 VOCABULARY findings; round 2, three small ones; no session note, no history. 25 glossary terms added, `shilling` widened to the soldo and the sou.
- intro-check: 3 INTRO-OK. translation-check: 18 quotations FAITHFUL, then 20.
- Arbiter, all accept: `round:source-reader|q:0508@3`, `round:source-reader|q:0510@3`, `round:quote-check|q:0510@3`, `ask:513b-last-units` (five units moved only by another check's wording), and the two Krakow notes named in the last line.
- `make record`, `make glossary`, `make question-sizes` (none over; 0508 stands at 19,972 bytes, its log of unread works moved into the note on Provence) and `make money-candidates CHECK=1` (0 owed).
FOR THE MERGE: from S2, `research/sources/010-works-cited/43200-allen-2001-great-divergence.html` (held by pages2, pages5 and pages7) gains in its "Used for" line, before the link: `; and the southern basket, its goods and fuel, and what the Florentine and Milanese prices rest on, for the cities of 1300-1820`; `research/to-download/part-027.md` keeps entries 341, 342 and 343 beside any other tree's. From C2: `l7r/diagram/interactive/assets/glossary/23750-shilling.json` gains a last sentence; no other page tree held it on 2026-12-23. `l7r/diagram/interactive/assets/glossary.json` and `research/assets/glossary-variants.txt` are assembled files: on a conflict run `make glossary`. The arbiter's rulings stand in `specs/513-money-europe-and-complete-servant/arbiter.jsonl` of `/diagram/.worktrees/coordinator`, not filed to staging: that tree has a merge conflict in `specs/511-lane-builder-followups-10/plan/22-t23.md`, left alone.
FOR A CORRECTION TASK: none.
LEADS NOT FOLLOWED: Michaud, "De la coutume a la realite: le versement salarial a Marseille, d'apres les actes notaries (1248-1400)" (2014), named in Harsch's bibliography: the best lead for a going day's wage at Marseille in the 1300s. The handoffs' lists stand otherwise.
STILL OWED: the archive searches KEY=513b-1 (Q2) and KEY=513b-2 (Q3), both on hold, on which these silences rest and stay PROVISIONAL: a day, a basket and the coin's silver at Lucca, food with a builder's pay at Florence, a basket and the silver in the sou and the gros in Provence, a going day's wage at Marseille in the 1300s (513b-1); every empty cell of the two grids, Vienna's basket about 1820 among them, and a later basket for the northern cities (513b-2). `make page-check` for the 25 new glossary terms and `shilling`. The filing of the arbiter's rulings to staging (above). A refused round: the arbiter accepted `round:source-reader|q:0509@3`, `arbiter-ruled` would not record it beside six other features' open triggers, and it was closed through `ask:513b-krakow-readers` instead. No check of queue B's units is owed; `source-reader` on 0435 and 0436 is another feature's.
