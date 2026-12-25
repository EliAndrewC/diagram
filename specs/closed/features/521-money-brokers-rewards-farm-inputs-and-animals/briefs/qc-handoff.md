# Handoff - feature 521, queue C: farm inputs, and the ox

## Session S4, write: DONE 2026-12-24 (its continuation holds what the key cap left)

**Sections written** (both questions new):

- SECTION=0577/what-did-fertilizer-for-a-tan-of-rice-or-cotton-cost
- SECTION=0578/what-did-seed-for-a-tan-of-rice-or-cotton-cost

**Verdicts, diagram#64 Q1**, `research/questions/0577-what-did-fertilizer-for-a-tan-of-rice-or-cotton-cost.html`:

- Oil cake's price, Japan: ATTESTED. A cake 3.6, 4.4 and 5 monme (west of Kyoto, 1746, 1747, 1814), 3.7 to 4 for rapeseed and 3 for cottonseed (a handbook of the 1830s), about four days' pay each time. By the koku 24 to 84.5 monme, mostly 31 to 38 (Settsu, 1780-1813).
- Dried sardines' price: ATTESTED, held by 0413; new here, 9.8 and 10.8 monme a bale (Settsu 1735, size of bale not given) and 2 sho of meal to the monme (Bitchu 1833).
- A tan of cotton, a year: ATTESTED. 80-145 monme, 88 to 159 Kyoto days (Kawachi 1746); 30 to 70, up to 100, by a manual of 1833, 32 to 74 days for the 30 to 70.
- A tan of rice, a year: ATTESTED. 30-45 monme, 33 to 49 days (Kawachi 1746); 25-40 (Omi 1724, 60 to 80 days by its silver for the 30 to 40); 3,500 mon (near Edo 1720-1732); 1 bu of gold (Dewa 1746); 20 monme (Kii 1688-1704); 25.5 and 40 (Suo, 1840s).
- How much went on: cotton ATTESTED (the manual, by province). Rice ATTESTED ONLY FOR night soil, ash and stable manure near Edo; sardines or cake on rice by measure NOT ATTESTED.
- Wheat: ATTESTED ONLY FOR Kii 1688-1704, 10 monme. Rapeseed: SILENT. Japan before 1603: SILENT.
- China, bean cake: price ATTESTED ONLY FOR Dantu (late Qing, about 80 cash a cake, ten to the mu of rice, 4 days' pay) and Jiangyin 1893 (1.6 dollars a picul, a dear year). Amount: rice 40-50 catties a mu at Songjiang, late Qing; cotton, no more than ten cakes when sown close, 1639. A price for cotton's cake: SILENT. Before 1639: SILENT.

**Verdicts, diagram#64 Q3**, `research/questions/0578-what-did-seed-for-a-tan-of-rice-or-cotton-cost.html`:

- Seed rice for a tan, its worth: ATTESTED in rice, 4 sho of hulled rice, two or three days (Kii 1688-1704; the Tokaido 1748). In coin ATTESTED ONLY FOR a disaster and a loan: 172 mon a sho in the husk (Kozuke 1784), 1.2 monme in notes (Kii 1733). An ordinary year in coin: SILENT.
- Its amount: ATTESTED, 4 to 12 sho in the husk (seven rows, 1688-1771).
- Cotton seed, amount: ATTESTED, 1.2 to 2 kan (1833). Price: for sowing ATTESTED ONLY FOR Kozuke 1784 (64 and 72 mon a sho); as press seed or manure 0.7 to 0.8 monme a kan (1746-1747, 1830s), so 1.4 to 1.6 monme a tan, a day and a half, as a least figure.
- A loan of seed rice: ATTESTED, three tenths added at the start, repaid over five years (a rule for the shogunate's officials, no year).
- China: cotton seed's amount ATTESTED (1 dou a mu, 1639); every price, and seed rice, SILENT. Before 1603, Japan: SILENT.

**The grid, empty**: Q1 Japan before 1688; Kyushu and Shikoku; rapeseed anywhere; the measure of sardines on rice; China before 1639, and any price of cake before the late Qing. Q3 any price in coin in an ordinary year; Japan before 1688; China's seed rice.

**The canon beside the history** (at about 12.8 sen to the laborer's day, 3.12 koku a year; the days above carry it):

- `sardines-dried-used`, 190-275 sen a bale: Settsu's 9.8 to 10.8 monme of 1735, in the better coin of that day, is about 20 to 22 days, 250 to 280 sen: agrees. `sardines-dried-made`, 37-125, and `herring-lees-koku`, 725: nothing new.
- E0451, sardines on a tan of cotton for a year, 200-600 sen: LOW. The manual's 32 to 74 days is about 400 to 950 sen, and Kawachi's 88 to 159 days about 1,100 to 2,000. A tan of RICE near Osaka, 33 to 49 days, is about 420 to 630.
- `farm-family-sale`, 50,000, and `tax-family-plot`, 5,000: no contradiction. Beside them: in Dewa in 1746 a tan's fertilizer was a fifth of the pledge price of the best paddy.
- The setting has NO bought fertilizer: `budgets.md` l. 1609 (hillside soybean and azuki fields "whose runoff fertilizes the paddies") and l. 1619 (the flooded paddy fixes nitrogen, and silt "carries in additional nutrients"). History has both: mountain villages of Kii put in no bought manure, while the commercial country around Osaka spent a month or more of wages on a tan of rice. A difference to say in the reply, for the GM to settle.
- E0453, seed rice for a tan, 10-30 sen: close, a little LOW. Two or three days is about 26 to 38 sen, and 4 sho at the canon's koku (10 bu, `l7r.md` l. 286) is 40.
- `l7r.md` l. 7443, "A farmer's seed rice outweighs a lord's sword": fits, since a tan's seed was two or three days' pay. L. 5584, a run on wheat seed: the history has seed carried in from other provinces in 1784; no price of wheat seed was found.

IMPLEMENTATION-CHECK LINES:

- 0577: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'fertili[sz]er (price|cost)|hoshika|oil cake' l7r pool (its only hits are the glossary term "oil cake")
- 0578: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'seed rice|cotton seed price' l7r pool

**Search hits sorted**, Q1. Held, it gives a figure the issue asks: 0413 (sardines by the bale and the koku). Held beside it: 0498 (fertilizer on credit), 0304 (Osaka's index), 0312 (40 days a year cutting grass for manure). False hits, the word without a price or an amount to a field: 0009 0010 0014 0018 0023 0042 0047 0061 0073 0077 0078 0101 0127 0129 0131 0146 0174 0332 0411 0414 0420 0467 0473 (0101, 0131 and 0174 price night soil by the household and by the year, this queue's Q2, not by the tan; 0473 is herring's gain on a voyage, 1876). Q3: all false hits, 0018 0304 0318 0321 0501 0506 (rice seedlings in a pond, cottonseed OIL, how cotton came). Questions written since, 0500 to 0576: no hit beyond 0501 and 0506.

**Searches**: archive searches 521c-1 to 521c-5 ran on 2026-12-24 in the search session; none owed.

**New keys** (ten, the cap): `okura-menpo-yomu-ndl-1265820`, `kanzaki-gun-shiko-1-ndl-1186523`, `adachi-1956-kinko-sosaku`, `suo-fudoki-ndl-2560803`, `adachi-1978-daizukasu`, `jikata-kikigaki-ndl-1171170`, `denpata-choho-ki-ndl-953488`, `usui-gunshi-ndl-980719`, `minamimuro-gunshi-1-ndl-1020922`, `higashimurayama-gunshi-3-ndl-927080`. **Entries extended**: `abele-2018-kawata`, `nerima-rekishihen-noka-keiei`, `nerima-kushi-meisaicho`, `shirakawabe-2023-hiryo`, `shirakawabe-2020-kamikawarabayashi`, `nongzheng-quanshu-35`, `kinsei-chiho-keizai-shiryo-3-ndl-1171185`, `suiyu-ikken-ndl`.

**Checks run**: `source-reader`, 2026-12-24, 15 dispatches, on every note of both questions but the nine named next. All figures READ; 53 edits applied and the rest settled by hand. What it changed most: the oil cake buyer of 1746 was a rich merchant of the Nishioka district, not a farmhouse at Imazato; the village 嘉田 is Kata; ten cakes a mu is the limit for close-sown cotton only; fertilizer passed the Okamoto's WAGES, not all their hired labor with its food. After that round these were changed by hand from a page I read, so no agent has read them: 0577 `adachi-1978-daizukasu-5` (now p. 379, 100 to 280 cash a day, about 200 the middle), 0577 `nongzheng-quanshu-35` (two passages added), 0578 `jikata-kikigaki-2` (the husk and hulled measure, p. 408).

**source-reader, NOT RUN BY AN AGENT** (read by me on the page or its text, not checked by a second reader): 0577 `shirakawabe-2023-hiryo`, `shirakawabe-2023-hiryo-2`, `nerima-kushi`, `nerima-kushi-2`; 0578 `shirakawabe-2023-hiryo`, `nerima-kushi`, `nerima-kushi-2`, `tokuno-yoryaku`, `tokuno-yoryaku-2`. The guard refused the three dispatches because their keys' bundles also carry notes of 0413 (closed by the round arbiter), 0379 and 0523 (past the round cap), and `NOTES=` does not narrow a `KEY=` bundle. The check session needs the arbiter's batch ruling, or a bundle of these notes alone.

**Checks owed**: quote-check, record-format, intro-check and translation-check on 0577 and 0578; source-applicability on the ten new entries and the eight extended.

**Scans a check must see**, key, frame = archive path. The archive holds a library scan's page and text, NOT its image: `IMAGES=` come from `https://dl.ndl.go.jp/api/iiif/<pid>/R<frame, seven digits>/full/2400,/0/default.jpg`.

- `okura-menpo-yomu-ndl-1265820`: 149 = c2/c287bfba0d1c, 151 = 0a/0ac8984c0462, 152 = 78/78bdc6e14fbf, 156 = de/de095bbd02b7, 157 = 6d/6d201e98bef9, 176 = 9b/9bb0dba67731, 182 = c0/c0b9c0e63744
- `kanzaki-gun-shiko-1-ndl-1186523`: 503 = bf/bf056948f203. `suo-fudoki-ndl-2560803`: 198 = 29/293d234be5fd, 163 = df/df079a99ebd1
- `jikata-kikigaki-ndl-1171170`: 215 = 6f/6fb3aa599a45, 212 = 31/315361d49271, 6 = 6d/6df593a9e6b7
- `denpata-choho-ki-ndl-953488`: 93 = f8/f818e326545d, 94 = 85/85229487818f, 95 = b1/b1d49d3845de, 6 = 72/7227bc35b75f
- `usui-gunshi-ndl-980719`: 285 = da/da2de8de485c. `minamimuro-gunshi-1-ndl-1020922`: 373 = 44/44494c315fcb
- `higashimurayama-gunshi-3-ndl-927080`: 23 = cd/cd7ad4f5cf81, 17 = 81/81e6f7d89544
- `kinsei-chiho-keizai-shiryo-3-ndl-1171185`: 271 = e3/e3755d67150d. `suiyu-ikken-ndl`: 2547659/38 = 2e/2e1c2a52df3b
- PDFs, whose file the archive does hold: `adachi-1956-kinko-sosaku` 33/33043f241330, PDF pages 8 and 9 (pp. 24 and 28 name the house); `adachi-1978-daizukasu` 59/59116804d8a0, 19, 21, 26, 28, 29; `shirakawabe-2020-kamikawarabayashi` b2/b2e511dc9765, 19 and 20; `shirakawabe-2023-hiryo` d7/d70afe3c01c4, 8, 10, 14, 17, 18

**`make quote-verbatim`**: every note on a library scan comes back NOT-ON-PAGE (the page's text is the viewer's), and the PDFs above NOT-CHECKED (their text layer is broken): all are read on the images. `nerima-kushi-2` of 0578 comes back NOT-ON-PAGE because the page's editors' mark splits the words.

**Leads not followed**: the Kii book's other budget (frame 215, p. 414) puts grass, ash and leaves at about 10.5 sho of rice to the koku grown, by our sum some 10 monme a tan, half its stated 20: two terms in it (ほりこへ, 下木) are unclear. The Songjiang gazetteer, juan 5, may give the weight of a northeastern bean cake (Adachi 1978, note 88). The year 1842 for the Suo survey: https://petit.lib.yamaguchi-u.ac.jp/23134/files/155418, unread; the page says "the 1840s" without it. 0577 leaves out Shirakawabe's sardine series, which 0413 holds. Dropped from the pass: a tan's cotton seed priced by the sho at 12 to 20 sho, since no source gives a sho's weight in seed. The rest is in `F521/passes/c-farm-5-searches-and-leads.md` and the continuation.

FOR THE MERGE: none.

WAITS ON:

- Kawachi 1754, cotton seed 2.5 kan a tan: https://dl.ndl.go.jp/pid/1213801/1/52, under `fuse-choshi-ndl-1213801`, a key another tree reserved (`pages5` when last looked); it adds a place and a century to 0578's amounts.

FOR A CORRECTION TASK (from this queue's search session; pages not touched):

- `research/questions/0174-fields-and-gardens-inside-a-citys-wall.html`: the petition of 1789-90 now has sums (Kumazawa pp. 61, 68), and no price was ever ordered (p. 64). Its count of 1,016 villages is that of the 5th month of 1790 (p. 68), the movement having begun with 541.
- `research/questions/0369-what-did-a-farm-horse-or-packhorse-cost.html`: "No price was found" for a farm ox in China; the Kong estate's of 1651 and Hunan's are such prices.
- `research/questions/0260-what-did-hiring-a-horse-or-a-porter-cost.html`: a horse by the day in Japan is on record, 32 monme, 1843, for the shogun's journey (`shichu-gosankei-237-ndl`, 2588429/17).
- `research/questions/0372-how-many-years-did-a-horse-work-and-what-was-an-old-one-worth.html`: an ox stood five or six years' use on a Settsu farm of 1792 (Sakai part 2, p. 60).

## Session S4b, write: DONE 2026-12-24 (the continuation; no further continuation, one item waits)

**Sections extended**, no new question:

- SECTION=0577/what-did-fertilizer-for-a-tan-of-rice-or-cotton-cost
- SECTION=0578/what-did-seed-for-a-tan-of-rice-or-cotton-cost

**Verdicts changed, diagram#64 Q1** (0577):

- A tan of rice, a year: ATTESTED, and wider. Seven Suo villages of the 1840s at 5, 25.5, 30, 38, 40, 40 and 40 monme. At Nakamura, the lowest, most manure was grass.
- How much went on rice, by weight: was NOT ATTESTED, now ATTESTED ONLY FOR Kaga and Etchu. Nomi 1678, 13 kan of oil cake, then 15 kan more or one bale of ground sardines. Tonami 1786, three bales of sardines for 10 monme, about 14 days' pay at 0.7 monme a day.
- A tan of cotton: the tax office allowed 15 monme (between 1716 and 1736), far under what villages said they spent. The unit is printed as an unclear sign, read as monme.
- Undated officials' handbook: about 1 bu of gold of oil cake a tan.
- Share of a farm's costs, the whole Kaga domain's model budgets: 10 to 20 percent in the 1650s, 30 to 40 or more in the 1700s.
- Dried sardines' price over time: ATTESTED. Nozoe in Harima, 1 monme bought 4.75 to 6.5 sho in 1720-1735, about 2 in 1738-1743, 1.5 to 4 in 1747-1836. Osaka's yearly averages 1724-1743 have no stated quantity.

**Verdicts changed, diagram#64 Q3** (0578):

- Seed rice in coin, an ordinary year: was SILENT, now ATTESTED ONLY FOR Tonami 1786, 2.5 sho of hulled rice, 1.25 monme, not quite two days.
- Seed rice, amount: rows added for 1657, 1678, 1682, the 1690s and 1786, 4 to 15 sho in all.
- A loan of seed: ATTESTED for Fukuoka as well, from the start of Kuroda rule, 15 percent in hulled rice on husk (in truth 30), added to the tax every year and never ended; one village's sheet is of 1646.
- Cotton seed, amount: 1.5 to 3 kan a tan called usual, and a waste, by a farm book copied in Mikawa in 1859.

**The grid.** Filled: sardine prices 1720-1836, manure by weight on rice from 1678, seed from 1657, Shikoku for seed. Still empty: the size of the sardine bale, rapeseed, anything before 1603, Kyushu's fertilizer, and what S4 lists for China.

**The canon beside the history** (added to S4's list only where it changes): seed rice at about two days in 1786 agrees with the two or three days S4 had. Bought fertilizer on rice in Suo runs from 5 to 40 monme by village, so a village with grass spends almost nothing beside one without.

**What differs from the continuation's brief:**

- Item 7, Harima 1721: "five sho" is a PRICE (5 sho of meal to 1 monme), not a dose; Kusano tabulates it so. The price series is cited, no amount.
- Item 3, Fukuoka: the compilers doubt their own 1 to a tan with a question mark; the page says "perhaps".
- Item 1: the shares are of the domain's budgets, not Tonami's alone.
- Item 4: one hill village at 5 monme was read; "5 to 6 in four" was not checked. Nakamura was short of grass too and brought it from two other villages' hills.
- Item 9 waits (below).

**New keys, six**: `takazawa-1967-tahi-shuyaku`, `nihon-nomin-shiryo-shusui-11-ndl-1914732`, `chikuzen-densei-koso-ndl-1901069`, `suo-fudoki-ndl-2560800`, `suo-fudoki-ndl-2560804`, `suo-fudoki-ndl-2560805`. **Entries extended**: `kusano-1996-kinsei-shijo-keizai`, `jikata-kikigaki-ndl-1171170`.

**Checks run**: `source-reader`, 2026-12-24, 8 dispatches. 26 of 27 notes READ. One clause CONTRADICTED and fixed: at Tsurugi the 1 to of seed is around the lagoon (潟廻り, misprinted 後廻り), not "on the back side". 14 edits applied. After the round, by hand from the page images: Kusano's trend (p. 148) in the text and note of 0577 `kusano-1996`; "chiefly from the two places" in 0577 `suo-fudoki-2560804-4`; the lagoon's 10 sho in the table of 0578; limits in two entries.

**source-reader, NOT RUN BY AN AGENT**: 0577 `osaka-shi-shi-1`, read by me on the image of 1218100/412. The guard refused the dispatch because the key's bundle also carries a note of 0431, past its round cap (with 0408 and 0411). It needs the arbiter's batch ruling, or a bundle of this note alone. 0577 `kusano-1996` is owed a second reading for the trend added after its round (two of the three passages are ones the agent itself quoted). The nine S4 names stay as S4 left them.

**Checks owed**: quote-check, record-format, intro-check and translation-check on 0577 and 0578; source-applicability on the six new entries and the two extended (and S4's).

**Scans a check must see**, key, frame = archive path (images as S4 says):

- `nihon-nomin-shiryo-shusui-11-ndl-1914732`: 73 = 16/1648458b4307, 169 = e8/e8ccfa54bc74, 302 = 82/82120b2c890e, 15 = 50/5052a46fd30b
- `chikuzen-densei-koso-ndl-1901069`: 31 = ba/baf401ab03d0; 5, the preface, not archived
- `suo-fudoki-ndl-2560800`: 160 = 8b/8bdcdd726e2a, 189 = 2d/2d5f48173906; 158, the heading, not archived
- `suo-fudoki-ndl-2560804`: 5 = 2b/2b4d11281bd6, 44 = 68/682a78016083, 118 = 5a/5a9f659cb77a, 205 = ec/ecf16659588f; headings 3, 47 and 120, not archived
- `suo-fudoki-ndl-2560805`: 45 = 01/01cb87317d4b; heading 3 and the paddy total 42, not archived
- `jikata-kikigaki-ndl-1171170`: 5 = af/afe8b1680e53, 139 = 40/406fd7a12916, 233 = 2a/2a2b4d965737, 7 = 0e/0e8829d1cbe1
- `osaka-shi-shi-1-ndl`: 1218100/412 = 2d/2da8dbef14fc
- PDFs, whose file the archive holds: `takazawa-1967-tahi-shuyaku` 7d/7d511d97e5d6, pages 5, 7, 8, 9, 17, 18, 19, 28, 29; `kusano-1996-kinsei-shijo-keizai` 2f/2f678fe214af, PDF pages 154, 242-245, 254, 260-262, 268

**`make quote-verbatim`**: every note on a library scan comes back NOT-ON-PAGE (the archive has the viewer's text) and every Takazawa note and Kusano's trend passages NOT-CHECKED (garbled text layer): all read on the images.

**Leads not followed**: Takazawa's other seed figures (p. 29) and horse hire (p. 17, for S5); Kusano's fourth sheet of sardine prices, from 1837 (p. 257); Yabara's own rice rate, 1.1 koku to 100 monme (2560805/43), which may settle which silver Suo counted in; a second printing of Tsuji's text, to settle the monme (Nihon keizai sosho 6, Nihon keizai taiten 11).

FOR THE MERGE:

- `osaka-shi-shi-1-ndl`, not edited here because `pages4` and `pages5` list a commit for it (`git diff` on the file is empty in both). Its entry owes: the address https://dl.ndl.go.jp/pid/1218100/1/412 on the citation line; frame 412 in the READ comment; in "What it is", the limits and "Used for", the yearly average price of Kanto dried sardines at Osaka, 1724-1743, from the dealers' answer of 1743, no quantity stated.

WAITS ON:

- Kawachi 1754, cotton seed 2.5 kan a tan: https://dl.ndl.go.jp/pid/1213801/1/52, `fuse-choshi-ndl-1213801`, still only in `pages5`.

FOR A CORRECTION TASK: none new.
Session S5 and later go on in F521/briefs/qc-handoff-2.md.
