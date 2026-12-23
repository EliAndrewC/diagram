# 514-c file 5 - owed searches, searches run, leads, ranked sources, traps (diagram#51)

## Archive searches owed (none run: the hold)
1. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-1 Q="what a tailor or seamstress charged to sew a garment from the customer's cloth, and days in one" Q_JA="仕立賃 仕立代 縫賃 仕立屋 お針 袴 上下 綿入 単物" Q_ZH="裁縫 成衣匠 工錢 每件 每工 做衣服" TERMS="仕立賃|仕立代|仕立物;縫賃|縫手間;裁縫|成衣;tailor|seamstress"`
2. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-2 Q="price of mending clothes, patching, hem, collar, relining" Q_JA="繕い 継ぎ当て 綻び 裾直し 掛け接ぎ 仕立直し" Q_ZH="縫窮婆 縫補 補丁 織補" TERMS="繕|継当|綻;仕立直|縫直;縫窮|縫補;mending|patching"`
3. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-3 Q="washing, stretching and re-dyeing a kimono, price and how often" Q_JA="洗張 洗濯賃 染直し 色揚 染賃 悉皆屋 紺屋" Q_ZH="漿洗 洗衣 染坊 染錢 舊衣" TERMS="洗張|洗濯賃;染賃|染代|色揚;悉皆;漿洗|染坊"`
4. `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-4 Q="price of a used garment against new and share of clothing bought used" Q_JA="古着 古手 古着屋 富沢町 柳原 古手買得 質流" Q_ZH="估衣 故衣 舊衣 當鋪 滿貨" TERMS="古着|古手;富沢町|柳原;估衣|故衣;second-hand|used clothes"`

## Searches run
- NDL Lab full text (first 100-200 hits a word, filtered for sums): 仕立賃, 仕立代, 仕立物, 縫賃, 縫代, 仕立手間 and by garment; 洗張, 洗濯代, 洗濯賃, 湯熨, 染直, 染替, 染返し, 染賃, 染代, 紋付染, 小紋染, 悉皆屋, 洗張屋; 古着, 古手, 古手買, 古着買, 古手屋, 古着屋, 古着市, 富澤町, 古袷, 古綿入, 古布子, 木綿袷, 木綿單物; 綻縫, 衣類繕, 縫直し, つぎあて, 針妙, 縫物師, 洗濯休. Meiji and later hits swamp the everyday words.
- Whole books by keyword: 1842 price volumes 2588490-2588500; Suo survey 2560815-16, 2560850-60; Osaka city history 2, 4; Bakin's diary for 1831; Yoshida Shoin's accounts; palace diary 2592906, 2592915.
- Chinese Wikisource by phrase, about 30 searches; eight web searches; Silberstein's Oxford thesis and Moll-Murata's book by keyword.

## Pages read that did not bear
Kokubunken KS0180 (Sendai guilds); Doshisha 007000820008 (Daikokuya Matabei, a used-clothes wholesaler: trade, no price); Ochanomizu ronso_27_02 (women's primers); Kyoritsu kasei63 (silk orders); wannan.ahnu.edu.cn (pawn capital); palace diary 2592906 and 2592915 (sewing of covers only; "洗張仕立代 一五匁" in a snippet of 2592915 could not be tied to a garment).

## Could not be read
- Kokubunken KA1084 (timed out). Sinica PublicationDetail_1513 (Lai Hui-min on furs under Qianlong, with prices): not served here; the best Chinese lead.
- Ledger: pages were reached by the NDL Lab and direct copies; `make source-pages` calls for Doshisha, Kokubunken, Hirosaki and Tamada marked them unfetched or unreadable though a direct copy opened (all but Kokubunken KA1084). Correct those entries. I recorded outcomes only for the pages of the two lists above; none for a page these files quote.

## Leads not followed
- **More villages**: the Suo and Nagato survey is 273 books at NDL (about 2560800-2561070) with a printed edition (*Bocho fudo chushin an*); any book with 古手買得 adds a row to C46, and coast villages would test whether four in five is the hills only.
- Edo's own lists of 1842 by trade: *Shoshiki shirabe ruishu* 2548837-2548877, *Shichu torishimari ruishu* 2572055 on.
- The 46-volume directory of the eight trades (2588341-2588386), Edo 1850s: dealers by street.
- Case books for thieves' lists with a value a garment: 2550354-2550397.
- Diaries for how often: Bakin's other years, *Koume nikki*, *Kuwana nikki* (not at NDL Lab under those titles).
- Yun, Chen and Lin, *Wuzhi jihe* (prices from Qing confiscation files), its chapter on daily goods; pawn manuals (*Dangpu*); Li Ciming's diary for tailors' bills.
- Comparative Europe or Korea: not searched.

## Ranked sources (registry keys: not checked, except that 507 holds 2588495 and 1048683 in its passes)
**Q1**: 1. NDL 1912986 koma 80 (Tsuyama 1665: rates and day wage on one page). 2. NDL 1920647 koma 175 (1660). 3. NDL 1048683 koma 86 (Shoin 1851). 4. NDL 2588495 koma 87 (507's S68). 5. *Jin Ping Mei cihua* 40. 6. *Shenbao* 26 Feb 1897. 7. NDL 910091 koma 98.
**Q2**: 1. *Pinhua baojian* 51 (the trade). 2. Tamada 2010 (74 washers and resewers; patch cloth). 3. NDL 2540756 koma 67.
**Q3**: 1. NDL 2588495 koma 47-48 (dyeing, crests, washing). 2. NDL 982491 koma 78 (Bakin, a robe re-dyed). 3. NDL 2588440 koma 17 (hospital washing). 4. NDL 1048683 koma 86 (*kamishimo* dyed). 5. NDL 2560839 koma 124. 6. JRBH 39.
**Q4**: 1. NDL 2588495 koma 48 and 28 (used and new, one list). 2. NDL 2560856 koma 173-174 and 2560857 koma 95 (price and share). 3. NDL 2560854 koma 50, 139; 2560855 koma 59, 135, 141. 4. NDL 2540756 koma 67. 5. NDL 2587611 koma 50. 6. Tamada 2010. 7. Ishiyama, Hirosaki 144. 8. *Xingshi yinyuan zhuan* 79. 9. Silberstein, *West 86th*.

## Traps
- **The share (C46) is an official's scheme**, not a count: round ranks, one garment a head, the same rates copied between villages. "About 1842" rests on Tenpo 13 figures in the same books, the survey's own date a year or more later. "Four in five" is poor hills.
- Mitake's money (2,500 monme for the middle rank) fits 100 new and 100 used, not the 200 and 200 its words imply. Noya's ranks add to 591 in a village of 505. Hirose's lower rank: I read 1,843, its money needs 1,873; its name comes from the opening pages by OCR.
- "5 monme a person" is not said to be one garment.
- C40's used-against-new ratio pairs an AVERAGE used garment with a cloth of my choosing: 52 to 107 percent by the cloth. Never give 52 alone.
- The 108 mon a monme is an assumed rate for Osaka and for Edo; 1842's official and market rates differ.
- C2 prints 道脇 (胴) for the coat, and two rows run side by side; "leather-worker" does not mean the garments are leather. Its unlined crepe coat costs more than the lined (2.0 against 1.2): check the page before using either.
- C31: いろあけ is read as "color-raising", a renewal; the garment was silk or silk-like (ふとり), not cotton. Bakin ordered it back: the price was quoted, perhaps never paid.
- C30 prices dyeing a length; it does not say "re-dyeing".
- C36 may hold more than washing (refilling, lending).
- 1723: 1,182, not Tamada's 1,812; and 1,407 are buyers, not sewers.
- C53's margin is dealers' own reporting in inflation; OCR figures besides koma 50 need the image.
- *Hizakurige*, *Jin Ping Mei*, *Xingshi yinyuan* are stories; *Guanchang xianxing ji* is satire on an upside-down price.
