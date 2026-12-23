# Queue C's handoff, part 2 - feature 510, sessions S3c and S3d (part 1: `qc-handoff.md`)

## Session S3c

**Sections**
- SECTION=0447/how-a-fishing-village-was-taxed
- SECTION=0449/what-the-fish-wholesalers-took-and-paid
- SECTION=0450/how-much-fish-escaped-the-tax

**Archive searches: ALL FOUR STILL OWED** (KEY=510c-1 to 510c-4): `launch.md` on staging said HOLD: ON at the start and later in the session. Every silence stays PROVISIONAL.

**0448 is NOT touched**: zh.wikisource answered 429 to each of five reads, so neither Chinese text could be archived. Both were read in the pass's saved copies; what they say, exact passages with it, is in the continuation's brief (S3d).

### Verdicts changed since S3b
- Q1 (`0447`), share laid down: now with the 1600s in Iyo - Ozu a seventh from 1625, sardine nets a twentieth from 1641 - Uwajima a fifth of the catch or its goods, the shogunate's land in Iyo a hundredth of sales to 1769, Sakai a tenth of sales from 1763. Matsuyama NONE after 1761 (a historian's word). Shares turned into fixed sums: ATTESTED (Iyo 1769, Sakai 1787, Shishikui twice).
- Q1, a whole village's bill: ATTESTED ONLY FOR Futtsu, 1811: 122 of 135.5 kan of ei on fishing, no catch beside it. Edo's fishing quarter: ATTESTED ONLY FOR Fukagawa, 1792, 66,700 mon in place of daily fish.
- Q1, before 1600: also a net ground's 2,000 flying fish or 1 kan, 1332. No share.
- Q1, burden as a share of a catch: UNCHANGED, Habu alone here.
- Q3 (`0449`), the wholesaler's dues a year: also Sakai 1787, 1,500 monme from 20 houses (75 each, a division). Collecting the lord's due: on the shogunate's land in Iyo the historian infers it ("seems") from a rule of 1809.
- Q3, the castle's fish: 59 percent above the fixed price granted in 1743 to a contractor who had asked to be released; live bream bought at 16 percent of the town's price in 1865, the dealers' own figure.
- Q3, before 1600: Yodo's market paid a noble house 1,200, 1,000, 700 and 300 mon in 1520.
- Q3, the fisherman's share of a city price: still SILENT, provisional. A landing price (live bream, 250 mon, 1751-1764, hearsay) and a town price (26.5 monme, 1865) are a century apart and no share is drawn.
- Q4 (`0450`), known and answered: Shishikui's fixed sum because of sales on the side, the share still being collected at the office and the sum paid out of it ("half contract"); leave to sell at sea bought in Iyo, 25 monme a net boat. An untaxed share: still SILENT, provisional.

**The GM's guess, met further**: "sell to a wholesaler and then they get taxed" - in Iyo the wholesaler gathered the tax itself; "a million ways to get around that" - Shishikui's domain fixed the sum it was owed, in part for that reason.

### The canon beside it
No contradiction found; nothing new quoted.

### The pass's readings that were wrong on the page
- Iyo's volume is the LAST (下巻). The fixed sum of Kawarazu and Sakurai is a due on outsiders' nets, whether they came in or not (入漁の有無): not used.
- Sakai's 1,500 monme is the wholesalers' together by the settlement of 1787; the guild's record says 1,500 EACH, which the historians doubt. The page gives both.
- Tsuchiura (KA1807) splits a commission and names no rate and no lake fish: not cited.
- The Edo-Tokyo Museum paper holds much more than the pass took: the town's price of bream beside the castle's.
- The Guangdong memorial is Wang Shijun's of 1729, and *Xu wenxian tongkao* 24 has the fish tax of 1578 by province (for S3d).

### The grid's empty cells
Periods: any burden before 1841 but Izu's (0425). Places: Kyushu; mainland China as S3 says. Kinds: lakes; a river's or pond's sum.

### New keys (8)
ehime-kenshiko-2-ndl-925916, fukagawa-kushi-1-ndl-1020207, shishikui-sonshi-ndl-918739, dai-nihon-shiryo-9-12-ndl, futtsu-gyogyoshi-ndl-802579, sakana-osamenin-shirabe-ndl-2587566, ota-2008-edojo-chotatsu, haruta-2010-seigyoreki. `sakai-shishi-1930-3` stood already and is cited again, its entry not changed: its "Used for" does not name the fish.

### Scans a check must see (archive path; all read on the image by this session)
- 925916 (Iyo): koma 436 `67/67479c378493`, 437 `6b/6b0a806ffdc7`
- 1155035 (Sakai): koma 292 `29/29a14cd8e4fc`
- 1020207 (Fukagawa): koma 113 `b4/b445d0ba052a`, 114 `89/89eefecfedaf`
- 918739 (Shishikui): koma 34 `b5/b5ddbba17898`
- 802579 (Futtsu): koma 84 `8c/8c18f871a5cb`, 85 `97/97e098ba6035`
- 3450622 (Yodo): koma 49 `7a/7ae5bf7de777`
- 2587566 (the contractor, CURSIVE): koma 16 `8a/8a1c1f3a2a49`, 17 `01/01f214d913a1`
- Haruta 2010 `e0/e0cec46e09fb`: printed p. 59 is file page 9, vertical text its text layer breaks
- Ota 2008 `9b/9b4b99b8ba78`: pp. 69 and 74 are file pages 7 and 12. THE ARCHIVE COPY IS AN ERROR PAGE: the museum answered the archiver HTTP 406 twice, so a check reads the PDF from its address, where a plain fetch follows the redirect and opens it; the archiver's request wants a fix, or the PDF a place on the GM's list
- The NDL archive copies are the viewer's page, not the picture: render from `https://dl.ndl.go.jp/api/iiif/<PID>/R<koma, 7 digits>/full/2000,/0/default.jpg`.

NOT-CHECKED or NOT-ON-PAGE by `make quote-verbatim`, to be read on the image: every passage of the seven NDL scans above and Haruta 2010's.

### Implementation-check lines
S3's stand; no new question.

### Leads not followed
- In the continuation's brief. Besides: Hiwasa in Awa paid the fifth through an office of its own whose boats and nets were lent and repaid (NDL 1176946 koma 139, image read), which adds no cell; its koma 151 not read. NDL 1020207 koma 114 shows Fukagawa's sum still paid for 1835.
- NDL 2560885 koma 263: not pursued, the Choshu survey being queue A's and B's.

### FOR THE MERGE:
S3's lines stand, and:
- To 0447, from `suisan-chosa-shiryo-3-ndl-1234176` (held in `pages4`): Shimizu's tenth of 1759 (koma 48), an Izu shore's 7 and 10 in the hundred (koma 45), Tanami's "a little over a tenth" in fish and Kushimoto's seventh with 200 mon a boat (koma 109), all answers written after 1868. The passages are in `passes/c-taxes-1-tax-japan.md`, S5; not re-read here. To 0450, the same volume's koma 48: the order of 1773 at Shimizu.
- To 0449, from `koji-ruien-897690-ndl` (held in `pages11`), koma 34: Miyakoshi's later rates, 3.5, 6 and 8 percent; not re-read here.

### WAITS ON:
S3's lines stand.

### FOR A CORRECTION TASK:
S3's lines stand, and `ei-sen` in the glossary: see the end of this section.

### Checks run and owed (Session S3c)
- source-reader: run on all eight new keys from their bundles, and on `sakai-shishi-1930-3`'s two notes from the page images; every finding applied. Futtsu's rate of ei to gold now has a note of its own (`jawiki-sanka-seido`, question 0287's source).
- What the readers found wrong, now mended: Matsuyama's dues are only told as taken BEFORE 1761, with no year for their end; Shishikui's share was still collected under the fixed sum; the 12,000 ryo is the fish wholesalers' guilds' own and not all the castle's fish; the bream's shore price names neither Izu nor who paid it; the contractor of 1743 was granted 59 percent and did not name it; Fukagawa's paper names no castle; Sakai's second paper is of the next month, not the next year; Futtsu's compiler regrets the loss of tax records only.
- Not re-read since: notes whose words were mended after their reading, and `jawiki-sanka-seido` in 0447. `make record-owed UNANSWERED=1 Q=<n>` names them (it takes one to three minutes a question).
- To weigh in the checks: 地小買 (Futtsu) read as small buying on the spot; 一乘込 (Iyo) read as a net boat's crew; the reading Tsurube for 汲部, which no page found gives.
- OWED: quote-check, record-format, intro-check (0447, 0449, 0450), source-applicability (the eight write-ups), translation-check (`make translation-owed`).
- Run clean: `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`. No new glossary term was made. The glossary's `ei-sen` says its rate is not in the record; 0287 and now 0447 give 1 ryo to 1 kan, so its definition wants a look (FOR A CORRECTION TASK: `l7r/diagram/interactive/assets/glossary/24710-ei-sen.json`).

## Session S3d

**Sections**
- SECTION=0448/how-fishermen-were-taxed-in-ming-and-qing-china
- SECTION=0449/what-the-fish-wholesalers-took-and-paid
- SECTION=0450/how-much-fish-escaped-the-tax
- SECTION=0452/what-was-the-tithe-on-fish-in-europe

**Archive searches: ALL FOUR STILL OWED** (KEY=510c-1 to 510c-4): `launch.md` on staging said HOLD: ON at the start and near the end. Every silence stays PROVISIONAL, and the coordinating session has them run once it writes OFF.

zh.wikisource answered this session's one read of each page, through `make archive`, and both texts are archived. `make quote-verbatim` was refused there again (429); every original this session took from the two pages was found on the archived copies by a script before the readers ran, and the passages added after them were copied from the same copies.

### Verdicts changed since S3c
- Q2 (`0448`), the fishing tax through its offices: now ATTESTED for the Ming empire, 252 offices in 1382, a staffing scale from 300 to 10,000 shi of rice, turned into money by an order of 1385; lost households to be replaced from new boats, 1455 and 1457; silted lakes let off, 1439. Huguang's lakes had the most offices, so LAKES AND RIVERS are now ATTESTED for the form, with no sum for a boat or household.
- Q2, what it came to: ATTESTED for 1578 by province (Fujian 7,100 taels, Jiangxi 1,480.5, Songjiang 557.46, and others; Huguang and Zhejiang in paper money, not converted). Guangdong is not in the list.
- Q2, share of a catch: ATTESTED ONLY FOR the southern rivers under the Yuan, 1285: seven parts in ten to the office, which supplied the gear, so a state fishery more than a tax. Under the Ming and the Qing: still SILENT here, provisional; Zhangpu's phrase waits under FOR THE MERGE.
- Q2, salt: also Guangdong, 1729: 0.35 tael a boat, offered to the salt depot's merchant to escape official salt. No tax; no period given.
- Q3 (`0449`), the wholesaler's dues a year: also, in 80-mon silver, one dealer at Akiho 100 monme (1760), Hirao 200 (1767), Tonomi 300 (1860), Kariya 3,000 (it seems from 1838), Habu 5,300 (1859).
- Q4 (`0450`): Guangdong's "dry tags" of 1729 (salt dodged, not a fish tax), known to the officials; a stretch of the Yellow River let off by rule, 1397. An untaxed share: still SILENT, provisional.
- Comparative (`0452`), no verdict: Norway, five fish a man to King Sven, a saga's word.

**The GM's guess, met further**: Guangdong's boats paid a merchant a little to be left alone, one more of the "million ways to get around that".

### The canon beside it
No contradiction found; nothing new quoted.

### The brief's readings that were wrong on the page
- The 0.35 tael is what the fishermen OFFERED. The governor-general then forbade it and ordered salt sold at a reduced price; the text does not say outright that the sum bought the tags, or who issued them.
- Item 4 needed no split: the four dues fit in 0449 (about 19,700 of 20,000 bytes). ANY further addition to 0449 splits it.
- The Ming writer's word on the offices (大學衍義補) is conditional: they lose money if the paper money does not pass.

### The grid's empty cells
Q2: what one boat or household paid on any lake or river; Zhejiang and Fujian but for the totals of 1578; Guangdong's fish tax. The rest as S3c.

### New keys (3)
xu-wenxian-tongkao-024, zhupi-yuzhi-073-2, heimskringla-norway-taxes. `kibe-choshu-uoichiba-2` is cited again and its entry mended.

### Scans a check must see
None new. Archive copies: Xu wenxian tongkao `a4/a4eb301fb335`, Zhupi yuzhi `17/1785763311e8`, Heimskringla `1a/1ae3d2c1a965`. Kibe part 2 `30/307629f4277e`: Kariya and Habu file page 2, Akiho 4, Tonomi 10, Hirao 13, note 5 on 23, read in the PDF's text layer (columns broken) and not on the image.

### Implementation-check lines
S3's stand; no new question.

### Leads not followed
- Xu wenxian tongkao 24 also has a rate for paper money of the 1450s, for reeds and not fish: 10,000 strings to 22.5 taels.
- The Qing's quotas beside 1578's (Fujian 7,100, then 8,406 taels) wait on `daqing-huidian-zeli-050`.

### FOR THE MERGE:
S3's and S3c's lines all stand: none of the keys they name was in this tree on 2026-12-23. For 0449 the lines need a split first.

### WAITS ON:
S3's lines stand.

### FOR A CORRECTION TASK:
S3's and S3c's lines stand; none added.

### Checks run and owed (Session S3d)
- source-reader: run on the three new keys and on 0449's new note of `kibe-choshu-uoichiba-2`; one claim CONTRADICTED (the Ming writer's condition) and every other wording finding applied.
- Not re-read since: the notes mended after their reading, and passages added after it: `xu-wenxian-tongkao-024-6#3`, `zhupi-yuzhi-073-2#4` (0448 and 0450), `kibe-choshu-uoichiba-2#6` (0450), `kibe-choshu-uoichiba-2-2#5` and `#6` (0449). The reader itself supplied the zhupi and kibe originals.
- OWED: quote-check, record-format, intro-check, source-applicability (the three new write-ups and the one mended), translation-check (`make translation-owed`), all for the check session.
- Two stray closing-tag lines at the ends of 0448 and 0449 are removed.
- No continuation is written: what is left is the archive searches (on HOLD) and the merge.
