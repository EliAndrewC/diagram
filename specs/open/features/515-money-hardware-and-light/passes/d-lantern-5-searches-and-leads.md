# 515-d - searches and leads (diagram#53, questions 3 and 4)

## Owed archive searches (archive on hold; none run)
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515d-1 Q="price of a paper hand lantern, a standing lamp and a small stone garden lantern" Q_JA="提灯 挑灯 行燈 石燈籠 値段 代銀 張替" Q_ZH="燈籠 價 每個 銀 賃" TERMS="提灯;挑灯;挑燈;行燈;行灯;石燈籠|代;石灯籠|代;提灯|張替;燈籠|價;灯笼|价"`
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515d-2 Q="price of a brazier, flint, fire-steel, tinder and sulfur kindling" Q_JA="火鉢 火打石 火打鎌 火口 附木 付木 値段 代銀" Q_ZH="火盆 火鐮 火石 火絨 取燈 發燭 價" TERMS="火鉢|代;火鉢|匁;火打;燧;附木;付木;火口|文;火盆|價;火鐮;取燈"`

## Searches run
- Plain grep of `research/questions` and `sources` for the goods: 0269, 0387, 0391 for lanterns; nothing on braziers' or fire-making's price.
- The pulled NDL texts of 515-b and 515-c, all volumes of *Shoshiki shirabe ruishu* (2548841 to 2548872 but for 1279564, whose file is broken) and *Morisada manko*, for the goods beside a sum. *Morisada* has no price for them; koma 43 of 2592390 describes the box-brazier seller.
- NDL full text (lab.ndl.go.jp), 1 to 3 result pages a term, only hits beside money kept: 提灯張替, 提灯壹張, 弓張提灯, 小田原提灯, 高張提灯, 箱提灯, 行燈壹, 行燈代, 丸行燈, 火鉢壹, 火鉢代, 土火鉢, 唐金火鉢, 桐火鉢, 瀬戸火鉢, 箱火鉢, 長火鉢, 火打鎌, 火打石, 附木代, 付木, 火口, ほくち, 吉井火打, 石燈籠 (12 wordings), 雪見燈籠, and more.
- zh.wikisource search: 火鐮, 取燈, 燈籠, 火盆, 火石 with 銀 or 文: one price (juan 130).
- Web, one search each: stone lantern prices; lantern and brazier lists; the medieval price database; Nara braziers; Yoshii fire-steels (two); Qing prices (Chinese); China (English). No price.

## Read, did not bear
2587572 (1842 Seto wares: no brazier); 2548180 and 2548184 (goods sold to foreigners, 1859: braziers, but sums not matched to pieces); 2572963, 2548340 (lantern sums for mixed lots); 1230170 (Inari shrine, 1770s: mixed lots); 2549875 (1748: mixed lot).

## Could not be read
- https://sitereports.nabunken.go.jp/en/article/3600/pdf_page (Yoshii fire-steels): HTTP 429.
- The National Museum of Japanese History's medieval price database: an empty page. THE best place for braziers before 1603.
- zh.wikisource juan 130: 429 to me today; read in 515-b's saved copy.
- Not opened, though the common file asked for them first: `oishi-1966-tenpo13-bukka-kakiage`, `oamishirasato-tenpo13-bukka`, `kusama-sanka-zui`, `shinbo-1975`, `kusano-1996`, `bassino-2006`. `shomonya-saiko-1851-tools` was searched by machine text: no hit.

## Leads
- For #52: 2587573 koma 43-46 prices nails, hooks, rings and hinges in Edo, 1842, black and red. NOT in 515-a's list as far as I know.
- The other parts of *Bukka kakiage* 1842 (neighbors of 2587572 and 2587573), for andon, bronze braziers and fire-making.
- 2548389 and 2588257 ff.: monthly lantern counts and sums, 1831 on.
- 994202/47: 1868, a square red-glass andon 6 ryo, bow lanterns ten for 10.5 ryo.
- 1171252/178 (Ryukyu, 1861): braziers beside other wares.
- 2547923, 2547880 (mansion transfers) list stone lanterns with no price.
- *Neiwufu* accounts and pawnshop books for fire-steels.

## Ranked sources ("no key" is a grep of `research/sources` for the number)
Question 3:
1. 2587573 (no key) - the 1842 Edo lantern list.
2. 2588495 (`sakai-nesage-1842-ndl`) - lanterns, andon, wages.
3. 2550421 (no key) - 1812 contract.
4. 2571811 (no key) - 1868 andon and lantern, a man's day.
5. 2548339 (no key) - 1790, re-papering, wages.
6. 980789 (no key) - Akita 1850, wages.
7. 978747 (no key) - 1764 andon.
8. 2599411 (no key) - 1772 andon.
9. 1225091 (no key) - 1832 stone lantern.
10. `gao-shouxian-jiuqing-wuliao`; and the 1593 *Wanshu zaji* (no key found by its Douban number).
Question 4:
1. 2588495 - all four fire-making goods.
2. 2587573 - the cheapest braziers.
3. 1920647 (no key) - 1666.
4. 2548339 - 1790.
5. 2571811 - brazier and tinderbox, 1868.
6. 2572008 (no key) - 1834.
7. 2548856 (`shoshiki-shirabe-16-ndl-2548856`) - kindling, Edo.
8. 950887 (`wagaie-wagahan-ndl-950887`) - the Yoshii steel.
9. 2560879 (no key) - tinder and flint a house a year.
10. `daqing-huidian-zeli-130` - iron braziers.

## Traps
- 辻番火鉢 (H5): the hand's 火鉢 is my reading; the machine read 大紋. A 14-mon watchman's brazier fits what such a brazier was. It is a tiny clay pot, not a room's hibachi.
- Black is the 5th-month price of 1842 and red the 8th's, BOTH after orders to cut; neither is a free market's.
- L6's second list does not say how its lanterns differ from the plain white ones: probably oiled or with a crest, my guess.
- "Laborer's day = 99 mon" mixes a Kyoto-Edo merchant house's silver wage with the official copper rate; the Sakai laborer is 300 mon on his own list. Compare within one list where you can.
- The Sakai wage lines do not say "a day" (the registry entry says so too).
- L4's year: 1812 from koma 63; the entry itself says only "monkey". L5's 1831 is inferred from 文政十三年 at koma 6 and the hare year.
- H1's date is the final receipt's; the account's start (koma 199-200) was not checked for an earlier year. Its 5.5 monme a man for a bookbinder is high for the time.
- L2 and H2: the count stands under each entry, and I matched the counts to the goods by position. 大箱火鉢 at 2.28 monme each is cheap for "large".
- L14: 110 monme is for one or two lanterns; unknown.
- H4: 木品 of the wood (樅?) not settled.
- L12 and H8 are in inflated domain silver; do not set them beside earlier monme.
- 火口角石 (F3): 角石 read as flint; the survey may mean the pair by the year or by habit.
- *Wanshu zaji* is a private reader's transcription, with visible errors.
- The machine text wants checking on the image wherever OCR is marked.
- Pages were read through NDL's image and text services; `make source-pages` saves only an empty shell (17 characters) of an NDL page. All pids cited are on the ledger that way, their outcomes still open for the session.
