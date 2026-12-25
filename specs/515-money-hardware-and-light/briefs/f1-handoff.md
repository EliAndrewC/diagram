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

## Session T05 (2026-12-24, tree pages3)

`pages6`'s commits had landed, so the seven edits under `FOR THE MERGE:` above were applied, and T05 closes on them.

- 0491 (`candles-by-size`): Tokuyama's five candles of 1861, 1.3 monme, read again on the page image (NDL 910091, frame 98). The page says that whether the sum is notes or coin is not known: the 23 mon a candle holds only if it is notes.
- 0520 (`brazier-other`): Akita's twenty pairs of fire tongs, 1850, 2,500 mon, an eighth of a day's cash pay a pair, read on the page image (NDL 980789, frame 107).
- 0490, 0491, 0501, 0506, 0520, 0528, 0579: their comments say the archive searches ran whole. Every SILENT stands.
- The scan NDL 2587573 had two keys: `bukka-kakiage-3-1842-ndl-2587573` is joined to `bukka-kakiage-ndl-2587573`, 0518's note with it.
- 0519, 0520, 0525: "the domain's own money" is dropped, since the pages read (NDL 980789, frames 106-107) name the money only as 調錢 and do not say whose it was. No figure changed.
- The page images of all three frames are in the kept store, under their keys.
- CHECKS: source-reader 0491#tokuyama-candle and 0520#akita-tongs, all claims READ; translation-check 0491 (4 FAITHFUL, 1 LOOSE, applied) and 0520 (4 FAITHFUL); source-applicability on the three entries (one lacked two limits, applied: the clogs of 1861 were bought at Shimonoseki); quote-check 0518 SUPPORTS.
- PAST THE ROUND CAP, not run: quote-check on 0491 and 0520, record-format on 0518. The passages were compared with the page images by the session and by the source-reader.

VERDICTS, moved here from the head of the two pages, which had reached their size cap (queue A's pages keep theirs in a handoff too):

- 0491: Japan: price by weight ATTESTED for Kyoto 1741-1871, Edo 1710-1716 and 1818-1871, Osaka 1818-1871 (Mitsui), and for Edo 1842; price by size ATTESTED ONLY FOR Edo 1842 (one to ten candles for 100 mon, strictly by weight), an Edo guard post 1843, a 100-monme candle 1616 and painted candles at Hirosaki 1758. Vegetable wax by name (haze) in a price SILENT. 1603-1615 SILENT; before 1603 it is question 0528. What pleasure houses charged a guest for a candle ATTESTED ONLY FOR Kyoto and Osaka 1802, a charge and not a shop's price. Users ATTESTED for a lord's household, a guard post, pleasure houses, a village's buyers; a city block (Edo 1867, a month's sum); a poor household SILENT. Hours by size ATTESTED ONLY FOR two makers' modern tables and one modern test; a period text SILENT. An hour of candle against oil: no source sets the cost side by side, and a modern trade column ranks only the price; this project's arithmetic stands in its place. China: by weight ATTESTED for Beijing (1570s-1590s, 1615, 1736), by the piece ATTESTED ONLY FOR Jiading in the 1690s; a month's outlay, no quantity, Huizhou 1802; hours and the comparison SILENT. The archive search KEY=515c-2: its word half read over every archived text 2026-12-24 (small candles of the Kanto villages and at Mount Fuji 1855); its meaning half run 2026-12-24, over the index built 2026-10-29: nothing further
- 0520: Brazier: before 1603 ATTESTED for To-ji at Kyoto, 1446-1466, its stuff unsaid, and in rice for two temples' papers of about 889 and 1185 (session S4b, a museum's database); the 1600s ATTESTED ONLY FOR the shogunate's bookbinders, 1666; 1700s ATTESTED ONLY FOR Narumi 1764 and Honjo 1790; 1800s ATTESTED for a guard post's clay pot, Edo 1842, and ATTESTED ONLY FOR offices' and exiled nobles' box braziers 1829-1868. Bronze, lacquered or porcelain SILENT. Flint, steel, tinder, kindling ATTESTED for Sakai 1842; kindling for Edo 1842; a tinderbox and one place's steel, 1860s; tinder by the mon, a moralist's book of the mid-1800s; before 1603 a fire striker and flint ATTESTED ONLY FOR To-ji's accounts, 1475-1540, sulfur for a temple at Kanazawa, 1419-1424; 1541-1800 SILENT, tinder and kindling before 1800 SILENT. China: official rates 1736 and 1615, a county's allowance in a book of 1593; a stone with tinder and a small stove bought ONLY FOR Jiading, 1690s; a steel SILENT. The archive search KEY=515d-2: its word half read over every archived text 2026-12-24 (a training hall's brazier of 1842); its meaning half run 2026-12-24, over the index built 2026-10-29: nothing further

## Session T07 (2026-12-24, tree pages7)

The close, with what queue A had left: T03's figures stood on staging already (Kitami 1692 in 0494, 0507 and 0514; the river works' nails in 0499; the tinker's rounds and the link to 0497 in 0515; 0270 and 0276 corrected by 514 T09).

- ARCHIVE SEARCHES 515a-1, 515a-2, 515b-1, 515b-2: the word half ran, every term set of launch.md over the newest capture of each source (6,652 texts), the words of a set within 120 characters. 159 sources had a hit. Every hit beside a sum of money was read, and one passage of each other source. The meaning half was NOT run (this session was barred from it).
- FOUND, and written in: 0507 two villages of Saitama county, 1830 and 1862; 0492 a sword hall's nails, Edo 1841; 0514 a Mino household's pots, 1765-74 (Kashimo booklet, p. 20, found by the source check); 0515 a tinker's 300 mon in a play of 1866, a smith's 3 monme for a pot's bail in 1841, a household of Kashimo sending its vessels to a tinker in 1774.
- FOUND, not used: Kumehara's 丸錠, five at 80 mon (PDF p. 32; what it was is not clear); Satsuma's old iron, pots at 24 mon and nails at 16 a kin as metal (6756_20230221111232-1.pdf, the year not settled); a court noble's 5.2 to of rice to a nail smith of lower Kyoto, 1593 (kiyo0020-kawato.pdf), with no count; the Hagi domain's shipload of nails for its Edo mansions (miyazaki2000.htm), whose building 0493 has.
- THE SOURCE ENTRIES listed under FOR THE MERGE in qa-handoff.md and qa-handoff-2.md: all nine now say what queue A used them for, with their frames and limits; morisada-manko-6-ndl had its words already.
- THE FOUR CHINESE TEXTS of qa-handoff-3.md: LEFT. Chinese Wikisource refused liubian-jilue again (HTTP 429, "we suspect this request is automated"), so the other three were not asked for. Nothing of them is on a page.

- NOT USED for 0514: the river works' 鐵鍋 at 0.05 tael a jin (`zhihe-zouji-shu-2`). It is a misprint for 鐵鋦, the cramp that ties facing stones: 行水金鑑 175, which copies the schedule, has the cramp, and one sluice takes 1,800 of a jin each. Written in and taken out again in T07; do not add it back.
- LEAD, not cited: the smiths' agreement of 1841 in 0515 may be from Maruoka in Echizen, where the 馬面武治家文書 were kept; the prefecture's catalog record (data_id=010-290282-0) answered 403.
- PAST THEIR ROUND CAP, read by the session against the source instead: 0492 source-reader and quote-check; 0507 record-format and translation-check; 0514 quote-check, record-format and translation-check (the Kashimo pots); 0515 quote-check and record-format (the last rewordings).
