# 515-a - searches and leads (nails, locks)

## Owed searches (archive search on hold; none was run)
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515a-1 Q="what iron nails cost by size, hundred or weight, and how much they were used against pegs and joinery" Q_JA="和釘の値段 五寸釘 三寸釘 百本 千本 釘代 普請入用 使用量" Q_ZH="鐵釘 每斤 價銀 用釘 工程 物料價值" TERMS="nail|price;釘|代;釘|本;鐵釘|斤;nails|pegs"`
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515a-2 Q="what a padlock, chest lock, storehouse lock, hinge, latch or key cost" Q_JA="錠前 海老錠 土蔵錠 箪笥錠 蝶番 肘坪 掛金 鍵 値段" Q_ZH="鐵鎖 銅鎖 每把 價 合扇 鑰匙" TERMS="padlock|price;錠|匁;海老錠;蝶番;鎖|每把;hinge|cost"`
No grep of `research/archive` was made: it holds pointers (.json), not page text. `research/sources` and `research/questions` were grepped.

## Searches run
- NDL full-text search (lab.ndl.go.jp), terms: 五寸釘百本, 鉄物直段, 釘代百文, 大釘代, 五寸釘一連, 釘百文, 釘二連, 海老錠, 海老錠代, 五寸錠, 四寸錠, 錠鎰, 錠前代, 錠前壱ツ, 錠代, 鍵代, 鎰代, 蝶番代, 肱坪, 肘坪, 肘壺, 掛錠, 箪笥錠, 土蔵錠, 錠前師, 錠前直し, 鏁子一具 and others. It takes a term as a PHRASE; words parted by a space return nothing.
- Twelve or so web searches in Japanese, Chinese, English; only the Nagaoka papers, the Ranzan and Sapporo town histories came of them.
- Wikisource search (Chinese): 鐵釘 每斤, 釘每斤, 鐵鎖 每把, 銅鎖, 鎖一把.

## Opened and did not bear
- `sakai-nesage-1842-ndl` (NDL 2588495): one hit for 釘, koma 75, machine text 「釘板」 beside boards, not looked at on the image. `shoshiki-shirabe-16`, `-32`, `edo-bukka-1864`, `shomonya-saiko-1851-tools`: machine text has no nail or lock price. `kusano-1996`: no hit. Not opened: `kusama-sanka-zui`, `shinbo-1975`, `bassino-2006`, `oamishirasato`.
- 平山 2024 on an 1881 house at Mikuni (wrought and wire nails): https://www.jstage.jst.go.jp/article/aija/89/823/89_1724/_pdf/-char/ja - after 1868.
- NDL 1230204 稲荷神社史料 7: 「一銀六匁命婦洞錠鍵代」, OCR - a lock-and-key sum at Fushimi Inari, year not fixed (the volume's 天明七 heading is near). Worth the image.

## Not read
工部廠庫須知 and 工程做法 (no open text found); the lock-type literature; any chest-maker's bill.

## Best leads not followed
1. NDL 2548388 (月並入用勘定帳 vol. 1) opens with a 卯年直段書, the prison's contract price list set beside the year before.
2. The same prison books price fish oil by the sho, candles, lamp wicks, hand lanterns new and repapered, and iron pots, IN 1867: vol. 5 koma 7-9 and 21-22 (「丸挑灯」 5匁2分5厘, repapering 2匁2分, 「薬鍋」 6匁5分, 「魚油」 by the sho). For diagram#53 and #52 Q4.
3. Tamagawa and Kanda water-works books (NDL 25873xx to 25875xx): dozens of volumes with locks and nails beside wages, 1830s-1869.
4. 新札幌市史's source accounts for the priced lock and nails of 1866-67.
5. The other Hunan counties and other provinces of 物料價值則例 for 鐵釘; the Bochum database.

## Ranked sources
Nails
1. 平山 2018, nagaoka-id record 228 - 130 prices, 1697-1862. No key found.
2. NDL 2548683, 1784 wholesalers' list - size and weight. No key.
3. `oishi-1966-tenpo13-bukka-kakiage` - 1842, by the ten; hinges too.
4. NDL 2548845, 諸色調類集 9上 - 1811, 1841, 1844. No key.
5. NDL 2548429, hospital repair 1831 - price, count, wage in one bill. No key.
6. 嵐山町誌 (ranhaku.com) - a farmhouse's nails, 1806. No key.
7. 平山 2020, record 252 - Osaka 1830-1867. No key.
8. NDL 2551001 - To-ji 1356. No key.
9. `gao-shouxian-jiuqing-wuliao`; 10. `hunan-wuliao-jiazhi-zeli`.
Locks
1. NDL 2548391, prison book 1867. 2. NDL 2587413, 1857. 3. NDL 2587430, 1863. 4. NDL 2587335, 1833. 5. NDL 2589108, 1833, hinges. 6. `oishi-1966...`. 7. NDL 897604, Kyoto 1736. 8. NDL 2551001, 1356. 9. `gao-shouxian...` with 會典則例 130. 10. NDL 1909013, year 760.

## Traps
- Hirayama's columns 4 and 6 are deflated by rice to 1697: use column 3. His no. 9 (1723) turns 1 bu of gold into 400 mon, which looks far too low (a ryo near 4,000 mon makes it about 1,000), so its 180 is not used here; his silver-copper turns use EDO's rate for every place. His no. 74 sits under 揖宿史談 (Kagoshima), not Futtsu.
- "Large five-sun" is no 15 cm spike: about 2.1 sun really. Do not draw or price it by its name.
- 1345: 5 mon, not 25: the machine text runs it into the next item. 1736: 三匁, not 三分. 1475: 六連 may be a size, not six bundles.
- 1356's 250 mon is lock AND fitting; ハヽキ is left untranslated on purpose. The 800 mon reads as 8 men for two days by the like lines beside it.
- 1833: 35.8匁 is hinges, lock and key TOGETHER. The word read 臂坪 is the hinge set; the machine text misreads it.
- The hospital's 24,100 nails are a tender for repairs, not a new house. The farmhouse's 2% leaves out gifts of rope and labor.
- 1867 silver is of a debased, dear year; the prison's prices may have been fixed earlier.
- 辰三月 read as 1844 and 文化未 as 1811 are this pass's readings of the cycle years.
- The handwriting was read by this pass against the machine text; have the quoted lines reread before citing.
