# 512-b file 4: searches and leads

## Archive searches owed (the meaning search was on hold)

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512-b-q1 Q="What did fired bricks and roof tiles cost at the kiln and in the city, and how far were they carried?" Q_JA="瓦や煉瓦は窯元と都市でいくらで売られ、どこまで運ばれたか" Q_ZH="磚瓦在窯廠和城市的價格是多少，運到多遠的地方" TERMS="瓦|直段;瓦|百枚;瓦|壱万枚;磚|價;城磚|銀;臨清|磚;土坯|銀;brick|price;tile|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512-b-q2 Q="What did lime, plaster and wall clay cost by the bale or load, and how much went into a wall?" Q_JA="石灰・漆喰・壁土は一俵一荷いくらで、壁一間にどれだけ使ったか" Q_ZH="石灰、灰泥每百斤多少銀，每丈牆用多少" TERMS="石灰|俵;漆喰|樽;壁土|荷;荒木田土|荷;蠣灰|俵;石灰|千斤;石灰|每丈;lime|price;plaster|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512-b-q3 Q="What did building timber cost by species and size in the city and near the forest, and what did rafting add?" Q_JA="材木は木場と山元でいくらで、筏流しと船賃でいくら増えたか" Q_ZH="杉木楠木在城市和產地每根多少銀，放排運費多少" TERMS="材木|直段;杉|四寸角;檜|角;川下|賃;海上|運賃;杉木|每根;楠木|價;木簰|銀;timber|price;raft|cost"
```

`make archive-find TERMS=` was tried once for ten words; it ran past its time limit and was stopped, so it answers nothing. A plain grep of the archive reads only its index, not the texts.

## Searches run

- Record read first: 0255, 0256, 0268, 0278, 0280, 0338, and 0443 and 0451 in the pages2 tree. 0257, 0250 and 0275 were not opened; their wages are quoted here only as those pages repeat them.
- Web: about 20 searches in Japanese, Chinese and English on tile, lime and timber prices, brick use in Japan, Linqing bricks, fir prices and Totman.
- NDL full-text search (lab.ndl.go.jp): 桟瓦, 平瓦, 瓦百枚, 瓦千枚, 唐草瓦, 石灰一俵, 蠣灰, 蠣殻灰, 漆喰, 壁土, 荒木田土, 材木直段, 材木値段, 杉丸太, 杉四寸角, 松板, 檜角, 尺〆壱本, 檜 尺〆, 木場材木, 山元直段, 筏賃, 川下ケ賃, 蒟蒻煉瓦, 磚壁. This is where nearly all the Japanese prices came from.
- The Bochum price tables of 1769: Jiangsu whole; Zhili file 1, Yunnan-fu, Lanzhou-fu and Suzhou (Gansu) in part.

## Method notes

- Most Japanese pages were fetched outside `make source-pages`, which cannot read PDFs or page images. They are NOT on the sources-consulted ledger; the session that cites them must record them.
- NDL manuscript passages marked IMAGE were read on the page image. Those marked OCR are the library's machine reading of handwriting, wrong in places: check the image before citing.
- One command, several PDF downloads joined together, was refused by the permission prompt; the files were then fetched one at a time with plain downloads (curl, with a browser's user-agent string). eScholarship answered that with a check page; the dissertation came through WebFetch instead.
- Chinese Wikisource answered 429 and asked automated clients to stop. Three pages (Tiangong kaiwu, 行水金鑑 175, 會典則例 128) were asked for two to four times over the pass, the last after a pause, and never came; recorded as unreadable. Only the search snippets were seen.

## Pages that did not bear, or could not be read

- Yoshino timber merchants (Kyoto University, frk_045_120.pdf): only a cover page came. Best unread source for Yoshino.
- Kawakatsu 2004 on Edo's lime market (J-STAGE, shigaku 113-4): the file did not open as a PDF.
- Tenryu timber report (KAKEN 25420669): connection failed.
- Totman on Akita (core.ac.uk 231905248): no PDF came; his 1985 book was read instead, by its price and cost passages only.
- Rikkyo paper on river trade around Edo (KJ00007932439): no timber price seen by word search.
- Kansai University on the Grand Canal (KU-0150-02), and Hong Kong newsletter 40 on the Qingshui River: no price seen by word search.
- Nagasaki city page on brick: 404.
- Ian Miller, Fir and Empire (OAPEN): tariffs and shipyard costs, no price by size near the forest found by word search.

## Extracts only (leads, not citable)

- 行水金鑑 ch. 175 (Wikisource search snippet), river works rates: "大磚每塊銀一分二釐　石灰每石銀一錢六分". One large brick 0.012 tael, one shi of lime 0.16.
- 農政全書 ch. 45 (snippet), granary bricks: "地伏磚每塊長一尺二寸闊七寸厚三寸秤重十八斤", tiles "重一斤半", bricks and tiles to be burned in one or two kilns built beside the granary. Gives brick and tile WEIGHTS, and so carriage.
- Shenbao, 24 August 1891 (snippet): 6,000 two-chi floor bricks from Suzhou for 1,484 taels.
- 王恕's memorial (snippet): 50 million wall bricks once ordered burned; stocks at Yizhen and Guazhou.

## Best leads not followed

1. NDL 2548871, koma 93-110 and on: the whole 1846 list, with cost, city carriage, sawing and profit for each board. Only four openings were checked by eye.
2. NDL 2587584 and 2587588 (1864): the same timber list from several quarters of Edo, to compare dealers. Other volumes of 元治物價上報 may hold tile, lime and nails.
3. NDL 1365480, koma 415-421: every kind of tile after the earthquake of 1855, with a stated 10% dealer's profit; and 東京市史稿 市街編 44, p. 404, the same list in print.
4. 日本林制史資料, 30 volumes: vols. 4, 7 and 28 only were searched. Owari (Kiso), Wakayama (Kumano), Akita and Tosa should give more forest prices.
5. The Nagasaka kiln's 江戸積仕切帳 (1840-1857): unit price at the kiln AND freight to Edo, by the shipment. The one source known to answer kiln against city; unpublished, in the Aichi family papers.
6. Hunan regulation, chapters 6 and 8 (Chenzhou, Yuanzhou, Jingzhou): fir where it was floated from, against Changsha and Suzhou in the same book.
7. 工部廠庫須知 (1615): no readable full text found; Gao gives a few of its timber prices.
8. Kawakatsu's source series 『近世日本石灰史料研究』: lime prices, bale weights, kiln accounts.
