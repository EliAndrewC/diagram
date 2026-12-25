# 513 queue B handoff, part 2 - diagram#48, Q2 and Q3

Load this file when: you have read `qb-handoff.md` (session S2) and need what session S2b added or corrected. Read it by line (`make lines`).

## Session S2b

Written 2026-12-23 in `/diagram/.worktrees/pages8`. Ten new sources added to the three standing questions; no new question. No continuation is owed.

- SECTION=0508/florence-florin
- SECTION=0508/florence-laborers-day
- SECTION=0508/florence-basket
- SECTION=0508/marseille-provence
- SECTION=0509/north-grid
- SECTION=0509/north-cities
- SECTION=0510/what-did-a-years-goods-and-a-days-labor-cost-in-spanish-and-italian-cities-from-1500-to-1820
- SECTION=0510/south-grid
- SECTION=0510/south-cities
- SECTION=0510/south-spain-again (new)
- SECTION=0510/south-spans

**Size.** 0508 stands at 19,779 bytes of the 20,000 cap. Anything more there splits it: Marseille and Provence is the section to move.

### What S2's tables now say differently

| S2 said | now | verdict | section |
|---|---|---|---|
| Krakow about 1500, coin empty | grosz 0.76 g (mean of 1495-1505; 0.991 in 1461, 0.783 in 1500). The wage of 1461 was 2 grosze | ATTESTED from a transcription of Pelc, book not read; the grosze of the wage are arithmetic | 0509 north-grid, north-cities |
| Krakow about 1820, coin empty | 2.78 g, 1816-1825; the day is 0.90 of it | ATTESTED as "value of paper" in a transcription of Gorkiewicz. That the unit is the Polish zloty is this project's reading of "Zlp", carried down from 1810 | the same |
| Madrid before 1800 | mostly not Madrid: Hamilton's prices for New Castile, by one historian Toledo's | ATTESTED that the label misleads; which town is one historian's word | 0510 south-cities |
| Madrid about 1650, day empty | 9.86 g for 1626-1650, 8.07 g for 1651-1675 | ATTESTED as averages of 25 years, a historians' series. Allen's own cell stays empty | 0510 south-spain-again |
| Madrid about 1500, basket and day empty | 128 g and 2.64 g for 1501-1525, a cheaper basket | ATTESTED ONLY as an estimate: wages from Valladolid's, bread from wheat | the same |
| Madrid and Valencia about 1750 | also 283 and 371 g, day 5.82 and 5.66 g (Madrid); 333 and 405 g, day 5.69 and 5.75 g (Valencia), 1726-1750 and 1751-1775 | ATTESTED, the same series. Valencia's day no longer rests on Allen's estimate alone | the same |
| Florence, a florin's gold | a third statement, 3.54 g fine; its page lists the coin at 3.49 g whole, so it contradicts itself. None picked | ATTESTED as three statements | 0508 florence-florin |
| Florence, florin about 1340 | 61 to 67 soldi between 1341 and 1346, one account book. 1340 itself is still extrapolated | ATTESTED for 1341-1346 | the same |
| Florence, day | by the month, about 4 to 5 lire in the 1320s and 1330s; a dyeworks' common workmen 50 to 57 lire a year in 1341-1342. The second fits a day of 4 soldi in the 1340s and not one of 2.7 | the month ATTESTED ONLY as an estimate in passing; the year ATTESTED for another trade | 0508 florence-laborers-day |
| Florence, basket | beside Allen's 472 soldi (1336-1345), a living cost of a little over 41 lire, 820 soldi, at the end of the 1330s | ATTESTED at second hand (Najemy, in Harsch); goods, rent and heads not said | 0508 florence-basket |
| Provence, a laborer's going rate | the nearest: Toulon, two gros a day in 1410-1411 and most of the 1400s, a sixth of a florin of account | Marseille in the 1300s stays SILENT but for the lawsuit; a neighbor lifts nothing | 0508 marseille-provence |
| Marseille, what florins bought | 42 florins, a modest house or a decent vineyard, about 1337-1362 | ATTESTED ONLY as a historian's aside, no sale named | the same |
| Northern Italy, successors | Malanima's masons: 4.28, 9.11, 5.93 and 6.17 g at the four dates, Tuscany to 1605 and Lombardy after | ATTESTED for masons; that the wage is a day's is this project's reading | 0510 south-spans |
| Vienna about 1820, basket empty | still empty | SILENT, PROVISIONAL | 0509 |

For gm-assistant's "best cities by date" S2's ranking stands, with one addition: for Spain about 1650 and 1750 the table in `south-spain-again` serves better than Allen's, inside itself. Its goods are a cheaper list for an average person, so its day may be set beside Allen's day, but its basket never beside Allen's basket.

### Searches

- Vienna's basket about 1820: one search (English, 2026-12-23). A series exists, Zechner, Knapp and Adelsberger (2021), prices and wages at Vienna to 1850: the data site met a bot check and the publisher's page has no open text (download list, entry 343). Cvrcek (2013) begins in 1827.
- IISH: `iisg.amsterdam/en/hpw/data` answers 404, `www.iisg.nl/hpw/data.php` a bot check. Van Zanden's own series stays unread.
- GPIH's list has Warsaw's prices for 1701-1815; not opened, since Krakow's own coin was found.
- OWED, on hold: KEY=513b-1 (Q2) and KEY=513b-2 (Q3). Every SILENT above is PROVISIONAL until they run.

### New keys (ten)

`pelc-gpih-krakow`, `gpih-krakow-1796-1914`, `zegarra-2024-spain-wages`, `tognetti-2014-florence`, `harsch-2019-florence-wool`, `luccioni-2012-toulon`, `smail-1996-common-violence`, `bundesbank-florin-1318`, `malanima-italy-wages-prices`, `lopez-losa-piquero-2016-spain`. No new glossary term.

**Archived copies**, under `/diagram/.tooling/source-archive/<first two>/<hash>/`: Pelc `39858ff2da94`, Krakow 1796-1914 `3cb0a96438ce`, Zegarra `1be1890f7192`, Tognetti `ba2871d6ae55`, Harsch `28e0a066a324`, Luccioni `a7ff627114a2`, Smail 1996 `b5d97f4b0bae`, Bundesbank `d7e763c6b54a`, Malanima `339b280be43b`, Lopez Losa and Piquero `3a747a5536d4`. All are text; none is a scan.

### Checks

- Run: `source-reader` on all ten keys, one reader each; 31 EDIT blocks applied, every bundle answered. Zegarra's four blocks were not applied as written: its two bullets on Lopez Losa and Piquero were replaced by their own paper, which has the figures.
- OWED: `source-reader` on `harsch-year`, `harsch-living` and `luccioni-1500s` (0508) and on `madrid-sources` (0510), written or extended by this session after the reads, each passage compared with its archived text and found verbatim; the four S2 named; `quote-check` on every new note; `record-format`; `source-applicability` on ten write-ups; `translation-check` on the French of Harsch and Luccioni and the Italian of Tognetti.
- The two Krakow files are `.xls`: their sheets stand as text, `CELL=value`, in `/tmp/l7r-check/513b-pelc-gpih-krakow-source-reader/pages/` and `/tmp/l7r-check/513b-gpih-krakow-1796-1914-source-reader/pages/`. If they are gone, read the archived file with `xlrd`.
- NOT-CHECKED by `make quote-verbatim`: the cells of those two files.

### Leads not followed

Lopez Losa and Piquero's article of 2021 and its data file (yearly figures for Madrid; `addi.ehu.es`, 404 to the reader); GPIH's `Krakow_w's_int_realty_1393-1600.xls` (Pelc's day wages, in grams); Najemy 2006, p. 123, for what the 41 lire count; Zechner, Knapp and Adelsberger's data. S2's list stands otherwise.

FOR THE MERGE:
- `research/to-download/part-027.md` gains entry 343 beside 341 and 342.
- S2's line on `43200-allen-2001-great-divergence.html` still stands.

WAITS ON: nothing.

FOR A CORRECTION TASK: none.

IMPLEMENTATION-CHECK LINES (S2's stand; the terms this session added):
- 0508: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'florin|soldo|soldi|toulon|gros' l7r pool (its one hit is the glossary entry `31870-sols.json`)
- 0509: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'grosz|zloty' l7r pool (no hit)
- 0510: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'maravedi|Toledo' l7r pool (no hit)
- `make record-owed` at this session's end (2026-12-23) also names, for `source-reader`, the notes of 0508, 0509 and 0510 citing `allen-2001-great-divergence` (a key that stood before; S2 made no bundle for it): one bundle, KEY=allen-2001-great-divergence, answers them all.
