# 517-a: searches, unreadable pages, leads, ranked sources, traps

## Owed searches (archive meaning search was OFF)
1. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517a-1 Q="price of a new tatami mat by grade, of a facing, of re-covering, and how often mats were re-covered" Q_JA="畳の新調・畳表・表替の値段と、何年ごとに表替をしたか" Q_ZH="草席 蘆席 蒲席 價銀 更換" TERMS="畳表|匁;表替|畳;琉球表|備後表;畳|代銀;tatami|monme;席|價"`
2. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517a-2 Q="price of a cotton futon, a yogi, a quilt, and of re-papering a shoji screen" Q_JA="木綿の夜着・蒲団の値段、障子の張替の代" Q_ZH="棉被 被褥 鋪蓋 價銀 窗紙" TERMS="夜着|蒲団;布団|匁;障子|張替;棉被|錢;鋪蓋|兩;quilt|tael;futon|price"`

## Searches run
- National Diet Library full-text search, by book and by page: 畳表, 琉球表, 備後表, 近江表, 表替, 裏返し, 畳縁, 高宮縁, 薄縁, 古畳, 新規畳; 夜着, 蒲団, 布団, 夜具, 綿入蒲団, 繰綿, 打綿, 紙衾, 藁布団, 損料; 障子張替, 美濃紙, 腰障子; 計贓時估, 布褥, 綿花被, 棉被一牀, 普濟堂, 鋪蓋, 蘆席.
- zh.wikisource search: 棉被, 綿被, 被褥, 鋪蓋 with 銀, 錢, 値.
- Plain web, 6 searches (Japanese and Chinese: futon prices, mat intervals, Qing quilts, the Ming table, He Qiaoxin, Qing confiscation prices): nothing on the goods.
- Grep of the archive for the same words: my script returned nothing even for words it should hold, so count the archive as NOT searched.

## How pages were read
Library pages were read by script from its image and text service, NOT by `make source-pages`: no ledger entry exists for them. Fetch each page before citing it.

## Read, did not bear
- 804202 (a Japanese history of trade): only copies the Ming table. 1179516 (Yamagata): tolls on mat facings. 1048683 (Yoshida Shoin 1851): bedding in one lump with pictures. 1050487 (theft of a futon, 1732): no price. 2548182 (Edo 1859): futon, thread and trousers in one sum.

## Could not be read
- zh.wikisource, juan 27 of the penal section of Gujin tushu jicheng, and He Qiaoxin juan 33: HTTP 429, three tries on the first. The Ming table was read instead on the library's 1511 copy; He Qiaoxin stays an EXTRACT.

## Leads not followed, best first
1. 戶部則例 juan 90 itself, for the poorhouse quilt values and their year.
2. He Qiaoxin's memorial in another copy (名臣經濟録 juan 45).
3. Neighborhood watch-hut yearly accounts, Edo (pid 2571674, 2587561): mats as a yearly item, a second witness for the interval.
4. Yun Yan, Wuzhi jihe (物值几何), prices in Qing confiscation papers: may price bedding. A book.
5. Kojiruien 897881 koma 33: Bonshun's diary itself, to see whether other re-coverings fall between 1605 and 1612.
6. The heading of the 1858 purchase list (3432458, before koma 85): who bought, and where.
7. Akita wholesale list (763199 koma 198): its year; it prices futon wadding by the sheet.

## Ranked sources
Q1 tatami
1. https://dl.ndl.go.jp/pid/2588495/1/24 - `sakai-nesage-1842-ndl` - whole mats in three grades, three facings.
2. https://dl.ndl.go.jp/pid/2548330/1/11 with 2548332/1/21, 2548334/1/32, 2548336/1/50, 2548338/1/54 - new - one job's mats, 1759 to 1840.
3. https://dl.ndl.go.jp/pid/897881/1/33 and /54 - new page - Toyokuni shrine: dated re-coverings and prices, 1602 to 1614.
4. https://dl.ndl.go.jp/pid/2548857/1/248 to 251 - new - Edo 1845, facings and edging by grade.
5. https://dl.ndl.go.jp/pid/2588427/1/68 - new - guard post, a yearly re-covering at 3.3.
6. https://dl.ndl.go.jp/pid/2560879/1/64 and /65 - new - Suo villages, one facing a house a year.
7. https://dl.ndl.go.jp/pid/2548856/1/166 and /173 - `shoshiki-shirabe-16-ndl-2548856` - Edo 1842.
8. https://dl.ndl.go.jp/pid/2588438/1/25 - new - whole mat 7.5; year open.
9. https://dl.ndl.go.jp/pid/2588264/1/23 - new - jail contract 1867.
10. https://dl.ndl.go.jp/pid/2547710/1/25 - new - hall mats, Bingo with Korean edging, 20 (OCR, read it first).

Q2 bedding and shoji
1. https://dl.ndl.go.jp/pid/1463881/1/114 and /110 - new - Qing cotton quilt 1 tael and 0.741, mat 0.05.
2. https://dl.ndl.go.jp/pid/2545554/1/40, /41, /35 - same text as `ming-huidian-136` - Ming values.
3. https://dl.ndl.go.jp/pid/2572412/1/159 - new - futon 35 monme, about 1861.
4. https://dl.ndl.go.jp/pid/2588495/1/25 and /27 - `sakai-nesage-1842-ndl` - shoji by grade; wadding by weight.
5. https://dl.ndl.go.jp/pid/2587573/1/17 - new - hire of a yogi and futon, Edo 1842.
6. https://dl.ndl.go.jp/pid/9640906/1/326 - new - ready-made shoji, Edo 1856.
7. https://dl.ndl.go.jp/pid/3432458/1/104 - new - used futon, 1858.
8. https://dl.ndl.go.jp/pid/988906/1/555 - new - army futon, 1865.
9. https://dl.ndl.go.jp/pid/2571811/1/130 - new - battalion futon, 1867-68.
10. https://dl.ndl.go.jp/pid/1917615/1/209 - new - Dazaifu 1865: futon cotton, shoji paper, paper-hanger's day.

## Traps: my readings most likely wrong
- 襖 in Sakai's re-papering line: the machine read another character; if it is a kind of shoji, the 0.8 to 1.2 changes subject.
- 新規畳床共 in the jail account of 1867: the 2.8 may be a base alone.
- "Per mat" and "per screen" in the Sakai list are understood, not written.
- 1759: the last figure of 22.3 is faint. 1830: six mats written where the other years have six and a half.
- 四 in "6.4" (Edo 1842, red ink).
- About 1861 and 2588438's date (about 1842) are inferred: the first from the cyclical year, the second from its neighbors.
- Suo silver is domain note money, below coin: never set it beside Sakai or Edo.
- 2547719 is 0444's own source: its shoji figure is not a second witness.
- The futon build-up at Sakai (36 to 43) is my sum on an assumed 2 tan of cloth.
