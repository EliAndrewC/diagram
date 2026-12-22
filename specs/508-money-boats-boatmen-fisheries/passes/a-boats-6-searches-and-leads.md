# 508-a file 6 - searches, gaps, leads, owed archive searches

## Searches run
- **No archive search was run** (suspended). In its place: grep over /diagram/research/questions; 0250, 0275, 0357, 0358, 0365 read; 504-b file 4 and 504-c file 2, and 504-b's saved machine text of NDL 2542019.
- **NDL full-text search** (lab.ndl.go.jp/dl; one phrase at a time, hits kept only with a sum of money close by, at most the first 200 books), about 130 phrases. Boats: 漁船壱艘, 漁舟一艘, 船壱艘代, 舟壱艘代, 船代銀, 船代金, 新造船代, 新船造立, 船打立入用, 猟船壱艘, 茶船, 荷足船, 押送船, 伝馬船, 小船, 古船壱艘, 天当船, 川崎船, 図合船, 船売渡証文. River: 高瀬船一艘, 高瀬船代, 高瀬舟新造, 三十石船新造, 過書船新造, 渡船新造, 渡船造立, 渡船打替, 舟造替. Shipwrights: 船大工作料, 手間, 賃銀, 壱人, 給, 扶持, 船番匠. Gear: 地曳網一張, 地引網壱張, 鰯網一帖, 網代銀, 網代金, 網仕立, 網仕入金, 八手網一, 投網一, 松右衛門帆, 筵帆, 帆莚, 木綿帆, 碇一挺, 櫓一挺, 櫓代, 櫓櫂代, 碇綱代. A phrase written otherwise in the source is missed, and so is a hit outside the first 200.
- **zh.wikisource search**: 漕船 造價, 造船 料銀 軍三民七, 漁船 造船 價銀, 漕船志, 撥船 造價, 渡船 修造, 船匠 工銀, 漁船 本銀 網. Three more (造一船 漁, 漁船 工本, 小船 價銀) were refused (HTTP 429) and not repeated.
- **Web searches**, seven: fishing-boat building cost; takasebune cost and life; grain-boat cost; Qing fishing boat and net prices; Matsuemon canvas prices; Kujukuri seine capital; sampan and junk cost in English. None gave a price.

## Read and did not bear
NDL 1882344 and 1077812 (封建社会の統制と闘争: boat hire by the sail breadth), 1261477 (岡山市史: takasebune tax), 1461541, 2558258, 970559 (net taxes), 2587111 (船代 there is rice freight), 2572890 (service boats' hire), 2548499 (hire of lighters).

## Could not be read
- 古今圖書集成 book 169 is transcluded; the plain page text is empty and the rendered page was read instead.
- Many OCR passages above were not checked on the image; each is marked. Worth checking first: file 1 S1-S3 and the Sakai list (file 4).

## Leads not followed
- NDL 2548341-2548350, 鯨船并地所調, ten volumes: every building and repair of Edo's two fast boats, 1743 to the 1800s; vol. 1 should give the first building's price.
- NDL 2589067, 2549871, 2548658, 2588260: more copies of the hinin boat files, with builders' estimates (別紙積書) that may give the boat's size.
- NDL 1914732 (日本農民史料聚粋 11), 978627 (日高郡誌: a loan of 1 kan of silver on nets), 802579 (富津漁業史: a seine ground let for 46 ryo, 1746), 842714 (津呂捕鯨誌: hemp for whaling nets, a loan of 20 kan): **for #45**.
- NDL 1174999 (銭屋五兵衛真伝): the Joan-maru, built Osaka 1842-43, 2,013 ryo, shipwrights' pay apart: for 0357.
- NDL 946016 (安房郡水産沿革史) has more outfitting contracts; koma 39 gives crews' shares (for #42).
- NDL 842802 (Yamaguchi, 1908) prices fishing boats and nets item by item, after 1868: nets' share of capital could be had from it for that date.
- 龍江船廠志 book 5 has official timber and plank prices by girth; with book 7's lists the materials of the palace fishing boat could be priced.
- Xu Jianqing, 清代前期的民間造船業 (1992), and Yang Peina on Guangdong fishing boats (2008), named in a search summary, not seen.
- For #41: 1653, hired boats for grain at 35 taels per 100 shi (book 169); Edo hire boats at 7 to 13.5 monme a day in the flood of 1786 (NDL 2548499); a takasebune let at 1 bu a month (file 2 S2).

## The standing record
- **0357** gives the 1844 price of a ship (1,000 ryo for 1,000 koku, 500 for 500) from an encyclopedia "in a paragraph with no footnote". The likely source is **Kumai Riemon's answer to the magistrates, Tenpo 15 (1844)**, printed in 東京市史稿 港灣篇 vol. 2, NDL 1915641 koma 405 on: a 1,500-koku ship, hull 666 ryo 2 bu 2 shu 2.5 monme, all told about 1,521 ryo, every item of gear priced. That it is the encyclopedia's source is my inference from the year and the scale. It would give 0357 a primary text, the hull-to-gear split (44 to 56), and sail, cable and anchor prices.
- **0275** can take two pairs from one source: Sakai 1842 (shipwright = carpenter, 2.88 monme) and the 1858 schedule (carpenter 450, laborer 350, smith 770, boatman 500 mon).

## Owed archive searches
```
make research-search KEY=508a-1 Q="What did a small boat or fishing boat cost to build or buy, how long did it last, what was its yearly repair?" Q_JA="小舟や漁船の新造費・売買価格・耐用年数・修復費はいくらか" Q_ZH="小船漁船的造價、買賣價格、使用年限與歲修費用" TERMS="漁船|猟船|小舟|船壱艘;新造|造立|打立|代金|代銀;漁船|小船|舢板;造價|價銀|歲修;fishing boat|sampan|skiff;cost|price|ryo|taels"
make research-search KEY=508a-2 Q="What did a river barge, a passenger river boat, a ferryboat or a grain transport boat cost, and what did it carry?" Q_JA="高瀬舟・三十石船・渡船の建造費と積載量・乗客数" Q_ZH="漕船、內河船、渡船的造價與載重" TERMS="高瀬舟|高瀬船|三十石船|渡船|上荷船;新造|造立|代金|入用;漕船|淺船|渡船;造價|料價|大修;barge|ferry|river boat;cost|build"
make research-search KEY=508a-3 Q="What did sails, fishing nets, oars, anchors and rope cost, and what share of a fishery's capital were its nets?" Q_JA="帆・漁網・櫓・碇・綱の値段、漁業資本に占める網の割合" Q_ZH="帆、漁網、櫓槳、錨、繩索的價格" TERMS="松右衛門帆|筵帆|木綿帆|地曳網|地引網|櫓|碇;代金|代銀|仕立|両;漁網|船帆|鐵錨;價銀|銀;sail|net|seine|anchor;cost|price|capital"
make research-search KEY=508a-4 Q="What did a shipwright earn a day against a house carpenter, how many days went into a boat, how were boatyards run?" Q_JA="船大工の作料・手間賃、船一艘に要する人数、造船所の経営" Q_ZH="船匠工銀、造船工數、船廠經營" TERMS="船大工|舟大工|船番匠;作料|手間|賃銀;船匠|船廠|船木作;工銀|工食;shipwright|boatyard;wage|days"
```
Every SILENT in files 1 to 5 is provisional until these have run.
