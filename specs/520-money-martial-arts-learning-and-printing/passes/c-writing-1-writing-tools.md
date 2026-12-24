# 520 queue C, #61 Q1: writing tools - the search pass

Load this file when: you write or check the question on what an ink stick, a brush and an inkstone cost.
The pass agent's report, saved 2026-12-23; the session's own reading of the page comes first and wins over the report.

## Read again by the session

- **J, pid 2550421 frame 20, on the image: holds.** Low brush 2 fun a pair, before that four pairs to the monme, 5 rin less; fine ink 8 fun a stick, before that the 1-monme kind, 2 fun less (the 分 of 弐分 is written over a corrected character). Frames 19 and 21, on the image: hold too - fine brush 4 fun a pair, as before; middling 3 fun, before that two pairs to the monme; middling ink 6 fun, as before; low ink 4 fun, before that the 5-fun kind, 1 fun less; vermilion 5 fun, as before. No year stands on these three frames: 1812 is the pass agent's inference.
- **A, pid 1909013 frame 22, on the image: holds.** 37 hare-hair brushes 1,480 mon, 12 ink sticks 275 mon, 39 hired women 242 mon. The account itself bears no date: its editor files it under 758 beside a related account and says so on the page.
- **M, pid 1230204 frame 265 (p. 480-481), on the image: holds.** One inkstone 370 mon to Gyokusendo, 1839; one laborer 248 mon, for the Kyoto deputy's son's sight-seeing on the hill. It is a public work already registered: `inari-jinja-shiryo-7-ndl`.
- **R, the Wanping text, in the saved pages: the brush, ink, "inkstone tile" and wage figures quoted hold.**

**The archive search 520c-1 (run 2026-12-23) found one more priced buying: `c-writing-1b-archive-search.md`.**

# The pass agent's report

**ATTESTED** for the brush and the ink stick, by grade: Nara 758-770; Kyoto 1387; Edo 1711-1857; country offices in Kii 1845-52; Beijing about 1590. **The inkstone is thin**: one new stone at Kyoto in 1839, Korean stones of 1811, an office "inkstone tile" at Beijing about 1590, and Suzhou stones in the later 1600s.

How things were read:
- "Image" means I saw the page image. "Machine text" means NDL's OCR only.
- NDL pages were fetched with curl, not `make source-pages`. The files are in `/tmp/l7r-pass/520c-q1-ocr/`: `im_<pid>_<frame>.jpg` for images, `<pid>.txt` for the OCR of the book.
- Fetch hooks added lines to `research/source-attempts.jsonl` in pages10. I edited nothing else.
- Silver units: 1 匁 (monme) = 10 分 (fun). 1 両 (tael) = 10 錢 (qian) = 100 分 (fen).
- A pair (対) is two brushes; that is my reading.

## 1. Sources

### Japan before 1603

**A. 大日本古文書 vol. 14** (1921). Accounts of the scripture-copying office, Nara, 758 (天平宝字2). Edited account book. https://dl.ndl.go.jp/pid/1909013/1/22, also /1/19 and /1/20. Image (`dk14_19.jpg`, `dk14_20.jpg`, `dk14_22.jpg`).
- "一貫四百八十文 菟毛筆卅七管直料 / 二百七十五文 墨十二廷直料 / … 二百卌二文 雇女卅九人功料"
- "1,480 mon, 37 hare-hair brushes; 275 mon, 12 sticks of ink; 242 mon, pay of 39 hired women" (translation).
- That is 40 mon a brush, about 23 a stick, and about 6 a woman's day.
- Frame 20 has "百五十文墨六廷直" (150 mon for 6 sticks, 25 each) and "卅文筆一管直" (30 mon, 1 brush).
- Frame 19 has women at "別七文 … 別六文 … 別五文" (7, 6 and 5 mon each).

**B. 日本経済史 vol. 8** (1920), price table quoting older documents. https://dl.ndl.go.jp/pid/930917/1/101, /102, /104. Image. Scholarship over primary documents.
- 761 (frame 101): "風墨二十挺直三十文 中墨二挺直二十文 鹿毛筆六管直十二文". "20 'wind' ink sticks 30 mon; 2 middling sticks 20 mon; 6 deer-hair brushes 12 mon" (translation). That is 1.5 mon, 10 mon and 2 mon each. The sense of 風墨 is unsure.
- 762 (frame 101): "菟毛筆十四管直五百六十文 別四十文 鹿毛筆十管直十文 別一文 墨十三挺直三百九十文 挺別三十文 雇夫七十三人功六百九十二文". "14 hare brushes 560 mon, 40 each; 10 deer-hair brushes 10 mon, 1 each; 13 ink sticks 390 mon, 30 each; 73 hired men 692 mon" (translation). The men's rates run 7 to 15 mon.
- 770 (frame 102): "菟毛筆八十一管直廿八貫三百五十文 管別三百五十文 鹿毛筆五十六管直六百五十文 …十管別十三文". "81 hare brushes, 350 mon each; 56 deer-hair brushes 650 mon, … ten at 13 mon each" (translation).
- 1387 (嘉慶元, frame 104, citing 寳泉院日記): "八月十三日 墨一挺代二十四文 筆一管代十八文". "1 ink stick 24 mon, 1 brush 18 mon" (translation).
- Nearest wage: 1367, "人夫三人代二十四文", 3 laborers 24 mon.

**C. 東大寺物価食功** (Kashiwagi's notebook). https://dl.ndl.go.jp/pid/2552103/1/19, /24, /26. Machine text only.
- "狸毛筆一首四十文", a 狸 (raccoon-dog) hair brush, 40 mon.
- "四十文硯料陶宛十合へ別四文", 773 (宝亀4), "40 mon, ten lidded pottery bowls for use as inkstones, 4 mon each" (translation).
- This is the only inkstone price found before 1603. Check the image first.

**D. 鹿苑日録 vol. 2**, diary of a Kyoto Zen abbot, 1540 (天文9). https://dl.ndl.go.jp/pid/1921048/1/45. Machine text.
- "筆傳持筆五對來。與一百錢也", "Fude-den brought five pairs of brushes; I gave 100 coins" (translation).
- This is a New Year gift and return, not a price. 臥雲日件録 (pid 769659, frame 8, mid-1400s) has the same kind of exchange: 200 coins for five pairs of white-hair brushes.

### Japan 1600s

**E. 葦手物語抄本** (1922), an antiquary's notes quoting an account of 1619 (元和5) for a lord's young son, later lord of Miyoshi. Aki or Kii. https://dl.ndl.go.jp/pid/965539/1/10. Image.
- "二月廿四日 一三十五文 又六樣御手習筆二對墨二丁の代 / 五月一日 一三十文 又六樣御せつた一足"
- "35 mon, two pairs of writing-practice brushes and two ink sticks for Lord Mataroku; 30 mon, one pair of his leather-soled sandals" (translation).
- One sum for four brushes and two sticks, second-hand ("a certain person says"). No wage.

### Japan 1700s

**F. 伊勢町元享間記**, Edo ward meeting accounts, in 鼠璞十種 2 (1916). https://dl.ndl.go.jp/pid/1767733/1/221 and /234. Image.
- 1711: "一、五分 筆一對 … 一、二匁五分 日やう一人". "One pair of brushes, 5 fun; one day laborer, 2 monme 5 fun" (translation).
- 1715: "一、三十二文 筆一對代 一、三百文 人足二人". "One pair 32 mon; two laborers 300 mon" (translation).
- Later years run 30 to 38 mon (machine text).

**G. 南撰要類集 1**, Edo magistrates' file, 1787 (天明7). https://dl.ndl.go.jp/pid/2550410/1/66. Image.
- "此筆代銀壱匁ニ付三対 … 此墨壱挺ニ付代銀五分". "These brushes, three pairs for 1 monme; this ink, 5 fun a stick" (translation).
- Same file, the jail (frame 69, machine text): 240 pairs at 60 monme (2.5 fun a pair) and 120 sticks at 78 monme (6.5 fun each).

**H. 勘定請帳 1**, accounts of the Honjo office, Edo, 1788. https://dl.ndl.go.jp/pid/2548339/1/23. Image.
- "筆弐拾七対 代銀六匁七分五厘 但壱対ニ付弐分五厘ツヽ / 墨四挺 代銀四匁 但壱挺ニ付壱匁ツヽ / 朱墨弐挺 … 弐匁六分ツヽ"
- "27 pairs of brushes at 2.5 fun a pair; 4 ink sticks at 1 monme; 2 vermilion sticks at 2.6 monme" (translation).

**I. 出水一件 42**, Edo flood costs, 1793. https://dl.ndl.go.jp/pid/2548482/1/6. Image.
- "筆八対壱対ニ付代四分弐厘宛 墨壱挺代壱匁", and for the men "壱人ニ付昼夜ニ而銀弐匁ツヽ".
- "8 pairs at 4.2 fun; one ink stick 1 monme; each man, day and night, 2 monme" (translation).

### Japan 1800-1868

**J. 南撰要類集 第四下** (best source). The Edo magistrates' purchase prices from the dealer 駿河屋儀兵衛 (given name uncertain; check the image). https://dl.ndl.go.jp/pid/2550421/1/19 to /21. Image. Date: "申三月" (year of the monkey, third month), which I read as 1812 from the officials named and the "文化九申年" heading later in the volume.

| Grade | New price | Before (red ink) |
|---|---|---|
| 上筆 (fine), a pair | 4 fun | the same |
| 中筆 (middling), a pair | 3 fun | 5 fun (2 pairs to the monme) |
| 下筆 (low), a pair | 2 fun | 2.5 fun (4 pairs to the monme) |
| 上墨 (fine), a stick | 8 fun | 1 monme |
| 中墨 (middling), a stick | 6 fun | the same |
| 下墨 (low), a stick | 4 fun | 5 fun |
| 朱 (vermilion), a stick | 5 fun | the same |

- "一上墨壱挺ニ付 代銀八分 … 是迄壱匁形渡し候ケ所江渡し 弐分減". "Fine ink, 8 fun a stick … for the offices given the 1-monme kind until now; 2 fun less" (translation).
- These are cut prices, put out to bid under an economy order. "弐分減" is written over a correction.

**K. 東京市史稿 変災編 3**, Edo relief-hut account, winter 1836-37. https://dl.ndl.go.jp/pid/1915649/1/454. Image.
- "筆五十對 此代錢壹貫三百七十貳文 壹匁ニ付四對もの / 墨七挺 此代錢六百十五文 墨壹挺ニ付八分もの". "50 pairs, 1,372 mon, the four-pairs-to-a-monme kind; 7 ink sticks, 615 mon, the 8-fun kind" (translation). That is about 27 mon a pair and 88 a stick.
- Laborer: "壹人錢三百三十文", 330 mon for day and night.

**L. 玉川上水留 57**, Edo waterworks, 1856. https://dl.ndl.go.jp/pid/2587392/1/29. Image.
- "筆拾対 代銀六匁 但壱対ニ付銀六分 / 墨八挺 代銀八匁 但壱挺ニ付銀壱匁". "10 pairs at 6 fun; 8 ink sticks at 1 monme" (translation).
- Same job (frame 50, machine text): 29 laborers 87 monme (3 each); 13 carpenters 52 monme (4 each).
- The same prices recur in 1857-58 (pid 2587414, frame 87, machine text).

**M. 稲荷神社史料 7**, Fushimi Inari shrine accounts, Kyoto, 1839. https://dl.ndl.go.jp/pid/1230204/1/265. Image.
- "一同三百七拾文 右、神樂所參籠用硯石壹面代、 玉泉堂". "370 mon, one inkstone for the retreat at the sacred-dance hall, to Gyokusendo" (translation).
- Same page: "錢貳百四拾八文 … 人足壹人代", one laborer 248 mon.
- 1835 (frame 229, machine text): "貳拾四文 墨壹挺代", one ink stick 24 mon.

**N. 和歌山県日高郡誌**, yearly allowances of the domain's trading offices in the country. https://dl.ndl.go.jp/pid/978627/1/398. Image.
- 1845: "此筆二十對 但一對三分二厘", 20 pairs at 3.2 fun.
- 1852, Mio: "此墨十丁 但一丁二分五厘 … 此筆十對 但一對二分四厘", 10 ink sticks at 2.5 fun and 10 pairs at 2.4 fun (translations).

**O. 近世地方経済史料 6**, supplies for pasture guards at Usu and Abuta, Ezo, around 1858. https://dl.ndl.go.jp/pid/1171214/1/47. Image.
- "筆拾本代一本に付四拾文宛、墨二挺代一挺に付百文宛". "10 brushes at 40 mon each; 2 ink sticks at 100 mon each" (translation).

**P. 朝陽館漫筆**, "高麗太物定價" (set prices of Korean goods), from the Korean embassy at Tsushima, 1811. https://dl.ndl.go.jp/pid/1194331/1/88. Image.
- "色抽筆一本代百五十文 一、硯石一面代貳貫五百文 一、同上品代金貳分也 一、墨一丁代四百三拾文". "One brush 150 mon; one inkstone 2,500 mon; the same, better quality, 2 bu of gold; one ink stick 430 mon" (translation).
- Imported goods, so not an ordinary shop's price.

**Q. Household account, 1857** (安政4), in 大日本維新史料 3-6. https://dl.ndl.go.jp/pid/1114663/1/106. Machine text. "眞書筆貳本 代七拾貳文", 2 fine-script brushes 72 mon.

### China, Ming

**R. 沈榜 《宛署杂记》** (1593), county accounts, Beijing. https://daizhige.org/%E5%8F%B2%E8%97%8F/%E5%9C%B0%E7%90%86/%E5%AE%9B%E7%BD%B2%E6%9D%82%E8%AE%B0.html. Web transcription; saved at `/tmp/l7r-pass/520c-q1-wanshu/01-daizhige.org.pN.txt`.
- p5: "金墨六锭，价一钱八分；… 本笔六枝，价六分；大笔五枝，价五分；小笔十枝，价五分". Gilt ink 3 fen a stick; memorial and large brushes 1 fen each; small brushes 0.5 fen (translation).
- p6: "攒毫笔五十枝，每枝五分；好墨二斤，价一两二钱；烟墨十斤，价三两". Gathered-hair brushes 5 fen each; good ink 0.6 tael a jin; soot ink 0.3 tael a jin (translation).
- p6: "川毫笔三十枝，银九钱", 3 fen each. Also "兔毫笔二十枝，银四钱", 2 fen each, and "好墨一斤，计二十锭，银三钱", a jin of good ink is 20 sticks, 3 qian, so 1.5 fen a stick (translation).
- p7: "徽墨一锭，价二分", a stick of Huizhou ink 2 fen. "笔六十三枝，价一两二钱六分；墨三十一锭半，价九钱四分五厘", 2 fen a brush and 3 fen a stick.
- p4: "砚瓦二个，银壹钱陆分", two "inkstone tiles" at 8 fen each. **Trap:** "铁灸砚" and "炙砚" are warming stands, not inkstones.
- Wages (p6): bookbinders "每名每日工食银七分", 7 fen a day; shed builders "每日每名工食银五分", 5 fen.

**S. 謝肇淛 《五雜俎》 ch. 12**, scholar's notebook, late Ming (the 1610s from memory). https://zh.wikisource.org/wiki/五雜俎/卷12. Saved at `/tmp/l7r-pass/520c-q1-ws/五雜俎_卷12.txt` (API text).
- "今方、程二家墨，上者亦須白金一斤，易墨三斤 … 自造青麟髓，價又倍之。近日潘方凱造開天容墨，又倍之"
- "Of the Fang and Cheng houses' ink today, the best takes one jin of silver for three jin of ink … 'Green Unicorn Marrow' doubled the price; lately Pan Fangkai's 'Opening Heaven's Face' doubled it again" (translation).
- That is about 5.3, 10.7 and 21.3 taels a jin. Goat-hair brushes are only called "賤而易置", cheap and easy to replace.

**T. 沈德符 《飛鳧語略》**, late Ming collector's talk (same folder). Luo Longwen's ink: "即一兩博馬蹄一斤，亦未必得眞者", "even one liang against a jin of horse-hoof silver may not get a true one" (translation). An antique price.

### China, Qing

**U. 葉夢珠 《閱世編》**, Songjiang notebook, later 1600s. https://zh.wikisource.org/wiki/閱世編. Saved at `/tmp/l7r-pass/520c-q1-yueshi/`.
- On stones from Mt Guanyin at Suzhou: "初出時…假充古硯，人以重價購之，幾與端硯等。其後…價遂日賤…每方所值不過二三錢而已"
- "At first … passed off as antiques, bought dear, nearly level with Duan stones; later … cheaper by the day … each worth no more than 2 or 3 qian" (translation).

**V. 震鈞 《天咫偶聞》 ch. 7**, Beijing notebook, on the Guangxu years (1875 on). https://zh.wikisource.org/wiki/天咫偶聞/卷七. Saved in `/tmp/l7r-pass/520c-q1-ws/`.
- "光緒初，殿廷考試，皆尚明墨…价十餘换 … 新制松烟亦居然入用，价則寻常而已 … 墨合盛行，端硯日贱。宋代舊坑，不逾十金"
- "Early in Guangxu all wanted Ming ink for the palace examinations … over ten times its weight in silver … new pine-soot ink came into use at quite ordinary prices … with ink boxes in fashion Duan stones fell daily; Song old-pit stones, no more than ten taels" (translation; 換 as "times its weight" is my reading).

## 2. Reading per item

| | Ink stick | Brush | Inkstone |
|---|---|---|---|
| Japan before 1603 | 23-30 mon at Nara, 758-762; 24 mon in 1387 | Hare hair 30-40 mon, deer hair 1-2 mon; 18 mon in 1387 | Only pottery bowls at 4 mon (773, unverified) |
| Japan 1600s | Joint price only: 2 sticks and 4 brushes, 35 mon (1619) | As left | **SILENT** |
| Japan 1700s | Edo, 0.5-1 monme | Edo, 2.5-5 fun a pair, about 30-38 mon | **SILENT** |
| Japan 1800-68, town | Edo, 0.4 / 0.6 / 0.8 monme by grade; 1 monme by 1856; 24 mon at Kyoto in 1835 | Edo, 2 / 3 / 4 fun a pair; 6 fun by 1856 | 370 mon, Kyoto 1839 |
| Japan 1800-68, country | 2.5 fun (Kii 1852); 100 mon (Ezo) | 2.4-3.2 fun a pair (Kii); 40 mon each (Ezo) | **SILENT** |
| China, Ming | Beijing, 1.5-3 fen a stick; famous makers 5-21 taels a jin | Beijing, 0.5-5 fen | 8 fen for the "tile"; no price for a real stone |
| China, Qing | Only Ming ink at 10 times its weight; new ink unpriced | **SILENT** | Suzhou, 2-3 qian; old Duan, up to 10 taels |

Against a day's pay:
- **Nara, 758-762:** a hare-hair brush cost about 4 days or more of a hired man's pay, and an ink stick about 3.
- **Edo, 1711-1856:** a pair of brushes cost about a fifth of a laborer's day, and an ink stick a third to a half.
- **Kyoto, 1839:** a plain inkstone cost about a day and a half.
- **Beijing, about 1590:** an ordinary brush cost a seventh to a fifth of a craftsman's day, and an ink stick up to about half.

Chinese country prices are SILENT in both dynasties. No Japanese maker's price (Kobaien, Akama, Ogatsu, Takashima) turned up.

**Best sources, ranked:** J, L, K, R, A and B, M, F, N, U, S, E, P.

## 3. Traps

- **Nara coin:** the hare-hair brush goes from 40 mon in 762 to 350 in 770. The record already notes the new coin of 760, set at ten old, so compare within one year only.
- **Fine is not the same as costly:** the Edo grades are office supply, all cheap. The real luxury ink is in S, T and V.
- **By weight or by stick:** the Beijing "好墨" is 0.3 tael a jin in one entry and 0.6 in another.
- **1387:** NDL's machine text runs the columns together; the page image ties the price to 寳泉院日記.
- **"東製石筆"** at 1.25 monme (pid 2588126) is a slate or stone pencil, not a brush.

## 4. Not read, or silent

- **物価書上, pids 2587571 to 2587574, all four volumes:** the machine text has no brush, ink or inkstone return. The one "湖筆" (vol. pid 2587574, frame 17) looks like a misreading.
- **諸問屋再興調, pid 2548713:** the same. Its "筆" entries are misread tools or letter openings. The set's other volumes were not opened.
- **Oishi 1966:** not re-read for this question.
- **五雜俎 page:** `make source-pages` was refused (HTTP 429); I read the API text instead.

## 5. Leads not followed

- 両溜書留 (pids 2588263, 2588264) and 月並入用勘定帳 (pid 2548389): monthly Edo purchases of brushes and ink.
- 町入用書上 (pid 2587564, frame 36): a ward's brushes and ink.
- 周防国風土記 (pids 2560876 to 2560885): "墨筆硯代" per household, 0.3 to 1.1 monme, a country figure.
- 算経九章 (pid 3510690): a textbook sum with ink at 30 mon a stick.
- 工部厂库须知, 廣東新語 beyond ch. 5, Williams's *Commercial Guide*, and Bin Wang's article on the Canton trade in artists' materials: not read.
