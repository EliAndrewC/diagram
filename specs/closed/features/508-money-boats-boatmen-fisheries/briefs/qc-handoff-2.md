# Handoff - feature 508, queue c, part 2: the continuations S3b and S3c (diagram#45)

Part 1 is `qc-handoff.md`, session S3; where the two differ, this part holds.

## Session S3b (2026-12-22)

- SECTION=0413/what-did-dried-salted-and-fertilizer-fish-cost-and-how-far-did-it-go (extended: Uwajima, Suo, kelp; two sums of Kujukuri 1849-50 were marked monme, now ryo)
- SECTION=0414/what-did-fish-cost (extended: Kesennuma, Morioka, Tokuyama, Noto's mackerel, kelp)
- SECTION=0420/what-did-fish-cost-in-edo-and-kyoto (NEW, split from 0414: Edo 1864, the Kamo shrine)

VERDICTS (each SILENT is PROVISIONAL, the archive searches being on hold):
- Fish at the landing (0414): bonito ATTESTED ONLY FOR Kesennuma, 1788, 50 mon, a traveler's word. Live bream of Izu read but uncited, see FOR THE MERGE.
- Fish in a town (0414): Morioka 1756-57 (famine; up to 600 mon a salted salmon, 300 a cod), Tokuyama 1861 (paper money). Mackerel ATTESTED ONLY FOR Noto, salted, a domain's list price, 1736-1809. Seaweed ATTESTED ONLY FOR kelp, Tokuyama 1861.
- Fish in a great city (0420): ATTESTED ONLY FOR Edo 1864 and Kyoto's Kamo shrine (undated, before 1866). An ordinary day before the 1860s, and Osaka: SILENT.
- Fish against rice: ATTESTED ONLY FOR Kujukuri 1807 (0414) and Edo 1864 (0420). Against vegetables, and the share of a household's food money: SILENT.
- Processed fish (0413): dried sardines now also Uwajima 1732 and a Suo village about 1841. Kelp ATTESTED ONLY FOR Nagasaki 1761, buying against selling before freight. Share processed, cost of processing: unchanged from S3.

GRID (found / empty):
- 0413: from 1732 found, before it empty. Shikoku and Suo added; Tosa, Satsuma and the Sea of Japan coast still empty of processed-fish prices.
- 0414: Noto from 1736 found, before it empty; the north, the west and the Sea of Japan coast each have one place.
- 0420: Edo 1864 and Kyoto before 1866 found; Osaka and all earlier years empty.

WHERE THE PASS OR THE BRIEF READ WRONG:
- Uwajima 1732: 10 monme was the going price and 5.5 the set price; the pass had them reversed.
- Suo: fresh sardines are 5 monme a hai (盃), not a to, on NDL 2560882 frame 74. The rate by the to stands in 2560878, unread here. The village reads Tononyu, and the account carries the year 1841.
- Kamo: the salted bream is 3 monme, not 3.2 or 3.25. The last line of the price list is probably flying fish (鰩), not bonito, and was left out.
- The famine diary is Morioka's (frame 63, p. 96), and the month falls in January-February 1757.
- Aburakawa's year is Kyoho 11, 1726, by the order of the entries (NDL 763223 frame 23, p. 35).

CANON BESIDE: unchanged; 0420's intro names the money ledger. No contradiction of canon found.

SEARCHES: 508c-1 to 508c-4 all still OWED; launch.md on staging read HOLD ON at the start and near the end, so none was run.

NEW KEYS (ten, the cap): edo-bukka-1864-ndl-2578229, sakana-osamenin-shirabe-ndl-2587569, shichiura-sonshi-ndl-960755, kamo-sha-kiroku-85-ndl-2540601, toyu-zakki-ndl-1181378, wagaie-wagahan-ndl-950887, kinsei-kikin-shi-ndl-1235421, uwajima-1732-ndl-951633, hokkai-kelp-ndl-901167, suo-oshima-fudoki-ndl-2560882.

IMPLEMENTATION-CHECK LINES:
- 0420: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'price of fish|fish price|salted salmon|sea bream' l7r pool

CHECKS RUN:
- source-reader on each of the ten sources, from bundles with the page images (`/tmp/l7r-check/508c-<key>-source-reader`). Every quoted price stood. Four wordings were contradicted (Noto's loan, the wage beside Tokuyama's prices, the Suo village's name and date) and nine were unsupported; all are corrected by hand.

CHECKS OWED (the check session):
- quote-check, record-format, intro-check (0420) and translation-check on 0413, 0414 and 0420; source-applicability on the ten write-ups.
- source-reader on what was written after the readings, which only its author has read: 0413 suo-date, uwajima-1732, kelp-1761; 0414 morioka-diary, tokuyama-book, tokuyama-1871, noto-mackerel, north-1756; 0420 kamo-offerings. `make record-owed Q=<n>` has the exact list.

SCANS A CHECK MUST SEE (pid: frame archive-row):
- 2578229: 34 c5ab9acb554f, 35 9739c5c60cc1
- 2587569: 151 039e09774892, 152 c3e9598294dc
- 960755: 22 5cb86d5ada37
- 2540601: 13 6cb8de5cbbd0
- 1181378: 279 3cc3f2971548
- 950887: 5 7622f67d4336, 98 2a1b31049ca5
- 1235421: 63 a058ca7f2c66, 86 c06bc5d6a005
- 951633: 208 0428c24db5bc
- 901167: 21 6b06fd32c538 (blurred; ask the image server for full size)
- 2560882: 71 dd92db17d87e, 74 6d72ec0d36eb
- Every quoted passage of these ten is on a scan, so `make quote-verbatim` can match none of them; read them on the images.

READ, NOT CITED (no key left): Howell 1995, Scoresby 1820, the first bonito (NDL 2545197 frame 7), Aburakawa 1726. Their passages are in the continuation.

LEADS NOT FOLLOWED: the owners' books (Yamaguchi 1937, Arai Eiji); stranded whales of Ezo, whose frame in NDL 993820 was not found; Masutomi's 147 whales. TRIED AND CLOSED: Koga 2011 (library and museum both refuse it), 補農書 (404), the NBER chapters (403), EH.net (502).

WAITS ON 504: its question is `0425-what-did-fishermen-and-sailors-earn.html`, standing in pages3 and not in this tree. Once it lands, name it in 0411 (Izu's share rule, Ezo's hired hands) and 0412 (the Osakaya hands' pay).

FOR THE MERGE:
- Sakai 1842, key `sakai-nesage-1842-ndl`, held by queue A (pages8; read there for wages alone). It fills 0420's gap for a city on something like an ordinary day before the 1860s. NDL 2588495, a port beside Osaka, each trade's price before and after the cut of 1842, read on the images. Frame 59: salted mackerel, one, large 50 mon to 40, small 35 to 28 (同鯖壱本 大 五拾文, 小 三拾五文); ten dried sardines (干うるめ拾枚) 40 to 32 and 24 to 19; twenty dried squid 300 to 238 and 80 to 64; ten salted scad 60 to 48; fresh fish at the day's market price less two tenths. Frame 52: dried bonito, per kan, 24 monme to 19.2 and 20 to 16; kamaboko 80, 68 and 45 mon to 64, 44 and 36. Frame 53: wakame, per 100 monme weight, 35 mon to 28 and 25 to 20; cut kelp 1 monme to 0.8. Frame 18: white rice, one sho, 92, 86 and 80 mon to 73, 68 and 64. Frame 85: a man's day hire 200 to 300 mon, cut to 157 to 238. So a large salted mackerel cost about six tenths of a sho of white rice, and a sixth to a quarter of a man's day (this project's arithmetic).
  Ready words for 0420, "And before the great rise?": "In the port of Sakai in 1842, before the prices were ordered down, a large salted mackerel was 50 mon and ten dried sardines 24 to 40, when a sho (1.8 liters, ~7.6 cups) of white rice was 80 to 92 and a man hired by the day had 200 to 300." The verdicts of 0420 and 0414 (mackerel, seaweed, against rice) and the note city-fish-silent change with it.
- Izu's live bream, key `izu-gyomin-ndl-1461544`, held by queue A. NDL 1461544 frame 89, p. 87, document 1864; the year of the boar, 1719 or 1731; two villages' estimate for the shogunate, not a market's price.
  Ready words for 0414, "What did fish cost where it was landed?": "Two villages of Izu, asked in 1719 or 1731 what live sea bream would cost the shogunate at the landing, put one of 1 shaku 2 sun (36 cm, ~14 in) and up at 224 mon, one of 7 sun to 1 shaku at 100 and one of 5 to 6 sun at about 35. After the tenth of the tenth month the same fish would be 450, 272 and 50." Original: 「壹尺貳寸以上者壹枚ニ付水揚貳百貳拾四文位」「壹尺ゟ七寸迄ハ壹枚ニ付百文位」「六寸五寸壹枚三拾五文くらい」「壹尺貳寸以上壹枚ニ付四百五拾文位」「壹尺ゟ七寸迄ハ壹枚ニ付貳百七拾貳文位、五寸六寸五拾文位」. Page 86 has a watchman's wage of about 100 mon a day.
- `shen-bang-wanshu-zaji` (宛署雜記) stands in pages6: its text can be searched for the fish a Beijing county bought in the 1590s.

FOR T08 (0357): none.

FOR T09 (0301), prices of fish in a Japanese city:
- Edo, 12th month of 1864: `edo-bukka-1864-ndl-2578229`, NDL 2578229 frame 34. Salted salmon, one, 1 bu 2 shu or 1 bu, a slice 32 mon; young yellowtail, one, 380 mon; rice 4.5 go for 100 mon.
- Edo, 1864: `sakana-osamenin-shirabe-ndl-2587569`, NDL 2587569 frame 151. Live sea bream by size, town average in stormy weather 7 to 55 monme; the regular price 2.45 to 5.85.
- Kyoto, before 1866: `kamo-sha-kiroku-85-ndl-2540601`, NDL 2540601 frame 13. Salted bream 3 monme, carp 13.5.
- Sakai, 1842: as under FOR THE MERGE.
- With these, 0301's sentence that no recorded price of fish in a Japanese city was found is no longer true.

FOR A CORRECTION TASK: none.

CONTINUATION: written (S3c); it takes Howell, the owners' books, the stranded whales, the comparative whaling question, the first bonito and Aburakawa.

## Session S3c (2026-12-22)

- SECTION=0429/what-did-a-whaling-voyage-cost-and-return-in-europe-and-america (NEW, comparative; h3 whaling-voyage-dutch, whaling-voyage-british, whaling-voyage-american)
- SECTION=0411/what-did-a-great-net-fishery-cost-to-run-and-what-did-it-return (great-net-crew: a second Kujukuri house)
- SECTION=0412/what-did-a-whaling-group-cost-and-what-was-a-whale-worth (whaling-cost: dues on a whale; whaling-catch: the Masutomi; whaling-taiji: a line naming 0429)
- SECTION=0413/what-did-dried-salted-and-fertilizer-fish-cost-and-how-far-did-it-go (processed-fish-bonito: Edo selling prices, 1842)
- SECTION=0414/what-did-fish-cost (fish-town: Aburakawa, 1726)
- SECTION=0420/what-did-fish-cost-in-edo-and-kyoto (first and autumn bonito, Edo, 1780s)

VERDICTS (what changed; every other verdict of S3 and S3b stands, and every SILENT is still PROVISIONAL):
- Q1 crew (0411): ATTESTED, now for two houses of Kujukuri; the Iitaka had 48-64 net hands, 1821-65.
- Q1 capital, share, takings, profit: unchanged. No owner's book found.
- Q2 whales a season (0412): also ATTESTED for the Masutomi, 45 at two bays and 55 off Iki, 1788-89. No figure for the group's whole year.
- Q2 dues on a whale (0412): ATTESTED ONLY FOR two bays of Hirado, 1788-89: 1 kan a full right whale, 430 monme a full humpback, 136 kan 606 monme in all with the oil dues and a fixed advance of 50 kan.
- Q2 European and American whaling (0429): comparative, so no verdict; it lifts none.
- Q3 dried bonito (0413): also ATTESTED as a selling price, Edo, 1842: 10 kan at 280-200 monme in the second month, 265-200 in the fifth.
- Q4 town (0414): salmon 0.5 and cod 0.2 monme ATTESTED ONLY FOR Aburakawa, 1726, from a later chronicle.
- Q4 great city (0420): bonito in Edo, 1781-89, ATTESTED ONLY FOR one essayist's recollection: first bonito 2 ryo 2 bu, an autumn fish no more than 200 mon.

GRID (cells newly filled / still empty):
- 0412: 1788-89 filled; 1713-1787 and 1790-1846 empty.
- 0414: 1726 filled; Japan before it empty.
- 0420: Edo 1780s filled; before it, and 1790-1863, empty. Osaka empty.
- 0429: Dutch 1669-1778, British 1803-19, American 1791-1866. Empty: a landsman's day wage beside them; a whale's price in the Dutch and American fisheries.

WHERE THE PASS OR THE BRIEF READ WRONG:
- The "stranded whales of Ezo" (220 ryo 2 bu in 1854, 215 in 1857) are no whales. NDL 993820 frame 87, p. 128, reads 一本安政元年二百二十兩貳分同四年二百十五兩トアリ, "one text has ...": the rent of the fishing station of Isoya in another manuscript. Left out.
- Scoresby, p. 150: the wages of the 42 hands are 3,000 florins, not 8,000. The machine text misprints it, and only 3,000 makes the sum of 12,447.
- Masutomi's 147 whales a year: no page found that says it. Left out.

CANON BESIDE: unchanged. 0429's intro says no figure of it is Rokugan's. No contradiction of canon found.

SEARCHES: 508c-1, 508c-2, 508c-3 and 508c-4 all still OWED; launch.md on staging read HOLD ON at the start and near the end, so none was run. Web, one try each: the owners' books (Yamaguchi 1937, Arai Eiji), nothing; the Masutomi, which found Sueta 2013. The machine text of all 42 volumes of 諸色調類集 (NDL 2548837-2548878) was searched for fish beside a price: the dried bonito above, and one doubtful line (LEADS).

NEW KEYS (seven): scoresby-1820-arctic-regions-2, tower-1907-american-whale-fishery, iwata-2004-kujukuri-land, sueda-2013-masutomi-expansion (the author prints the name as Sueta; the key keeps the first reading), kumo-no-itomaki-ndl-2545197, aburakawa-enkakushi-ndl-763223, shoshiki-shirabe-16-ndl-2548856.

IMPLEMENTATION-CHECK LINES:
- 0429: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'whal(e|ing)' l7r pool (one false hit, the glossary's whale-foot measure)

CHECKS RUN:
- source-reader on each of the seven sources, from bundles with the page images (`/tmp/l7r-check/508c-<key>-source-reader`). Two claims were contradicted and corrected: the second-month bonito price is 280 monme, not 480 (confirmed on an enlarged crop), and Scoresby's flat 10,000 florins covers the fitting out alone. About fifteen wordings were narrowed by hand.
- `make record`, `make glossary`, `make question-sizes` and `make money-candidates CHECK=1` pass; 0429 has its two lines in feature 413's backfill.md.

CHECKS OWED (the check session):
- quote-check, record-format and translation-check on the changed units of 0411, 0412, 0413, 0414 and 0420; quote-check, record-format and intro-check on 0429; source-applicability on the seven write-ups. `make record-owed Q=<n>` has the exact list.
- source-reader on 0429 scoresby-first-voyage, written after the reading (the reader quoted the same passage in its report), beside those S3 and S3b name.

SCANS A CHECK MUST SEE (archive row):
- NDL 2548856: 160 ea65dde80b5b, 161 e3ba7a2c5801, 163 c76e64b78237
- NDL 763223: 23 d7155562e54f
- NDL 2545197: 7 1241d10c9484 (the date and the author's years are in the library's description of the item)
- Scoresby, archive.org accountofarcticr02scor, page/n<leaf>: 133 4bb2d42c16ef, 135 1b2fac16015e, 163 f62ab4564079, 164 b04988884b45, 174 b139f438f2dd, 218 c1a98e068825, 242 eef66639cfd8, 410 8d204589748a, 411 50e088c45145, 413 ba15fb2ac0c0
- Tower, archive.org historyofamerica00towe, page/n<leaf>: 86 6db5ae1ffbe2, 104 47ece0ddc08d
- Iwata's p. 205 is PDF page 13: its text layer interleaves the columns, so read the image. Sueta's pp. 119-120 are PDF pages 3-4.
- `make quote-verbatim` was not run on the changed pages.

LEADS NOT FOLLOWED: NDL 2548856 frame 153, a memorandum of price cuts at Osaka in 1842, opens with a bream at 1 kan 500 mon, but whether that is a price or a cut, and what stands before 鯛, could not be read. NDL 993820 frames 86-96 list the rents of Ezo's fishing stations one by one, 1820s to 1860s: rents, no returns.

WAITS ON 504: 0425 (fishermen and sailors) stands in pages3 and not on staging. Once it lands, name `0425-what-did-fishermen-and-sailors-earn.html` in 0411 (Izu's share rule, Ezo's hired hands) and 0412 (the Osakaya hands' pay).

FOR THE MERGE:
- Howell 1995 is held by pages3 as `howell-1995-capitalism-from-within`, the same page, so it was not cited here. Read on the page this session. Once 504 lands, ready words for 0411, "And the herring of Ezo, and the bonito of Tosa and Satsuma?": "What is known is what the right to fish cost. The merchants who leased Ezo's fisheries from the Matsumae domain paid on average 71 ryo a fishery in 1786 and almost 407 in 1854, about one ryo for every 7,500 kg (~16,500 lb) of goods in the west of the island. After 1860 one villager of Kumaishi was lent 300 ryo and some rice to set up a pound trap, a great fixed net; by 1869 the village had 21 of them, worked by 315 hands, 15 to a trap. One client fisher owed his merchant nearly 1,816 ryo in 1847. These are rents, a loan and a debt, not what a fishery returned."
  Passages: 「the jump in average fee per fishery from 71 ryo in 1786 to almost 407 ryo in 1854」; 「the typical western Ezochi fishery in 1854 commanded a fee of about one ryo for every 7,500 kilograms of marine products processed」; 「After the 1860 season one villager applied for and received a loan of 300 ryo and some rice from the magistrates' office to set up a pound trap in Kumaishi」; 「by 1869 there were twenty-one pound traps employing 315 workers in the village」; 「one Riemon, who was nearly 1,816 ryo in debt to Kishida in 1847」. The 15 to a trap is this project's arithmetic. The years 1854 and later stand in a debased coinage.
- S3b's lines on Sakai 1842, the live bream of Izu and `shen-bang-wanshu-zaji` stand.

FOR T08 (0357): none.

FOR T09 (0301), prices of fish in a Japanese city, beside S3b's:
- Edo, 1781-89: `kumo-no-itomaki-ndl-2545197`, NDL 2545197 frame 7. First bonito 2 ryo 2 bu, called cheap that day; an autumn bonito no more than 200 mon. An essayist's recollection, written in 1846.
- Edo, 1842: `shoshiki-shirabe-16-ndl-2548856`, NDL 2548856 frame 163. Dried bonito, 10 kan, 280-200 monme, then 265-200: an official's return of selling prices.

FOR A CORRECTION TASK: none.

CONTINUATION: none. What is left waits on others: the four archive searches (HOLD), 0425 and Howell's key.
