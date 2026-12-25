# 487 pass C: diagram#28, the trades by grade (search pass)

Clone: /diagram/.worktrees/coordinator. Archive keys used: 487c-carp (4 batches; the last added only record pages already read), 487c-teach (3 batches), 487c-groom (2 runs, new wordings), 487c-embr (2 runs, new wordings). Archive copies are under /diagram/.specify/source-archive/<hash>/. Pages fetched from the web went through `make source-pages` first. Where that tool could not read a PDF, the PDF was downloaded with curl and converted with pdftotext -layout.

**Two ledger items for the session:**
- The Ueno 2022 PDF and the Ishiyama 2003 PDF were read from direct downloads and are **not archived**. The session should archive them if it cites them.
- My mistake: I recorded `OUTCOME=unreadable` for the Ishiyama 2003 PDF (https://edo-tokyo-museum.repo.nii.ac.jp/record/2000158/files/kenkyu9_23-40.pdf). It was read and it bears (it gives the average pupils per school). Please override that outcome when citing it.

Two-column PDFs (Saito 1995, Hinata 1989, Ueno 2022) were re-extracted with pdftotext -layout, and each column was read on its own. The quotes below are rebuilt from one column only.

---

## 1. Carpenters by grade

### Saito 1995: Edo, 1854, two grades of carpenter's hire
- URL: https://econ-review.ier.hit-u.ac.jp/wp-content/uploads/files/1995/keizaikenkyu4404330.pdf (archived d9/d9a8d821ea4f).
- Date of the evidence: 1854 and 1856. The table itself is the Tokyo Chamber of Commerce's report of 1880, covering 1830-1879.
- 「東京商法会議所の大蔵省商務局宛上申書に附された大工賃金表によると，1854年の相場は上手間料4匁，並手間料3匁7分5厘，飯料1匁2分であったが，大地震の翌年には上手間料45匁，並手間料37匁5分，飯料1匁5分に騰貴した．」
- (translation) "By the carpenters' wage table attached to the Tokyo Chamber of Commerce's report to the Finance Ministry's Commerce Bureau, the market rate in 1854 was 4 monme for the upper hire, 3 monme 7 bu 5 rin for the ordinary hire and 1 monme 2 bu for meal money. In the year after the great earthquake it rose to 45 monme for the upper hire, 37 monme 5 bu for the ordinary, and 1 monme 5 bu for meals."
- In the same passage: the official wage of 1853-1860 was 「飯料込で一律0．125両（銀7匁5分）」 (translation: "meals included, a flat 0.125 ryo [7 monme 5 bu of silver]").
- Measures: the day hire of an Edo carpenter at two grades, 上 (upper) and 並 (ordinary). The upper grade is 1.07 times the ordinary. These are two grades of journeyman hire. They are not master against journeyman.
- Baseline: the Edo laborer of 1850-1859 was paid 0.92 monme (record 0250, Mitsui books; that series barely moved and record 0275 treats such multiples with caution). On it the ordinary hire with meal money (4.95) is about 5.4 laborer-days and the upper hire (5.2) about 5.7. This is my arithmetic. Morisada's own Edo pair (carpenter 5-5.5 monme, tobi laborer 300 mon) gives 1.75-2 times (record 0275).

### Hirai 2007: Myoshinji bathhouse repair, Kyoto, 1835-1837
- URL: https://www.jstage.jst.go.jp/article/jsahj/49/0/49_21/_pdf (archived 4a/4a0b62a25d95). The table was read from the rendered page 7 (page 27 of the journal), table 6.
- Date of the evidence: 1835-1837.
- Table 6, 天保8年（1837）『浴室修覆別牒』における工事費内訳表 (unit: silver monme):
  - 「大工（内子供173人）｜1405｜人｜5224.20」 (translation) "carpenters (of them, apprentices [kodomo] 173 man-days): 1,405 man-days, 5,224.20 monme"
  - 「日傭｜954｜人｜1530.61」 (translation) "day laborers: 954 man-days, 1,530.61 monme"
  - 「棟梁江祝儀｜13.50」 (translation) "gratuity to the master carpenter (toryo): 13.50 monme"
  - 「日傭頭江祝儀｜9.00」 (translation) "gratuity to the head of the day laborers: 9.00 monme"
- From the text: 「承応時の大工手間賃は飯米作料ともで銀一匁八分︑天保時は四匁一分となり」 (translation) "the carpenter's wage, rice allowance and fee together, was 1 monme 8 bu of silver in the Joo era [1652-1655] and 4 monme 1 bu in the Tenpo era."
- Measures: a temple's whole carpentry bill. It counts apprentice man-days inside the carpenters' total and pays the master a separate lump gratuity. My arithmetic:
  - 5,224.20 / 1,405 = 3.72 monme a man-day on average, apprentices included, against the stated 4.1 rate.
  - The site's laborers come to 1.60 a day.
  - The gratuity of 13.5 monme is about 3.3 carpenter-days at 4.1, for a job of 1,405 carpenter-days.
  - 1,232 full carpenter-days × 4.1 = 5,051.2; add 173 apprentice days × 1.0 = 173.0; total 5,224.2, the table's figure exactly. So the bill **implies apprentice (kodomo) days billed at 1 monme**, about a quarter of the 4.1 rate. The paper does not state this; the only 子供 in its text is the table line.
  - The same-site pair: carpenter 4.1 against the site's own day laborer at 1.60 (1,530.61 / 954), **about 2.6 times**.
- Baseline: the Mitsui books paid Kyoto's laborer about 0.95 monme (1830s) and 1.03 (1840s) (record 0250). Record 0275 flags that series' multiples as disputed; the site's own day labor ran higher, at 1.60.

### Hinata 1989: the Nakai carvers of Kaibara, Tanba, 1815-1819 (apprentice pay)
- URL: https://www.jstage.jst.go.jp/article/aijax/396/0/396_KJ00004074727/_pdf/-char/ja (archived f7/f7c2ce96943f). Record 0268 already cites it as hinata-1989-nakai-carvers.
- Date of the evidence: 1777-1819.
- Right column, rebuilt: 「中井氏には「子供」と称する弟子がおり，丈五郎には少なくとも亀之助，岩吉という2人の弟子がいた。文政2年（1819）における「御殿様げんくわん」の工事には，息子権次と，亀之助．岩吉の3人が従事し，1人工当りの単価はそれぞれ2匁5分，1匁8分，1匁7分であった。権次の作料単価が基準の3匁（飯料なし）より低いのは御用作事であったことによるのであろう。そして「子供」の作料は，権次の2匁5分を1人工としたとき，亀之助はその72％，岩吉は68％であった。」
- (translation) "The Nakai had pupils called 'children' (kodomo); Jogoro had at least two, Kamenosuke and Iwakichi. On the work of the lord's entrance hall in Bunsei 2 (1819), his son Gonji, Kamenosuke and Iwakichi worked, at 2 monme 5 bu, 1 monme 8 bu and 1 monme 7 bu a man-day respectively. Gonji's rate was below the standard 3 monme (without meals) presumably because it was the lord's work. And the 'children's' fee, taking Gonji's 2 monme 5 bu as one man-day, was 72% of it for Kamenosuke and 68% for Iwakichi."
- Also from the paper: 「中井氏の作料は3匁で，別に飯料が6分というのが基準の作料であったとみられる」 (translation) "the Nakai's standard fee seems to have been 3 monme, with 6 bu meal money besides."
- Also: 「丹後宮津では安永6年（1777），大工，屋根屋，木挽等の作料は1匁8分に定められている」 (translation) "at Miyazu in Tango in An'ei 6 (1777) the fee of carpenters, roofers, sawyers and the like was fixed at 1 monme 8 bu." It adds that 20-odd carpenters on a merchant's house in 1783 were each paid 1 monme 8 bu.
- Measures: what the client paid per man-day for a master's son and two live-in pupils of a carving-carpenter house (彫物大工). The pupils' days were billed at 68-72% of the son's rate. That the money went to the master's household is my reading; the page does not say who kept it.
- Baseline: the nearest laborer figures are Kyoto's 0.92 monme (1810-1819) and the Kami-Kawarabayashi farm rate of 1.0 (1802-1804) (record 0250). On those, the apprentice rate of 1.7-1.8 is about 1.8-1.9 laborer-days, and the standard master rate of 3.6 with meals about 3.6-3.9.

### Bank of Japan IMES 2017: an Edo carpenter's household, about the Bunsei era
- URL: https://www.imes.boj.or.jp/cm/research/kinken/mod/cm_201703kinsei.pdf (archived f6/f69e09f70dbc).
- Date of the evidence: the passage gives none, but the same budget is dated about the Bunsei era (1818-1830) in records 0262 and 0306.
- 「大工の給料は1日4匁2分、飯米料(食事代)として1匁2分支給された。旧暦の一年354日のうち、正月･節句･風雨で仕事のできない日を合わせて60日ほどは休んだというから、294日働いたとすると、銀1貫587匁6分となる。」
- (translation) "A carpenter's pay was 4 monme 2 bu a day, with 1 monme 2 bu as rice money (meal money). Of the lunar year's 354 days he rested about 60, for New Year, the festivals and wind and rain, so working 294 days he earned 1 kan 587 monme 6 bu of silver."
- Measures: one journeyman's day and his year (about 26 ryo at 60 monme). The text gives his household's outgoings as 1 kan 514 monme.

### Kumehara village rules, Musashi, 1818
- URL: https://www.town.miyashiro.lg.jp/cmsfiles/contents/0000002/2922/okayasukebunsyo.pdf (archived 53/539d0fda2d5b; key miyashiro-kumehara-1698, already cited in records 0255 and 0273).
- Date of the evidence: Bunka 15 (1818).
- 「文化十五年 諸職人規定 … 一、弐百文 大工手間代 一、百八拾文 木挽手間代 一、百八拾文 車力手間代 一、百七拾弐文 鑿手間代 一、百七拾弐文 桶屋手間代」
- (translation) "Bunka 15, rules for the craftsmen: 200 mon, carpenter's wage; 180 mon, sawyer's wage; 180 mon, carter's (sharyoku) wage; 172 mon, chiseler's wage; 172 mon, cooper's wage."
- Measures: a rural day wage set jointly by 39 villages, one grade per trade. No laborer's rate is given in it.

### Morioka domain register of craftsmen, 1849 (stipends of domain-held masters)
- URL: https://komonjokan.net/cgi-bin/komon/kirokukan/kirokukan_view.cgi?mode=details&code_no=80017&class_id=17 (archived 58/58eabedb67d8).
- Date of the evidence: 嘉永二年三月改御支配帳 (1849). The original title is 天保御支配帳.
- Lines under 御作事支配御職人:
  - 「一、百石餘　大工棟梁　美松末治」
  - 「一、三駄弐人扶持　大工棟梁　川村理右衛門」
  - 「一、四駄三人扶持　大工棟梁　徳右衛門」
  - 「一、四両弐人扶持　大工棟梁　木村助五郎」
  - 「一、弐人扶持　大工棟梁　中村半兵衛」
  - 「一、四駄三人扶持　大工小頭　忠八」
  - 「一、壱人扶持　大工小頭　長吉」
  - 「一、八人扶持　江戸大工棟梁　宮坂平助」
- (translation) "100-odd koku, master carpenter Mimatsu Sueji; 3 da [horse-loads of rice] and 2 men's rations, master carpenter Kawamura Riemon; 4 da and 3 rations, master carpenter Tokuemon; 4 ryo and 2 rations, master carpenter Kimura Sukegoro; 2 rations, master carpenter Nakamura Hanbei; 4 da and 3 rations, carpenters' sub-head Chuhachi; 1 ration, sub-head Chokichi; 8 rations, Edo master carpenter Miyasaka Heisuke."
- Measures: a castle town's retaining stipends for master carpenters (toryo) and sub-heads (kogashira). These are retainer stipends, not day wages, and are presumably on top of work fees, which the page does not give. One man's ration is about 1.8 koku a year (record 0017).

### Doolittle 1865: Fuzhou, about 1850-1864
- URL: https://archive.org/download/sociallifeofchin01dool/sociallifeofchin01dool_djvu.txt (archived ce/ce3bd5278564).
- Date of the evidence: the 1850s and early 1860s.
- 「The wages of the common people are low. Carpenters and masons obtain from twenty to thirty cents per day, boarding themselves. Hired men and women, who do coarse work in the fields or in houses as servants, generally receive from four to six dollars per month, and they board themselves. If their employers board them they get from one to three dollars per month.」
- Measures: a Fuzhou carpenter's day, with the same city's unskilled hire beside it. My arithmetic, at 25-30 working days a month: 4-6 dollars a month is about 13-24 cents a day, so 20-30 cents is roughly 0.8 to 2.3 times, about 1.3-1.5 times at the middle of both ranges.

### Gamble 1921: Peking, 1918-1919 (modern; listed, not counted in the verdict)
- URL: https://archive.org/stream/pekingsocialsurv00gambuoft/pekingsocialsurv00gambuoft_djvu.txt (archived 4a/4a15b702c436).
- Date of the evidence: 1918-1919, after the window.
- 「Apprentices do not ordinarily receive the full gild wage as soon as they have completed their apprenticeship, but start in at from 50 cents to $1 a month, and then are gradually paid more and more until they receive the regular gild wages.」
- Also: 「The ordinary worker in Peking receives his room and board and, on the average, from $4.50 to $6.50 a month」
- Also: 「the requirement which most of them have, of a three-year apprenticeship」
- Also: 「The carpenters say that, including contractors, workers, apprentices, wood dealers, etc., there are over 10,000 connected with their gild.」
- The one contractor's cut found: 「The painters receive 65 cents a day, board themselves and have to pay 5 cents to the contractor who furnishes them the work.」 That is about 8%, Peking 1918-1919, outside the verdict.
- The appendix "Gild Wages" table, with its "Olden Time" column, is OCR-scrambled in the archived text, and no carpenter row could be read.

### Reading: carpenters
**ATTESTED ONLY FOR** the journeyman's day and the apprentice as a share of it. No master's own day rate or yearly income was found.
- **Journeyman.** The Edo journeyman's day in the 1850s is attested at two grades of hire, 4 and 3.75 monme plus 1.2 meal money (Saito, 1854). The same day is about 5.4 monme with meals around the Bunsei era (BOJ IMES). In Kyoto it is 4.1 monme in the 1830s (Hirai). Against the same site's own day laborer it is **about 2.6 times** (Myoshinji, 1837: 4.1 against 1.60). Against the Mitsui laborer series it would be 4-6 times, a multiple record 0275 already flags as disputed.
- Wages already in the record, not repeated here: record 0275 (Osaka helpers 236 mon in 1785; Morisada's Edo carpenter 5-5.5 monme against a tobi's 300 mon; Osaka carpenter 3.1 monme without meals); records 0262 and 0259 (Morisada's Osaka carpenter 4 monme 3 bu, with 1 monme 2 bu taken off when the house feeds him); record 0255 (Musashi and Tama carpenters of 1749 and 1818).
- **Apprentice.** The apprentice's day is attested in only two forms:
  - billed by a carving-carpenter master at 68-72% of his son's rate (Kaibara, 1819);
  - counted inside a temple's carpentry man-days (173 of 1,405 at Myoshinji, 1837). The bill's total implies 1 monme a day for them against 4.1 (my arithmetic; not stated).
  No apprentice's keep or yearly pay was found.
- **Master.** The master's earnings above the day rate are attested only as a lump gratuity, 13.5 monme on a 5,224-monme carpentry bill (Myoshinji, 1837), and as domain retaining stipends (Morioka, 1849): most master carpenters hold 2-3 men's rations, some with 3-4 da of rice or 4 ryo; an Edo master holds 8 rations; the head holds 百石餘 (100-odd koku). Sub-heads hold 1-2 rations, one of them 4 da and 3 rations.
- **Years between grades.** Not found in Japan for the window. Gamble's three-year apprenticeship is Peking in 1918.
- **China.** Qing carpenters are attested only as one craftsman grade: Fuzhou 20-30 cents a day in the 1860s (Doolittle), and the 1736 Beijing and 1769 Zhili lists already in record 0275. No guild list with grades within carpentry was found.

---

