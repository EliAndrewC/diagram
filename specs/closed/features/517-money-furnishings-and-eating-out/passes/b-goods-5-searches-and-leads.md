# 517-b: owed searches, what was searched, leads, ranking, traps

## Owed archive searches (archive search was OFF for this pass)

In the task's tree, one line per question:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517b-3 Q="what a chest of drawers, long chest, wicker clothes box, travelling box, hide chest and oiled paper umbrella cost" Q_JA="箪笥 長持 葛籠 挟箱 両掛 柳行李 番傘 蛇の目傘 の値段" Q_ZH="衣箱 皮箱 木箱 雨傘 油紙傘 價銀 每把 每個" TERMS="箪笥|匁;長持|匁;葛籠|匁;挟箱|匁;傘|匁;皮箱|兩;雨傘|文;umbrella|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517b-4 Q="what straw sandals, zori and wooden clogs cost a pair, and how many days or ri a pair of straw sandals lasted on the road" Q_JA="草鞋 草履 下駄 雪踏 一足の値段 何里で履き替え 道中日記" Q_ZH="草鞋 木屐 每雙 價 文 行路 穿幾日" TERMS="草鞋|文;草履|文;下駄|文;雪踏|匁;わらじ|文;草鞋|里;木屐|文;sandals|pair"
```

## Searched

- `make archive-find` and plain grep in the registry, for keys and page numbers.
- NDL Lab full-text book search, single words: 桐箪笥, 箪笥一棹, 箪笥代, 箪笥壹本, 葛籠一荷, 挾箱壹荷, 長持壹棹, 柳骨折, 傘壱本, 草鞋壱足, わらじ, 下駄壱足, 雪踏.
- The machine text of Edo's 1842 price returns (NDL 2587571-2587574, 2548856, 2548857), Sakai's (2588495), Yamagata's (969719), Choshu's village survey, Shimoda's purchases (2548165, 2548184), Morisada book 30.
- Web: Japanese on travel diaries and waraji; Chinese on 雨傘, 草鞋, 皮箱 prices (3 searches); English on straw sandals and cash a pair.
- Chinese Wikisource text search: 雨傘, 傘一把, 草鞋一雙, 草鞋每雙, 皮箱, 木屐. Some of these queries failed at the server's limit and were not all repeated: the Chinese silence is a light one.
- Western books by word: Kaempfer, Thunberg, Bird, Morrison, Kendall, Doolittle, Gray, Fortune, Cooper.

## Read and did not bear

- https://www.nippon.com/ja/japan-topics/bg900210/ : no figure for waraji.
- *Bukka kakiage* 4 (NDL 2587574): no chest, umbrella or footwear price found.
- Bird, https://www.gutenberg.org/ebooks/77853 , and Morrison, https://www.gutenberg.org/ebooks/19172 : sandals named, no price or wear.
- *Da Ming huidian*: a tax on 雨傘 by the piece, and the sizes of processional umbrellas. Tax, not price.
- HKUST *Tianye yu wenxian* 81, a cloth dealer's account of 1813: search extract only, not opened.

## Could not be read

- The printed Morisada (NDL 991467): its machine text is refused. The manuscript 2592416 was used.
- *Qing meng tuo* chapter 7: only a search snippet.
- *Gongbu changku xuzhi* (1615) beyond chapter 4: not opened; it may price chests and umbrellas for Beijing.

## Best leads

1. NDL 1917615 koma 227: a "small tansu" at 2,400 mon, Dazaifu 1863-1866. Open the image; the nearest thing to a household's chest.
2. Osaka's 1842 returns: not read. A furniture dealers' return there, or in the Edo volumes not opened, would close the tansu gap.
3. *Gongbu changku xuzhi*, the chapters on the ministry's workshops.
4. NDL 2592416 koma 28-39: Morisada's clogs, zori and setta with prices, OCR seen, images not read.
5. NDL 1189301 koma 50: waraji at 2 mon a pair, Kaga domain, date unchecked (may be 17th century).
6. NDL 2599411 koma 4: 「わらし一足三拾弐文」, date of the list unclear.
7. Oakura's diary, second half (9th month 8 to 10th month 16): would double the count.

## Ranked sources

Question 3
1. *Bukka kakiage* 2, NDL 2587572, no key: Edo umbrellas by grade, 1842.
2. Morisada book 30, NDL 2592416, no key: umbrella prices outside the reform.
3. *Chikkyo yohitsu besshu*, NDL 1920647, no key: long chest, wicker box, travelling box, 1659 and 1670.
4. `gao-shouxian-jiuqing-wuliao`: Beijing hide and wood chests, 1736, with wages.
5. `sakai-nesage-1842-ndl`, koma 39: umbrella beside a carpenter's pay.
6. `shoshiki-shirabe-16-ndl-2548856`, koma 164: umbrella and geta, highest and lowest.
7. `shen-bang-wanshu-zaji`: umbrella hire, document chest, about 1590.

Question 4
1. Tanigama 2009, https://toyo.repo.nii.ac.jp/record/730/files/toyohogaku53-2_374-357.pdf , no key: price and wear of waraji.
2. *Bukka kakiage* 1, NDL 2587571, no key: Edo retail geta by wood, grain and lacquer.
3. `inari-jinja-shiryo-7-ndl`, koma 221: waraji and zori paid for, 1834, beside a watchman's pay.
4. Oakura's diary, https://toyama.repo.nii.ac.jp/record/19676/files/Toyamashidan_197_050to072.pdf , no key: one man's count.
5. `sakai-nesage-1842-ndl`, koma 40-41: straw zori and geta.
6. Town orders, NDL 2587975, no key: twelve pairs to 100 mon, and pairs made in a day.
7. *Haru no momiji*, NDL 2565317, no key: price after the 1829 fire.
8. Nakahara's diary, NDL 2390683, no key: a purchase a day, 1858.
9. `shen-bang-wanshu-zaji`: straw sandals, about 1590.
10. Kendall 1913, https://www.gutenberg.org/ebooks/27481 , no key: sandals in 1911.

## Traps

- Umbrellas and zori parts are priced by the TEN in the 1842 returns, janome and geta by the one.
- 1842 geta prices are WITHOUT the thong. Add one before quoting a wearable pair.
- The 1842 "before" figure is what sellers declared under orders to cut.
- After 1853 every copper price climbs: waraji at 32-100 mon are the inflation, not the grade.
- The 1670 print has 拾八匁 where the total proves 四拾八匁.
- The 1670 "tansu" are small book cases, not clothes chests. The 1659 "load" is probably a pair of boxes, but the page does not say so.
- OCR misread numerals here more than once (廿文 as 五文; 壱匁六分 as 壱疋六分). Open the image for anything marked OCR.
- Choshu's silver is domain silver, not Osaka's.
- The distance per pair is between purchases, not wear seen.
- 1659-1670 prices and 19th-century wages must not be divided one by the other.
