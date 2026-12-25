# Handoff - feature 515, queue b (diagram#53), part 2

The first part, `qb-handoff.md`, holds sessions S3 and S3b.

## Session S3c (2026-12-23): five more sources; no question split, no continuation

SECTIONS CHANGED:
- SECTION=0490/what-did-lamp-oil-cost (h3 lamp-oil-edo-shops, lamp-oil-towns-country, lamp-oil-china; under the 20,000-byte cap by `make question-sizes`)
- SECTION=0501/how-long-did-lamp-oil-burn (h3 lamp-oil-nights, lamp-oil-hours)
- SECTION=0506/how-did-lamp-oils-compare-in-price (h3 fish-oil-price, dearer-oils-price)
- SECTION=0491/what-did-candles-cost-who-burned-them-and-how-did-they-compare-with-oil (h3 candle-users, candles-china)

VERDICTS (new, or in place of S3's and S3b's; every SILENT stays PROVISIONAL):
- Q1 oil before 1603: a price ATTESTED ONLY FOR 762 (63.5 mon a sho, sold; 9.4 sho of rice; 6.4 days of the 10 mon a petition of that year reckons for a man-day, rice besides) and for 889-898 (50 mon in five provinces, 80 in Iyo, 100 in Tosa: values set on goods due to Todai-ji). Kind and use are not said, so lamp oil BY NAME before 1700 stays SILENT (0490).
- Q1 a city block's light: ATTESTED ONLY FOR Akasaka Omote-Denmacho 1-chome, Edo, 1867: lamp oil about 5,000 mon in the 9th month and 5,400 in the 10th, candles 3,800 and 5,000. No quantity (0490, 0491).
- Outside the window: Fukagawa, 1st and 2nd months of 1870, 7 go of oil a month at 3,648 and 3,736 mon (0490).
- Q1 nights a sho: now ATTESTED also for an imperial consort's household at Kyoto, undated: 1 sho 5 go a room a month, 20 nights a sho; that it was for lamps is not said (0501).
- Q1 hours: a period text still SILENT. A dealer's trial of 2025, two rush wicks, canola with olive: 65 hours a go. Rapeseed oil alone in a dish stays SILENT (0501).
- Q1 rapeseed oil by name in China: a price SILENT; that it rose and fell with pork ATTESTED ONLY FOR Songjiang, late 1600s (0490).
- Q2 candles in China, 1800s: ATTESTED ONLY FOR one month's outlay of a Qimen household, 2nd month 1802, 5,830 cash, no quantity (0491). A candle's price there: SILENT.

GRID, new cells: 0490 762, 889-898, Edo 1867 by the block, 1870. Still empty: 899-1709 but for 0286's unnamed oil of 1620-1650, all villages (money), China's 1800s. 0491 China 1802 (a sum only); before 1616 still empty.

WHERE THE BRIEF OR THE MACHINE TEXT READ WRONG:
- Todai-ji, frame 31: 9,959 mon is the sutra office's sundry costs, the next line. The oil, 3 to 7 sho 3 go (37.3 sho), is 2,369 mon. Its seven receipts add exactly to the stated total. It is SOLD, not bought.
- Frame 84 of 2592941 names no 1746, and none was found on frames 85-92. The lady is 近衛家常君御方, 常 probable, and not 市君: 常君 was the former name of Konoe Hisako, consort 1716 to 1720 (Japanese Wikipedia, the reader's find). An inference, kept in a comment and out of the prose.
- The 5 kan and a digit of 1867 is 5,001: 壱 is confirmed against the return's total on frame 45. That total reckons 9,000 mon to the ryo, so the days are 25 (oil) and 19 (candles) of Mitsui's laborer. No building laborer's wage of 1867 is known.
- 2587565 is of 1870: 去巳, last year the snake, and block elders of a kind first appointed in 1869.
- The Yotsuya print runs a month's 1 sho and a night's 3 shaku 3 sai into "1 sho 4 go 3 shaku 3 sai". The manuscript is followed.
- NDL 1175195, p. 66: "oil" and "perilla water" were two names for two oils in that month; whether "perilla water oil" is one oil or two stays open.

CANON BESIDE THE HISTORY: as S3's section; nothing new, no contradiction.

SEARCHES: archive searches 515c-1 (0490, 0501, 0506) and 515c-2 (0491) both OWED: launch.md read "HOLD: ON" here and on staging. The hits stand as S3 sorted them. Web, one search each: the palace women's oil register, Toji and Oyamazaki: no price.

NEW KEYS (five): machi-nyuyo-kakiage-ndl, kinri-gosho-goyo-nikki-ndl-2592941, yotsuya-kushi-1934-ndl-1235783, todaiji-bukka-shokko-ndl-2552103, sugita-sekizai-tomyo-2025.

IMPLEMENTATION-CHECK LINES: S3's and S3b's four stand unchanged (the grep run again: no code decides a price).

CHECKS RUN: source-reader, five agents, on the sixteen new or changed notes and the sums, each scan on its image: every quoted passage READ. 27 EDIT blocks applied by `make apply-edits`; one not taken (a second wording of 0490's rice comparison). By hand after them: frames 45 and 46 of 2587562 (read by the reader and by this session), 0491's 19 days, and two stored originals. Recorded for all four questions. `make record`, `make glossary`, `question-sizes` (none over) and `money-candidates CHECK=1` (0 owed) pass.

CHECKS OWED (C2): quote-check, record-format and intro-check on 0490, 0491, 0501, 0506; source-applicability on S3's ten entries, tiangong-kaiwu-gaoye, S3b's ten and these five; translation-check on every pair.

SCANS (archive row's hash, then pid/frame; no text layer, so `make quote-verbatim` cannot find them):
- 2587562: e9e937a23bad /42, 7487707843bb /43, 07e95179a609 /45, b6da3f215238 /46. 2587565: 70746cfc0da6 /32, c1a534b4b873 /33, 25096ff09758 /34, b6effb5b851c /35.
- 2552103: c73c9828629e /26, c20c4f89183f /27, f108cc5a9ebf /28, d14e0a21d44c /29, 394fdedc07a6 /31, 7d7c9eda05f0 /32.
- 2592941: eb45deb15163 /88, 05679720dc07 /91. 1235783: 67b3f25cea35 /236. 2548853: 6aa28639cfe7 /76. 1175195: cd130ba5e6eb /40.
- Text: dd6db2b34a74 (the dealer's post), bb920550231c (Xiong 2015, Table 3, p. 207).

LEADS NOT FOLLOWED: Toji hyakugo monjo WEB, pages 134 and 403 (403 Forbidden to every automated request; on the download list for the GM). Shirin 60-4 (its address served a web page, not the PDF). Earlier papers of 2552103 beyond frame 35, not read.

FOR THE MERGE:
- S3's and S3b's lists stand. ye-mengzhu-yueshibian and xiong-2015-qimen-household were held by no other page tree and have their `Used for:` words already.
- specs/413's backfill.md: both sides of a merge add lines at its end; keep both (done here for develop's).
WAITS ON: none; the two archive searches wait on launch.md's HOLD.
FOR A CORRECTION TASK: none.
## Session S4 (2026-12-23): lanterns, braziers and fire-making; two new questions, one line added to 0490
SECTIONS CHANGED:
- SECTION=0519/what-did-a-lantern-cost (new; h3 lantern-edo-1842, lantern-repaper, lantern-offices, lantern-other-towns, lantern-andon, lantern-stone, lantern-china)
- SECTION=0520/what-did-a-brazier-cost-and-the-means-of-making-fire (new; h3 brazier-clay, brazier-box, brazier-other, fire-making, brazier-china)
- SECTION=0490/what-did-lamp-oil-cost (h3 lamp-oil-japan-periods: one line, the magistrates' contract of 1812, 3.5 monme a sho)
VERDICTS (every SILENT is PROVISIONAL):
- Q3 paper hand lantern: ATTESTED for Edo, 1790-1868, and Sakai, 1842; single purchases ATTESTED ONLY FOR Tokuyama 1856-1861; new paper alone, Dazaifu 1865. Edo 1842, plain, 120 mon hung, 160 on a bamboo bow (8th month). Before 1790 SILENT (0519).
- Q3 andon: a shop's price ATTESTED ONLY FOR Sakai 1842 (7 to 11 monme, cut to 5.6 to 8.8); an embassy's 1764, a fire's 1772, a militia's 1868, exiles' 1865. A poor household's SILENT (0519).
- Q3 small stone garden lantern: SILENT. Beside it a pair for a shrine (0269), a sum without a number (Tango 1832), a legal ceiling (1842) (0519).
- Q4 brazier, plain: a clay "guard-post brazier" (a kind of small warmer, not one bought for a post) ATTESTED for Edo 1842 (14 and 8 mon); box braziers ATTESTED ONLY FOR offices, an embassy and exiles, 1764-1865 (2.28 to 53.5 monme). Before 1603 SILENT; the 1600s WAITING (below). Fine: ATTESTED ONLY FOR Dazaifu 1865, 10.5 monme with tongs; bronze, lacquer, porcelain SILENT (0520).
- Q4 flint, steel, tinder: ATTESTED for Sakai 1842 (3, 20, 10 mon; kindling 10); kindling also Edo 1842; a tinderbox 1868; a steel "of Yoshii" (a place, not a maker) 1862. Before 1800 SILENT (0520).
- China, both: Beijing's official rates of 1736, a handbook's of 1615, Wanping's purchases and hire of the late 1500s (its braziers, for an execution, are undated in a book of 1593). Flint, steel and tinder, and any shop's price, SILENT.
GRID, still empty: Q3 all before 1764, any village but for Tango's sum. Q4 the 1700s before 1764, any village (Suo below fills one), any shop's price for a wooden or metal brazier.
WHERE THE BRIEF, THE PASS OR THE MACHINE TEXT READ WRONG:
- Tokuyama's small lantern is of 1859, not 1860. 小提燭 at 54 mon (1860) is probably candles: left out.
- The gaol brazier of 1834 has no drawers; they belong to the next item, a document box. The burned one was copper-lined (frame 33), though the note of 1829 that prices it, about 17 monme, plans an iron liner (frame 57, a price the pass missed); the new one has an iron liner. The wood is one character not surely read: 桐 by machine text on 57, 樅 as likely on the image.
- The 5.877 monme a day of 1868 is headed 賄料, meal money: no wage, so no days from it.
- Narumi, 1764: the pass missed boatmen at 148 mon a day (frame 137). It is a rate paid IN to a boat office, not a wage received, and 0519 and 0520 say so. The embassy's goods were SENT to the town, not bought there.
- The waterworks bill (2587495) is dated 1865, 3rd month 29th, on frame 73; its estimate is of the 12th month before.
- 0519's guard posts (2588427) are contractors' ESTIMATES, not bills.
- Dazaifu's 上火鉢 are FINE braziers (上なら茶碗 on the same page).
- The rider's lantern of 1842: 9.2 monme in Oishi, 4.2 in the manuscript (2587573, frame 28). Both given.
- Oishi's other returns (lead 1): no andon, bronze brazier or steel.
- The gaol book 2548389 is probably of 1867, not 1831: the label says 慶應, and its rice line (frame 108) fits.
CANON BESIDE THE HISTORY (`/host-l7r-repo/setting/l7r.md`): nothing contradicts it.
- Q3: 5677 "The most common lantern is the hexagonal firebox with two openings and carvings of deer"; 5679 snow-viewing and hanging lanterns; 5675 and 5693 a garden's lanterns at night; 7349 masonry "covering shrine foundations, lanterns, steps and walls"; 1497 dancing "under paper lanterns" at Obon; 4359 a temple's team that "couldn't afford the cost of the candles and lanterns". The stone pair priced is in 0269, which 0268 names. E0404, "an ordinary paper hand lantern", 5-20 sen: the history has 1.2 to 1.6 days of a poor laborer for a plain one, 0.4 to 0.5 of a tobi's.
- Q4: 3236 "the decorative leg of a brazier in his room"; 7329 charcoal, the Temples of Bishamon and Hotei; 7359 Hotei's "charcoal, candles, opium, sake, tea, and pottery". The ledger's charcoal is lines 227-234 (`charcoal-bag`, 1-2 sen, "a day or two of a brazier").
SEARCHES: archive searches 515d-1 (0519) and 515d-2 (0520) both OWED: launch.md read "HOLD: ON" here and on staging. The brief's hits, sorted:
- Price or hire, linked by file: 0269, 0387, 0391. Named in the brief, no price of its own: 0268, 0270 (hanging metal: none found), 0416 (within an undertaker's hire).
- Lanterns without a price: 0103, 0104, 0132, 0171, 0184, 0215, 0222, 0225, 0233, 0388. The word only, another matter: 0076, 0257, 0278, 0302 (a festival), 0360. New since the brief: 0491, 0501.
- Q4: 0171 (no price), 0323 (flints carried to Korea, no price).
NEW KEYS (ten): kanjo-ukecho-1790-ndl-2548339, choho-kaisei-1868-ndl-2571811, chita-gunshi-2-ndl-978747, gokyo-taizai-kiroku-ndl-1917615, nansen-yoruishu-1812-ndl-2550421, sanseiroku-furoku-ndl-2599411, nenban-toriatsukai-7-ndl-2572008, kaya-choshi-ndl-1225091, bukka-kakiage-ndl-2587573, suido-fushin-ndl-2587495. Shared entries changed: oishi-1966-tenpo13-bukka-kakiage, shichu-torishimari-ndl-2588427, bakin-nikki-sho-1911-ndl-888927, shen-bang-wanshu-zaji.
IMPLEMENTATION-CHECK LINES:
- 0519: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'lantern|chochin|andon' l7r pool (the grep finds garden and court lanterns drawn, and pool notes; none decides a price)
- 0520: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'brazier|hibachi|tinder' l7r pool (the grep finds only the glossary's Imado ware)
FOR THE MERGE:
- `suo-fudoki-ndl-2560879` (pages2, 46610): NDL 2560879, frame 64, read on the image, about 1842: a survey's allowance for the 448 houses of Oki-Kamuro: 「火口角石代軒別三分七り宛」, tinder and flint 0.37 monme a house, 165.76 in all; 「付木小把 ... 軒別四把 ... 壱把ニ付壱分七厘」, kindling, four small bundles a house at 0.17 each. The domain's paper silver (0437). For 0520, h3 fire-making. A rate times a count, not what a house was seen to spend.
- `suo-fudoki-ndl-2560865` (pages2): frame 47, the pass's reading: 150 large bundles of kindling made and sold at 0.8. For 0520.
- `watanabe-onomatsu-ndl-980789` (pages2): Akita, 1850, frame 107, the pass's reading: an andon 3.5 kanmon, a basket lantern 1.5, tongs 125 mon a pair, a laborer 1 kanmon WITH food, itself some 1.45 kanmon by the same bill. For 0519 (lantern-andon, lantern-other-towns) and 0520.
- Words for entries other trees hold. `sakai-nesage-1842-ndl` (pages), Used for: "what paper lanterns, standing lamps and the means of making fire sold for in Sakai in 1842, beside its laborers' pay"; frames 35, 51, 52. `shoshiki-shirabe-16-ndl-2548856` (pages), Used for: "what kindling and Imado ware sold for in Edo in 1842"; frames 163, 166. `wagaie-wagahan-ndl-950887` (pages2), Used for: "what a small lantern, a rider's lantern and a fire steel cost a samurai household, 1856-1862"; frames 95, 96, 124, 125, 132. `daqing-huidian-zeli-130` (pages2), Used for: "the Qing rate for an iron brazier by weight". `gao-shouxian-jiuqing-wuliao` (never edited by a queue), Used for: "Beijing's lantern, lampstand, brazier and kindling prices in 1736, with a brazier of 1615".
WAITS ON:
- `chikkyo-yohitsu-ndl` (pages, feature 514), NDL 1920647, frame 201: five EARTHEN braziers of 1666, 1 shaku 2 sun square, 1.2 monme each; cypress boxes to set them in, 3 each, so 4.2 boxed; a trivet 1.5, tongs 0.8. The account's bookbinder had 5.5 a day (frame 200). No Edo laborer's wage of the 1600s: Tsuyama's of 1665, 1 monme (0276), and Edo's 1.75 of 1710-1716 (0250), both named. For 0520, before Narumi's.
- `edo-gaol-accounts-ndl` (queue A), NDL 2548389: Edo's gaol, 1867 (see above: name the doubt), thirty round lanterns at 5 monme, fifteen re-papered at 2 (frames 106-107): 4.2 and 1.7 days of 0250's 1.18. The magistrates' offices' part, by machine text (frames 34, 36, 48): round 5.5, box 8.3, new paper 2.4 and 1.5. NDL 2548391, frame 135, machine text: round 5.25, new paper 2.2, box 8.3. For 0519, h3 lantern-offices.
- Feature 507's question with a re-papering at 1.2 monme (a story's list of about 1699; its pass `c2-services-2-barbers-baths-small-trades-2.md`, S71): not in this tree. Once it stands, 0519's "before 1790" line names it by file.
FOR A CORRECTION TASK: none found.
NOT WRITTEN: item 3 (what light cost elsewhere): its source was not read this session. On the continuation, with NDL 2540722, 754978, 994202, 1171252 and leads 2-8.
CHECKS RUN: source-reader, six agents, every note of 0519 and 0520 and 0490's new one, each scan on its image. Every numeral held. 0519: 7 notes READ (three sentences contradicted); 13 notes, 10 READ, 3 CONTRADICTED; 15 claims, 14 READ, 1 CONTRADICTED. 0520: 18 notes, 14 READ, 4 CONTRADICTED in part; 5 notes, 4 READ, 1 CONTRADICTED. 0490: 5 READ, 1 CONTRADICTED ("oil dealer"). All corrected: 101 EDIT blocks applied by `make apply-edits`, none refused; no reader has read the corrected words. Recorded for the three questions; 0490's record also stamps its 44 older notes, which S3 to S3c's readers read, not this one. After the edits: `make record`, `make glossary`, `question-sizes` (none over), `money-candidates CHECK=1` (0 owed). develop was merged in (fcc53136e9), which the bundles needed; in specs/413's backfill.md the 60 lines develop had moved to `backfill/16-0447-to-0472.md` were dropped here.
CHECKS OWED (C2), by `make record-owed UNANSWERED=1`: quote-check on 0519 (26 units), 0520 (25), 0490 (47); record-format and intro-check on all three; translation-check on 0519 (23 pairs), 0520 (22), 0490 (43); source-applicability on the ten new entries and the four shared ones changed.
SCANS (pid: frame hash; a hash is `research/archive/<its first two>/<hash>.json`; no text layer, so `make quote-verbatim` answers NOT-ON-PAGE for every passage from them):
- 2548339: 46 464f607e9e16, 61 5e864058874a, 62 8edd386fe7ca
- 2571811: 8 c246ec1a1a94, 131 5d2bf65e8945, 132 0f863f8f1750, 133 f81ffb51dd94
- 978747: 137 f4d16a8e335a, 138 cea06908101f
- 1917615: 180 e355731575ba, 181 0a639b3c3241, 184 019dd535b017, 193 2c43d6180d1e, 203 6dc313a5a3df, 211 1b60ac454b03, 212 96c1dc8491bc, 214 69ca9299fda0, 216 6ae9ea795505
- 2550421: 13 38fe43588247, 22 fe1de112a630, 23 eeaee74ac94b, 24 91bb2639d716, 25 0b41b6db9a9e, 63 240f2fe98f8f
- 2599411: 3 7d3c39385f0e, 4 7ddc3e10393a
- 2572008: 31 46201561a589, 33 a1dc1fffa2b5, 56 8437a5e1ad82, 57 0dfdd7212842, 62 41cb5f3bbb66
- 1225091: 461 f4c98ff7599c, 462 ee51d4774eb7. 2587573: 28 c5463c333761
- 2587495: 64 a7dacdb3301d, 65 345a9107da6c, 73 d22d580630f9, 75 03ee9007d916
- 2588427: 37 91684f33f797, 45 6c415dddaf1b, 67 80c0ba64ef70, 73 57e9174577ef, 80 de471215fe17
- 2588495 (Sakai): 35 d5559d004e03, 51 ac5bd8b966ee, 52 01c0288fc76b. 2548856: 163 c76e64b78237, 166 03dbd6e5415c
- 950887: 95 60508505f6a9, 96 2f5ff92743e1, 124 d73ed901c77b, 125 a641ac9231df, 132 02fe41f76c2f
- 888927: 173 b6f1377725b1, 174 127d5b944a72, 182 5216ac33e154
- PDFs: 714c023c43be (Oishi 1966, no text layer), d7234ae5c7ec (Gao). Text: b10fbe859261 (Wanping), 82e8e4c96cb7 (the statutes, juan 130).
NOT-CHECKED by `make quote-verbatim`: Oishi's passages (no text layer) and Gao's round bamboo lantern (not verbatim in the archived text): read both by hand. The live pages of dpm.org.cn and zh.wikisource.org refused it this time.
LEADS NOT FOLLOWED: on the continuation (session S4b), its items 1 to 3.
## Session S4b: its section is in `qb-handoff-3.md`
