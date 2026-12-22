# 488 pass C, follow-up - diagram#31: the archive searches finished (S0C, T08)

Leads for session S3, not citations. Continues `c-street-food-1` to `-3` (their S1-S18); what they already read is not repeated. Every hash is under `/diagram/.tooling/source-archive/`; "key" is the source's registry key as its capture records it.

## The searches, and how the sources were read

Each key was called with the brief's words at `LIMIT=500 RECORD_LIMIT=200`, one at a time under the lock. The pass's shown-lists had lapsed, so each batch printed the key's whole list. None was killed for memory. (A first trade call was ended with the session while still waiting for the lock, and was run again whole.)

| key | printed | of them the record's pages | archive sources | left |
|---|---|---|---|---|
| 488c-streetfood (Q1) | 84 of 84 | 29 | 55 | 0 |
| 488c-fruit (Q3) | 110 of 110 | 20 | 90 | 0 |
| 488c-trade (Q2) | 82 of 82 | 33 | 49 | 0 |

The confirming second call the brief asks for was NOT run. Each first call printed its whole list ("84 of 84" and so on), so a second could only print none; it had waited over 20 minutes for the lock, on a machine near its memory cap, ahead of other sessions' searches, and was withdrawn.

- The three lists overlap: 141 archive sources in all.
- **A SCAN, NOT A READING END TO END.** Each source's text was scanned by script for food, fruit and seller words within a few dozen characters of a price, a wage or a count, and the passages found were read. The same scans were run over every text in the archive, listed or not; several finds below come from there.
- A scan misses a garbled text layer, a price in a picture, and a table that sets names and prices far apart. Only the Oishi returns were read as page images.
- Quotations were checked by script against the archived text, apart from the page-image rows and F13, which are assembled. In English ones, words the scan broke at a line end are rejoined.

## The finds that change the pass's answers

- **A village price order of 1842 prices soba, tofu and sweets beside a farm day laborer's wage in the same table** (F1). It is the one same-document pair found for Japan.
- **A tavern's rice, late Edo or early Meiji**: 30 mon a bowl (F6).
- **Dango is no longer SILENT**: 4 mon a skewer of four (F2). The pass read this sheet and took only its soba.
- **Grilled tofu 4 mon and fried tofu 5 mon apiece, Edo 1842**, with hanpen at 10 to 14 (F3).
- **China is no longer SILENT on portions**: one cash bought a slice of pear, a dozen fried beans or a cup of tea in the 1840s, and 200 cash started a petty trader (F8). Kaifeng's night market sold portions at up to 15 wen in the Northern Song (F12).
- **Yangzi fruit has a price**: oranges at a shilling a hundred, in or near 1871 (F9).

## Q1. Prepared food

### Japan

**F1. Nagata village group, Kazusa, 1842 (Tenpo 13).** Key `oamishirasato-tenpo13-bukka`, a0/a00bca6caec7, https://adeac.jp/oamishirasato-city/texthtml/d100010/mp100010-100010/ht012240, Table 38. Already cited in 0262 and 0273 for sake, salt and the wage; its food rows are unused.
- 「そ　ば　銭16文のところ14文」 (translation: soba, 14 mon where it had been 16).
- 「菓　子　1つ　銭4文のところ3文」 (translation: a sweet, apiece, 3 mon where it had been 4).
- 「豆　腐　1丁　銭28文」, 「焼豆腐　1枚　銭3文」, 「油　揚　1枚　銭3文」 (translation: tofu, a block, 28 mon; grilled tofu, a piece, 3; fried tofu, a piece, 3).
- 「百姓日雇　男　1人　女　1人　銭132文　銭100文」 (translation: farm day laborer, man, woman, 132 mon, 100 mon). The page runs the columns together; the man's and the woman's are read in listed order, as 0262 does.
- Against that wage (arithmetic): soba 14 is about 1/9 of the man's day and 1/7 of the woman's; a sweet 1/44; grilled tofu 1/44.
- Limits: prices ORDERED under the Tenpo reform for a rural village group, not found in a market. The soba row names no unit; a bowl or tray is a reading.

**F2. BOJ currency museum teaching sheet.** Key `boj-imes-edo-ichiryo`, 28/280522866266, https://www.imes.boj.or.jp/cm/history/historyfaq/mod/1ryou.pdf, pp. 3-4. Musashi and the Kanto villages, first half of the 1800s.
- 「団子 1,625本（1本4文、4ツ刺し）」 (translation: dango, 1,625 skewers to the ryo, 4 mon a skewer, four to the skewer). So 1 mon a ball (arithmetic).
- 「饅頭 約2,170個（1個3文）」 (translation: manju, 3 mon apiece); 「油揚げ…（1枚４文）」 (fried tofu, 4 mon a piece); 「卵…（1個7文）」 (an egg, 7 mon); 「豆腐…（1丁24文）」 (tofu, 24 mon a block); 「こんにゃく 1丁 8文」 (konnyaku, 8 mon a block).
- 「料理人の賃金 １日 300文」 (translation: a cook's wage, 300 mon a day). One skewer is 1/75 of it (arithmetic).
- Limits: the sheet says it draws on several documents and names none, so no item has a village or a year, and the wage need not be from the same place.

**F3. The Edo price returns of 1842, the returns the pass did not open.** Key `oishi-1966-tenpo13-bukka-kakiage`, gm-copies/keizai_2_2_69_128.pdf. READ ON THE PAGE IMAGES, name page and price page together; rows matched by order and count, so each is ASSEMBLED, as in S1. "Before" is the 5th-month price unless noted, then the 8th-month one.
- (28) 豆腐引下げ値段書上 (pp. 98-99): 「水豆腐 1挺ニ付（1箱ヲ9挺ニ切）」 48 → 44 文; 「焼豆腐 1ツニ付（1箱ヲ108ニ切）」 4 → 4 文; 「油揚 1ツニ付（1箱ヲ162ニ切）」 5 → 5 文 (translation: fresh tofu, a block, one box cut in 9; grilled tofu, apiece, one box cut in 108; fried tofu, apiece, one box cut in 162). A fresh block is cut to the size of 12 grilled pieces, and 12 of them cost the same 48 mon (arithmetic).
- (19) 蒲鉾類引下げ値段取調書上 (pp. 92-93), Nihonbashi makers: 「上角半へん 1ツニ付」 and 「上丸半へん 1ツニ付」 14 → 13 文 (translation: best square and round hanpen, apiece); 「中角半へん」 and 「中丸半へん」 12 → 11 文 (middling). Outside Nihonbashi: 「下角半へん 1ツニ付」 12-14 → 11-13 文; 「下丸半へん 1ツニ付」 10-12 → 10-11 文. Small-board kamaboko 上小板 14 → 13 文; bamboo-stick kamaboko (竹輪) 100 → 90 文 (best) and 80 → 74 (middling).
- (47) pickles, dried noodles and flours (pp. 114-115): 「茗荷 1串」 (myoga pickled in miso, a skewer) 14 → 13 文; miso-pickled eggplant 14 → 13 文 apiece.
- What the unopened returns price: (14) hemp; (25) straw sandals; (28) tofu; (36) lanterns; (38) straw (queue 1); (41), (42), (43) mats; (49) printed twice, the end of (48)'s leather-soled sandals and then sugar; (54) lamp oil. ONLY (28) IS FOOD EATEN AS SOLD. (49) lists sugar by the catty and sugared sweets, 「三色砂糖漬」 and 「金米糖」, in silver.
- Fruit: none fresh. See F14.

**F4. Uwajima castle town, 1716-1740.** Key `ehime-kenshi-seiryoki`, 03/03a54f20ec74, https://www.i-manabi.jp/system/regionals/regionals/ecode:2/49/view/6464, orders to the town magistrate as the prefectural history quotes them.
- 「饅頭、花餅、伊賀餅其外果物等に形取細工致し候類以後五銭迄に限り其以上差留候」 (translation: manju, flower mochi, Iga mochi and sweets shaped like fruit are henceforth limited to 5 mon; anything above is stopped).
- 「近来町方端々迄も煮食売買等のもの相増し、酒肴或は雑煮麺類等仕成し商ひ致し候者共数々有之」 (translation: of late sellers of cooked food have multiplied to the edges of the town, and many deal in snacks for sake, zoni and noodles).
- Limits: a ceiling, not a price paid; no wage. It is a castle town, which Edo's figures are not.

**F5. Hirosaki, 1724 (Kyoho 9).** Key `iwahashi-2010-zenmonme-tsugaru`, 2c/2c305a9b2135. The town elder's return: 「最小値は蕎麦切折１枚３分５厘（＝２１文）」 (translation: the lowest unit price is soba, one tray [折], 3 bu 5 rin, that is 21 mon). The conversion, at 60 mon to the copper monme, is the author's. Same return: tofu 5 mon a block. No wage.

**F6. Four-mon food, three secondary statements.**
- Key `jawiki-kanei-tsuho`, 94/94b7bcdc87f1, on the four-mon coin of 1768: 「1串に5つの団子を5文で売られていたのが、1串4つで4文になったという」 (translation: dango, sold five to a skewer for 5 mon, are said to have become four for 4). It agrees with F2, but it is an encyclopedia's hearsay.
- Key `muraoka-edo-izakaya` (S10): tea stalls sold sake at 28-32 mon. New from the same page: a tavern print of the restoration years (undated, the page says) with its wall menu, 「かもうり(冬瓜)葛かけ三十五文」, 「とうなす(南瓜)煮付け三十六文」, 「ふぐ鍋六十四文」, 「めし一膳三十文」 (translation: winter melon in kudzu sauce 35 mon, simmered squash 36, blowfish pot 64, a bowl of rice 30). A satirical picture, after the inflation of the 1860s: beside the 11-14 mon of 1842 (S1) it shows the rise, not a price list.
- Key `eonet-shoyu-edo-seiho`, fd/fdcf9321ed3b, quoting a novel of 1798: 「うどんやの汁しるつきをもって醤油を六文」 (translation: take the udon seller's broth jug and buy 6 mon of soy).

**F7. Sweet potatoes: season and seller, still no portion price.** Key `jawiki-satsumaimo`, 53/53c84108679b, quoting Edo books:
- From 江戸府内絵本風俗往来, a memoir: 「焼き芋は9月下旬から12月まで売られた」 and 「1月から2～3月は焼芋ではなく蒸し芋または芋の丸揚げが売られた」 (translation: roast potatoes were sold from late in the 9th month to the 12th; from the 1st month to the 2nd or 3rd, steamed or whole-fried ones). The ward watchmen's huts always sold them (「町々の木戸の番太郎の店（番屋）では必ず焼芋を売っていた」).
- From 宝暦現来集 (1831): roast potatoes first sold in Edo in the winter of 1793, at a watch hut in Hongo 4-chome.
- Limits: tertiary; the books themselves are the thing to cite.

### China

**F8. Huc, central China, 1840s.** Key `huc-journey-chinese-empire`, vol. 2, 46/46a3120f3519, pp. 146-147 (English).
- 「One may buy a slice of pear, a dozen of fried beans, a few melon-seeds, or one walnut, or one may also drink a cup of tea, or smoke some pipes for a sapeck ; and a citizen who is not rich enough to afford himself a whole orange will often purchase a half.」
- A sapeck is one cash: 「A string of a thousand of these pieces is equivalent usually to a Chinese ounce of silver」.
- Limits: a general statement about China, made while Huc is on the middle Yangzi; no town, no wage.

**F9. Hangzhou eating houses, about 1849.** Key `fortune-1852-tea-countries`, 74/7490bcb1ba9f, pp. 36-37 (English): 「they were all crowded with hundreds of natives, who, for a few cash or " tseen," can obtain a healthy and substantial meal」. No figure.

**F10. Tientsin street cooks, about 1863.** Key `michie-siberian-overland`, 0b/0bd056c336e0 (English): 「The itinerant cooks carry with them, as part of the wonderful epitome of a culinary establishment with which they perambulate the streets, a cylinder of bamboo, containing a number of sticks」; the coolie wanting hot dumplings draws one 「and according to the writing found on it, so does he pay for his repast」. Who bought, and how; no price.

**F11. Canton, 1835.** Key `chinese-repository-1835-diet`, b1/b10e3dc5fb9b (English): 「Bread in small loaves, 0. 0. 2. 5 per loaf」, 「Eggs, (ducks, hens, &c.) 0. 0. 0. 7 apiece」 (tael, mace, candareen, cash). Same article: 「A common laborer can live for $2 25 per month including clothes and rent, but $3 00 is probably nearer」. Provisions, not street food; living cost, not a wage.

**F12. Kaifeng, about 1100-1126.** Keys `dongjing-menghualu-juan2` (d1/d1fb471afaa3) and `dongjing-menghualu-wikisource` (3a/3aa733b96fad).
- The Zhouqiao night market, of cooked game, eel buns, chicken skin and giblets: 「每個不過十五文」 (translation: none over 15 wen apiece).
- The taverns before dawn: 「酒店多點燈燭沽賣，每分不過二十文，並粥飯點心」 (translation: the taverns light lamps and sell, no more than 20 wen a portion, with congee, rice and snacks).
- Limits: a memoir written after the city fell; Song, 700 years before the Japanese figures; no wage. 「不過」 sets a ceiling.

**F20. Hangzhou, 1270s.** Key `mengliang-lu-13-wikisource`, 09/0943a12a3177: sellers cried food along the streets, 「又有沿街頭盤叫賣姜豉…羊脂韭餅、糟羊蹄、糟蟹，又有擔架子賣香辣罐肺、香辣素粉羹」 (translation: and along the streets, from trays on the head, they cry ginger relish... mutton-fat leek cakes, pickled sheep's feet and crab, and from carrying-frames spiced lung and spiced vegetable-noodle soup). Who and what, no price.
