# 520 queue C (writing and printing, diagram#61) - the handoff

Load this file when: you write, check, continue or merge queue C's questions, or answer diagram#61.
Read it by line (`make lines`), write it with `make append`.

## Session S5 (2026-12-24): Q1 writing tools, Q2 seals

- SECTION=0555/what-did-ink-sticks-brushes-and-inkstones-cost
- SECTION=0556/what-did-a-personal-seal-cost
- SECTION=0558/what-did-ink-sticks-brushes-and-inkstones-cost-in-china (split from 0555 for its size, so S5 made three questions)
- This tree took develop (merge 9f535aa6cb), as `make check-bundle` told it to. That brought feature 515's four Edo and Nara keys, and 0555 and 0556 cite them.
- Pass files: all present (1, 1b, 2, 2b, 5). Archive searches 520c-1 and 520c-2 were DONE 2026-12-23 (308 and 171 sources), so no silence of Q1 or Q2 is provisional. This tree's briefs still say the hold is on: out of date.

### Q1 verdicts: Japan in 0555, China in 0558

- Brush: ATTESTED. Nara about 758, 760, 761, 762, 770; 1387; Edo 1711, 1715, 1788, 1812, 1836-37, 1856; Nagoya 1768; Kii 1845, 1852. China: Beijing about 1590 and 1736.
- Ink stick, ordinary: ATTESTED. Nara about 758 to 762; 1387; Nagoya 1768; Edo 1788, 1812, 1836-37, 1856; Fushimi 1835; Kii 1852; Beijing about 1590.
- By grade, Japan: ATTESTED ONLY FOR the Edo magistrates' supplies of 1812: brushes 0.4, 0.3 and 0.2 monme a pair, ink 0.8, 0.6 and 0.4 a stick.
- Ink stick, fine, by a named maker: Japan SILENT. China: 1736 by the jin only (0264); 0558 gives a stick by arithmetic, marked so. The late Ming makers' prices (五雜俎) wait for the continuation.
- Inkstone, Japan: ATTESTED ONLY FOR pottery bowls at Nara (773, 4 mon), one with its writing box at Edo (1790, 3.9 monme) and one at Fushimi (1839, 370 mon). China: stones bought by officials at Beijing about 1590 (0.08 tael; the pass's "inkstone tile", 砚瓦, is only a word for an inkstone) and 1736 (0.03, 0.1, 0.22 tael), and Suzhou stones of the later 1600s (0.2 to 0.3 tael).
- **What the pass missed, found by S5**: `gao-shouxian-jiuqing-wuliao`, Table 13, prices six kinds of brush and three stone inkstones in 1736 (the pass had a Qing brush SILENT); `kanjo-ukecho-1790-ndl-2548339`, frame 61, the writing box with its inkstone (the pass had Japan's 1700s SILENT), and frame 62, a marking stamp; `dai-nihon-komonjo-14-ndl-1909013`, frame 191, the brushes and ink of 760.

| Q1 grid | before 1603 | 1600s | 1700s | 1800-1868 |
|---|---|---|---|---|
| Japan, town | all three found (the inkstone a bowl) | empty | all three found, Edo | all three found |
| Japan, country | empty | empty | brush and ink bought at Nagoya for a village | brush and ink found; inkstone empty |
| China, Beijing | brush, ink and inkstone found (about 1590) | empty | brush and inkstone found (1736); ink by weight | empty |
| China, elsewhere | empty | Suzhou inkstones | empty | empty |

### Q2 verdicts, all in 0556 (Japan first, then China)

- Japan, wood: ATTESTED ONLY FOR an Edo cutter's undated receipt (cherry 200 mon; boxwood 3.2 monme for two).
- Japan, horn: the same receipt (13 monme; 10 for three) and a second one, which the pass missed: ONE horn seal, 10 monme (Chiba 2020, p. 2).
- Japan, stone: only the redressing of one, inside a lump sum of 1857. Carving in stone, and ivory: SILENT.
- Japan, a business seal: ATTESTED ONLY FOR the late Edo period: three accounts seals, 4.5 to 13 monme, and a merchant house's seal at 1 bu of gold, about 15 monme (Chiba 2024, p. 38; the pass missed it).
- Japan, a neighbor: an office's one-character marking stamp for timber, 4.5 monme (Honjo, 1790). It is the only dated price before 1800, and it is not a seal for papers.
- Japan, a registered seal: how one was changed is ATTESTED (Kogure village, 1737); a fee is SILENT.
- China, stone and ivory: ATTESTED (about 1660; lists of 1881 to 1902). Wood: ATTESTED ONLY FOR named Shanghai cutters' lists (1881, 1882, 1902). A stall in Fujian in the 1600s, by the character, material not said.
- China, raw stone: ATTESTED, the finest by weight only. A seal registered for business: SILENT.

| Q2 grid | before 1603 | 1600s | 1700s | 1800-1868 | 1868-1912 |
|---|---|---|---|---|---|
| Japan, Edo | empty | empty | empty | wood, horn, business | not sought |
| Japan, elsewhere | empty | empty | a rule, no price (1737) | empty | not sought |
| China, town | raw stone (1500s) | stone, ivory, stall | hearsay only (Ding Jing) | empty | stone, ivory, wood (Shanghai) |
| China, country | empty | empty | empty | empty | empty |

- "Invoice seal" in the pass is 仕切判, which Chiba takes for a seal used at the closing of account books: 0556 says "accounts seal".
- The date "about 1850" for the receipts is this project's, from the cutter's job of 1848. Chiba leaves the year unknown. Lu Liuliang's list has no date in the essay: 0556 says "the mid-1600s".

### The canon beside the history (for the reply only)

The ledger's unskilled day is 12-13 sen. The conversions below are this project's arithmetic, through the day's pay.

- **E0438, an ordinary ink stick, 2-10 sen: it stands.** An Edo stick was a quarter to two fifths of a laborer's day on official accounts, 3 to 5 sen. By the Mitsui laborer's lower wage it was about a whole day, 11 to 14 sen.
- **E0439, an ordinary brush, 1-4 sen: high on the first wage, right on the second.** One brush (half a pair) was a twenty-fourth to a tenth of the same account's day, 0.5 to 1.3 sen; by Mitsui's wage, an eighth to a third, 1.6 to 4 sen.
- `paper-large-sheet` (1-2) and `paper-sheet-shrine` (1): nothing here bears on them. An ordinary brush costs about what the ledger has for a sheet or two.
- An inkstone has no estimate: about 1.5 laborer-days, at Edo in 1790 with its box and at Fushimi in 1839, 18 to 20 sen.
- **E0440, carving a seal in wood or soft stone, 10-50 sen: it stands for wood.** The cherry seal was two thirds of a laborer's day to two days, 8 to 26 sen. A horn seal, not in the estimate, was two and a half to three carpenter's days, 43 to 102 sen at `wage-skilled-day` (17-34).
- The setting's lines, read: `l7r.md` l. 7334 (pine-soot ink, the temples of Benten and Fukurokujin), l. 2313 (a temple's yearly money for "books, ink, paper"), l. 7673 (a folded paper "bearing the seal of the specific Kitsune household"), l. 886 (forged papers); `budgets.md` l. 1285 ("Court materials, paper, ink"). None gives the price of an item, and nothing found contradicts them. A bounded grep of the setting for inkstone, ink stick, hanko, personal seal and signet found no price either.

### The searches' hits, sorted

- Q1, held: 0264 (ink by the jin, 1736; no stick), 0515 (mending a brush case, not in this tree). Named beside it: 0305, 0367 (a pair of brushes as a pupil's gift, no price), 0498 (a "brush and ink" fee on a loan). False hits: 0054 0069 0073 0074 0077 0078 0090 0091 0093 0114 0138 0149 0190 0241 0276 0330 0394 0497.
- Q2, held: none. Named in 0556 as not a seal's price: 0364, 0511. Of the same kind: 0382, 0384, 0552 (a broker's seal fee), 0406 (a fine). False hits: 0023 0077 0137 0138 0143 0146 0149 0160 0165 0166 0176 0190 0197 0206 0221 0230 0304 0409 0410 0418 0419 0422 0425 0430 0432 0433 0435 0477 0516 0553.

### Keys, scans and archive copies

- New keys, ten (the cap): `tamagawa-josui-dome-57-ndl-2587392`, `tokyo-shishiko-hensai-3-ndl-1915649`, `nihon-keizaishi-8-ndl-930917`, `sohaku-jisshu-2-ndl-1767733`, `hidaka-gunshi-ndl-978627`, `chiba-2020-edo-inbanshi`, `chiba-2024-edo-inbanshi`, `shenbao-1881-10-10`, `zhou-lianggong-yinren-zhuan`, `sohu-qing-seal-market`.
- Entries edited (no other tree held them when they were edited): `shen-bang-wanshu-zaji`, `ye-mengzhu-yueshibian`, `nerima-rekishihen-noka-keiei`, `inari-jinja-shiryo-7-ndl`, `rinseishi-booklet-9-kashimo`, `nansen-yoruishu-1812-ndl-2550421`, `dai-nihon-komonjo-14-ndl-1909013`, `todaiji-bukka-shokko-ndl-2552103`, `kanjo-ukecho-1790-ndl-2548339`.
- Scans a check must see, with the archive hash: pid 2587392 frames 29 (cc2c658fa388) and 50 (3799d4b6d723); 1915649 frame 454 (f8f99c931e23); 930917 frames 101 (6868b7b4fc64), 102 (4d89a9a70fc4), 104 (36cc3339c4f3); 1767733 frames 221 (2042b3a15896) and 234 (826a7552bd38); 978627 frame 398 (255548a3bc2d); 1230204 frames 265 (eba9928991c6) and 229 (ab4ca05fca87); 1909013 frames 22 and 191; 2548339 frames 1, 22, 23, 61 and 62; 2550421 frames 19 to 21; 2552103 frame 24 (their hashes: `make archive-find URL=https://dl.ndl.go.jp/pid/<pid>/1/<frame>`). A page image is `https://dl.ndl.go.jp/api/iiif/<pid>/R<frame, 7 digits>/full/2400,/0/default.jpg`; this session's are in `/tmp/l7r-pass/520c-s5/img/<pid>-<frame>.jpg`.
- Vertical print whose text layer is out of order, so read the page image: Chiba 2020 pp. 1-4 (88bcd0681e6d), Chiba 2024 pp. 36 and 38, PDF pages 4 and 6 (5d91202ff57c). The booklet of Kashimo, PDF p. 83 (c47e027b4ab9).
- `sohu-qing-seal-market`: the `text.txt` of its archive copy (c324ca070bd3) stops at the page's "show more" fold. Read its `served.html` or `page.mhtml`, which hold the whole essay.

IMPLEMENTATION-CHECK LINES:
- 0555: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'ink stick|inkstone|writing brush' l7r pool
- 0558: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'ink stick|inkstone|writing brush' l7r pool
- 0556: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'personal seal|hanko' l7r pool (its hits are the domain school, hanko, and the city Hankou)

FOR THE MERGE: none.

WAITS ON: none. 0515 (mending a brush case, feature 515) prices no brush.

FOR A CORRECTION TASK:
- `0264-what-did-paper-and-ink-cost.html`: it says that no price for an ink stick was found in Japan or China (its opening, "And an ink stick?", "Edo Japan" and the note `ink-stick-absence`). 0555 and 0558 now give both. It should point there.

### The checks run, and those owed

- **Run**: source-reader on every note of 0555, 0556 and 0558 that S5 wrote (four readers, 2026-12-24): three sentences or clauses contradicted, about a dozen too wide, all corrected, and recorded with `make record-checked`.
- **Recorded but NOT read this round**: the notes copied from standing questions, `kashimo-hand`, `tobi-wage`, `mitsui-wage`, `copper-rate`, `carpenter-pay`, `delta-wage` and `shanghai-barrow`. They stand word for word as on 0273, 0523, 0275, 0250 and 0483. A bundle's record answers all its notes, so the record shows them answered.
- **Changed or added after the readers replied, so read by S5 alone**: `ebihara-receipt` (new), the last quotation of `edo-1711`, the heading in `edo-1780s`, the last quotation of `suzhou-stones` and of `inaba-house`.
- **Owed**: quote-check, record-format, intro-check, translation-check and source-applicability on the ten new entries and the nine edited ones, all for C3.
- Two readers on one bundle at one time: the freeze guard keeps the edits of only one of them. Record the round first, then make the other's edits by hand.

### A lead for S6

- Q3: `chiba-2020-edo-inbanshi`, pp. 2-3 (page image): in 1848 a village in Shimosa paid the seal cutter Morita Yoshichi 11 monme for cutting a printing block, 456 mon for paper and 1 monme for printing, for the leaflet of a temple's showing of its image: 「版木の彫り代銀一一匁、紙代銭四五六文、摺り代銀一匁が村から支払われた」. The key stands now, so citing it costs none.
- Q4: `kanjo-ukecho-1790-ndl-2548339`, frame 62, ends on a line about hire for help with drawings and papers (絵図書物手伝雇賃), its sum on the next frame, not read.

## Session S5b (2026-12-24): the sources S5 left, Q1 and Q2

- SECTION=0555/what-did-ink-sticks-brushes-and-inkstones-cost
- SECTION=0556/what-did-a-personal-seal-cost
- SECTION=0558/what-did-ink-sticks-brushes-and-inkstones-cost-in-china
- No split was needed: all three stay under the size cap. No continuation was written.

### What changed in the verdicts (S5's stand otherwise)

- Q1, Japan (0555), the 1600s: ATTESTED ONLY FOR one joint sum of 1619, two pairs of practice brushes and two sticks of ink at 35 mon, copied at second hand. A price for either alone: still SILENT.
- Q1, Japan, the 1700s: ink now also at Edo in 1787 (0.5 monme; the jail's 0.65) and 1793 (1 monme); brushes 0.33, 0.25 and 0.42 monme a pair.
- Q1, Japan, 1800-1868: Ezo 1858, 40 mon a brush and 100 mon a stick. Imported Korean goods, 1811: ATTESTED ONLY FOR one list (inkstone 2,500 mon or 2 bu of gold, ink 430 mon, brush 150 mon).
- Q1, Japan, a fine stick by a named maker: still SILENT. An inkstone in the country: still SILENT.
- Q1, China (0558), a famous maker's ink: ATTESTED by weight (early 1600s), 0.33, 0.67 and 1.33 taels of silver to the tael weight. A stick of it is this project's arithmetic: two taels' weight, about 0.67 tael. A Huzhou brush at 100 cash, the same writer.
- Q2, Japan (0556), a cheap ready-made seal: ATTESTED ONLY FOR its name, "three-mon seal", in a comic verse of 1780-83. A price: SILENT.
- Q2, Japan, why the early record may hold no price: villagers cut their own seals in 1624-44, and village officers used shop-made ones by 1661-73 (Sasamoto).
- Q2, China, a stamp given by an office: ATTESTED ONLY FOR Taiwan's head tenants in the 1830s, a "quite large" payment, the sum SILENT. A shop's or broker's: SILENT.

Grid cells filled. Q1: Japan, 1600s, from empty to a joint sum; Japan, country, 1800-1868, now also Ezo; China, elsewhere, before the Qing, Huzhou brush and the makers' ink. Q2: China 1868-1912, one more Shanghai list (1891). Every other cell is as in S5's grids.

### The canon beside the history (for the reply only; it changes S5's by this much)

- **E0438, an ordinary ink stick, 2-10 sen: it stands.** The official accounts now run from a fifth to two fifths of a laborer's day, 2.4 to 5 sen at 12-13 sen a day.
- A FINE stick has no estimate. By the late Ming makers' price a two-tael stick was about ten to thirteen days of a Beijing workman's pay, 115 to 170 sen; a finger-sized one less. That is China's price and this project's arithmetic.
- An imported inkstone was about ten days of a laborer's pay, 120 to 130 sen, against S5's 18 to 20 for a plain one.
- Nothing found contradicts the setting.

### Keys, scans and archive copies

- New keys, ten (the cap): `xie-zhaozhe-wuzazu-12`, `nansen-yoruishu-1787-ndl-2550410`, `ashide-monogatari-ndl-965539`, `choyokan-manpitsu-1811-ndl-1194331`, `shussui-ikken-1793-ndl-2548482`, `kinsei-chiho-keizai-shiryo-6-ndl-1171214`, `kotobank-sanmonban`, `sasamoto-1980-hyakusho-insho`, `shenbao-1891-09-19`, `chen-shengshao-wensulu-6`.
- **Not followed, by choice, out of the brief's order**: 申報 1887/05/24 (stone 5 fen, ivory double: the same prices as the list of 1881, at another relief sale) and 平平言 (a second payment for a stamp with no sum; it says only that some plaint-writers send one). The tenth key went to 問俗錄 instead, since it alone changed a verdict.
- Scans a check must see, with the archive hash: pid 2550410 frames 66 (7faa728a6361), 45 (454c308acc1c), 68 (17966a21c7c7) and 69 (86cf5c41e6fd); 965539 frame 10 (349b9d787f24); 1194331 frame 88 (7725629d1d84); 2548482 frames 6 (b50b48623edf) and 3 (21a6c0589035); 1171214 frame 47 (233ffbefd5ec); Sasamoto printed p. 56, PDF p. 13 (6a655fc14491), whose text layer is garbled. The page images are in `/tmp/l7r-pass/520c-s5b/img/<pid>-<frame>.jpg`, Sasamoto's as `sasamoto-p56.png`.
- 1793's laborers and their total are on frame 5 of pid 2548482, and 1787's frame 64 is a neighbor: both read, neither cited or archived.
- `make quote-verbatim` could not reach Chinese Wikisource (error 429). The saved texts are `wzz.txt`, `sb1891.txt` and `wsl.txt` in `/tmp/l7r-pass/520c-s5b/txt/`. Every passage from a scan above is left NOT-ON-PAGE by it, so it is read on the image.

IMPLEMENTATION-CHECK LINES: S5's three lines stand; both greps were run again 2026-12-24 with the same result.

FOR THE MERGE: none.

WAITS ON: none.

FOR A CORRECTION TASK: S5's line on 0264 stands. The three-mon seal, the makers' ink and the joint sum of 1619 add nothing to it.

### The checks run, and those owed

- **Run**: source-reader on the new notes of all three questions (2026-12-24). Every price, count and year was on its page. One registry sentence was contradicted (Chen Shengshao defends the payment, he does not attack it); that and about a dozen wordings were corrected and recorded.
- **0555's was its third round**, so the round arbiter ruled first. Its ruling on the round was refused by `make arbiter-ruled` because 44 rounds of other queues are owed with it. A second ask, `ask:520-s5b-0555-source-reader`, was ruled continue. That ruling stands in F520/arbiter.jsonl in the coordinator's tree and is NOT YET FILED on staging: `make file-staged` refused it over 140 check passes with no ledger row.
- **Not read by a reader**: `ebihara-receipt`'s seal line and the second quotation of `inaba-house` (S5's). The round answered the whole bundle, so the record shows them answered.
- **Owed, for C3**: quote-check, record-format, intro-check and translation-check on the three questions, and source-applicability on the ten new entries (with S5's).
