# 515-b file 4 - searches and leads (diagram#52, questions 3 and 4)

## Owed archive searches (archive on hold; none run)
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515b-1 Q="price of sewing needles, scissors, tweezers, awls and fishhooks" Q_JA="縫針 木綿針 鋏 毛抜 錐 釣針 値段" Q_ZH="針 剪刀 鑷子 錐 釣鉤 價" TERMS="縫針|針;木綿針|針;鋏|直段;毛抜;釣針;剪刀|價;鐵針"`
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515b-2 Q="price of iron cooking pots and kettles by size, and the tinker's charge for mending" Q_JA="鍋 釜 鉄瓶 直段 鋳掛 鋳懸" Q_ZH="鐵鍋 廣鍋 價 補鍋 錮漏" TERMS="鍋|直段;釜|直段;鋳掛;鋳懸;鉄瓶;鐵鍋|價;廣鍋;補鍋"`

## Searches run
- Plain grep of `research/questions`, `sources`, `archive` for 鋳掛, 釣針, 毛抜, 剪刀, 鐵鍋, 補鍋, 錮漏, 鐵瓶, 薬缶, 縫針, 鋳物師: only 0205, 0307, 0385, 0437, 0270.
- NDL full text (lab.ndl.go.jp), first one to eight result pages a term: 鍋釜直段, 鋳掛賃, 鋳懸, 鋳懸屋, 鍋鋳懸, 鍋代, 鍋壱ツ, 鍋壱枚, 五升鍋, 三升鍋, 鍋釜損料, 釜一口, 古鍋, 古釜, 針百本, 木綿針, 絹針, 縫針, 針一包, みすや針, 鋏, 剪刀, 毛拔, 釣針, 鐵瓶, 鐵鍋一口. The service failed (502, 503) on part of them; 絹針 was not answered. Its hits are filtered to those beside a sum of money.
- Whole-book OCR: 2548713, 2548845, 2548856, 2548857, 2588495, 2578229 and the books cited.
- zh.wikisource search: 鐵鍋 每口, 補鍋, 錮路, 箍漏 (no hit), 小爐匠, 廣鍋, 鋼針, 鐵針, 剪刀, 計贓時估, 買針.
- Web, one search each: the tinker's charge (Japanese; Chinese; English), needle price (Japanese), Guangdong pots at the horse markets (two). None gave a price.

## Read, did not bear
2548856, 2548857, 2578229 (no line for these goods); 2576906 (「針一包」 in a gift list, no price); 2542683, 1135891 (OCR false hits). 507-c2 holds 2548392 (a town office's 鍋釜鋳掛代).

## Could not be read
- https://donwagner.dk/tinkers/tinkers.html (HTTP 454): the best page on Chinese tinkers, quoting Percy 1864 and Hommel 1937.
- Not opened: `oishi-1966-tenpo13-bukka-kakiage`, `oamishirasato-tenpo13-bukka`, `kusama-sanka-zui`, `shinbo-1975`, `kusano-1996`, `bassino-2006`. I did NOT look in them for these goods, though the common file asked for it first.
- The *Morisada manko* on the needle seller: not opened.

## Leads
- *Shoshiki shirabe ruishu* 9-1 (2548845): nails and iron (koma 5, 149) stand in it too, for question 1.
- 卷130 (C5) prices iron padlocks by length and nails by the hundred, for questions 1 and 2.
- 1692 Kitami (P3): nails 0.6 monme per 100 beside a carpenter's wage, for question 1.
- *Suo no kuni fudoki*, 273 volumes: more tinkers and pot sums, village by village.
- The other volumes of the 1842 city lists beside 2588495.
- Percy, *Metallurgy* (1864), and Hommel, *China at Work* (1937), for a tinker's fee.

## Ranked sources
Question 4: 1. 2548845 (no key found) - Edo pots by mouth, 1842-44. 2. 980789 (no key found) - Akita pots by sho with a wage. 3. 2588495 (`sakai-nesage-1842-ndl`) - pots, boilers, kettle with wages. 4. 1920647 (no key found) - 1692 with a wage. 5. 2560865, 2560821, 2560812, 2560879 (no key found) - the tinker's year and a house's. 6. 1189301 (no key found) - 1681. 7. 1242708 (no key found) - 1835. 8. Huidian zeli 卷130 (key not checked) - Qing. 9. 804202 (key not checked) - Ming code. 10. 1171252 (no key found) - Ryukyu.
Question 3: 1. 2548713 (`shomonya-saiko-1851-tools`). 2. 950887 (no key found). 3. Huidian zeli 卷130.
"No key found" is a grep of `research/sources` for the NDL number alone.

## Traps
- 同針 of 1851 (N1): read by me as the tatami maker's needle from the line before it. 0276 calls it "needles".
- 針 is often a NAIL: Ryukyu's 「九分針百五拾本」 (P9's page) and temple accounts' 針代; 針銅 is wire. Akita's 針 (N3) stands beside cloth and boards and could be nails.
- The founders' cost prices of 1790-1842 (P4): 拾 and a cursive unit, ten kan or ten pieces. I lean to kan, since copper is priced by the kan on the next page; not settled.
- P6's second date, which I read 当十月迄, stands in a return dated the 4th month: one of the two is misread.
- P6a, bronze pot: 14.2 on one copy, OCR 14.8 on the other.
- P6, boilers of 4 to 8 sho: 茶釜 is the machine's reading and mine is unsure.
- Copper kettle, Sakai: that 3.9 monme is per 100 me is inferred from 同 above it.
- Akita, Ryukyu and Edo mon are three different coins: compare only in days.
- T1 and T2 are a survey's estimates, not accounts; T3 mixes mending with buying.
- Images were read in cursive by me alone; everything marked OCR or EXTRACT is a lead only.
- Pages were fetched by script from NDL and zh.wikisource, NOT through `make source-pages`, so the ledger has only the Wagner attempt: the session must fetch those it cites.
