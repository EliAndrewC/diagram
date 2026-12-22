# 507-c file 5 - owed searches, queries, leads (diagram#38)

## Archive searches owed (none was run; the hold)
All as `make research-search LIMIT=500 RECORD_LIMIT=200 ...`
1. KEY=507c-1 Q="what a physician's visit, a packet of medicine and a midwife cost" Q_JA="医者 薬礼 薬代 一服 一貼 往診 取揚婆 産婆 礼 売薬 値段" Q_ZH="诊金 请封 轿钱 药钱 稳婆 收生 谢仪" TERMS="薬礼|藥禮|薬代;一貼|一服;取揚婆|産婆;診金|請封|藥錢;穩婆|收生;physician|doctor;fee"
2. KEY=507c-2 Q="price of a haircut, a woman's hairdresser and a public bath" Q_JA="髪結床 髪結賃 女髪結 湯銭 風呂銭 留桶" Q_ZH="剃头 钱 浴堂 混堂 价" TERMS="髪結銭|髪結賃|女髪結;湯銭|風呂銭;剃頭|剃髮匠;混堂|浴堂;barber|bathhouse;mon|cash"
3. KEY=507c-3 Q="what a masseur, letter-writer, laundress, seamstress and mender charged the customer" Q_JA="按摩 上下 四十八文 仕立代 仕立屋 洗張 代書 鋳掛 傘張替 下駄歯入" Q_ZH="代书 缝穷 补锅 修伞 按摩 工钱" TERMS="按摩;仕立代|仕立賃|仕立屋;洗張;鋳掛;張替;代書|縫窮|補鍋|修傘"
4. KEY=507c-4 Q="interest charged by pawnbrokers, moneylenders, temples and rotating credit groups" Q_JA="質屋 利息 利足 札差 座頭金 祠堂金 名目金 頼母子 無尽 土倉 文子" Q_ZH="当铺 月利 三分 二分 印子钱 合会 摇会 京债 违禁取利" TERMS="質利|質物利足|利足;札差;座頭金;祠堂金|祠堂銭|名目金;頼母子|無尽;土倉;當舖|典當;三分|二分;合會|搖會;京債|印子錢"

## Queries tried
- NDL Lab full text: 藥禮, 藥代, 取揚婆; 髮結錢, 髮結床, 髮結賃, 女髮結; 湯錢, 風呂錢; 仕立代, 仕立賃, 仕立手間; 按摩代, あんま代, 按摩; 質物利足, 質利足, 質屋利息; 祠堂金, 座頭金; 賴母子, 無盡, 日濟, 札差利足; 賴母子講, 無盡講; 土倉利子, 祠堂錢利, 德政; 剃頭. Only first pages of hits, filtered for sums. Morisada vols. 3-6 and 25 by keyword.
- Web: fees of Japanese physicians; Qing physicians' fees; Qing pawn and club rates; medieval and village interest. None gave a figure.
- China: codes (Wikisource); *Jin Ping Mei cihua* by keyword; *Qingbai leichao* parts 078, 082, 093, 099 by keyword (nothing); Doolittle, Gray, Williams (parts of *The Middle Kingdom* and his history), Smith, by keyword. Five Wikisource searches (barber, 請封, 印子錢, 收生, 混堂) were REFUSED for too many requests: run them again. China's share of this pass is thinner than was asked.

## Failed, or not read
- *Shirin* 42/6 on medieval mutual credit (https://repository.kulib.kyoto-u.ac.jp/dspace/bitstream/2433/249451/1/shirin_042_6_773.pdf): no text could be drawn from the download.
- Higashino's Kurashiki lecture (2021) on village credit: a keyword search for rates found none; not read through.
- Morisada vol. 24's "髪結" and the rest of vol. 25 (women's hairdressers) not read.

## LEDGER - one entry to correct
While testing the tool I recorded https://dl.ndl.go.jp/pid/1240670 (Mitamura 1930) as `nothing-found`. That is WRONG: it is S2 and S44. Record it as cited. No other outcome was recorded; all pages were reached by the NDL Lab interface, not `make source-pages`.

## Leads not followed
- THE BEST: the shogunate's price files, *Shoshiki shirabe ruishu* (https://dl.ndl.go.jp/pid/2548837 to 2548877) and *Shichu torishimari ruishu* (2572055 and its neighbors), for 1842 price orders by trade: tailors, launderers, tinkers, umbrellas, clogs.
- Yoshida Shoin's accounts of 1851 (complete works 10, https://dl.ndl.go.jp/pid/1048683 ; 7, pid 1155589): 「百文 九月分風呂錢」, about 100 mon a month for baths in Edo: a samurai student's own ledger, day by day.
- *Nihon mojinshi* (https://dl.ndl.go.jp/pid/1920879 , continuation 1920855): loan notes of the blind lenders and their fees for massage.
- The palace diary (https://dl.ndl.go.jp/pid/2592764 ) records medicine thanks sent in *nanryo* silver; the OCR is too broken to use.
- The rest of S1 (koma 34-38): hospital day charges of the first Meiji years.
- Yamagata's price list (pid 1179511): a provincial town's 1842 prices, whole.
- *Tokugawa kinreiko*, later part 15 (https://dl.ndl.go.jp/pid/787001 ): the rulings on high interest.
- For the debt-collection request: S44 koma 54-62 on suits not heard, and the brokers' settlement of 1747; S1's quotation on doctors' clinics; Smith's chapter on loan societies.
- China: Pan Ming-te on pawnshops; Peng Xinwei's rate tables; *Shen bao* for doctors' posted fees; *Baxian* cases; Li Dou, *Yangzhou huafang lu* for bathhouses.
