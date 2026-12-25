# 517-d Q3 and Q4: owed searches, what was read, leads, ranking, traps

## Owed searches (archive meaning search was on hold)

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517d-3 Q="What did a meal per person cost at a fine restaurant such as Yaozen, and what made it expensive?" Q_JA="八百善のような高級料理茶屋の一人前の値段はいくらで、なぜ高かったのか" Q_ZH="酒樓飯莊上等筵席燕窩魚翅席每席價銀多少，為何昂貴" TERMS="八百善|平清|川長;料理茶屋|会席|會席;燕菜席|燕窩席|魚翅席|滿漢;飯莊|酒樓;Yaozen|restaurant"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517d-4 Q="What did a banquet with hired geisha or musicians cost per guest, and how were the entertainers paid?" Q_JA="芸者を呼んだ宴席の費用と、線香代・玉代・祝儀・見番の取り分" Q_ZH="宴客叫局侑酒堂會之費，伶人歌妓賞錢多少" TERMS="芸者|藝者|藝子;線香|花代|玉代|祝儀;見番|検番;叫局|出局|侑酒;堂會|堂会;geisha|taikomochi"
```

## Searches run

- NDL full-text book search: 八百善, 料理茶屋, 会席, 町芸者, 見番, 線香代, 花代, 太鼓持, 一席金一分, 柳橋新誌, 江戸繁昌記. Web: Yaozen's prices, 料理切手, 1841-42 restraint, geisha fees, 柳橋新誌, late Qing feasts and calls.
- zh.wikisource whole text: 清稗類鈔 077-107, 滬游雜記 1-2, 京塵雜錄 1-4, 揚州畫舫錄 2, 5, 9, 11, 舊京瑣記, 閱世編, 歧路燈, 儒林外史.
- English travelers searched by word: Satow, Mitford, Jephson, Fortune, Lindau, Beauvoir, Black. Geisha dinners are told, no price given.
- The files of 517-c were read once; two leads from there (Yanxiadong, the 80-tael meatless feast) are used in 3b.

Most NDL and wikisource texts were fetched directly, not by `make source-pages`, so the ledger lacks them; only the outcomes named below are recorded.

## Read, did not bear

- 江戸買物独案内, food volume, https://dl.ndl.go.jp/pid/8369322 : Yaozen listed, no price.
- Osaka Museum of History bulletin 22 (2024), https://www.jstage.jst.go.jp/article/omhbull/22/0/22_55/_pdf (standing as `sugimoto-2024-osaka-chaya`): warehouse officials' parties of 1851 with 4 or 6 geisha sent in from other houses; no cost.
- 金瓶梅 at zh.wikisource: a versions page only.

## Unreadable

- Hakodate museum bulletin 29-2 (PDF, hakohaku.com): connection timed out. May hold a port town's geisha rates.
- Morisada's 1908 print (NDL 991466, 991467): refused; the manuscripts were used.
- The report on 越縵堂日記 (diary of Li Ciming, 1880, Beijing): PDF did not come. EXTRACT only.

## Best leads

1. 越縵堂日記 itself: a paying host's diary, feasts with actors, tips and carriages item by item. The likeliest source for a party's whole bill in China.
2. 妻志留志 (Osaka, 1843) and 澪標 (1783): the printed price books; read here only through Morisada.
3. Mitamura Engyo, 江戸時代のさまざま (1929), https://dl.ndl.go.jp/pid/1187205/1/50 , IMAGE read, not used as evidence: geisha's stick at 2 shu in a book of 1766 (当世坐持話), against 2 bu for some two sticks elsewhere; Tempo sticks at 1 bu, five from 6 a.m. to midnight. Open the named books.
4. 柳橋新誌 二編 (events of c. 1871), https://dl.ndl.go.jp/pid/992928/1/152 , OCR: fee unchanged, tips doubled to 2 bu or 1 yen. After the window.
5. A retainer's or merchant's diary with a bill at Yaozen, Hirasei or Kawacho: none found.
6. 市中取締類集, volumes on geisha and restaurants, 1842-45: limits on price may stand there.
7. Harris's Kichi, 120 ryo a year (古事類苑 人部, pid 897840, OCR): a contract, not a party's fee.

## Ranked sources, Q3

1. 守貞謾稿 5, https://dl.ndl.go.jp/pid/2592394/1/40 and /41 (`morisada-manko-5-ndl`): price a head by class of house and city; what made it dear.
2. 柳橋新誌 初編 in 柳北全集, https://dl.ndl.go.jp/pid/992928/1/144 , new: 1-4 shu a head, 1859.
3. 清稗類鈔 105, https://zh.wikisource.org/wiki/清稗類鈔/105 , new scroll (`qingbai-leichao-*` are others): tables at Beijing and Lanzhou.
4. 寛天見聞記, https://dl.ndl.go.jp/pid/991270/1/66 , new: the tea-over-rice tale's source.
5. 五月雨草紙, https://dl.ndl.go.jp/pid/1088306/1/59 , new: coupon and pickle tales.
6. 市中取締書留, https://dl.ndl.go.jp/pid/2572237/1/61 , new: Yaozen in the 1841-42 survey.
7. Kobayashi 2019 (URL in file 3), new: numbers of houses, the 29.
8. 舊京瑣記, https://zh.wikisource.org/wiki/舊京瑣記 , new: 4-5 taels a table.
9. J. Food Culture Japan 13 (URL in file 3), new: Kyoto 1737.

## Ranked sources, Q4

1. 柳橋新誌 初編, frames 144-148, new: fee, tip, every share.
2. 守貞謾稿 22, https://dl.ndl.go.jp/pid/2592408/1/29 , /30, /40, /45 (`morisada-litters-ndl` cites frame 13): sittings, registry's share, its accounts of 1858.
3. 守貞謾稿 21, https://dl.ndl.go.jp/pid/2592407/1/9 , /19, /34, /35, /47, new: Kyoto and Osaka by the stick; food trays.
4. De Becker 1899, https://archive.org/details/b24858882 , new: the 1779 rule. Check the page image before citing.
5. 航薇日記, https://dl.ndl.go.jp/pid/992928/1/91 , new: Kotohira 1869.
6. House circulars, https://dl.ndl.go.jp/pid/2586692/1/35 , new: food tied to the fee.
7. 清稗類鈔 090, 091, new scrolls: actors and calls by town.
8. 滬游雜記 2, new: Shanghai c. 1876.
9. 京塵雜錄 4, new: a feast with plays, 1842.

## Traps

- **1 bu buys a pair at the Yoshiwara, one woman at Yanagibashi.** Morisada's town geisha at 1 bu a sitting does not say pair or single in the passage; Yanagibashi says single.
- 銖 in Ryuhoku is the shu (1/16 ryo), 方金 the 1-bu piece; not Chinese weights.
- The 1 ryo 2 bu tale is one party's bill and a story; popular pages quote it as Yaozen's price.
- 十三五匁 in Morisada is 13 to 15, not 35.
- A stick has no fixed length: about 24 minutes at Gion, 60 at Shimanouchi, 86 at the Yoshiwara by the rule (sums).
- Gion's price is one for courtesan and geiko alike; 太夫 and 天神 prices in the same pages are courtesans'.
- 清稗類鈔 091 has 「每席銀幣一圓，下腳五圓」 for a feast in a Shanghai house: a feast cheaper than its tips. Probably a digit lost in the digital text (12?); check a print. Not used.
- Beijing "ten thousand cash" is money of account; 金 may be taels or, by 1910, dollars.
- 滿漢全席 menus and prices on popular pages are modern.
- The Fuzhou 3-5 yuan is what a guest lays down, not a cost a head.
