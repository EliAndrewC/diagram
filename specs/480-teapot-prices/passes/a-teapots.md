# 480 pass A: teapots, plain to fine (EliAndrewC/diagram#25)

NOTE TO DISPATCHER: this pass's contract is read-only in every repository, so this report was NOT written to
specs/480-teapot-prices/passes/a-teapots.md. Save this text there yourself.

Wages used below:
- "Mitsui day": Edo's day laborer in the Mitsui books, 0.88-0.91 monme in 1842 (0250, 0337), and 1.18 monme on
  average over 1860-67 (0250). At the record's 1842 rate of about 105 mon to the monme (0277), 1842's figure is
  about 92-96 mon.
- "Tobi day": 300 mon (Morisada, 1830s-1850s, 0275).
- The Mitsui and tobi figures differ about threefold, so both are given.
- All laborer-day arithmetic below is this pass's. Which of the GM's three grades a source fits is marked as my
  reading; each source is described by what it measures.

## Sources

### J1. Edo, 5th month of 1842: the setomono price return (town-shop prices for wares from named kiln districts)
Oishi Shinzaburo, 「天保13年8月"銭相場公定に伴う物価引下げ令"による『物価書上』について」, table (17)
「瀬戸物引下げ値段書上」, by the 諸色掛 nanushi of 佐内町 and 大伝馬町, pp. 90-91.
Archive: gm-copies/keizai_2_2_69_128.pdf (PDF pages 21-22).
- The text layer drops the price column. I paired items with prices by row position across the two facing
  pages, read from the page images: 20 item rows and 20 price rows, each in four blocks of five. The rows below
  are given as item | unit | 是迄の値段 (当5月値段) | 此度引下げ.
  - 尾州瀬戸焼 腰黒茶碗 | 1ツニ付 | 8文 | 7文
  - 尾州瀬戸焼 柿色大土鍋 | 〃 | 92文 | 84文
  - 尾州瀬戸焼 1升入土瓶 | 〃 | 152文 | 142文
  - 濃州焼 錆1升入徳利 | 1本ニ付 | 68文 | 64文
  - 京都焼 1升入土瓶 | 1ツニ付 | 186文 | 172文
  - 相馬焼 青地1升入土瓶 | 〃 | 116文 | 108文
  - 泉州焼 並壱番摺鉢 | 〃 | 264文 | 246文
  - 尾州常滑焼 並四荷入水瓶 | 〃 | 銀18匁 | 銀18匁
  - 肥前焼 口紅山水絵鱠皿 | 10ニ付 | 銀6匁8分 | 銀6匁8分
  - 肥前焼 上茶漬茶碗 | 10ニ付 | 銀22匁5分 | 銀22匁5分
  - (平均引下げ率 0.93)
  - (translation) Owari Seto ware: a black-waisted tea bowl at 8 mon each, a large persimmon-glazed earthen pot
    at 92, and a 1-sho dobin at 152. Mino ware: a 1-sho rust-glazed sake bottle at 68. Kyoto ware: a 1-sho dobin
    at 186. Soma ware: a blue-ground 1-sho dobin at 116. Hizen ware: good chazuke bowls at 22.5 monme of silver
    the ten. The copper prices were cut to about 0.93; the silver prices were not cut.
- What kind of price these are, in the author's words (checked on the page images):
  - p. 69: 「当時の江戸市中諸商品値段を知るうえに（なかんづく小売値段を知るうえに）非常に有効であると思われる」
    (translation) "It seems very useful for knowing the prices of goods in Edo at that time (above all, for
    knowing retail prices)."
  - p. 70: 「この「物価書上」が天保改革段階の江戸の商品値段（時に小売値段）を知る貴重な史料たることを失わない」
    (translation) "This price return does not lose its value as a source for the prices of goods in Edo at the
    stage of the Tenpo reform ('at times', as printed: retail prices)."
  - p. 70 quotes another return, for paper: 「右之通小売値段相改」 ("we have revised the retail prices as above").
  - The setomono return itself does not say retail or wholesale.
- Period: Edo, prices of the 5th month of Tenpo 13 (1842).
- Beside the wage:
  - Seto dobin, 152 mon: about 1.6 Mitsui days, or 0.5 tobi day.
  - Kyoto dobin, 186 mon: about 2.0 Mitsui days, or 0.6 tobi day.
  - Soma dobin, 116 mon: about 1.2 Mitsui days, or 0.4 tobi day.
  - Seto tea bowl, 8 mon: about 0.08 Mitsui day.
  - Hizen chazuke bowl, 2.25 monme (about 236 mon): about 2.5 Mitsui days, or 0.8 tobi day.
- My reading of the grade: J1 fits grade 2 (named district, town shop). Kyoto ware is the dearest dobin listed.

### J2. Otsukawa village (Chita, near Tokoname), 8th month of 1843: a Tokoname kyusu, maker's price against the village dealer's price
Takabe Yoshiko, 「幕末・明治初年における常滑焼の流通」, Nihon Fukushi Univ., 知多半島の歴史と現在 16, pp. 170-171.
URL: https://nfu.repo.nii.ac.jp/record/2597/files/13%E6%AD%B4%E5%8F%B2%E3%81%A8%E7%8F%BE%E5%9C%A8%2016%E3%80%80%E9%AB%99%E9%83%A8%E6%B7%91%E5%AD%90.pdf
Read by per-page `pdftotext` on a direct download, after `make source-pages` reported no text layer.
- 【史料17】:
  「一常滑焼きびしやふ　元方御当地常滑作右衛門　百文ニ付　買入直段五ツ　壱ツ代十九文二分当ル　売直段廿六文
  売徳三割五分四厘」
  「一徳利　元方御当地常滑作右衛門　買入直段百文五ツ　壱ツ代十九文二分当ル　売直段廿六文　売徳三割五分四厘」
  (translation) "Tokoname kyusu, from Sakuemon of Tokoname in this province as supplier: bought at five for 100
  mon, which is 19.2 mon apiece; selling price 26 mon; profit 35.4%." The sake bottle from the same maker is the
  same: five for 100 mon, 19.2 mon each, sold at 26 mon, 35.4%.
- The author: 「【史料17】は、1843年（天保14年）8月に尾張藩が、各地の消費物資の価格を調査し、値下げを命じたときの史料である。
  乙川村の源治郎が扱う商品のなかに、常滑の作右衛門の作った急須と徳利が含まれている。米1升80文、酒1升115文、饂飩1膳14文
  という同時期の小売値段と比較すると、徳利・急須はそれほど高価な商品ではなかったと思われる。」
  (translation) "Document 17 comes from the Owari domain's survey of consumer prices in the 8th month of 1843,
  with its order to lower them. Among the goods handled by Genjiro of Otsukawa village are kyusu and sake bottles
  made by Sakuemon of Tokoname. Against the retail prices of the same time (rice 80 mon a sho, sake 115 mon a sho,
  a bowl of udon 14 mon), sake bottles and kyusu do not seem to have been expensive goods."
- Reading:
  - Selling price 26 mon against the 19.2 mon paid to the maker: 1.354 times. The 35.4% is a markup on cost.
  - 19.2 = 96/5, which suggests the 96-mon string counted as 100. That is my reading; the paper does not say so.
  - The Handa museum's archived Otsukawa list is a different document: 「諸品直段書上帳 天保十三年寅四月」, food
    only, with no kyusu in the text read.
  - The record's 0273 dates "the Otsukawa price return" to 1842; Takabe's 史料17 is 1843.
  - My reading of the grade: a Tokoname pot sold near its kiln. Tokoname is one of the GM's named grade-2
    districts, so it fits grade 1 by place of sale and grade 2 by district.
- Beside the wage: no Otsukawa wage was found.
  - Against the nearest, the Kazusa village of Nagata's 132 mon farm day of 1842 (0262/0273), 26 mon is about 0.2
    of a day.
  - Against a Mitsui day of 1842, it is about 0.27.

### J3. Edo setomono tonya's purchase prices for Tokoname kyusu, 1850s-1867 (wholesale)
Takabe, vol. 16 (above), p. 161, and Takabe, 「近世･近代初頭における常滑焼の窯と生産者」, 知多半島の歴史と現在 18,
pp. 33-34:
https://nfu.repo.nii.ac.jp/record/2556/files/2%20%E9%AB%98%E9%83%A8%E6%B7%91%E5%AD%90%E3%80%80%E7%9F%A5%E5%A4%9A%E5%8D%8A%E5%B3%B6%E3%81%AE%E6%AD%B4%E5%8F%B2%E3%81%A8%E7%8F%BE%E5%9C%A818.pdf
Both read by `pdftotext` on a direct download. The vol. 18 columns were checked on the page images.
- Vol. 16, 【史料8】, 1867:
  - The bill: 「一弐百五十一匁五分　五〇　い印　火色きひ正　三四合　五百○三ツ」
  - The author: 「【史料８】は1867年（慶応3年）江戸の高嶋屋藤右衛門が瀧田儀三郎から急須や水鉢を仕入れた時の代金の勘定書である
    …「い印」の3～4合入「火色きひ正」503個、単価は「五〇」つまり0.5匁なので、急須503個分の代金は251.5匁」;
    「高嶋屋は6種類の急須を合わせて3500個近く仕入れている。急須の単価は0.3匁から0.65匁」
    (translation) "Document 8 is the 1867 account of Takashimaya Toemon of Edo, for kyusu and water basins he
    bought from Takita Gisaburo. The first item: 503 fire-colored kyusu of the 'i' mark, holding 3-4 go, at the
    unit price '50', that is 0.5 monme, 251.5 monme in all." And: "Takashimaya bought nearly 3,500 kyusu of six
    kinds, at unit prices from 0.3 to 0.65 monme."
- Vol. 18, 【史料12②】: the detail of an Edo tonya's settlement, from Mikiya Buhei to the maker Matsumoto
  Matashiro and the shipper Takita Yataro, dated 3月16日. I found no year for it; the paper's neighbouring bills
  run 1855-1875. Verbatim lines:
  - 「一廿一匁六分　三合急須五拾四入五　八〇」
  - 「一拾弐匁九分六り三合急須五拾四入三　八〇」
  - 「一八匁六分四り　三合急須五拾四入弐　八〇」
  - 「一弐拾匁　火色四合急須四拾入弐　二五」
  - 「一拾九匁弐分　同弐合九拾六入一　二〇」
  - 「一九匁　同三合□□形五拾入一　一八」
  - The author: 「「四拾入」などと記されるのが１俵内の個数、一つ書の左にある「一三」などは１個当たりの価格である」
    (translation) "Figures such as 'forty to the bale' are the count in one bale; figures such as '13' to the left
    of each item are the price per piece."
  - (translation) The lines are 3-go kyusu at 54 to the bale, at 0.08 monme apiece: 5 bales for 21.6 monme, 3 for
    12.96 and 2 for 8.64. Fire-colored 4-go kyusu, 80 at 0.25 monme, 20 monme. 2-go, 96 at 0.20, 19.2 monme. A
    3-go of another form, 50 at 0.18, 9 monme. The arithmetic checks.
- Vol. 18, 【史料13】, Mikiya to Takita Yataro, 9月5日 (year not found): 「一九拾七匁弐分　弐七火色キヒ正三百六十」.
  (translation) 360 fire-colored kyusu at 0.27 monme, 97.2 monme.
- Vol. 16, p. 171, Nagoya: 「名古屋広小路の広瀬屋武助も、「火色丸形」の急須を504個仕入れている。この時の急須は「至而不出来」
  として値引きされ、総額282匁余で買い取りとなった。単純に割ると1個当たり0.56匁程度」.
  (translation) "Hiroseya Busuke of Hirokoji, Nagoya, also bought 504 'fire-colored round' kyusu. They were
  discounted as 'very poorly made', and he paid a little over 282 monme in all, about 0.56 monme each."
  I found no year for this purchase.
- Reading:
  - What an Edo setomono tonya paid for Tokoname kyusu: 0.08 monme for a plain 3-go pot, up to 0.65 monme for
    better fire-colored ones. That is roughly an eightfold spread.
  - Against the Mitsui day of 1860-67 (1.18 monme), that is about 0.07-0.55 of a day. That sets a wage beside
    undated bills, so treat it as approximate.
  - No Edo retail kyusu price of the same years was found, so no Edo wholesale-to-retail ratio is given. J1's
    dobin is a larger pot, 25 years earlier.

### J4. Kashimo village (Mino, an Owari forest warden's household), 1768-1774: small domestic ware
Tokugawa Rinseishi Kenkyujo, 林政史ブックレット9 『人・物・お金にみる山村の暮らし』 (2024), pp. 19-20, and p. 11.
Archive key rinseishi-booklet-9-kashimo; URL https://rinseishi.tokugawa.or.jp/pdf_file/booklet_09.pdf
- 「85 饂飩皿・琖・小皿 各20人前 2分 67文 明和5年 5/15」
  「86 天目茶碗 5つ 28文 明和5年 12/12」
  「91 徳利 1つ 12文 明和9年 7/11」
  (translation) Udon plates, small cups and small dishes, 20 settings of each, 2 bu and 67 mon (1768). Five
  tenmoku tea bowls, 28 mon (1768). One sake bottle, 12 mon (1772).
- The wage, p. 11, with the ruby readings removed: 「日数廿七日相働候賃銭一日六拾文充之積壱分ト四百文」.
  (translation) "For 27 days worked, wages reckoned at 60 mon a day: 1 bu and 400 mon." This was paid in 1774 to
  a man doing autumn farm work.
- Reading: no teapot price. A tenmoku bowl was 5.6 mon, about 0.09 of a day at the village's 60 mon.

### C1. Beijing, 1736: official assessed prices
- The original text: 欽定大清會典則例 (四庫全書本) 卷130, archive key daqing-huidian-zeli-130,
  https://zh.wikisource.org/wiki/欽定大清㑹典則例_(四庫全書本)/卷130:
  「砂鍋每套計五箇銀一錢大砂鍋徑八寸銀二分五釐砂銚徑四寸每箇銀一分三釐」
  (translation) "Clay cooking pots, a set of five, 0.1 tael of silver; a large clay pot 8 cun across, 0.025 tael;
  a clay boiling pot (砂銚) 4 cun across, 0.013 tael each."
- Gao Shouxian, 《九卿议定物料价值》的分类整理, 故宫学刊 2022, 表7. Archive key gao-shouxian-jiuqing-wuliao;
  https://www.dpm.org.cn/Uploads/File/2023/02/10/u63e60647c73ae.pdf. He dates the list to its compilation in 1736:
  「砂铫子（径4寸）每个0.013」 「细瓷茶碗每个0.027」 「饭碗（系常用）每个0.018」 「粗大瓷碗每个0.02」
  「黑瓷碗每个0.0063」 「瓷盖碗（径6寸）每个0.15」 「茶盅每个0.01」
  (translation) In taels each: a clay boiling pot of 4 cun 0.013; a fine porcelain tea bowl 0.027; an everyday rice
  bowl 0.018; a large coarse porcelain bowl 0.02; a black porcelain bowl 0.0063; a porcelain lidded bowl of 6 cun
  0.15; a tea cup 0.01.
- The wage, same list: 「壮夫 每日…不论长、短给钱75文」, at 「银1两兑钱800文」.
  (translation) "laborers: whether the day is long or short, 75 cash"; "1 tael of silver for 800 cash."
  That makes 0.094 tael.
- Reading:
  - These are official assessed prices for Beijing, not shop prices.
  - A 砂銚 is a clay pot for boiling water or tea, a neighbour of the dobin, not a Yixing teapot. At about 10 cash
    it was 0.14 of a laborer's day.

### C2. Yixing, about 1640: Zhou Gaoqi, 陽羨茗壺系 (EXTRACT ONLY)
https://zh.wikisource.org/wiki/陽羨茗壺系. The page returned 429 to `make source-pages`; these lines came through a
WebFetch extract and need checking against a printed edition.
- 「至名手所作，一壺重不數兩，價重每一二十金，能使土與黃金爭價。」
  (translation) "As for those made by famous hands, a pot weighs only a few liang, yet each fetches ten or twenty
  jin, so that clay can vie with gold in price."
- 「供春、大彬諸名壺，價高不易辦。」
  (translation) "The famous pots of Gongchun and Dabin are dear and not easily had."

### C3. Late Ming, written by Zhang Dai after 1644: 陶庵夢憶 卷二 「砂罐錫注」 (EXTRACT ONLY)
https://zh.wikisource.org/wiki/%E9%99%B6%E5%BA%B5%E5%A4%A2%E6%86%B6/%E5%8D%B702 (WebFetch extract)
- 「宜興罐，以龔春為上，時大彬次之，陳用卿又次之。…器方脫手，而一罐一注價五六金，則是砂與錫與價其輕重正相等焉，豈非怪事！」
  (translation) "Of Yixing pots, Gong Chun's are first, Shi Dabin's next, Chen Yongqing's after. ... A piece just
  off the maker's hands, a pot or a pewter ewer, fetches five or six jin, so that the price of sand or pewter
  equals its own weight. Is that not strange!"
- The phrase 「砂與錫與價」 is unverified (an extract); check it.
- Reading for C2-C3:
  - 金 read as taels of silver is my reading.
  - These are new pots from the named masters.
  - The record's nearest Jiangnan wage (0250) is a Yangzi delta construction laborer at 0.0456 tael (1700
    baseline), with farm laborers at about 0.04-0.045 tael. A historian quoted there suggests wages of the 1600s
    were not far from later ones.
  - On that wage, 5-6 taels is about 110-150 laborer-days and 10-20 taels about 220-440, my arithmetic, across
    60 years or more.
  - Gao's Wanli Ministry of Works range (0.03-0.07 tael, Beijing) spans craftsmen and laborers, long and short
    days, so it is not used.

### Listed, not counted toward the verdict (outside the window, or hearsay)
- F. H. King, Farmers of Forty Centuries (1911; travel of 1909), archive 84/842e8bba9073 (gutenberg pg5350):
  "At important stations hot tea is brought to the car windows in small glazed, earthenware teapots provided with
  cover and bail, and accompanied with a teacup of the same ware. The set and contents could be purchased for five
  sen, two and a half cents, our currency."
  Meiji Japan, 1909: a station dobin, cup and tea for 5 sen. These are Meiji yen-sen, not the ledger's sen.
- 風神窯 blog, 2010 (a modern potter's unsourced hearsay), https://fuujingama.work/2368/:
  「湯呑だったら、江戸時代、一日１０００個も引く職人もいたと聞く。２００個程度でひいひいいっているんじゃ勝負にもならないか。」
  (translation) "For yunomi, I've heard that in the Edo period some craftsmen threw as many as 1,000 a day. Someone
  like me, puffing at around 200, wouldn't stand a chance."

## Reading

**ATTESTED ONLY FOR** the following.
- **Edo town-shop prices, May 1842, for 1-sho dobin from named districts (J1):**
  - 152 mon (Seto), 116 (Soma) and 186 (Kyoto ware, the dearest listed).
  - About 1.2-2 Edo laborer-days by the Mitsui wage, or 0.4-0.6 of a tobi's 300 mon.
  - Neighbours: a Seto tea bowl at 8 mon; a good Hizen chazuke bowl at 2.25 monme.
- **A Tokoname kyusu at a village dealer near the kiln, Otsukawa, 1843 (J2):**
  - Sold for 26 mon, about 0.2-0.27 of a day; bought from the maker at 19.2 mon.
  - The dealer's price was 1.35 times his cost (35.4% markup), and the same held for sake bottles.
  - This is the only buy-sell ratio found, and it is one village dealer's.
- **What Edo setomono tonya paid for Tokoname kyusu, 1850s-1867 (J3):**
  - 0.08 monme for a plain 3-go pot, up to 0.65 for better fire-colored ones.
  - Roughly 0.07-0.55 of an Edo laborer's day of the 1860s.
  - No Edo retail price of the same years sits beside them.
- **Small-ware neighbours, each beside its own wage:**
  - Kashimo (Mino), 1768: tenmoku bowls at 5.6 mon against a 60 mon day (J4).
  - Beijing, 1736: a clay boiling pot at 0.013 tael and a fine tea bowl at 0.027, against a laborer's 0.094 (C1).
- **Named-master Yixing, late Ming (C2, C3, from extracts):** 5-6 and 10-20 jin (taels, by my reading) apiece.

**SILENT** on the following.
- A Japanese kyusu or dobin from a noted workshop of the kind a samurai house receives guests with (Banko,
  Mokubei, Dohachi and the like).
- Ordinary and middle-grade Yixing pots in Qing.
- Pieces thrown per potter-day: only modern hearsay, listed above. The Seto paper's "永代轆轤一挺制" (one wheel per
  house) gives no output figure.
- A kiln-gate price set against an Edo retail price for the same pot and years.

What was searched:
- Archive: `make research-search` under KEY 480-teapots, six batches over three wordings. The last batch added
  nothing that bears.
  - Terms: 土瓶, 急須, 茶碗|値段, 瀬戸物, 萬古, 常滑, 宜興, 茶壺|價, 轆轤, ろくろ, 窯元, 窯屋, 時大彬, 供春, 陽羨, 紫砂,
    砂壺, 茶瓶, きびしょ, 急焼, 信楽, 茗壺, 砂銚, Yixing, teapot, potter|day, wheel|throw, Banko, Tokoname,
    Shigaraki.
  - `archive-find` on Rein, thrower, potter's wheel, Banko, Tokoname, Seto.
- Web queries: 守貞謾稿 土瓶 急須; 江戸 土瓶 値段 卸値 窯元; 轆轤 一日 挽く 個数; 急須 購入 日記 匁; 瀬戸 御蔵会所
  仕切値段; Edo potter pieces per day; 酒井伴四郎 土瓶; 山形万里子 陶器専売; 陽羨名陶錄 價; 陶庵夢憶 砂罐錫注.
- Pages read that did not bear:
  - Handa museum Otsukawa list: food only.
  - global-center.jp kyusu-in-gesaku poster: no prices.
  - crd.ndl reference 1000159368: bibliography only.
  - Seto city sometsuke paper (仲野泰裕): the 蔵元 monopoly from 1802, a 10% levy on sales, the 永代轆轤一挺制,
    no prices.
  - bakumatsu.org on Sakai Banshiro: he bought a dobin in Edo in 1860, no price given.
- Unreadable:
  - ctext (bot check).
  - teaforum (503).
  - zh.wikisource via `make source-pages` (429), hence the extracts in C2 and C3.

## Leads not followed
- Yamagata Mariko, 『藩陶器専売制と中央市場』 (2008), and 『瀬戸市史 陶磁史篇』 3, 5 and 6 (the 蔵元 system,
  pp. 101-133 and 263-386): the likeliest place for Seto kiln-gate prices against Edo tonya prices. Not online.
- 『酒井伴四郎日記』 (Edo-Tokyo Museum transcription), 1860: his dobin purchase in Edo, likely with its price.
- The whole Owari 1843 price survey (Takabe's note 40), for other wares and perhaps a Chita wage.
- The years of Takabe vol. 18 【史料12②】 and 【史料13】, from the paper's notes 22-23.
- 陽羨茗壺系 and 陽羨名陶錄 from a printed edition, to confirm the extracts and look for ordinary-grade prices.
- Morisada manko on setomono shops: not found online.
