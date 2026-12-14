# 488 pass B - diagram#30, swords and armor: search pass report (2026-12-13)

Scope: the four questions of diagram#30 (request.md, "diagram#30" section): Japan first, then Ming/Qing China. Each price
is set beside the nearest day wage. Every conversion marked "arith." is this pass's own arithmetic, not the source's.

**Wages used** (from the record):
- 0250: Kyoto laborer 0.80 monme a day (1760-62), 0.85 (1790s); Edo laborer 0.91 (1830s-40s).
- 0275: Edo carpenter 5-5.5 monme, tobi laborer 300 mon (Morisada, 1830s-50s).
- 0263/0276: Beijing 1736 laborer 75 cash, craftsmen 154 cash. 0276 takes 800 cash to the tael (「见在京城，每纹银一两，换大制钱八百文」), which gives about 0.094 and 0.19 tael. 0263 itself declined to convert.
- 0263: a Ming compendium's smiths 0.03-0.04 tael a day.
- Gold to silver (0287): Osaka 1766, 63.82 monme to the ryo; Osaka 1820s, 63.4.

**Archive passes:**
- `make research-search` under KEY=488-arms (3 batches; the third added nothing), 488-arms-work (2 batches) and 488-arms-words (1 batch).
- The meaning server (l7r-embed) was killed by memguard during the last call and was not relaunched.
- **Stop rule not met:** 488-arms-work's 2nd batch still added a bearing source (the Morioka register), with 194 sources unprinted; 488-arms-words has 157 unprinted. They were not rerun after the kill.
- In its place, `make archive-find TERMS=` (text only) was run for 質|刀, 具足|代 and 鎧|代. Its hits were a daimyo-residence blog, a safflower-trade paper, a 床の間 page, kotobank 鍛冶町, a 処刑場 page and a book review: none bearing.

**Opened from the archive:**
- 82e8e4c96cb7 (Huidian zeli 130)
- 6727ecf4be8f (zeli 122)
- 17f7faddccc4 (Gujin tushu jicheng, Jintan)
- 754d33c2f199 (Tan Lun 7)
- d7234ae5c7ec (1736 Beijing list paper)
- 99a16776ac41 (Wubian 5)
- 7b063eb637af (Kawado)
- c47e027b4ab9 (Kashimo booklet)
- 78124611e8fa / NDL OCR of 1912986 (Tsuyama 1665 register, pages 75-80)
- f765163599be (Ehime kenshi)
- 1265f7ee9a35 (Kotobank 質屋)
- 58eabedb67d8 (Morioka 1849 craftsmen)
- 2866eb3c06e4 (medieval iron; not bearing)

## Q1. Swords, plain and fine

### Japan

**S1. Tsuyama (Mimasaka), 1665: the province's fixed ceilings for its smiths' work.** Source: 『作州記』「諸職人作料値段定帳」, 吉備群書集成 2 (printed pp. 115-125), NDL pid 1912986.
- The archived copy (78124611e8fa) holds only NDL's cookie banner.
- This pass read the text from NDL's OCR (lab.ndl.go.jp/dl/api/book/fulltext-json/1912986, fetched by curl, outside make source-pages) and checked it against the page images IIIF R0000075-77 (dl.ndl.go.jp/api/iiif/1912986/R00000NN/full/2000,/0/default.jpg).
- Quoted from the image, laid out as the table prints:

> 「寛文五年巳の八月朔日 ▲鍛冶 兼景新五左衞門・同市右衞門・兼光五郎左衞門
> 一、刀 長二尺一寸より七寸迄 胴かけて代丁銀六十目 胴かけず同一枚
> 一、大脇指長一尺七寸より二尺迄 同 一枚 同 三十目
> 一、中脇指長尺三寸より同六寸迄 同 三十五匁 同 二十五匁
> 一、小脇指同 一尺より一尺二寸迄 同 二十目
> 一、十文字鑓 胴かけて同 一枚 同かけず三十五匁 …
> 右九色は此書付に二割増」

and (p. 120) 「右三人の外鍛冶打物は直段下直に相對仕請取可申候」

(translation) "Kanbun 5 [1665], 8th month, 1st day. Smiths Kanekage Shingozaemon, the same Ichiemon, Kanemitsu Gorozaemon:
- a katana, blade 2 shaku 1 sun to 2 shaku 7 sun: body-tested, 60 monme of chogin; not body-tested, one mai.
- a large wakizashi, 1 shaku 7 sun to 2 shaku: [tested] one mai; [untested] 30 monme.
- a middle wakizashi, 1 shaku 3 sun to 1 shaku 6 sun: 35 monme; 25 monme.
- a small wakizashi, 1 shaku to 1 shaku 2 sun: 20 monme (no untested price printed).
- a cross-bladed spear: tested one mai; untested 35 monme …
For the nine kinds above, 20% more than this list."

The 20% clause is not interpreted here. The register also says (p. 120): "Smiths other than these three are to agree prices lower than these."

Notes on reading S1:
- A mai of silver was conventionally 43 monme. That is this pass's gloss; the page does not give it.
- These are bare blades: the polishers, the habaki makers, the scabbard makers, the lacquerers and the hilt wrappers each have their own table (Q2).

Wage beside it, in the same register (p. 125, image R0000080 not viewed; NDL OCR):
> 「日用賃の定…御國にて一日役一人に付、上一匁、賄にては六分。中八分、賄にては五分。」 and 「大工上一匁中八分下六分」

(translation) "Day-labor rates … in this province, per man per day: top 1 monme, or 0.6 with meals; middle 0.8, or 0.5 with meals." and "Carpenters: top 1 monme, middle 0.8, low 0.6."

0276 said no 1665 Mimasaka wage had been found. This register has one; the session should note it.

Arith.:
- A tested katana is 60-75 laborer-days; an untested one (43) 43-54.
- A small wakizashi (20) is 20-25 laborer-days.

**S2. Nagoya, 1763: Uchiki Hikoshichi buys a cheap katana and wakizashi from sword shops.** He was 内木彦七武久, eleventh head of the Uchiki house of Kashimo village and hereditary forest warden (御山守) for the Owari domain, per the booklet. Source: his diary, in 徳川林政史研究所 booklet 09, https://rinseishi.tokugawa.or.jp/pdf_file/booklet_09.pdf (archived c47e027b4ab9). The year, 宝暦13年 (1763), is inferred from the booklet's note 71 on the same purchase: 「宝暦一三年「日記」三月八日条に「脇差代壱匁同人払来り呉候由ニ付、則壱匁六拾四文同人へ渡ス」とある」.
> 「下直成脇指望ニ有之間、壱腰買呉」… 「七間町筋刀・脇指差おろし相尋相越、木屋七右衛門と申所ニ而刀壱腰、代金壱両ニ而買、但下緒共」… 「山形屋吉兵衛と申所ニ而脇指壱腰、下緒共代弐分壱匁ニ而買之」

(translation) "As he wants a cheap wakizashi, [asks Suke'emon to] buy him one" … "went along Shichiken-cho asking after katana and wakizashi sashi-oroshi; at the place called Kiya Shichiemon bought one katana for 1 ryo of gold, sword-cord included" … "at the place called Yamagataya Kichibei bought one wakizashi, cord included, for 2 bu [gold] and 1 monme [silver]."

The booklet's gloss: 「下緒付きの刀一腰を金一両で購入しました。本書でみてきた買い物のなかで一番の高額商品です」 (translation) "He bought a katana with its cord for 1 ryo, the most expensive purchase in this book." It also says the wakizashi was cheap by the buyer's own wish (「安価（「下直」）の品を望んでいた」).

Notes on reading S2:
- 差おろし is left unread: ready-made, or second-hand, is not decided here.
- Both are mounted (cord included).

Arith.: at about 64 monme to the ryo (Osaka 1766), the katana is about 64 monme and the wakizashi about 33. Beside Kyoto's 0.80-monme laborer (1760-62; another city), that is about 80 and 41 laborer-days.

**S3. Edo, 1840: a shinshinto master's invoice for a carved wakizashi.** Source: Markus Sesko, "Breakdown of price for sword blade", https://markussesko.com/2019/09/06/breakdown-of-price-for-sword-blade/. It transcribes a receipt from 本間 Kantō Hibi Shō.
> 「覚 長サ壱尺五寸壱分 一弐両 平作代 一弐両壱分 彫物 一壱分弐朱 ほんち二字 一三分弐朱 研上クさや代 金〆金五両弐分 … 上杉内三月十四日綱俊「印」」 with Sesko: "Tenpō, year of the rat (1840)".

(translation) "Memo: nagasa 1 shaku 5 sun 1 bu. 2 ryo for making the [hira-zukuri] blade; 2 ryo 1 bu, carving; 1 bu 2 shu, two Sanskrit characters; 3 bu 2 shu, polish and saya. Total 5 ryo 2 bu."

Sesko adds, of the same smith and his fellow pupil: "Tsunatoshi was at around the same level as Taikei Naotane … who also charged, on average, 5 ryõ."

This is a blade with polish and plain saya, no koshirae.

Arith. (Osaka's 1820s rate, 63.4 monme, applied to Edo in 1840):
- 5.5 ryo is about 350 monme: about 380 Edo laborer-days (0.91) or 64-70 carpenter-days.
- The forging alone (2 ryo) is about 140 laborer-days.

**S4. Edo, 1830s: Kiyomaro's subscription sales.** Source: 刀剣博物館, caption 「清麿 後期」 (English text), https://touken.or.jp/Portals/0/pdf/english/Caption/江戸三作展/清麿_後期.pdf. Read by WebFetch plus pdftotext.
This is the English caption only. It brackets the bukikō between his move to Edo in 1835 and Hagi in 1842.

> "In 1835 (the 6th year of the Tenpō era), KIYOMARO moved to Edo, where he studied under the renowned Kubota Sugane … Sugane established a sales system for weapons called bukikō (sales channels at three ryō per sword)."

Arith. (Osaka 1820s rate): 3 ryo is about 190 monme, about 210 Edo laborer-days.

**S5. Named smiths' prices, undated; the Hon'ami origami.** Source: Markus Sesko, "Sword Prices, Origami, and Samurai Income", https://nihonto.com/samurai-income/. He gives no dates for the prices and no primary citation (he credits Yamamura 1974 and Sugiyama, Tōken Bijutsu 598).

On smiths' prices:
> "The Ôsaka-Shintô swordsmith Inoue Shinkai (井上真改) received 15 hakugin packs of silver coins (白銀) for a long sword, which is 11 ¼ ryô … Tsuda Sukehiro (津田助広) received 7 ½ ryô … and Kunisuke (国助), Yoshimichi (吉道), or Tadatsuna (忠綱) 5 ¼ ryô … During the Shinshintô period, a blade by Suishinshi Masahide (水心子正秀) cost 7 ½ ryô and his pupil Taikei Naotane (大慶直胤) charged 5 ryô … but gave a 50% discount to customers from his own fief"

> "in the fifth year of Genna (元和, 1619) Tamiya Heibei Shigemasa … ordered a blade by Hizen Tadayoshi (肥前忠吉) who charged the very high amount of 100 kan"

> "the vast majority of simple hanshi and gokenin wore off-the-peg kazuuchi-mono (数打ち物) and higher-paid hatamoto and daimyô orderd individual chûmon-uchi"

On the origami:
> "On the origami of the Hon´ami family we find a declaration of value in the form of „dai-kinsu X-mai" (代金子X 枚) … one kinsu was equivalent to one ôban … worth – according to inflation – 10 to 7 smaller koban"

His example: 「代金子参拾枚」 "value 30 kinsu", dated 享保六年 (1721).

> "appraisals of the first 14 generations may be regarded as reliable ; whereas those of the 15th generation Kôjun … are also known as „Tanuma origami" and have to be taken with a grain of salt."

**S6. Sengoku (outside the Edo window, listed).** Source: 川戸貴史, 『戦国大名の経済学』 excerpt, https://gendai.media/articles/-/72981 (archived 7b063eb637af).

> 「著名な刀工が製造したような、権力者の間で贈答品に使われるような美術的価値の高い太刀は、およそ10貫文程度で取引されていた」

(translation) "A tachi of high artistic value by a famous smith, of the kind used as gifts among the powerful, was traded at about 10 kanmon."

> 「「万疋之太刀」（「朝倉孝景条々」）という表現があるように、極端なものになると一万疋（…100貫文）もの価値が与えられるような高級品もあったようだ」

(translation) "As the phrase 'a tachi of ten thousand hiki' (Asakura Takakage's articles) shows, an extreme luxury piece could be valued at 10,000 hiki (100 kanmon)."

> 「天文3（1534）年に毛利元就が…太刀の代わりに銭を贈っているが、その金額は500文だった（『毛利家文書』270）」

(translation) "In 1534 Mori Motonari … sent cash in place of a tachi, 500 mon (Mori papers 270)."

> 「打刀…数百文から高くても数貫文程度だったと考えられる」

(translation) "An uchigatana … is thought to have been several hundred mon to at most a few kanmon." This is the historian's estimate.

Wage beside it, in the same article: 「北条氏では、家来として抱えられた職人衆の日当が50文に設定されていた（『小田原衆所領役帳』）」 (translation) "Under the Hojo, retained craftsmen's day wage was set at 50 mon."

Arith.: a fine tachi is about 200 craftsman-days; the 1534 gift tachi about 10.

### China

**S7. Qing provincial troops' sabers, 1650.** Source: 欽定大清會典則例 卷130, 工部 虞衡清吏司 軍器, https://zh.wikisource.org/wiki/欽定大清㑹典則例_(四庫全書本)/卷130 (archived 82e8e4c96cb7).
> 「一直省兵丁軍器順治四年議準鐵盔每頂工料銀一兩五錢鐵甲每副工料銀三兩三錢○七年議準棉甲每副工料銀二兩弓每張銀一兩箭每枝銀四分腰刀每把銀九錢二分鳥槍每杆銀一兩三錢長槍每杆銀一錢」

(translation) "Arms of the provincial troops: in Shunzhi 4 [1647] it was ruled that an iron helmet be 1.5 taels for labor and materials, an iron armor 3.3 taels a set; in [Shunzhi] 7 [1650], a cotton armor 2 taels a set, a bow 1 tael, an arrow 0.04, a saber 0.92 tael each, a musket 1.3, a spear 0.1."

**S8. Banner sabers, 1733.** Same source. This is the Yongzheng 11 schedule priced by the military supply depot:
> 「官員腰刀每把銀三兩五錢六厘兵丁腰刀每把銀二兩二錢八分」

(translation) "An officer's saber 3.506 taels each; a soldier's saber 2.28 taels each."

Arith.: a soldier's saber is about 24 Beijing laborer-days at the 1736 wage.

**S9. Beijing official price list, 1736: a fine saber.** Source: the Palace Museum paper on the 1736 list, https://www.dpm.org.cn/Uploads/File/2023/02/10/u63e60647c73ae.pdf (archived d7234ae5c7ec), 表16:
> 「铜镀金镶宝石什件腰刀每口5」

(translation) "A saber with gilt-copper fittings set with gems, 5 taels each."

On the list's basis: 「这份物料价值清单系以市场价格为基础，经过工部和九卿反复斟酌确定的，应当能够大致反映当时北京市场的价格水平」 (translation) "This list was based on market prices, settled after repeated deliberation by the Ministry of Works and the Nine Chief Ministers, and should roughly reflect Beijing market prices of the time."

Arith.: about 53 laborer-days.

**S10. Ming, Jizhou/Miyun: the cost estimate for Qi Jiguang's army.** No year is in the passage. Qi Jiguang took up the Jizhou command in the late 1560s, so a date of about 1568-70 is this pass's inference. Source: 譚綸, 譚襄敏奏議 卷7, https://zh.wikisource.org/wiki/譚襄敏奏議_(四庫全書本)/卷07 (archived 754d33c2f199).
> 「牌手腰刀一千四百把該工料銀一千四百五十七兩四錢長刀一千四百把該工料銀一千六百五十六兩二錢…箭手腰刀一千六百二十把該工料銀一千六百八十六兩四錢二分」

(translation) "1,400 sabers for the shield-men, labor and materials 1,457.4 taels; 1,400 long sabers, 1,656.2 taels; … 1,620 sabers for the archers, 1,686.42 taels."

Arith.: about 1.04 tael a saber and 1.18 a long saber, which is 26-35 days of the Ming compendium's smiths at 0.03-0.04 tael.

**S11. Ming book value and the 1646 commutation, Jintan county.** Source: 古今圖書集成 職方典 卷731, https://zh.wikisource.org/wiki/欽定古今圖書集成/方輿彙編/職方典/第0731卷 (archived 17f7faddccc4).
> 「此項舊額銀一百二十五兩一錢七分三釐二毫二絲零。原辦盔三十三頂六分，甲三十三領六分，腰刀三十三口六分，弓箭靫袋折銀二十四兩七錢四分…於順治三年六月內奉旨改折、每盔一頂、折銀三兩五錢。甲一領、折銀七兩零；腰刀一口，折銀二兩」

(translation) "The old quota was 125.17 taels: 33.6 helmets, 33.6 armors and 33.6 sabers to be supplied, with bows, arrows and quivers commuted at 24.74 taels … In the 6th month of Shunzhi 3 [1646] by decree commuted at 3.5 taels a helmet, 7 taels and a fraction an armor, 2 taels a saber."

Notes on reading S11:
- The 1646 figures are a tax commutation rate, not a cost (as 0263 found for arrows).
- Arith.: the old Ming quota comes to about 3 taels for a helmet, an armor and a saber together.

**Readings, Q1:**
- **Plain katana and wakizashi, Japan: ATTESTED** for 1665 Tsuyama as province-fixed ceilings for bare blades: katana 43-60 monme, wakizashi 20-43, beside a same-register laborer at 0.8-1.0 monme. **ATTESTED** for 1763 Nagoya as one shop purchase of a mounted, cheap katana (1 ryo, about 64 monme) and wakizashi (about 33 monme). No Edo dealer's price list was found.
- **Fine blade, named smith: ATTESTED** for 1840 Edo (Tsunatoshi: 2 ryo for the blade, 5.5 ryo carved and polished) and for the 1830s (Kiyomaro, 3 ryo). ATTESTED, undated, in Sesko: 5-11.25 ryo for shinto and shinshinto masters, and 100 kan for Tadayoshi in 1619.
- **Old famous blade: ATTESTED ONLY FOR** appraised values, not prices paid: an origami of 30 mai in 1721 (Sesko, about 210-300 ryo at his 7-10 ryo an oban), and Sengoku valuations of 10 to 100 kanmon (Kawado).
- **Origami against prices paid: SILENT.** No pair of an origami value and a paid price was found. Sesko says the Tanuma-era origami are unreliable but gives no figures. Searched: 本阿弥 折紙 代金 枚 実際の売買価格 江戸時代 刀, plus the archive term set 本阿弥|折紙 and 折紙|代金. The Edo-Tokyo Museum's 1763 「刀代金書付」 by 本阿 (https://www.edohakuarchives.jp/detail-241379.html) is a catalogue entry with no amount, so it is a lead.
- **China: ATTESTED** official prices: provincial saber 0.92 tael (1650); banner soldier 2.28 and officer 3.506 (1733); jeweled saber 5 (Beijing 1736 list, market-based); Ming estimate about 1.04 (undated, about 1568-70 by inference). A market sword sold in a shop: **SILENT** (searched 清代 腰刀 價銀 市價 刀鋪 and 軍器則例 腰刀 每把 工料銀; results were modern auctions).

