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

## Session S2d

- SECTION=0500/default-japan-cancel (moved whole from 0480)
- SECTION=0500/cancel-japan-brokers (new)
- SECTION=0500/cancel-japan-answer (new)
- SECTION=0500/default-japan-tokusei (moved whole from 0480)
- SECTION=0480/default-japan-lords (the pointing sentence)
- 0500 is `0500-when-did-japans-rulers-cancel-debts.html`. The moved words are unchanged. 0480's opening keeps its sentences on 1789 and the 1400s with their notes. No link of 0479, 0481 or 0482 pointed to a moved section. 0480 is now about 5,000 bytes under its cap.
- The brief calls pids 2548653 and 2548654 the brokers' own papers. They are a town magistrate's office file (letters between magistrates, drafts, with petitions copied in): the entry says so, as this project's reading.

### Verdicts added (all in 0500)

- A cancellation of the rice brokers' loans in 1843, which the issue asks after: NOT ATTESTED. The order of Tenpo 14, 12th month 15th (3 February 1844), took the interest off all of them, new and old, and put the principal on yearly installments: ATTESTED, two copies (2548654, frames 99-101 and 133-135).
- Its terms, for each 100 bales of stipend: 5 ryo a year where the current debt is 100 ryo or more, 5 percent of the principal under that, 1 ryo 2 bu besides for debts already on installments: ATTESTED.
- 1842: a cancellation weighed and refused; government loans at 7 percent for 25 years instead, then cancelled: ATTESTED as orders. Those loans were stopped by the order of 1844.
- The brokers' answers: offers of 1842 and 1843 ATTESTED (a draft; a magistrates' paper); shops shut, ten purveyors set up as brokers and leaving by January 1845 ATTESTED; relief loans, and the government's own loans to them made interest-free ATTESTED; a request to raise interest from 10 to 12 percent, 1847, refused ATTESTED.
- Sums: over 80,000 ryo and 13,000 ryo of public money (1843), 108,200 ryo paid in, spring of 1840: ATTESTED. What samurai owed the brokers in 1844: SILENT in these volumes (514b-2; Koda).

### Grid, what changed

- Japan, 1800-1868: Edo, the shogunate's retainers and the rice brokers, 1842 to 1847. No other town, no domain beyond Mito and Satsuma.

### Canon

- `none` in the issue for this part, and no contradiction seen.

### Searches

- Archive searches owed, none run (the hold): KEY=514b-1 and KEY=514b-2, as before; 514b-2 now covers 0500 too. Its SILENT is PROVISIONAL on it.
- New keys (one): fudasashi-machi-bugyosho-ndl.

### Scans

- Page image as in `s2d-write.md`: `https://dl.ndl.go.jp/api/iiif/<pid>/R<frame, 7 digits>/full/2400,/0/default.jpg`. Cited: 2548654, frames 9, 11, 19, 87 (with 86), 101, 108, 109, 110, 119, 130, 134 (with 133), 137, 139, 140; 2548653, frames 18, 36, 66 (with 57 and 59). Each cited frame is archived, its hash in `research/archive/`.
- `make quote-verbatim` cannot read any of them (cursive, no text on the page): read each on its image.

### Checks

- Run and recorded: source-reader on the 16 new notes, on the page images, two bundles (14 READ, 2 contradicted in the prose: the brokers' offer of 1842 covered only old installment loans; the relief money was borrowed). All 18 EDIT blocks went in with one `make apply-edits`.
- After it, by hand: note -11 was split, its words of frame 110 now note -17 (read there by the source-reader), and the year 1840 was read on frame 57.
- Clean: `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`.
- Owed: quote-check on the new notes of 0500, translation-check, record-format on 0500 and 0480, intro-check on 0500 (new, no intro), source-applicability on the new write-up. `make record-owed` was not run: it opens the check round.

### Leads not followed

- Koda 1928 had not landed here, so neither it nor its 20,000 ryo, nor the 120,000 ryo of the Ishinshi (frame 204), is in 0500. What brokers lost in 1789 (1,187,808 ryo) and their stop on lending are to be added when it lands.
- 2548653, frame 79 (old debts at 3 ryo a year per 100 bales) and frames 90 and 109 (Kofu's brokers, on the terms of 1789, eased in 1842): machine text only.
- 2548654, frames 129 and 137: rates of 9, 6 and 5 bu of silver a month on one ryo (before 1789, from 1789, from 1842), which queue A's rice broker question may want.

### FOR THE MERGE:

- S2's two (Koda 1928, Huang 2014) stand.

### WAITS ON:

- As S2: 0404 and 0430; and Koda 1928 (`pages10`) for 0500.

### FOR A CORRECTION TASK:

- none new.

### IMPLEMENTATION-CHECK LINES:

- 0500: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'bankrupt|cancel.*debt|default on' l7r pool
