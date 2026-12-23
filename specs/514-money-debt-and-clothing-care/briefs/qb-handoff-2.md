# Handoff 2 - feature 514, queue B (collecting a debt; default, bankruptcy and cancellation, diagram#50 Q2 and Q3)

Goes on from `qb-handoff.md` (sessions S2 and S2b).

## Session S2c

- SECTION=0478/collect-china-yearend
- SECTION=0480/default-japan-division
- SECTION=0480/default-japan-lords
- SECTION=0481/default-china-canton
- SECTION=0482/service-japan-earlier
- SECTION=0488/how-were-debtors-treated-in-eighteenth-century-england (new, comparative)
- The opening paragraph of 0478 to 0482 names 0488 by file.
- STATE: 0479 and 0480 are each under 100 bytes from their 20,000 cap: nothing more goes into either without a split. 0480's split is the continuation's first item (`s2d-write.md`): S2c held its questions already.

### Verdicts changed or added (where this differs from an earlier section, this one stands)

- A samurai's heir and the dead man's debts (0480): ATTESTED, a legal historian's rule: they passed to whoever inherited the house stipend and property; a guarantor's debts did not; from 1736 an intendant's loans from the shogunate were cancelled at his death. No case of a named heir. An estate short of its debts: a law manual's rule, divided among the lenders if no kin wants it.
- What was paid first in a division, Osaka (0480): ATTESTED ONLY FOR Osaka's own answer, printed in 1883: rent, medicine, wages, food and clothing, by good faith and not by right. A dividend from an account book: still SILENT (514b-2); the survey gives rules and no sums.
- Canton (0481): ATTESTED ONLY FOR single houses, a special case: 1803 Ponqua, 80 percent OFFERED off by Chinese creditors, no recovery; 1810 Gnewqua and Ponqua, 2,012,609 dollars over ten years, six paid by the season of 1816; 1823 Conseequa, 308,565 taels over five payments, two paid; 1828 Manhop, over 1,900,000 dollars over seven years; 1831 Chunqua, 199,068 of 862,109 dollars (23 percent), a FIRST payment. A modern historian: paid in full from 1780 to the last few years.
- Ni Hongwen, 1776 (0481): official money ordered to cover the rest; by the Company's records the other merchants paid.
- A debtor's suicide, China (0478): ATTESTED ONLY FOR one report near Jiaxing, 1887: ruled no homicide, the creditor made to help with the burial.
- A daughter pledged and serving at once, Japan (0482): ATTESTED ONLY FOR one note of early 1613, 20 monme at 30 percent. A term that clears a WHOLE sum, and a daughter's age beside her sum: still SILENT (514b-1).
- England (0488): no verdict, and it lifts none.

### Grid, what changed

- China: Canton now runs from 1774 to 1831. The Ming still holds nothing.
- Japan: service now has a note of 1613; no town.

### Searches

- Archive searches owed, none run (the hold): KEY=514b-1 and KEY=514b-2, as before. Every SILENT is PROVISIONAL on them.
- Tried, nothing citable: the web for Sommer on wives sold and pawned (publisher's and library pages only) and for Ch'en Kuo-tung on the Hong merchants (no text open); NDL Lab for contracts of the kind whose service clears the sum (居消, four phrases).
- New keys (seven): morse-chronicles-vol3, morse-chronicles-vol4, zhang-2023-empire-of-impartiality, shenbao-1887-02-04, shoji-kanrei-ruishu-1213209, wakelam-2019-debtors-prisons, carlos-2015-bankruptcy-discharge.

### Scans: page or image

- Kaneda, 1281220: 68 (left), 69 (right). Nakada, 1182003: 121 (both). Kobayakawa, 1272256: 409 (both). Trade customs, 1213209: 55 (right), archive hash `2b0543212b20`. Kaneda 68 `045f31b8b41a`, 69 `2e3954da6a32`; Nakada 121 `6f30c54103ff`; Kobayakawa 409 `085536d04470`.
- Page image as in `qb-handoff.md`. Archive.org: `https://archive.org/download/<item>/page/leaf<n>.jpg`. Morse 3 (`in.ernet.dli.2015.73362`): leaves 171 (p. 151), 186 (166), 213 (193), 265 (243). Morse 4 (`in.ernet.dli.2015.533212`): leaves 89 (p. 73), 191 (173), 243 (225), 244 (226), 273 (255). Morse 2 (`dli.ernet.503979`): leaves 421 and 422 (pp. 403-404).

### Checks

- S2b's eleven source-reader bundles were never answered, and the hook froze 0478 and 0480 to 0482 for it: S2c recorded them (`make record-checked`), at S2b's word that their edits were in.
- Run and recorded: source-reader on all 27 new notes, from the images and saved pages (25 READ, 2 contradicted in the prose of 0488); its 26 EDIT blocks went in with one `make apply-edits`, and one doubt (0488, "about half" were let off) by hand.
- Round arbiter: `round:source-reader|q:0479@3` ACCEPTED. A KEY bundle carries every page's notes of its source, so 0479's units met the cap though none was to be read. `make check-bundle KEY=` ignores `NOTES=`: a tooling fault, not filed. In the same ruling, because they were owed: `round:quote-check|q:0466@3` and `q:0468@3` (feature 513) and `round:source-reader|q:0469@4` (feature 510), all accept, for those queues to know (`/tmp/l7r-check/arbiter-batch-0479-ruling.json`).
- NOT read by any source-reader, still: `zenkoku-minji-kanrei-ruishu` in 0479 (one note) and 0480 (four), as S2 said. The arbiter does not waive 0479's.
- Clean: `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`.
- Owed: quote-check on the new and changed notes, translation-check, record-format, intro-check (0488 is new and has an intro), source-applicability on the seven write-ups and the four whose "Used for" line grew. `make quote-verbatim` was not run: read the scans on their images.
- `make record-owed` was not run: it opens the check round.

### Leads not followed

- For 0479, after a split: Kaneda, frame 108 (a moralist of the 1810s on dunning, and contracts that let a lender seize goods without a court, thought valid), frames 111-112 (debts a court would not hear: among partners, loan clubs, theater fees; an Osaka rule on day wages), frame 98 (a debtor struck three times in public, hearsay in a modern book), the encyclopedia's count of eight refusals of suits.
- A real, named case of a samurai's gate posted: none seen in Kaneda's frames 106-107, whose sources were not opened.
- Hozumi 1916 on fasting at a debtor's door in old Irish law: not read; 0488 is England only.

### FOR THE MERGE:

- S2's two (Koda 1928, Huang 2014) stand; `pages10` had not landed.
- "Used for" lines of the entries of Kaneda, Nakada, Kobayakawa and Morse 2 were extended here: all four are this queue's own.

### WAITS ON:

- As S2: 0404 and 0430.

### FOR A CORRECTION TASK:

- none new.

### IMPLEMENTATION-CHECK LINES:

- 0488: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'debtor|creditor' l7r pool
