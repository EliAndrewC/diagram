# 507-a2 file 5 - searches, leads, and the grid after two passes (diagram#36)

## Archive searches owed
The first pass's four stand. Add, all as `make research-search LIMIT=500 RECORD_LIMIT=200 ...`:
1. KEY=507a2-1 Q="toll for crossing a city bridge, and what a traveler paid at a customs gate" Q_JA="永代橋 渡銭 弐文 町橋 渡船賃 関銭" Q_ZH="崇文门 行李 索费 过关 路引 费" TERMS="永代橋|新大橋|大川橋;渡銭|橋銭;崇文門;行李;toll|bridge"
2. KEY=507a2-2 Q="fee of a scribe who wrote plaints, and of a litigation master" Q_JA="訴状 認料 代書 公事師 礼金 内済" Q_ZH="官代书 笔资 戳记 讼师 酬劳 官纸 民纸" TERMS="官代書|官代书|代書;筆資|戳記;訟師|讼师;scribe|plaint"
3. KEY=507a2-3 Q="price of a rice broker's, barber's or brewer's share; sake tax; brokers' license by grade" Q_JA="札差株 髪結株 酒造株 譲渡 酒運上 五割 十分一役米 十組冥加金" Q_ZH="牙帖 牙税 上则 中则 下则" TERMS="札差|髪結株|酒造株;両;酒運上|役米;牙帖|牙稅"
4. KEY=507a2-4 Q="buying off a beating or penal servitude; poll silver; province levy; a house's yearly ward levies" Q_JA="国役金 高百石 軒役 町夫銀 家役 過銭 棟別銭 段銭" Q_ZH="纳赎 收赎 有力 稍有力 丁银 火甲 总甲 铺户 九则" TERMS="納贖|收贖;有力;國役金|国役金;軒役|家役;火甲|總甲|鋪行;丁銀"

## Tried
- NDL Lab full text: about 170 phrases. Without a hit that bears: 橋錢+新大橋/大川橋 rates, 女手形禮, 新居關所 (titles only), 札差株 with 千兩, 質屋株 (rules only), 酒株代銀, 訴狀認料, 代書料, 扱人禮, 江戶宿筆工, 公事宿筆墨, 訴訟入用 (no sums), 淀關 and 桑名關錢 (names only), 關錢 with 二, 三, 五, 十文 and 一人, 旅籠屋冥加, 軒役一軒. First pages of hits only.
- Chinese Wikisource: about 25 searches, two of which failed on the server's limit; the scanned Siku books open through its page service.
- Web searches: women's passes, Eitai toll, Osaka suit costs, fudasashi shares, broker licenses, Beijing shop levy (Chinese and English), Nanjing watch, scribes' fees, Chongwen gate. ctext shows a robot check and was not read.
- Read, nothing used: Ohira in Ritsumeikan 07-6; Igeta in Doshisha 19704; two Osaka University papers; a Sina page on the Wanping book. Unreadable: Wu Peilin on official scribes (Faxue yanjiu 2008/2; the file did not download).
- Page images read: Tokyo-shi shiko 19 p. 438; Koji ruien Seiji 85 pp. 528-529; Sakai-shi shi 6 p. 912; You 2015 p. 188. Everything else is OCR or typed text.
- Ledger: pages were fetched with curl and noted by the hook; outcomes set for the four pages above that gave nothing or did not open. The citing session records the rest.

## Leads, one line each
- 宛署雜記 (Shen Bang, 1593): Beijing's shops by nine grades in silver, night watch, headmen. Best lead for a Ming ward levy.
- https://dl.ndl.go.jp/pid/2587557/1/7 : an Edo ward's levies of 1789, 37.41 monme a unit and 5.87 extra (units and house not clear in the OCR).
- https://dl.ndl.go.jp/pid/1939655/1/168 : Osaka, two sums by house unit, 0.93 and 8.58 monme a year; what for is on the page before.
- https://dl.ndl.go.jp/pid/897690/1/80 : Kyoto's sake-shop money of 1441, half-rate shops 327; the OCR's sums do not add up, so the image must be read.
- Kaga, Tosa, Awa and Tsu domain codes: the sum of the 1600s "suit money" (S33).
- https://dl.ndl.go.jp/pid/2596068/1/16 : a brewer's share deed, Musashi, 1803, by capacity; price not seen.
- https://dl.ndl.go.jp/pid/2572657 : a private settlement of 13 ryo over a death, with a go-between's costs in it.
- Fujian shengli (福建省例) p. 970, and Tian Tao's Huizhou suit account book (S36's sources): a whole suit item by item.

## The grid after two passes
F = a figure with its source; (F) = one case, a special levy or a rule only; - = empty. Pass numbers in brackets.

| Question | Muromachi, Sengoku | 1600s | 1700s | 1800-68 | Ming | Qing |
|---|---|---|---|---|---|---|
| 1. Pass fee | - | - | - | (F) offering, novel; 32 mon for two [1] | - | - |
| 1. Barrier toll on a person | (F) 3, 5, 10 mon [1] | - | (F) boat office [1] | (F) [1] | - | (F) no sum [2] |
| 1. Bridge toll | - | - | F Edo [2] | F provinces [1], Edo free 1809-19 [2] | - | - |
| 2. Village's suit, capital | - | - | - | F [1] | (F) lineage, 4,000 taels [1] | - |
| 2. Townsman's debt | - | - | (F) told [1] | (F) smallest claim [2] | - | F parts [1] |
| 2. Local suit | - | (F) stake, no sum [2] | - | - | (F) paper money [2] | F [1] |
| 2. Scribe, suit broker | - | - | - | - | - | F scribe, F master [2] |
| 3. Share price | - | - | F bath, rice-pounder [1], rice broker [2] | F bath [1, 2], barber, brewer, rice broker [2] | - | - |
| 3. Yearly due | F brewer, lender [2] | (F) sake 1697 [2] | F sake to 1709 [2] | F Osaka [1], Ten Guilds, sake [2] | - | F pawnshop [1], broker by grade [2] |
| 3. Percent | - | (F) sake 50 [2] | (F) same [2] | (F) tenth of rice [2] | - | - |
| 4. Fines | (F) 1596 [2] | F 1640 [2] | F code [1] | F [1] | F [2] | F [2] |
| 4. Service per man or day | (F) house and field money [2] | - | F Edo [1], Kyoto, coopers [2] | F relay villages [1] | (F) penal labor [2] | F poll silver [2] |
| 4. Province levy | (F) [2] | - | F [2] | F [2] | - | - |
| 4. House's ward levies | - | - | F Sakai, Kyoto [2] | F Edo landlords [1] | (F) Nanjing, no sum [2] | (F) placard [2] |

By class: warriors appear only as free of Eitai's toll; the poor as serving in person or taking the blows; the rich through the redemption table and the fines set by means. No question has a full cheapest-to-dearest run by class in any one place and period.
