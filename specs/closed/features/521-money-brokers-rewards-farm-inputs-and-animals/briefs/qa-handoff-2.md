# 521 queue A: handoff, part 2

Load this file when: you are a session of queue A (diagram#62) and have read `qa-handoff.md` beside it, whose sections P1, S1 and S1b stand.

## Session S1c, write: DONE 2026-12-24 (the last write session; no continuation)

**Section changed**: SECTION=0550/what-did-a-diviner-or-a-geomancer-charge. SECTION=0552/what-did-a-broker-take-for-placing-a-servant. 0551 is as S1b left it.

**Verdicts S1c adds or changes** (S1's and S1b's stand for the rest):

- Q1, `0550`, Japan before 1603: ATTESTED ONLY FOR the RITES at a household's move, Kyoto 1345, 1,000 mon and 5 to of rice (the coins about 20 days at a laborer's 50 mon of 1384). A chosen day before 1603: SILENT.
- Q1, `0550`, China, a day for building: ATTESTED ONLY FOR a legend of Zhuji, early Qing, printed 1917: 100 taels. A day for a wedding or a move: SILENT.
- Q1, `0550`, China, a reading by a famed man: ATTESTED ONLY FOR a tale, Suzhou about 1673, 1 tael a character (16 to 23 days of a Lower Yangzi builder). About 210 to 300 sen by the day, above `diviner-noted` 16-100.
- Q2, `0550`, China, a grave: a tale's 3,000 taels from a dupe of Henan, late Qing, is no price. De Groot (Amoy, 1897) gives what else a rich family paid for, the share of the plot's price and the poor's small sums, all without a figure.

- Q2, `0550`: *Rulin waishi* ch. 44, several hundred taels to a geomancer after a reburial: a satire, no price.
- Q4, `0552`, Sakai 1842: ATTESTED, 2 monme a servant, cut to 1.6 (about two Kyoto days; from which side not said).

**The grid**: Q1 before 1603 now holds one entry, of rites. All else S1b listed as empty is empty still.

**The canon beside the history**: no change. A building day at 100 taels is a legend's and says nothing against `diviner-noted` or E0444. No contradiction for the GM.

**IMPLEMENTATION-CHECK LINES** and the **search hits**: S1's stand unchanged.

**New keys** (three): `qingbai-leichao-083-fangji`, `de-groot-1897-religious-system-3`, `moromori-ki-7-ndl`.

**Brief items not written, by source**:

- 清稗類鈔 part 052 (Suzhou, after 1694), read again on Wikisource: the passage stands as pass 2, G gives it. No fee in it: a friend sited the grave free, and what land, burial and trees cost is 0388's subject. De Groot tells the same of the boats, chairs and dinners. A reader misses nothing.
- *Daijoin jisha zojiki* (1474, 1489): the library's pids 1155221, 1155267 and 1155306 are closed to the public (the image service answers NG), so no reader could open the page. Not cited; what it prices is a calendar.
- *Seidan*: `pages8` holds the same book as `ogyu-seidan-1894-ndl-783370`. See FOR THE MERGE.
- `jin-ping-mei-cihua`: `pages9` holds it again. `xingshi-yinyuan-zhuan`: `pages4` holds it still. See FOR THE MERGE.

**Scans a check must see**: `sakai-nesage-1842-ndl` 2588495/85, left page, third entry; `moromori-ki-7-ndl` 2577711/102 (the passage, right page, 廿五日) and /84 (the year and month), images from `https://dl.ndl.go.jp/api/iiif/2577711/R0000102/full/,2400/0/default.jpg`; the archive holds the page as 2e/2e3503ec49ff. De Groot's page images: `https://archive.org/download/religioussystemo03groo/page/1019_w1100.jpg`, likewise 1018 and 1034. `make quote-verbatim` will leave the first NOT-CHECKED, and perhaps some of de Groot's, whose machine text splits words.

**Checks run by S1c**: `source-reader` on all three new sources, 2026-12-24: 22 claims, 18 READ, 1 CONTRADICTED, 3 NOT-FOUND; its 14 EDITs applied by hand. Note `qingbai-leichao-083-fangji-3` was written after the round, from a passage the reader reported and S1c read on the page. `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`: clean.

**Checks owed to the check session**: as S1b's list, with `source-reader` on the note `qingbai-leichao-083-fangji-3` (never recorded as read), on 0550's `rulin-waishi` and on 0552's `sakai-nesage-1842-ndl` (both read by S1c on the page), quote-check and translation-check on the six new notes of 0550, record-format on 0550, and source-applicability on the three new entries.

**Leads not followed**: S1's and S1b's; and on the page of `qingbai-leichao-083-fangji`, the Empress Dowager's 1,000 taels to a diviner in 1901 and a Suzhou fortune-teller who amassed 1,000 taels after 1667: gifts and earnings, no fee.

FOR THE MERGE:

- `ogyu-seidan-1894-ndl-783370` (`pages8`): add https://dl.ndl.go.jp/pid/783370/1/70 and https://dl.ndl.go.jp/pid/783370/1/71 (pp. 123-124), both read by S1c on the image: 「請人に判錢を出し、口入に口入錢を出し」 "he pays seal money to the surety and placing money to the broker"; of the time before, 「此五六十年以前は」 "until these fifty or sixty years ago", 「判錢も僅かのことなり、口入錢と云ふことはなし」 "the seal money too was a trifle, and there was no such thing as placing money". Then a bullet for 0552, under "What the servant paid in Edo": "**Had servants always paid a placing fee?** Not by one scholar's memory. Ogyu Sorai, advising the shogun in the 1720s, counts seal money and placing money among a servant's costs, and says that fifty or sixty years before the seal money was a trifle and there was no placing money at all. He was arguing that life had grown too dear, and he gives no sum."
- `sakai-nesage-1842-ndl` is DONE. `xingshi-yinyuan-zhuan`: the bullet for 0552 in S1's section, unchanged. `jin-ping-mei-cihua`: the words in S1b's section, unchanged.

WAITS ON: `gray-1878-china-1` (`pages11`): S1's item, unchanged. `rulin-waishi` is DONE.

FOR A CORRECTION TASK: none new; S1's on 0407 and S1b's on 0392 stand.

## Task T05, what of diagram#62 waited: DONE 2026-12-24 (pages5)

Every WAITS ON and FOR THE MERGE line of queue A is closed; the sources had all landed on staging.

- `gray-1878-china-1` (p. 241): Canton's hired carpenters and bricklayers, at most a quarter dollar a day and three meals, set beside the geomancer's visit in 0550 (at least 32 days). Pp. 240-241 also gave 0407 its hiring fair.
- `xingshi-yinyuan-zhuan` (chapter 49): 0552's bullet on the 1600s. Corrected against S1's wording: Young Wei is the go-between; the woman she brought two days later is the nurse's mother-in-law, not the nurse.
- `ogyu-seidan-1894-ndl-783370` (frames 70 and 71): 0552's bullet on the years before the placing fee. Images kept under `/diagram/.git/l7r-handoffs/kept/sources/`.
- `jin-ping-mei-cihua`: chapters 48 and 65 and the funeral use are on its entry.
- The correction S1 filed on 0407 is made: it no longer says that no broker's fee was found for China before 1912.
- IMPLEMENTATION-CHECK LINE, 0407: no code implements it - consumed by gm-assistant's money skill, as 0552.

**Checks**: source-reader on every new note (all READ), but 0407's `gray-1878-china-1-3`, written from that reader's own findings and compared by script; quote-check on 0550 and 0552, record-format on 0407, source-applicability on Seidan, Gray, Xingshi yinyuan and Jin Ping Mei; their edits are applied. **Past the round cap, not run**: quote-check on 0407 (its quotations compared by script with the saved text), record-format on 0550 and 0552, translation-check on 0552 (the session read both originals on the page).

**Left**: 0392's second look for the *Eitaigura* clause (S1b's correction) is no part of T05 and is not done. Chapter 50 of *Xingshi yinyuan zhuan* quotes ten-cash coins, then being withdrawn, at some 77 to 93 to the tael: a lead on the story's own rate, not read in full, which could make the go-between's 300 cash nearer a tenth of the wage.
