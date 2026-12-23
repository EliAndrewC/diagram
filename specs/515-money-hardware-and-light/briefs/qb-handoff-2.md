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
