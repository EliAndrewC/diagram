# 520a, #59 Q3: sword care

Pass of 2026-12-23, saved as the search agent reported it.

**Read again on the image by the session**: K (Bakin 1828, image 61: holds; 10 + 12 + 6 + 5 + 9 = 42, and the shop's master is printed 大和田), H (Yamagata 1842 scabbards, image 43: every sum holds; the list is the scabbard makers' and prices 塗賃, "lacquering charge", for "one new scabbard", and does not say whether the wood is in it), B (Mimibukuro, image 123: the hilt wrap, 5 cut to 3, holds; the polish, 10 cut to 7, holds on image 124), A (Mimasaka 1665, image 76: every figure of both blocks holds, and the headings are kinds and lengths of blade).

---

I read the page images myself except where marked "OCR only". Saved pages are in `/tmp/l7r-pass/togi/` (scratch, not archived). `make source-pages` cannot decode NDL's JPEGs, so I took those with curl. In the URLs below, k = NDL image number.

## 1. Sources

### Polish

**A. Mimasaka register, 1665** (official ceiling). 『作州記』, 『吉備群書集成』2, printed p. 116 = **k76**, https://dl.ndl.go.jp/pid/1912986/1/76; saved `kibi/k76.jpg`.

The steps you asked about are **kinds and lengths of blade, not grades**. The columns, quoted in full:

> ▲研屋 助左衞門・平右衞門・多兵衞・九兵衞・茂兵衞・忠右衞門・庄兵衞・安兵衞。

First block, headings「刀／大脇指／中脇指／小脇指／鑓五寸より七寸まで」:

| Row (verbatim) | Katana | Large wakizashi | Medium | Small | Spear, 5-7 sun |
|---|---|---|---|---|---|
| 古身研賃 (old blade) | 代十匁 | 七匁 | 六匁 | 四匁五分 | 三匁 |
| 同上の中砥 (the same, "middle stone") | 七匁三分 | 四匁五分 | 三匁六分 | 二匁八分 | 二匁 |
| 新身 かなとこおろし (new, fresh off the anvil) | 十四匁五分 | 十一匁 | 七匁三分 | 五匁九分 | 三匁六分 |
| 同上の中砥 | 九匁五分 | 七匁三分 | 五匁五分 | 三匁六分 | 三匁 |

Second block, headings:
- 「鑓八寸より九寸迄 但釼鑓は七分增」
- 「鑓一尺より同三寸まで 但一尺三寸より上は研賃一寸に付四分增」
- 「長刀」
- 「十文字」

| Row | Spear, 8-9 sun | Spear, 1 shaku to 1 shaku 3 sun | Naginata | Cross-spear |
|---|---|---|---|---|
| Old | 3.7 | 4.5 | 11 | 17.3 |
| Old, 中砥 | 2.4 | 3.2 | 7.3 | 11.3 |
| New | 4.5 | 5.5 | 13.8 | 26 |
| New, 中砥 | 3.2 | 3.7 | 9 | 17.3 |

> 右の外切物手間入有之は、相對次第に請取可申候。右八人之外研や此直段より下直に相對仕請取可申候

"Other blades needing extra work are to be charged by agreement. Polishers other than these eight are to agree on less than these prices" (translation).

- The unit is monme of silver.
- **The one real grade of work is 中砥.** I read it as a polish stopped at the middle stone; the register does not define it. For a katana it is 73% of the full price on an old blade and 66% on a new one.

**B. Edo, going rates, 18th century** (told story). Negishi Yasumori, 『耳嚢』 vol. 3, 「精心にて家業盛なる事」, pp. 23-24 = **k123-124**, https://dl.ndl.go.jp/pid/1243517/1/123; saved `mb123.jpg`, `mb124.jpg`. A mounting shop in Yotsuya undercut its rivals:

> 外〻拵屋にて、五匁の束卷賃をば、三匁に引下げ、拾匁の研賃を、七匁に引下げる故、自然と賴みても多くなりし

"The hilt-wrapping fee, 5 monme at other mounting shops, he cut to 3, and the 10-monme polishing fee to 7, so custom naturally grew" (translation).
- The rival shops of Yotsuya and Kojimachi sued. He told the magistrate that his prices still left a good profit, and he won.
- It is hearsay. The dating is mine, from the author's lifetime; the page gives no year for this tale.

**C. Yamagata, 1842** (guild price returns under the Tenpō cuts: old price, cut, second cut). 『山形経済志料』1, https://dl.ndl.go.jp/pid/969719/1/35 (pp. 58-59); saved `ya35.jpg`. Dated 「天保十三壬寅年六月」 at k31 (OCR).

> 一金具師 一日手間 貳匁の所 壹割引 壹匁八分 … 一研師 同 貳匁の所 五分引 壹匁九分 增三分引 壹匁八分四厘

"Metal fitter, a day's work, from 2 monme, 10% off, 1.8 … Polisher, the same [a day's work], from 2 monme, 5% off, 1.9, a further 3% off, 1.84" (translation).
- **This is a polisher's day wage, not a job price.**
- The same return gives a day laborer (k34, `ya34.jpg`): 「日雇取 貳百もんに酒代の所 … 百六拾文 酒代三十文」, 200 mon plus drink money, cut to 160 mon plus 30.
- A carpenter there was to give 8 to 9 days for 1 bu of gold.

**D. Edo, 1606** (bill paid). The Sagara house's building accounts, 『東京市史稿 市街篇』3, p. 289 = **k176**, https://dl.ndl.go.jp/pid/3450782/1/176; saved `ts176.jpg`.

> 一、同廿三文 長太刀ときちん。

"23 mon, for polishing a naginata" (translation).
- The coin is Eiraku. By the account's own rate (p. 278, k171: 2,993 mon = 221.4 monme) this is about 1.7 monme, my arithmetic.
- An Edo carpenter in the same account had 「一日ニ壹匁六分ツヽ」, 1.6 monme a day. So this was a cheap touch-up at about one day's pay.

**E. Edo magistrates' polishing allowance (研代)** to the constable who beheaded a prisoner. An official allowance, not a polisher's bill. 100 hiki of gold = 1 bu.

| Year | Case | Passage | Source |
|---|---|---|---|
| 1835 | Two headsmen, three condemned | 「研代 金百疋ツヽ 金貳百疋」, 100 hiki each | https://dl.ndl.go.jp/pid/2548586/1/156, `oi156.jpg` |
| 1848 | One condemned | 「研代金百疋被下之」, 100 hiki | https://dl.ndl.go.jp/pid/2548647/1/255, `v2548647.jpg` |
| 1849 | An execution at Senju | 「研代金三分被下之」, 3 bu, and 「金三百疋」 in the other book | https://dl.ndl.go.jp/pid/2548641/1/234, `v2548641.jpg` |
| 1845, 1859 | A second at a seppuku (OCR only) | 「御手當金弐両 刀研代金五百疋」, 500 hiki (1 ryō 1 bu) beside a 2-ryō reward | 2548586, k148 |

**F. Tango, Kumihama intendancy, 1852** (bill). 『京都府熊野郡誌』 p. 94 = **k73**, https://dl.ndl.go.jp/pid/925932/1/73; saved `ku73.jpg`. 「一金壹分 首切刀研代」, "1 bu of gold, polishing the beheading sword" (translation).

**G. OCR only, two small ones.**
- Execution-ground swordsman, undated daily record, https://dl.ndl.go.jp/pid/2584345/1/46: 「刀拭用之紙并為砥代銀壱両」, "paper for wiping the sword, and 1 ryō of silver for the whetstone" (translation).
- Ōtsuchi, Nanbu domain, 1730s, https://dl.ndl.go.jp/pid/8664057/1/11: 「研代五百文」, 500 mon.

### Scabbard, hilt wrap, metalwork

**H. Yamagata, 1842, scabbard lacquering by grade.** Same volume, pp. 74-75 = **k43**; saved `ya43.jpg`. Submitted by the scabbard makers.

> 一御刀新鞘一本塗賃 金貳分の所 … 金壹分貳朱 … 一同中塗 金壹分一朱の所 … 一同下塗 金壹分の所 … 一脇差上 金壹分三朱の所 … 一同中塗 金壹分の所 … 一同下塗 金三朱の所

"Lacquering one new katana scabbard, from 2 bu … to 1 bu 2 shu. Middle lacquer, from 1 bu 1 shu. Low lacquer, from 1 bu. Wakizashi, best, from 1 bu 3 shu. Middle, from 1 bu. Low, from 3 shu" (translation).
- First cuts for the katana: 1 bu 2 shu, 1 bu, 3 shu.
- First cuts for the wakizashi: 1 bu 2 shu, 3 shu 2 monme, 10 monme.

**I. Yamagata, 1842, hilt wrap.** k35:

> 柄卷師 大小にて 八匁五分の所 … 七匁五分 … 七匁貳分四厘五 但し刀四匁五分 脇差參匁

"Hilt wrapper, for a pair, from 8.5 monme, to 7.5, to 7.245; of which katana 4.5, wakizashi 3" (translation).

**J. Yamagata, 1842, a pair's metal fittings, labor.** p. 77 = **k44**; saved `ya44.jpg`:
- 「金貳兩 但し無地大小分 銀太刀金工作料」: silver tachi-style, plain, 2 ryō.
- With stone-ground finish and small end-cap, 2 ryō 3 bu.
- 「金壹兩 … 半太刀金具作料」: half-tachi, 1 ryō.

The guard is not named.

**K. Edo, 1828, Takizawa Bakin's diary** (price agreed). 9th month, 6th day, 『近世文芸叢書』12, p. 111 = **k61**, https://dl.ndl.go.jp/pid/993465/1/61; saved `bk61.jpg`. It covers his son's pair of swords, at a mounting shop named Yamatoya or Ōwada (大和田).

> きくの目貫代銀拾四匁のにとり極め、此方目貫下物に遣し候處、やうやく四匁に引替、差引十匁のつもり、依之大小共鞆糸卷かへ、赤銅鍔銀ふくりんかけ候樣申付、右代金つかいと十二匁、つかまきちん六匁、ふくりんの銀二匁にて代五匁、手間九匁、〆四十二匁のよし申之、金貳分三朱にとり極め

"We settled on chrysanthemum hilt ornaments at 14 monme. Our old ones went in part exchange, at only 4 monme, leaving 10. I then ordered both swords' hilts rewrapped and silver rims put on the shakudō guards: hilt cord 12 monme, wrapping labor 6, silver for the rims (2 monme of it) 5, labor 9; 42 monme in all, he said. Settled at 2 bu 3 shu of gold" (translation).

This is the best single upkeep bill found.

**L. Kyoto, 1710, fiction.** 『野白内証鑑』, https://dl.ndl.go.jp/pid/2554558/1/36 (OCR only): 「柄糸一かけ五匁の物」, "a 5-monme set of hilt cord" (translation), named in a passage on peddlers' overpricing.

### Guard

**M. Edo, 1861-63: working notebooks of the engraver Yoshioka**, 『彫物細工控』. Fine work, for great houses, **in the arms-rush years**. The readings of the brush hand are mine.
- 1861, 1st month, for Nabeshima's presentation to the shogun, https://dl.ndl.go.jp/pid/2560700/1/8, `h5-8.jpg`: 「八両弐分 上々赤銅磨御鍔 台金代 折手間共」, "8 ryō 2 bu: best polished shakudō guard, base metal and labor included" (translation). Its hilt collar was 3 ryō 1 bu.
- About 1862-63 (undated volume), https://dl.ndl.go.jp/pid/2560701/1/11, `e6-11.jpg`: 「四両弐分 … 鉄鍔 赤銅ニ而大いかり 縄焼金」, "4 ryō 2 bu: iron guard, a great anchor in shakudō, the rope in gold" (translation).
- Same volume, k17, `e6-17.jpg`: 6 ryō 2 bu for a small shibuichi guard with autumn grasses and butterflies.
- 1863 (the entry beside it reports British warships at Kanagawa), https://dl.ndl.go.jp/pid/2560710/1/18, `v2560710.jpg`: 「雨龍鉄鍔之料五両」, "5 ryō, for the rain-dragon iron guard" (translation).

No plain or ready-made guard was found priced alone.

### Whole mounting

No bill for one complete new mounting was found. Near evidence:

**N. Edo, Shiba Mishima-chō, 1860** (sales to foreigners, reported to the magistrates). 『外国人買物』, https://dl.ndl.go.jp/pid/2548181/1/80; saved `gk80.jpg`. 「鮫柄脇差 三本 但鍔鉄丸形 … 縁頭赤銅草花 鞘石地ぬり … 身新打 … 此代金壱両壱分」, "three ray-skin-hilted wakizashi, round iron guards, shakudō collars with flowers, stone-lacquer scabbards, newly forged blades … 1 ryō 1 bu" (translation).
- The day's total (3 bu + 1 ryō 1 bu + 1 ryō 1 bu = 3 ryō 1 bu) shows this price is for the **three together**.
- So a complete cheap wakizashi, blade and all, was about 1.7 bu.
- A new-bladed mounted katana there was 2 ryō (k78, OCR only).

**O. Edo, about 1859, OCR only.** Mounted pairs from the fittings dealer Genjirō for foreigners at Tōzenji: 4 ryō 2 bu to 11 ryō (https://dl.ndl.go.jp/pid/2548626/1/21, k21-22). A treaty-port sale; blades included.

**P. Echizen, 1621, OCR only.** Prices for old Gotō-school hilt ornaments, 『大日本史料』12-42, https://dl.ndl.go.jp/pid/3450662/1/52: 「連鯉ノ御目貫代銀子拾枚」, "the carp ornaments, 10 pieces of silver" (translation). Collector's items, not a mounting.

### Upkeep

**Q. 『万宝鄙事記』, 1705** (printed household manual). Vol. 3, https://dl.ndl.go.jp/pid/2536930/1/65 and k66; saved `bh65.jpg`, `bh66.jpg`.

> 刀わきざしは。十月より正月までの間に研てよし。二月より九月までの間に磨ば。水の性ちがひて精出るもの也。

"Have swords polished between the 10th and 1st months. If polished from the 2nd to the 9th, the water's nature differs and rust comes out" (translation).

> 扨刀はさい〳〵拭てよし。あら身の磨立たる刀など。夏月には五日に一度必ずぬぐふべし。然らざればさび出てくさる

"Wipe a sword often. A new blade fresh from polishing must be wiped once every five days in summer, or it rusts and spoils" (translation).

It adds that stone powder is for rust, rain damp or summer sweat only, and that overuse dulls the blade (k67, OCR only).

**R. Tsuchiura domain.** Nishiguchi Masataka's paper, https://kokubunken.repo.nii.ac.jp/record/4198/files/KA1702.pdf; saved `ka/KA1702.pdf`.

> 城内で毎年秋頃に行われていた風干（虫干し） … 打粉や椿油、拭紙などを準備していた（安政４年

"The airing held in the castle every year around autumn … they prepared stone powder, camellia oil and wiping paper (1857)" (translation).

**S. Bakin again, 1828.** Same page as K, 5th day: 「今日刀箱虫干、刀刄拭之」, "aired the sword boxes today and wiped the blades" (translation).

**T. Nanbu house, a 1929 newspaper book** (OCR only), https://dl.ndl.go.jp/pid/1177686/1/146. An heirloom tachi was wiped once a year, each New Year.

### China

**U. Qing banner sabers.** Mandarin Mansion, citing the Qianlong and Jiaqing equipment regulations, which it does not quote, https://atarn.mandarinmansion.com/item/chinese-saber-chaoyang-army; saved `d/03-atarn.mandarinmansion.com.txt`.

> "expected to last 40 years until they could be written off. A major repair could be initiated every 20 years, other repairs and maintenance were to be arranged by the soldier himself."

## 2. Reading, by part

- **Polish by quality: ATTESTED ONLY FOR** kind of blade, old or new blade, and full or "middle stone" finish (Mimasaka, 1665). No source prices a polish by the blade's quality or maker. An ordinary old katana cost **10 monme** in Mimasaka in 1665 and in the Edo tale alike, with 7 as the cut price. Against 0374's held laborer's rate of 0.8 to 1 monme, that is about 10 to 13 days. The 1 to 3 bu paid for execution swords is an allowance.
- **Scabbard: ATTESTED.** Lacquering came in three grades at Yamagata in 1842: 2 bu, 1 bu 1 shu and 1 bu for a katana. That is lacquer only; no new price for the woodwork was found.
- **Hilt wrap: ATTESTED.** 5 monme, cut to 3 (Edo tale); 4.5 (Yamagata, 1842, after the cut); 3 a sword for labor plus 6 for cord (Edo, 1828, halving the pair's price).
- **Guard: ATTESTED ONLY FOR** fine commissioned work in Edo, 1861-63, at 4½ to 8½ ryō. A silver rim on two existing guards was 14 monme in 1828. The ordinary guard is **SILENT**.
- **Whole mounting: SILENT** as a single price. Upper bound: a cheap complete new wakizashi, blade included, was under half a ryō in 1860.
- **Upkeep: ATTESTED** for wiping: often, every five days in summer for a freshly polished blade, and a yearly airing. How often a blade was repolished is **SILENT**; only the season is given.
- **China: ATTESTED ONLY FOR** the repair interval, at second hand. Any price for polish or scabbard is **SILENT**. I made two Chinese web searches and ran eight Chinese terms in NDL.
- **Before 1603: SILENT.** The NDL hits for 磨料 are lacquer-box work and those for 拵代 in the Daijōin diary are temple set-up fees. Neither concerns swords.

**Traps**
- 「磨代金百枚」 in 『埋忠銘鑑』 and 「磨代金二百枚」 in the 『名物帳』 are 磨 (shortened) followed by an appraisal value, not a polishing fee.
- A forum post credits Sesko with tsuba prices "as much as 45,000 mon". It is unsourced.

**Searched without result**
- Morisada koma 94: NDL now refuses that volume.
- The 1842 Edo returns (2587571 to 2587574): the OCR shows no polisher, scabbard maker or hilt wrapper.
- Katsu Kokichi: an OCR search found no polish or mounting price.
- Web searches on 『鸚鵡籠中記』, 『桑名日記』, 『石城日記』, Hon'ami fees and tsuba prices found nothing usable.

## 3. Leads not followed

- The other volumes of the engraver's notebooks (2560696 to 2560711) hold dozens more guard and collar entries. 2560697 (1857) has plainer work.
- 『外国人買物』, all 5 volumes: many itemized cheap mounted swords, 1859-60.
- Ōhara Yūgaku's letters (https://dl.ndl.go.jp/pid/1038088/1/355): sword dealing, with a wakizashi mounting discussed.
- Bakin's diary, k62: a quote for mounting a wooden sword, "unexpectedly dear", sum not given.
- Mizobe Izumi's articles on the Sanada house's sword management.
- The Qing 『欽定工部軍器則例』 itself, for the saber.
- 『鸚鵡籠中記』, the Hirosaki domain diary and the Inoyama accounts, in print or on restricted access only.
