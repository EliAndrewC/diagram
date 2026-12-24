# Handoff - feature 515, the follow-up on diagram#53

## Session follow-up (2026-12-24, tree pages9)

**No question was edited here.** The tree `pages6` holds all eight of the questions these items touch (0490, 0491, 0501, 0506, 0519, 0520, 0525, 0528), in commits not yet on staging: b7f124b2aa, 9e09809f94 and 2a46841080, made this morning, before this session started. They do most of this brief already. Rule 1 of "You run beside other queues" bars a page another tree holds, so what this session adds stands below under `FOR THE MERGE:`, word for word.

SECTIONS CHANGED: none. NEW KEYS: none. CHECKS OWED BY THIS SESSION: none, since no fragment or entry changed; for the same reason `make record-owed`, `make record`, `make question-sizes` and `make money-candidates` were not run here.

ITEM 1, THE ARCHIVE SEARCHES:
- `pages6` ran the word half (the `TERMS`) of 515c-1, 515c-2 and 515d-2 over every archived text, and 515d-1. Its notes left the MEANING halves of 515c-1, 515c-2 and 515d-2 owed, "held for memory".
- Those three meaning halves RAN here on 2026-12-24: launch.md's commands without `TERMS`, LIMIT=500 RECORD_LIMIT=200, exit 0, 95, 58 and 74 seconds. This session's first start, with `TERMS`, was stopped by this session once it saw the word halves were done: nothing was killed for memory.
- 515c-1 (0490, 0501, 0506, 0528; China now 0579): 32 archive sources, no new figure. 515c-2 (0491, 0528): 52, none. 515d-2 (0520): 55, none. How they were read: the passages printed were searched for the words for oil, lamps, candles, braziers and fire-making, and those holding one were read around the word; the rest were not read one by one.
- Looked into and FALSE: `kusano-1996-kinsei-shijo-keizai` (2f678fe214af) names lamp oil and candles beside a village of Nasu district, but they are goods in its Edo price index, and the village gives only a rice yield. No village price. Doolittle, Staunton, the Chinese Repository and two travelers name candles or braziers, with no price beside them.
- **THE LIMIT, for whoever writes the reply.** The meaning index was last built on 2026-10-29. Every hit is a capture of October 2026, and no question above 0315 came up. The archive holds about 4,000 captures of November and December that it has not read, this feature's own sources among them. So a meaning half is "nothing found in the archive as it stood in October"; the word halves, by `pages6`'s notes, covered every archived text. The same holds for the meaning search 515d-1 of this morning. `make semantic-index` was not run: it takes half the cores (the load was 57 on 22) and pushes to the archive.
- VERDICTS: none changes. Every SILENT stands and PROVISIONAL comes off, with that limit said in the comment.

ITEM 2, THE ACCOUNTS T05 LEFT (compared with the lists in `qb-handoff-2.md`, `qb-handoff-3.md` and `c2-checks.md`):
- WRITTEN in `pages6`, seen in its diff and not read again on the scans here:
  - 0519: the round lanterns of Edo's two holding houses, 1867, and the magistrates' offices' that month; Akita's basket lantern, 1850; the re-papering in a story of 1699, naming 0497; a mission's lantern at Jiading, 1690s.
  - 0525: Akita's standing lamps, 1850; Ryukyu's, 1861.
  - 0520: the shogunate's clay braziers of the 1660s with box, trivet and tongs; Ryukyu's glazed one, 1861; a sword hall's, 1842; Suo's tinder, flint and kindling, about 1841; Jiading's stove and tinder, 1690s.
  - Beyond T05: 0490 an oil of 1657 and Sado's rate of 1714; 0491 candles of the Kanto villages and Mount Fuji 1855; 0579, lamp oil in China, split off 0490. The `Used for:` words are added on the eight entries `c2-checks.md` names.
- NOT WRITTEN in either tree: Tokuyama's candles of 1861 (S3b's `FOR THE MERGE:`). Read here on the page image, NDL 910091 frame 98, p. 184 (archive df67b7bd53fb): it is there as the pass says. Its words are below.
- NOT IN 0520: Akita's tongs, 125 mon a pair (1850, NDL 980789 frame 107, the pass's reading, not read here). A small thing, left to the coordinating session.

FOR THE MERGE (after `pages6` lands; a page session applies these, and they owe the usual checks on 0491 and on the entry):
1. `research/questions/0491-*.html`, h3 candles-by-size, after the bullet on Mount Fuji:
   `<li><strong>In the far west five candles were <span class="money" data-amount="1.3" data-coin="monme" data-era="edo-1860" data-paid="Tokuyama region, 12th month 1861, five candles">1.3 monme</span> in 1861.</strong><br>They are in a list of prices for the last month of that year, in a family history from the Tokuyama region, with no size given.<sup class="fn" data-note="tokuyama-candle"></sup> The list mixes paper notes and coin and does not say which this is. At the 88 mon it reckons to a monme of notes, one candle was about 23 mon.<sup class="fn" data-note="candle-arithmetic"></sup> No day wage of that place and year was found; the nearest used here, an Edo tobi's 300 mon of the 1830s to 1850s, would have bought thirteen.</li>`
2. Its `.notes.html`: `<li data-note="tokuyama-candle"><a href="https://dl.ndl.go.jp/pid/910091/1/98"><code>waga-ie-waga-han-ndl</code></a> - 「Prices in Bunkyu 1 (1861), twelfth month」 (translated; <span class="orig" data-orig="tokuyama-candle#1"></span>); 「candles, five, 1 monme 3 bun」 (translated; <span class="orig" data-orig="tokuyama-candle#2"></span>); 「Two bundles of paper, 360 mon in coin (4 monme in notes and 8 mon)」 (translated; <span class="orig" data-orig="tokuyama-candle#3"></span>)<!-- p. 184, page image of frame 98 --></li>`
3. Its `.originals.html`: #1 `original: 「文久元年（一八六一年）物價　十二月」`; #2 `original: 「蠟燭五挺一匁三分」`; #3 `original: 「半紙二束錢三百六十文（札四匁と八文）」`.
4. The comment of candle-arithmetic: `Tokuyama 1861: (360 - 8) / 4 = 88 mon a monme of notes; 1.3 x 88 = 114 mon, / 5 = 22.9; 300 / 22.9 = 13.`
5. `44550-waga-ie-waga-han-ndl.html`, Used for: `; candles in 1861`. The same book stands also as `wagaie-wagahan-ndl-950887`; 0476 cites this list by the key used here.
6. In 0490, 0491, 0501, 0506, 0520 and 0579, wherever a comment says the meaning half is `still owed, held for memory`: `its meaning half run 2026-12-24, over the index built 2026-10-29: nothing further`. In 0528's two notes, `their meaning halves run 2026-12-24, over the index built 2026-10-29: nothing further`.
7. 0528's verdict comment still reads `Every SILENT is PROVISIONAL: archive searches KEY=515c-1 and 515c-2 are owed`: put `The archive searches KEY=515c-1 and 515c-2 ran on 2026-12-24, their meaning halves over the index built 2026-10-29: nothing for before 1603`.

A FACT OUTSIDE THE WINDOW, same page and the next (pp. 184-185), read on the image, for 0490 if wanted, dated and with no verdict: in the first month of 1871 lamp oil was 6.25 monme for 2.5 go, a candle 0.5, a bundle of kindling 0.4, and a day's hire 6; by the eleventh month the oil was 7.5. So 2.5 go was about a day's hire.

FOR THE REPLY ON diagram#53, once `pages6` has landed: what a reader finds new is the list under "WRITTEN in `pages6`", in 0490, 0491, 0519, 0520, 0525 and 0579. 0501, 0506 and 0528 gain no figure, only the searches' results. Item 1 above adds 0491's Tokuyama candle once it is merged.

STILL OWED:
- The landing of `pages6`'s commits, then the seven edits above and their checks, before T05 is ticked and T06's reply goes out.
- One scan under two keys, NDL 2587573: `bukka-kakiage-ndl-2587573` (46760) and `bukka-kakiage-3-1842-ndl-2587573` (46820). Both still stand in `pages6` too: keep one.
- `make page-check` for the glossary terms 37940 to 38300, as `c2-checks.md` has it; not looked at here.
- A meaning index that holds the captures since 2026-10-29. It touches every feature's searches, not this one alone.

FOR A CORRECTION TASK: none.
