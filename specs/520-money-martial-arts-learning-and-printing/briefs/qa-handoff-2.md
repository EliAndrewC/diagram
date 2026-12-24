# 520 queue A (diagram#59): the handoff, part 2

Load this file when: you write or check sword care (0564) or armor upkeep (0565) for feature 520, or write the reply on diagram#59. Part 1, session S1, is `qa-handoff.md`.

## Session S2 (write: Q3 and Q4), 2026-12-24

- SECTION=0564/sword-care-polish, sword-care-mounting, sword-care-upkeep, sword-care-early, sword-care-china (new question, Q3)
- SECTION=0565/armor-repair-work, armor-repair-cost, armor-repair-interval, armor-repair-china (new question, Q4)

### Verdicts, S2

| Q | Part | Verdict |
|---|---|---|
| 3 | polish by quality | ATTESTED ONLY FOR kind of blade, old or new, and finish: Mimasaka, 1665, ceilings, 2 to 26 monme (0564). By the smith or the worth of the blade: SILENT |
| 3 | polish, other prices | ATTESTED: Edo 1606, 23 mon Eiraku, a day's carpenter pay; Edo, later 1700s, 10 monme cut to 7 (a tale); Yamagata 1842, a polisher's DAY, 2 monme cut to 1.84 |
| 3 | new scabbard, lacquering | ATTESTED: Yamagata 1842, by grade, 3 shu to 2 bu, cut by order. Whether the wood is in it: not said |
| 3 | hilt wrap | ATTESTED: Edo tale, 5 monme cut to 3; Yamagata 1842, 8.5 monme a pair, cut to 7.25 |
| 3 | guard | ordinary: SILENT. Fine: under WAITS ON |
| 3 | whole new mounting | SILENT. Nearest: complete cheap swords, Edo 1860, 1.7 bu to 2 ryo; Bakin's part-refit of a pair, 1828 (FOR THE MERGE) |
| 3 | how often polished | SILENT in years. ATTESTED: the season (10th to 1st month) and wiping every five days in summer, 1705 |
| 3 | before 1603 | price SILENT; days ATTESTED, Engishiki, 927: 21, 25 or 28 for a sword, step by step |
| 3 | China | ATTESTED ONLY FOR the Ming ministry's budget, Beijing 1615: burnishing a saber, 0.117 tael of materials; repairing one, 0.167 of materials by the price list; refits by the thousand, 0.072 and 0.10 with wages. A shop: SILENT. Qing: a camp's sabers repaired at 20 years; no sum |
| 4 | relacing | price SILENT; ATTESTED ONLY FOR a loan of 3 ryo, Yonezawa 1793, the same for buying a suit |
| 4 | re-lacquering | ATTESTED ONLY FOR a payment to an armor lacquerer, Kyoto 1585, 1,500 mon, the work not named (new or old, one suit or more) |
| 4 | whole repair, Japan | ATTESTED ONLY FOR a lord's gift of 20 ryo (Shinjo 1774) and that loan; days: 41, Engishiki, 927 |
| 4 | years between, Japan | ATTESTED ONLY FOR one scholar's "five or ten years", later 1700s; no suit with two dated repairs |
| 4 | China, cost | ATTESTED ONLY FOR the Ming ministry's budget, Beijing 1615: 0.66 and 0.65 tael a cloth suit, 0.04 to 0.10 a helmet; 32 workdays a full set against 98 new. The pass had SILENT. A shop: SILENT |
| 4 | China, years between | ATTESTED ONLY FOR state stores: yearly, with three-yearly proposed (Beijing 1615); cotton armor at 10 years, remade at 20 (Guangdong, 1830s) |

Grid, found: Japan 927; 1600s (Edo 1606, Mimasaka 1665); 1700s (Kaga, Yonezawa, Shinjo, Kyoto, Edo); 1800-1868 (Yamagata, Edo, Fukuyama); Ming 1615; Qing 1751, 1830s. Empty: any village; Osaka; a commoner's sword by name; a polish by the smith's name; a Qing sum for either; Japan 928-1602 but for 1585. The 1585 sum has no wage beside it and no money era, so it carries no span: an open item.

### Canon beside the history (never in a fragment)

- `ledger.jsonl` `sword-polish` 125-225 sen: 0564's 10 monme for an old katana is 10 to 13 laborer-days, 125 to 165 sen at 12.5 a day; the "middle stone" finish, 7 to 9 days, about 90 to 115, is below it. Fits; the ledger could go lower for a cheap finish.
- `ledger.jsonl` `sword-scabbard-hilt` 50-230: Yamagata's lacquering alone, 7 to 17 laborer-days, about 90 to 210. Fits.
- `estimates.jsonl` E0432, polishing an ordinary blade, 100-400: 7 to 18 days found, 90 to 225. The low end fits; nothing found reaches 400.
- `estimates.jsonl` E0433, relacing a suit, 100-500: no price to set beside it. A loan of 3 ryo is about 2,100 sen in goods, 2,700 in days, and a ceiling. Beijing's cloth suit is 0.66 tael, about 440 sen in goods, 145 in a craftsman's days at 12.5. Not contradicted.
- `ledger.jsonl` `armor-soldier-qing` 360-440 and `armor-fine` 39,000-134,000: a repair at a third of the labor of new is the only ratio found (1615), and a sixth to a fifth in 927.
- `sword-katana-plain` 550-1,000, `sword-wakizashi-plain` 525, `sword-named-smith-new` 1,600-7,000: 1860's complete katana at 3 bu and 2 ryo are about 460 and 1,240 sen in goods. No contradiction.
- The setting: `l7r.md` l. 266 "Togishi (sword polishers)"; l. 7345, a temple's craftsmen "make the fittings, the lacing and the lacquered plates"; l. 5751, a legion company's "upkeep and replacements of weapons and armor"; l. 892 is on license fees. `budgets.md` l. 652, 718, 795 (~2 koku a samurai for equipment), l. 687, 761, 844 ("sword maintenance"), l. 1143, l. 1166. None contradicted: 2 koku a year is far above a yearly share of any repair found.

### Search hits sorted

- Q3: 0373, 0374, 0376 hold figures, named in 0564 (0376 in 0565). 0276 quotes 0374's Owari fee. 0393, 0394: no figure the issue asks. 0038, 0088, 0190, 0264: false hits. New since: 0546 (`pages11`), not read.
- Q4: 0375, 0376, 0193 hold neighbors. 0061, 0087: false hits. The rest name armor without a repair.
- Archive searches: 520a-3, 265 sources, nothing that bears on Q3. 520a-4, 178 sources: two finds, the Ming handbook and the Kyoto diary of 1585. Both settled; no search is owed.

### New keys and sources, S2

- Ten, the cap: `mimibukuro-3-ndl-1243517`, `banpo-hijiki-1705-ndl-2536930`, `tokyo-shishiko-shigai-3-ndl-3450782`, `gaikokujin-kaimono-1860-ndl-2548181`, `engishiki-1931-ndl-1442231`, `heishu-zenshu-1921-ndl-926542`, `mogami-gunshi-1929-ndl-1214671`, `guangdong-haifang-huilan-ndl-2567980`, `enkinkyo-1912-ndl-1920602`, `ogyu-seidan-1894-ndl-783370`.
- Standing entries added to, no tree holding them: `yozan-seiki-ndl-781090`, `kokuji-zassho-ndl-1210414`, `kibi-gunsho-2-sakushuki`, `gongbu-changku-xuzhi-4` (now chapters 1, 3, 4, 8).
- Chapter 3 of the Ming handbook also stands under `gongbu-changku-xuzhi-6`: one book, two entries, both true. `kawato-2010-kanemi-kahei`, `daqing-huidian-zeli-130` and `ng-2017-boundaries-and-beyond` are cited, their entries not touched.
- Every passage from an NDL scan is NOT-ON-PAGE for `make quote-verbatim`; the handbook's are on text pages and were matched word for word. Images a check needs, at the library's address `https://dl.ndl.go.jp/pid/<pid>/1/<image>`: 1243517: 123, 124; 2536930: 65, 66; 3450782: 171, 176; 2548181: 78, 79, 80; 1442231: 337; 926542: 112; 1214671: 83; 2567980: 4, 5; 1920602: 167, 168; 783370: 60; 781090: 280, 281; 1210414: 132, 133; 1920647: 271; 969719: 34, 35, 43, 44; 1912986: 76. Copies, while they last: `/tmp/s2a/img/`.

### Traps, S2

- Yamagata's split, 4.5 and 3 monme, is of the FIRST cut (7.5); its first cut for the best katana, printed 1 bu 2 shu, is a misprint for 1 bu 3 shu (12.5 percent and the second cut both say so). Do not "correct" the table back.
- Yamagata's carpenter: nine days to the bu until the second month of 1842, then eight; the table's days use nine, the older rate, beside the older charges.
- The 98 and 32 workdays are for the guard of honor's BRIGHT gear, not a soldier's cloth suit, which is about 5 workdays of wages to repair.
- The handbook of 1615 is machine-read. The lists used were added up item by item and agree with their totals; the chapter 3 sums for single pieces have no total to test.
- The iron-cap helmets (20,000) were left out: 9,000 of them were made new.
- Nijo's armor money: the pass's pid 945837 is another scan of the standing `chikkyo-yohitsu-ndl` (1920647, image 271).

IMPLEMENTATION-CHECK LINES:

- 0564: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'sword polish|scabbard' l7r pool (glossary definitions only)
- 0565: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'armor.{0,20}(repair|lac)' l7r pool (nothing)

FOR THE MERGE:

- `research/sources/010-works-cited/40580-yamagata-keizai-shiryo-ndl-969719.html` (listed in `pages`, `pages5`, `pages6` by their merge commits): add to the citation line https://dl.ndl.go.jp/pid/969719/1/35, /43 and /44 (34, 41, 42, 45 and 46 are there); to What it is, "Other returns of 1842 give what craftsmen charged, before and after prices were ordered down."; to Used for, "what a polisher, a hilt wrapper, a scabbard lacquerer and a fittings maker charged in 1842, and the day's pay of a carpenter and a laborer".
- `research/sources/010-works-cited/44450-chikkyo-yohitsu-ndl.html` (held by `pages7`): add https://dl.ndl.go.jp/pid/1920647/1/271; to Used for, "what the repair of Nijo castle's armor cost in a usual year, about 1708".
- `research/sources/010-works-cited/33150-daqing-huidian-zeli-130.html` (as Yamagata's): to Used for, "the ruling of 1751 on repairing the provinces' arms".
- 0564, `sword-care-mounting`, a bullet under the whole mounting, once `bakin-nikki-1828-ndl-993465` (`pages4`) is on staging. Image https://dl.ndl.go.jp/pid/993465/1/61, p. 111, 1828, 9th month 6th day, read: 「きくの目貫代銀拾四匁のにとり極め、此方目貫下物に遣し候處、やうやく四匁に引替、差引十匁のつもり、依之大小共柄糸卷かへ、赤銅鍔銀ふくりんかけ候樣申付、右代金つかいと十二匁、つかまきちん六匁、ふくりんの銀二匁にて代五匁、手間九匁、〆四十二匁のよし申之、金貳分三朱にとり極め」. Words: "In 1828 the Edo novelist Bakin had a pair of swords partly refitted: hilt ornaments at 10 monme after his old ones were traded in, hilt cord 12, the wrapping 6, and silver rims on the shakudo guards 5 for the silver and 9 for the work, 42 in all, settled at 2 bu 3 shu." The wrapping fee joins the hilt bullet.
- `kawato-2010-kanemi-kahei`: to Used for, "a payment to an armor lacquerer at Kyoto in 1585". `ng-2017-boundaries-and-beyond`: to Used for, "the date of the Guangdong coast defense survey".

WAITS ON:

- `horimono-saiku-hikae-1862-ndl` (in this tree since the merge, but its entry is listed by other trees' merge commits, so not edited; volume 14 is pid 2560709) and its sister notebooks: fine guards, read by the pass and not again here. 1861, 8 ryo 2 bu, shakudo, https://dl.ndl.go.jp/pid/2560700/1/8; 4 ryo 2 bu, iron with an anchor, 2560701/1/11; 6 ryo 2 bu, 2560701/1/17; 1863, 5 ryo, iron with a rain dragon, 2560710/1/18. Arms-rush years. For 0564, the guard bullet, which calls only the ORDINARY guard unfound.
- Edo's price returns of 1842 (`bukka-kakiage-*`): the pass found no polisher, scabbard maker or hilt wrapper in their machine text.

FOR A CORRECTION TASK:

- 0374, "What did a Chinese polisher, scabbard maker or hilt wrapper charge? No price was found.", and its `smith-day-absence`: the Ming handbook of 1615 (0564, `sword-care-china`) gives a burnishing's materials and a refit; and the Engishiki's 21, 25 and 28 days (0564, `sword-care-early`) bear on "no count of days".
- 0375 has no Ming figure for new armor from the handbook: a tin-studded suit, materials 1.60 taels, and a full set in 98 workdays (chapter 3). It also lacks the pass's itemized Myochin suit, Kagoshima 1853, 23 ryo 2 bu, not read here.

### Checks and builds, S2

- `make record`, `make glossary` and `make question-sizes` (no question over the cap) are clean; `make money-candidates CHECK=1` exits 0, with four lines in the 413 backfill.
- `source-reader`: every quoted passage of every cited source was READ on its page, thirteen agent runs, none contradicted; their wording and scope faults are fixed. Recorded on `/tmp/l7r-check/520a-0564-source-reader` and `520a-0565-source-reader`. `make record-owed` still lists `ng-2017-boundaries-and-beyond` in both questions, whose quotation was lengthened after the bundle, by the words its reader copied from the page.
- After the reading, quotations were ADDED to 0564 `gongbu-changku-xuzhi-4` (one saber's repair) and to 0565 `gongbu-changku-xuzhi-4` (three cloth and thread items) and `-4-6` (the memorial's "term of years"): each is a reader's own find, quoted in its reply and matched on the text page. quote-check should look at them first.
- OWED, for the check session: quote-check (0564, 28 units; 0565, 27), translation-check (24 and 23), record-format, intro-check, and source-applicability on the ten new and four changed entries.

### The tree, S2

- `make check-bundle` refused until the tree held develop's tip, so develop was merged in, locally (46180abab0); nothing was pushed. Conflicts: three archive rows took develop's; `research/to-download/part-027.md` and the 413 backfill keep both sides.

### Leads not followed, S2

- What "long", "middling" and "short" work meant: the Yoro code's 営繕令, or 唐六典.
- Tokai City's PDF holds Heishu's passage as typed text, printed p. 476: https://www.city.tokai.aichi.jp/_res/projects/default_project/_page_/001/004/710/isou-06.pdf
- Fujizane's study of the 1860 manuscript: https://kokubunken.repo.nii.ac.jp/record/4197/files/KA1701.pdf
- Morioka craftsmen's stipends, in `komonjokan-shokunin-sho`.

## Session S2b (write: Q3 and Q4 again), 2026-12-24

- SECTION=0564/sword-care-polish, sword-care-mounting, sword-care-upkeep, sword-care-china
- SECTION=0565/armor-repair-cost, armor-repair-interval, armor-repair-china

### Verdicts, S2b (no price SILENT of S2's is lifted)

| Q | Part | Verdict |
|---|---|---|
| 3 | polish after a beheading | ATTESTED ONLY FOR sums the authorities gave: Edo 1835, 1 bu each to two headsmen; Edo 1849, 3 bu to one; Tango, 1 bu |
| 3 | guard | ATTESTED ONLY FOR fine commissioned work, Edo: 8 ryo 2 bu (1861), 5 ryo (spring 1863, our dating). Ordinary: SILENT |
| 3 | airing | ATTESTED ONLY FOR one lord's castle store, Tsuchiura, 1857 |
| 4 | years between, Japan | ATTESTED ONLY FOR state stores before 1603: three years, if damaged (commentary of 833, edict of 780); fifty suits a year (927) |
| 4 | China, years between | ATTESTED: cotton armor due at 10, 13 or 15 years by place, and in the provinces mended only if damaged (1816); sabers at 20, Chengdu |
| 4 | Hiroshima 1853 | a used suit, 5 ryo 2 shu; the repair's cost SILENT |

Grid, newly found: Japan 780, 833, 1717, 1731, 1820, 1835, 1849, 1850s, 1861-63; Qing 1816. The empty cells are S2's. Canon: S2's stands. Searches: none run, none owed.

### New keys and images, S2b

Ten, the cap. Each image is https://dl.ndl.go.jp/pid/PID/1/IMAGE; the hash is its folder in the source archive.

- `koji-ruien-897645-ndl` 897645/112 (f089a33d4084); `shochokushu-1916-ndl-945316` 945316/176 (c4b8864f4a13); `nikko-gobansho-nikki-6-ndl-1207801` 1207801/184, 185, 218 (517c5d3fd11f, 5be5351137a1, de7011bab74b); `murakami-kyodoshi-1931-ndl-1178732` 1178732/58 (e475403871a4)
- `nanajussatsu-ruishu-ndl-2548586` 2548586/156 (e38e97c2e0ca); `kumano-gunshi-1923-ndl-925932` 925932/73 (d9cdea22542a); and, S2's key, `horimono-saiku-hikae-1862-ndl` 2560700/8, 2560710/18 (fac3e397ed97, 3141e041f8bb)
- PDF pages: `nijo-zaiban-tedome-1820` 48, 56, 57 (45e4dcc47254); `murakami-kajo-hiroshima-1853` shiryoshu12 7, 136, 137, 169, 204 (c134259c2227), shiryoshu11 32, 38 (291051965916); `junqi-zeli-1816-cadal` 02089771 5, 42, 55, 122, 126, 137 (f58bba970534), 02089769 19, 70, 88 (66671ebd0d21); `nishiguchi-2021-tsuchiura-swords` 5, 13 (1c0af0602718)
- NOT-CHECKED by machine: every NDL scan above and both CADAL scans, which have no text to match. Read them on the image.

### Traps, S2b

- Hiroshima: armor went to Watanabe on 9/11 of 1853 and came back 12/29 and 1/21, the pass's "four months". The talk of the 11th month was of Fukae's armor. Neither suit is said to be the bought one.
- Nikko: three entries, perhaps one suit. The shrine first said that it did not know.
- A Qing term is when repair fell due, not how often it was done. 1816 is the year of issue; the book was presented in January 1815.
- 俄に is "suddenly", not "in haste". 大坂廻 is a label; no route is stated. Tango's list is dated 1852 by its book, but says "tiger year" (1854).
- Two Edo wages disagree: 1 bu is 16 days of a Mitsui laborer, under 6 of a scaffolder.

### Checks and builds, S2b

- `make record`, `make record CHECK=1`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`: all clean. The implementation greps find only glossary entries: S2's two lines stand.
- source-reader: one pass over the NEW notes alone, five readers, 66 claims, 40 READ, 16 CONTRADICTED, 7 NOT-FOUND, 3 read with a wording fault; all mended (the RESULT words on the two records, 40 and 22 claims, were a miscount). Recorded on `520a-s2b-0564-source-reader` and `520a-s2b-0565-source-reader`, whose bundles hold both pages whole, so the older notes were marked again too: S2's readers read those, not mine.
- The round cap had stopped that pass; the round arbiter ruled `continue` for both pages (`ask:520-s2b-0564-0565-source-reader`). `make arbiter-ruled` on one trigger is refused while other sessions' triggers are owed; `make arbiter-ask` is not.
- Added AFTER the readers, read by this session on the page images: 0564 `junqi-zeli-1816-cadal-3` and 0565 `-5` (the readers' own finds). quote-check should look at them first, with 0565 `murakami-kajo-hiroshima-1853-2` and `-4`.
- OWED: source-reader on four notes changed or added from the readers' own finds (0564 `junqi-zeli-1816-cadal-3`, `nishiguchi-2021-tsuchiura-swords`; 0565 `junqi-zeli-1816-cadal-5`, `murakami-kajo-hiroshima-1853-4`); quote-check, translation-check, record-format, intro-check on both questions; source-applicability on the ten entries. `make record-owed` for the whole delta printed nothing in ten minutes under load; with `Q=0564 UNANSWERED=1` it answers.
- Develop was merged in locally (331cee89b7), for `make check-bundle`. Commit a784c40129 also carries 13 rows of `docs/records/review-ledger/2026-12-102.md` that were pending in the tree and are not this session's.

### Leads not followed, S2b

- Loan armor of 1791 (2548882/138), 1843 (2572453/80) and 1857 (2562206/152): estimates and rewards, no sum. Edo 1848, 100 hiki (2548647/255). Seppuku second, 1845, 500 hiki "polishing money" (2548586/155, a reader's find). Guards at 4 ryo 2 bu and 6 ryo 2 bu (2560701/11, /17), undated volume.
- No wage for Tango in the 1850s or Edo after 1859.

FOR THE MERGE (S2's lines stand, Bakin's among them): `horimono-saiku-hikae-1862-ndl`, held by other trees: add https://dl.ndl.go.jp/pid/2560700/1/8 and https://dl.ndl.go.jp/pid/2560710/1/18 to its citation line; to Used for, "what fine sword guards cost in Edo in the 1860s". This settles S2's guard item.

WAITS ON: none new. FOR A CORRECTION TASK: S2's stand.

## T04: what of diagram#59 waited, 2026-12-24 (tree pages5)

- WAITS ON: nothing for 0553 and 0554. For 0564, the engraver's guards of 1861 and 1863 stand on the page (S2b); the price returns of 1842 hold no polisher, scabbard maker or hilt wrapper, as the pass found.
- FOR THE MERGE, written in: `yamagata-keizai-shiryo-ndl-969719`, `chikkyo-yohitsu-ndl`, `daqing-huidian-zeli-130`, `horimono-saiku-hikae-1862-ndl`, `kawato-2010-kanemi-kahei`, `ng-2017-boundaries-and-beyond` (images, uses, and the limits of what was taken from each). No page's words changed.
- Read again on the image for this: Nijo's armor, `chikkyo-yohitsu-ndl` image 271 (p. 526): a little over 3 kan a year; the note is an official's, on which coin to pay in, dated the 10th month of a rat year, the large coin being stopped in the first month of the next, an ox year: so 1708.
- Bakin's bill of 1828 for 0564 is tree pages6's (its commit 8e26b8a5e1, not on staging when this was written).
- The scans are kept under `.git/l7r-handoffs/kept/sources/<registry key>/`.
- Checked: source-applicability, two rounds on the six write-ups, all APPLICABLE-WITH-LIMITS. Round 1: four lacked a limit or misdescribed what was used (the polisher's 2 monme is a day's pay; Nijo's sum is in silver debased two years before; the ruling of 1751 names no price; the footnote of 1838 dates a printing), all mended. Round 2: five honest; one clause on Yamagata's fittings mended after it, against image 44 as the check quoted it, and not read again.
