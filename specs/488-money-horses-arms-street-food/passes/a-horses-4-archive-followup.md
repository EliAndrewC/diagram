# 488 pass A, part 4 - horses (diagram#29): the archive searches finished (S0)

Leads for session S1, not citations. Run 2026-12-22, archive only (no web page was fetched). Parts 1-3 are unchanged; this file adds to them.
Translations and lines marked "(arithmetic)" are this session's. Archive paths are under `/diagram/.tooling/source-archive/`.

**What it adds**
- **Q3, a fodder price in Edo**, which pass a did not have: 1 ryo bought 170 kanme of fodder in 1842, 180 after the ordered cut (F1).
- **Q3, a price for horses' straw shoes**, which pass a marked SILENT: about a halfpenny a pair, late 1890s (F2; after 1868).
- **Q2 and Q4, a Qing army estimate of 1793**: 20 taels a horse, a tenth written off each year (F3).
- **Q2, the Qing tea rates by grade of horse**, with a silver value for the tea (F4). Pass a had only the Ming rates.
- **Q1, Q2 and Q3, smaller finds**: a Jiangnan levy price, a county's mounted runners, a post station's budget, a medieval ox (F5-F10).
- **Still SILENT**: a farm horse or packhorse at a Kanto or Kinai village, Miharu, district against town, a late Sengoku warhorse, an old horse's price, a Qing donkey or farm ox at a village price.

## What was searched

The questions and terms were pass a's own, taken word for word from its session log. All searches ran under
`flock /home/agent/.cache/l7r-archive-search.lock`, one at a time; no guard refused it and none was killed for memory.

| Key | Batch | Printed | Not shown to pass a | Left |
|---|---|---|---|---|
| 488-horses | pass a, 3 batches | 60 | - | 372 of 432 |
| 488-horses | S0 batch 1 (default size) | 20 of 440 | 0 | 420 |
| 488-horses | S0 batch 2 (`LIMIT=500 RECORD_LIMIT=200`) | 420 | 380 | none |
| 488-horse-keep | pass a, 1 batch | 20 | - | 266 of 286 |
| 488-horse-keep | S0 batch 1 (`LIMIT=500 RECORD_LIMIT=200`) | 290 of 290 | 270 | none |

- A key's list of shown sources lapses after one day, so the first batch reprinted pass a's sources. The rest was asked for in one large batch per key, which loads the model fewer times; pass a's sources were taken out by its saved lists.
- The archive has grown since pass a (432 to 440 sources, 286 to 290).
- **How they were read**: 373 sources new under the first key and 163 more under the second. Their full texts were scanned for an animal word near a price, a feed measure, an age or a purchase, in Japanese, Chinese and English, and the passages found were read. They were NOT each read from end to end, so a price in badly garbled OCR, or worded some other way, could be missed.
- The same scan ran over the 57 sources pass a was shown but does not list as opened, records 0280 and 0281 among them. It found F1 and nothing else on a horse's price or keep.
- Four sources have no `text.txt`: `65/65495f5e7b36`, `c9/c970cb5b9b87`, `fb/fb75c0555ba8`, `72/7202a671baa9`. Their saved page text was checked for horses instead; nothing bears.

## Findings

### F1. Edo fodder price, 1842 (Q3) - `oishi-1966-tenpo13-bukka-kakiage`
Oishi 1966, return (23), pp. 94-95 (PDF pp. 25-26), `gm-copies/keizai_2_2_69_128.pdf`; read on the page images, as the text layer is garbled. Place: Edo, returned by the headmen of Azabu Nagasaka-cho and Aoyama Kubo-cho. Date: Tenpo 13, 8th month (1842).
- 「飼葉引下げ値段書上」; 品名 「飼葉」; 単位 「金1両ニ付」; 是までの値段 「170 貫目」; 此度引下げ 「180 貫目」; 引下げ率 「0.94」
- (translation) "Return of the reduced price of fodder"; item "fodder"; unit "per 1 ryo of gold"; price until now "170 kanme"; as now reduced "180 kanme"; rate of reduction "0.94".
- READING: the figure is the weight a ryo buys, so the price falls as it rises. The return does not say what the fodder was (hay, cut straw or a mix).
- (arithmetic) At 3.75 kg a kanme, 1 ryo bought about 640 kg, then 675 kg. At the canon's 20 pounds of hay a day (F11), a year is about 3,310 kg, or 4.9 ryo: about 320 days of an Edo laborer at 0.91 monme, 60 monme to the ryo. This is roughage only, no beans, and joins a canon ration to a historical price.
- **Same source, return (38) (pp. 108-109, PDF pp. 39-40), straw**, per 10 bundles (把), before and after the cut: from the Ayase river side, best 240 to 224 mon, middling 140 to 132, low 80 to 72; from the Omori and Tama river side, 164 to 153, 100 to 90, 48 to 45. The return does not say it was for horses, nor what a bundle weighed.

### F2. Straw horse shoes (Q3) - `hoofcare-japanese-hoof-sandals`
`2c/2c86e9959bab`, https://hoofcare.blogspot.com/2013/02/hoofcare-history-japanese-hoof-sandals.html. A 2013 blog quoting an article "in the late 1890s in Horseshoers Journal"; place: Japan, not named more closely.
- 「Even the clumsiest of cart-horses wear straw shoes, which, in their cases, are tied around the ankle with straw rope, and are made of the ordinary rice-straw, braided so as to form a sole for the foot about half an inch thick. These soles cost about a halfpenny a pair.」 (English original)
- LIMITS: Meiji, not Edo; quoted at second hand; a foreigner's sterling equivalent. The page adds that they did not take long to wear out, but gives no number of days, so no yearly cost follows.

### F3. Qing army estimate, 1793 (Q2, Q4) - `staunton-1797-embassy`
`bc/bc6b5f14789d`, https://archive.org/stream/authenticaccount02stau/authenticaccount02stau_djvu.txt, appendix, "A rough Calculation of the Military Establisbment oj China" (OCR). Place: China as a whole. Date: the 1793 embassy, printed 1797.
- 「800,000 Cavali-y, at four ounces each, provisions included . . - If 800,000 horses cost, at twenty ounces each zz 16,000,000 ounces, the annual wear and tear at ten per cent, will be」 (English original, as the OCR has it), with 1,600,000 in the column of totals.
- READING: 20 taels a cavalry horse, and a tenth of the horses' value written off a year. (arithmetic) That implies about ten years in service, matching the ten-year limit on a rider's liability in pass a's Qing sources. 20 taels is five months of the trooper's 4 taels, provisions included.
- LIMITS: the source calls it a rough calculation; the round numbers are an assumption, not a count of horses or a record of purchases.

### F4. Qing tea-for-horse rates (Q2) - Draft History of Qing, chapter 124 (`qingshigao-124-qianfa`)
`7e/7ed74a3ad876`, https://zh.wikisource.org/wiki/清史稿/卷124, section on tea. Place: the five tea-horse offices of the northwest.
- Opening of the Shunzhi reign (from 1644): 「順治初元，定茶馬事例。上馬給茶篦十二，中馬給九，下馬給七。」 (translation) "At the opening of Shunzhi the tea-horse rule was fixed: for a top horse 12 bi of tea, for a middling one 9, for a low one 7."
- Later Kangxi, told between entries for 1705 and 1722: 「尋又定西寧等處停止易馬，每新茶一篦折銀四錢，陳茶折六錢，充餉。」 (translation) "Soon after, it was also fixed that Xining and the other places stop trading for horses, and that each bi of new tea be commuted at 4 qian of silver, old tea at 6 qian, to go to army pay."
- 1685: 「洮、岷諸處額茶三十餘萬篦，可中馬萬匹」 (translation) "the quota tea of Tao, Min and the other places, over 300,000 bi, could obtain ten thousand horses" - about 30 bi a horse (arithmetic), far above the 1644 rule.
- (arithmetic) At 4 qian a bi, 12, 9 and 7 bi come to 4.8, 3.6 and 2.8 taels; the 1685 ratio comes to about 12 taels.
- LIMITS: state rates. The silver value is some 60 years or more after the 1644 rule and is a commutation rate for the tea, so these are NOT silver prices of horses. The weight of a bi is not in the passages read.

### F5. A Jiangnan county's levy horses (Q2) - `zhifangdian-zhenjiang-arrows`
`17/17f7faddccc4`, https://zh.wikisource.org/wiki/欽定古今圖書集成/方輿彙編/職方典/第0731卷. Place: Jintan county, Zhenjiang prefecture. Date: older quota undated; new rate 1645.
- 「原泒馬一百四十二匹，每匹銀二十四兩，該銀三千四百八兩」; 「於順治二年准太僕寺劉題准：俵馬無論本折，每匹折銀三十兩」
- (translation) "originally assigned 142 horses, at 24 taels each, making 3,408 taels"; "in Shunzhi 2 [1645], as approved on the memorial of Liu of the Court of the Imperial Stud: levy horses, whether in kind or commuted, are commuted at 30 taels each".
- READING: the tax due for a horse, not a market price. It sits beside pass a's Jiangnan army purchases of 1645-57 (about 24 to 50 taels).

### F6. Fodder silver of a county's runners (Q3) - `pingyao-yamen`
`42/429e9a2d5a67`, Baidu Baike, Pingyao county yamen. Place: Pingyao, Shanxi. Date: Qing, no year.
- 「清代平遥县署设捕快8名，年工食银及草料银共134．4两」; other runners 「每名皂隶年工食银一律6两」
- (translation) "under the Qing the Pingyao office had 8 constables, whose yearly wage-and-food silver and fodder silver came to 134.4 taels together"; "each lictor's yearly wage-and-food silver was uniformly 6 taels".
- (arithmetic) 134.4 / 8 = 16.8 taels a man; less a runner's 6, 10.8 taels a year for a horse, IF all eight were mounted and drew the common 6. That equals the 10.8 taels in pass a's K6.
- LIMITS: an encyclopedia page with no source for the figure; it also says constables were divided into foot and mounted.

### F7. A post station's budget (Q3) - `visitbeijing-jimingyi` (compare `jimingyi-visitbeijing`; already used in record 0188)
`61/61d93c5ec5a2`, https://www.visitbeijing.com.cn/article/47QrmalSb31. Place: Jimingyi, Huailai, Zhili. Date: Qing, "at its largest", no year.
- 「据《怀来县志》记载，在清朝驻兵最多时也达到300多人，月耗米493石，饲养驿马82匹，年支马料44石，驿站年支饷银3287两。」
- (translation) "By the Huailai county gazetteer, under the Qing the garrison at its largest reached over 300 men, using 493 shi of rice a month; 82 post horses were kept, with 44 shi of horse feed issued a year, and the station's yearly pay silver was 3,287 taels."
- READING: 44 shi among 82 horses is about half a shi each a year (arithmetic), too little to feed them, so the feed figure is partial or miscopied. The silver is pay for the whole station; do not divide it by the horses as their keep.

### F8. A medieval ox (Q1, neighbor) - `nishitani-2023-chusei-nogyo`
`87/87cc0d5ff129`, https://www.jstage.jst.go.jp/article/sehs/89/3/89_217/_pdf/-char/ja. Place: Japan generally. Date: medieval, told beside the late Kamakura period.
- 「中世の牛の価格は 1〜2 貫文ほどであり，牛馬の生産量が増えて，庶民層でも手が届くようになったのである。」 (translation) "The price of an ox in the medieval period was about 1 to 2 kanmon; as more oxen and horses were bred, common folk too could afford them."
- No horse price is given. It is the only pre-Edo animal price found.

### F9. Oxen at Dinghai, 1840s (Q1, neighbor) - `fortune-1843` (registry file 0450)
`d7/d71fce34d07c`, https://www.gutenberg.org/files/54720/54720-h/54720-h.htm. Place: Tinghae (Dinghai), Zhoushan, during the British occupation.
- 「keep the market well supplied with bullocks, which were sold at prices varying from eight to twelve dollars」 (English original)
- LIMITS: beef for a foreign garrison, so not a farm price.

### F10. Smaller passages
- **Ming salt for horses (Q2)**, `mingshi-80-chafa`, `e8/e8ccaa65d57f`, 1438 and after: 「上馬一匹與鹽百引，次馬八十引」; Hezhou 「上馬二十五引，中減五引」; Songpan 「上馬三十五引，中減五引」. (translation) "for a top horse 100 yin of salt, for the next grade 80"; "top horse 25 yin, middling 5 less"; "top horse 35 yin, middling 5 less". State rates in salt certificates; no silver value.
- **Army feed, Yunnan 1768 (Q3)**, `yang-2013-hankou-copper`, `02/027a12003541`: 「永昌无马料，以米代之，马十万匹，每马一升，日需米千石」 (translation) "Yongchang has no horse feed, so rice is used in its place: 100,000 horses at 1 sheng a horse need 1,000 shi of rice a day." A planner's ration, no price.
- **An ox lent for the season (Q1, neighbor)**, record 0048: Awa villagers lent oxen to Sanuki for 1 koku of rice (「牛を貸してかわりに米１石をもらって行く」). A hire, not a sale.

### F11. Canon beside it (Q3)
`3e/3e8000251790` (the campaign notes), beyond what pass a quoted: "An active horse typically eats about 20 pounds of hay per day. Hay is usually sold in bulk - a ton of hay usually costs around 1 koku, and in fact in Unicorn lands the government pegs 1 koku to 1 ton of hay". (arithmetic) 20 pounds a day is 3.65 short tons a year, about 3.65 koku of hay. The Moto also pay taxes in horses, "since the "blue book" value of a horse is considered 2 koku".

## Leads not tried
- Pass a's own list of leads (part 3) stands; none was followed here, as this job was the archive only.
- The Horseshoers Journal article behind F2, for its date and place; and an Edo price for 馬沓.
- The Huailai county gazetteer behind F7, for the feed and silver figures and their year.
- The weight of a bi of tea in the early Qing, without which F4 cannot be set beside the Ming rates in jin.
- What Edo dealers sold as 飼葉, and the weight of a bundle of straw in the 1842 returns (F1).
- Nishitani's source for the 1 to 2 kanmon ox (F8), which may also price a horse.
