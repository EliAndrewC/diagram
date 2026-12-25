# Feature 507's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 507's page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 507 sends you here for the state of the archive searches.

| Queue | Issue | Briefs | Starts |
|---|---|---|---|
| A | diagram#36, dues, suits, licenses, fines | `s1-write.md` (with `s1-sources.md`), `c1-check.md` | READY: in any free page tree, whatever the others do |
| B | diagram#37, repairs and upkeep | `s2-write.md` (with `s2-sources.md`), `c2-check.md` | READY: in any free page tree, whatever the others do |
| C | diagram#38, services in a town | `s3-write.md` (with `s3-sources.md`), `c3-check.md` | READY as soon as the tree's base holds seven keys now in `pages5`, `pages7`, `pages8` and `pages10` (listed below). Started sooner, it needs one more write session at its end |

**Queue C's seven keys**: `sakai-nesage-1842-ndl` (its best source), `osaka-shi-shi-2-ndl`, `koda-1928-nihon-keizaishi-kenkyu`, `morisada-manko-25-ndl`, `komine-1939-medical-fees-ndl`, `jin-ping-mei-cihua`, `xingshi-yinyuan-zhuan`: `ls research/sources/010-works-cited` in its tree shows which are in. A tree gets no new key while its queue runs. If C starts without some, then after its end, once they have landed, the coordinating session starts one more write session and its checks from a brief naming the missing keys, and T05 is not ticked before that.

All read `shared.md` first. Each queue is expected to run several continuations (A: five or more; B: three or more; C: four or more) before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.

## State to fill in

**HOLD: ON** (archive searches, since 2026-12-22, 1:47 PM Eastern).

- **What the line above means.** While it says ON, no session of this feature runs an archive search. Only the coordinating session writes OFF there, and FILES it onto staging, where the running sessions read the line (`shared.md`, section 1), once the container's memory allows: it stood at its 11 GB cap that afternoon and the search program was killed in two trees (observed 2026-12-22, method: the memory watch's notice). A queue may start while it is ON.
- **When it says OFF**: the queue's session runs its own queue's searches FIRST, each ALONE, one at a time across every tree, in the background, as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question; it may write other questions meanwhile. One not ended when it stops is its continuation's; the check session runs none. A session killed for memory, or told to stop, runs no more and says so in its handoff.
- **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
- **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: two queues never both write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
- **One still owed when its queue has landed**: before T09 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, up to three to a source. Written in: fines laid at Komatsu in 1780 and on Sado in 1783 and 1816, and Hirosaki's fines of 1810 (0406); a province levy threatened in 1854 (0432).
  - **Leads, not written in** (0498 has no room under its size cap): a historian's 5 percent a month as the usual rate for coin in the Middle Ages (`nishitani-2023-chusei-nogyo`), beside Kyoto's 5 of 1459, for 0498; Hiroshima's order of 1853 that no pawnbroker take over 1 bu 5 shu, 1.5 percent (`murakami-kajo-hiroshima-1853`), for 0498; the sewing of mourning clothes at 1.5 monme and of a formal suit at 2.5 (`yamanaka-kobori-1985-chikuzan-funeral`), for 0497; a massage at 16 mon, recalled by a groom who had worked for foreigners (`adachi-tenpo-tsuho`), for 0497.
  - **The meaning half has not run**: the brief of this close forbade it, for memory (observed 2026-12-24, method: the kept hit file, `.git/l7r-handoffs/kept/2026-12-24-money-archive-word-hits.jsonl`, joined to the archive's keys).
- **Other trees' questions** (`git -C /diagram worktree list`; the newest files of each `pages*` tree's `research/questions/`). On 2026-12-22, about 7:00 PM Eastern, money questions in trees and not landed: queue A's in `pages10` (0403 to 0406, 0415, 0421 to 0423, 0430); 504's in `pages3` (0424 to 0427), `pages4` (0380 to 0382, 0407, 0408) and `pages5` (0383 to 0386, 0409, 0410, 0418, 0419); 506's in `pages6` (0387 to 0390, 0416) and `pages7` (0391 to 0394, 0417, 0428); 508's in `pages8`, `pages9` and `pages11`. `make reserve` keeps the numbers of every tree apart.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 507a-1 | #36 Q1, passes, barriers, bridges | word half read 2026-12-24; meaning half owed |
| A | 507a-2 | #36 Q2, going to law | word half read 2026-12-24; meaning half owed |
| A | 507a-3 | #36 Q3, shares, licenses, dues | word half read 2026-12-24; meaning half owed |
| A | 507a-4 | #36 Q4, fines, service, ward levies in Japan | word half read 2026-12-24; meaning half owed |
| A | 507a-5 | #36 Q4, the same in China | word half read 2026-12-24; meaning half owed |
| B | 507b-1 | #37 Q1, carpentry repairs | word half read 2026-12-24; meaning half owed |
| B | 507b-2 | #37 Q2, gardens and ponds | word half read 2026-12-24; meaning half owed |
| B | 507b-3 | #37 Q3, walls, roofs, paint | word half read 2026-12-24; meaning half owed |
| B | 507b-4 | #37 Q4, a house's yearly upkeep | word half read 2026-12-24; meaning half owed |
| C | 507c-1 | #38 Q1, physicians, medicine, midwives | word half read 2026-12-24; meaning half owed |
| C | 507c-2 | #38 Q2, barbers, hairdressers, baths | word half read 2026-12-24; meaning half owed |
| C | 507c-3 | #38 Q3, masseurs, letter-writers, washing, sewing, menders | word half read 2026-12-24; meaning half owed |
| C | 507c-4 | #38 Q4, borrowing | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED; the passes wrote alternatives with `|`, which would find almost nothing. The words are both passes', set right: the second pass's four (its KEYs 507a2-1 to 507a2-4; for B 507b2-1 to 507b2-4; for C 507c2-1 to 507c2-3) are taken into these.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-1 Q="what a commoner paid for a travel pass, at a barrier, and as a bridge or road toll" Q_JA="往来手形、関所手形、女手形の礼金、関銭、橋銭はいくらか" Q_ZH="路引、過關、過橋錢，行人行李被索費多少" TERMS="往来手形|文;往来切手|文;関所手形|文;女手形|礼;関銭;橋銭;橋賃;渡銭|橋;永代橋|文;新大橋|文;関所|礼金;路引|錢;路引|费;過橋錢;过桥钱;崇文門|行李;崇文门|行李;關津|需索;bridge|toll;barrier|toll;travel|pass|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-2 Q="what a lawsuit cost a village or a townsman, with its parts and the days spent" Q_JA="訴訟、出入の入用、公事宿の宿代、訴状の認料、公事師や内済の礼金、江戸滞在の日数はいくらか" Q_ZH="訴訟費用、陋規、差費、紙筆費、代書、訟師的錢多少" TERMS="公事宿|文;公事宿|両;郷宿|入用;訴訟|入用;出入|入用|両;公事銭;公事師|礼金;内済|両;訴状|認料;代書|文;官代書;官代书;戳記;讼师|钱;訟師|銀;陋規|訟;差費;纸笔费;歇家|訟;和息|錢;litigation|cost;lawsuit|fee;yamen|fee;scribe|plaint"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-3 Q="price of a guild share and the yearly thank-money, trade dues or license of a shop" Q_JA="湯屋株、髪結株、質屋株、酒造株、札差株の値段、冥加金、運上はいくらか" Q_ZH="牙帖、牙稅、當稅、行規入行錢多少" TERMS="湯屋株;髪結株;髪結床|両;質屋株;酒造株;札差|株;株代金;株仲間|両;冥加金;冥加銀;運上|両;酒運上;役米|酒;旅籠屋|冥加;牙帖;牙稅;牙税;當稅;当税;帖費;入行|錢;guild|share|price;broker|license;pawnshop|tax"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-4 Q="fines for common offenses, labor service paid in coin, and a town house's yearly ward levies in Japan" Q_JA="過料、過銭、公役銀、国役金、助郷の代銭、町入用、軒役、棟別銭はいくらか" Q_ZH="日本江戶時代罰金、徭役折銀、町費多少" TERMS="過料|貫文;過銭|貫;公役銀;町夫銀;国役金;国役|高百石;助郷|代銭;助郷|文;町入用;小間割;軒役|匁;家役|匁;七分積金;火消|入用;棟別銭;段銭;ward|expenses;corvee|commuted"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-5 Q="buying off a beating or penal servitude, service turned into silver, and ward or shop levies in China" Q_JA="中国の贖罪銀、丁銀、火甲、鋪戸の負担はいくらか" Q_ZH="納贖、收贖、丁銀、均徭折銀、火甲、總甲、鋪行、更夫攤派多少" TERMS="納贖;纳赎;收贖;收赎;贖銀;丁銀|兩;丁银|两;均徭|銀;火甲;總甲|錢;鋪行|銀;铺户|摊派;更夫|錢;門牌|錢;保甲|費;九則|錢;redemption|taels;poll|silver;night watch|China"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-1 Q="what a carpentry repair to a house, temple, veranda, garden pavilion or small pagoda took in carpenter-days and materials" Q_JA="家屋や寺の修復に大工は何人かかったか、柱の根継、土台、縁側、東屋、塔の修復入用" Q_ZH="修理房屋、寺廟、亭、塔，木匠用工、工料、換柱多少" TERMS="修復|大工;修復|入用;根継|柱;土台|大工;本途|大工;縁側|修復;東屋|修復;塔|修復|匁;修繕|大工手間;歲修|木匠;岁修|木匠;墩接|柱;修理|工料;repair|carpenter;veranda|repair;pagoda|repair|cost;pavilion|repair"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-2 Q="what a gardener earned by the day and what a garden or its pond cost to make and to keep up in a year" Q_JA="植木屋、庭師、庭者、山水河原者の手間賃、作庭、池浚え、庭の維持費はいくらか" Q_ZH="花匠、山子匠、園戶工價，疊石假山，造園、挖池費銀多少" TERMS="植木屋|手間;植木屋|匁;庭師|賃;庭者|給;庭者|築地;植木|虫拂;山水河原者;作庭|貫;庭|入用|匁;泉水|浚;池浚;築山|人足;山子匠;花匠|工食;園戶|月支;园户;假山|工價;假山|工价;造園|兩;gardener|wage;pond|dredg;rockery|cost;garden|upkeep"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-3 Q="what replastering a wall, re-roofing in tile, thatch, bark or shingle, and painting or lacquering woodwork cost, and a plasterer's and roofer's day" Q_JA="左官、壁塗、屋根屋、塗師の手間賃、築地塀、瓦葺、茅葺替、檜皮葺、柿葺、漆塗、丹塗はいくらか" Q_ZH="泥水匠、瓦匠、油漆匠、裱糊匠工價，粉牆、苫蓋草房、瓦房每丈多少" TERMS="左官|匁;左官|坪;壁塗|手間;塀|壱間|匁;築地|修理;葺替|入用;葺替|屋根屋;檜皮代;檜皮|坪;茅葺|人足;萱|葺賃;屋根葺|手間料;張付師;柿葺|坪;瓦葺|坪|匁;塗師|手間;丹塗|匁;漆塗|坪;泥水匠|工;油漆|工價;油漆|工价;裱糊匠;苫|草房;粉牆|工;粉墙|工;plasterer|wage;roofer|wage;thatch|cost;lacquer|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-4 Q="a house's yearly upkeep, how often mats were re-covered and shoji re-papered, and repairs as a share of value or rent" Q_JA="畳表替、障子張替は何年ごとか、繕普請、修復料、普請入用は沽券や店賃の何割か" Q_ZH="房屋歲修、修理銀佔房租多少，裱糊窗紙幾年一次" TERMS="表替|畳;表替|毎年;疊表替;疊刺;畳刺;障子|張替;繕普請;普請入用|地主;普請金|沽券;修復|店賃;修復|毎年|匁;歲修|房租;岁修|房租;修理|房租;糊飾|窗;裱糊|窗纸;會館|修理|銀;裱糊|窗;保固|年;upkeep|rent;repair|rent|share;tatami|renew;shoji|paper"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507c-1 Q="what a physician's visit, a packet or course of medicine and a midwife cost" Q_JA="医者の往診、薬礼、薬代は一服いくらか、取揚婆、産婆の礼" Q_ZH="醫生門診、出診、請封、轎錢、藥金多少，穩婆收生謝銀" TERMS="薬礼;藥禮;薬代|一服;一貼|文;薬|一服|文;往診|匁;医師|謝礼;取揚婆;産婆|礼;請封;轎錢|醫;轿钱|医;輿金|醫;號金;醫金;开箱钱;開箱錢;門診|出診;门诊|出诊;穩婆|錢;稳婆|钱;收生|錢;收生|钱;physician|fee;doctor|fee;midwife|fee;medicine|packet"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507c-2 Q="price of a man's haircut and shave, a woman's hairdresser and a public bath" Q_JA="髪結賃、髪結銭、女髪結、湯銭、風呂銭、留桶、薬湯はいくらか" Q_ZH="剃頭、浴堂、混堂、洗澡每次幾文" TERMS="髪結賃;髪結銭;髮結錢;女髪結;月代|文;湯銭;湯錢;風呂銭;風呂錢;薬湯|文;剃頭|文;剃头|文;剃髮匠;混堂;浴堂;官湯;barber|price;hairdresser|mon;bathhouse|fee;bath|cash"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507c-3 Q="what a masseur, letter-writer, laundress, seamstress and mender of pots, umbrellas or clogs charged the customer" Q_JA="按摩賃、代筆料、洗張、湯熨、仕立代、鋳掛、傘張替、下駄歯入はいくらか" Q_ZH="按摩、代寫書信、縫窮、漿洗、補鍋、修傘工錢多少" TERMS="按摩|文;按摩|代;仕立代;仕立賃;仕立物;仕立屋|匁;洗張;湯熨;洗濯代;代筆|料;鋳掛;鑄掛;傘|張替;歯入;代寫書信;代写书信;縫窮;缝穷;漿洗|錢;浆洗|钱;補鍋;补锅;修傘;修伞;成衣|工價;masseur|price;sewing|price;laundress|price;tinker|price;umbrella|mend"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507c-4 Q="interest charged by pawnbrokers, moneylenders, temples and rotating credit groups, and the legal caps" Q_JA="質屋、札差、座頭金、祠堂金、名目金、頼母子、無尽、土倉の利息、利足は月、年いくらか" Q_ZH="當鋪月利、減利、印子錢、營債、京債、合會、搖會、違禁取利" TERMS="質利;質物|利足;質屋|利息;札差|利;座頭金;祠堂金;祠堂銀;祠堂銭;名目金;頼母子|利;無尽|利;土倉|利;文子;當鋪|利;当铺|利;典當|月利;典当|月利;減利;减利;讓利;印子錢;印子钱;營債;营债;京債;京债;扣頭;合會|利;合会|利;搖會;摇会;違禁取利;违禁取利;pawnbroker|interest;pawnshop|interest;moneylender|interest;temple|loan|interest;rotating|credit;usury;村借|利;郷借|利;藏宿|利;蔵宿|利"
```
