# Feature 504's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 504's three page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 504 sends you here for the state of an archive search.

| Queue | Issue | Briefs | Starts |
|---|---|---|---|
| A | diagram#32, servants | `s1-write.md`, `c1-check.md` | in any free page tree |
| B | diagram#33, carriers | `s2-write.md`, `c2-check.md` | in any free page tree |
| C | diagram#39, yearly incomes | `s3-write.md`, `c3-check.md` | in any free page tree, once 488's queue 3 has landed and the tree holds its questions; where it does not land, with the fallback the brief names |

All six read `shared.md` first. Every queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Fill the lines below for that day: they are what the briefs send a session here for.

## State to fill in

- **Other trees' questions** (`git -C /diagram worktree list`; the newest files of each `pages*` tree's `research/questions/`). On 2026-12-22, at noon Eastern: `pages2` 0369 to 0372 (horses), `pages` 0373 to 0376 (swords, armor), `pages3` 0377 to 0379 (street food, fruit), all of feature 488 and none landed. Queue A runs in `pages4` and queue B in `pages5` from that afternoon; `make reserve` keeps the numbers of every tree apart.
- **488's stall keeper question**, for queue C: `0378-what-did-a-food-stall-keeper-earn`, written in `pages3` and not yet through its checks (observed 2026-12-22, method: the file read there). It holds the Edo vegetable peddler's day (1,200 to 1,300 mon taken; 580 or 400 kept; a modern estimate of 200 to 300), the tags of 1659 with no fee found, the Yokkaichi stall's rent, and for China rents and a carrier's pay; it is silent on what a food stall took and kept. Read it as it lands, and correct this line.
- **Keys 488 wrote that 504 also needs** (cite them once landed; until then `make reserve` refuses them): `morisada-manko-5-ndl` (NDL 2592394; queues A and B), `morisada-manko-6-ndl` (NDL 2592395); `ehara-foodculture-edo-vegetables` (queue C).
- **The archive searches owed**: all eight, none with a result (observed 2026-12-22, method: the run's log and its one output file read; it was stopped at 12:40 PM Eastern that day because the container was out of memory).
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, two to a source; one lead, not written in: Jiading in the 1690s, a load of water at 5 cash and rice porterage at 9 and 15 (`zhang-wenqin-2010-jiading`), for 0419. **The meaning half has not run**: the brief of this close forbade it, for memory (observed 2026-12-24, method: the pass's log and hit file).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model.
  - **When it says OFF**: the queue's write session runs its own queue's searches first, one at a time, in the background, each as `export L7R_GATE_STALE_OK=1; <the command below>`. It reads the result and settles each "nothing found" verdict of that question. If the hold is lifted only after S has run, the queue's next continuation does it, and the check session never.
  - **One that ends**: its new finds go in the handoff, and its state here becomes `done <date>`. **One killed for memory** stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T07 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 504a-broker | #32 Q3 | done 2026-12-22 |
| B | 504b-3 | #33 Q3, letters | word half read 2026-12-24; meaning half owed |
| B | 504b-4 | #33 Q4, ferries | word half read 2026-12-24; meaning half owed |
| B | 504b-1 | #33 Q1, porters | word half read 2026-12-24; meaning half owed |
| C | 504c-1 | #39 Q1 | word half read 2026-12-24; meaning half owed |
| C | 504c-2 | #39 Q2 | word half read 2026-12-24; meaning half owed |
| C | 504c-3 | #39 Q3 | word half read 2026-12-24; meaning half owed |
| C | 504c-4 | #39 Q4 | word half read 2026-12-24; meaning half owed |

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504a-broker Q="menservants hired by the day or the season through a placement broker, and their cost" Q_JA="人宿・口入屋を通して雇う渡り中間や日用の奉公人、大名行列の人足の賃銭はいくらか" Q_ZH="通過牙婆薦頭人市短期雇用僕人的工錢" TERMS="人宿;口入屋;桂庵;渡り中間;日用取;通日雇;六組飛脚;牙婆;薦頭;人市;短工市"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504b-3 Q="what did it cost to send a letter by courier, by distance and speed" Q_JA="飛脚の賃銭、書状一通の飛脚賃は江戸大坂間でいくらか" Q_ZH="民信局寄信的信資酒力多少，按距離" TERMS="飛脚賃;三度飛脚;定飛脚;六日限;仕立飛脚;町飛脚;七里飛脚;継飛脚;飛脚問屋;民信局;信資;酒力;courier|letter|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504b-4 Q="what did a ferry or river crossing cost and what did ferrymen and boatmen earn" Q_JA="渡船賃、川越賃銭、大井川の川札、船頭や渡守の給金はいくらか" Q_ZH="渡船錢多少，渡夫工食銀，雇船價錢" TERMS="川越賃;川札;蓮台;渡船賃;渡し銭;船賃;渡守;船頭|給;三十石船;猪牙;屋形船;七里の渡し;渡夫|工食;渡船|錢;義渡;船價;ferry|fare;boatman|wage"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504b-1 Q="what was a porter hired privately paid by the day or the load, and what did he earn in a year" Q_JA="相対賃銭で雇う人足、雲助、日用、背負人足の賃銭は一日いくらか、年に何日働いたか" Q_ZH="腳夫挑夫的腳錢多少，按里按擔，腳行抽頭，一年收入" TERMS="相対賃銭;雲助;人足|賃銭|一日;持夫;背負|賃;車力|賃;夫賃;人夫賃;小揚;軽子;腳夫;挑夫;腳價;腳錢;腳行;槓夫;porter|wage|day"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504c-1 Q="what did a peddler take in a day and keep after his stock, and what did a small shopkeeper's household earn in a year" Q_JA="棒手振や振売の一日の売上と利益はいくらか、小商人の一年の家計と収入はいくらか" Q_ZH="小販貨郎一天賺多少錢，小店主一家一年的收入" TERMS="振売|利;棒手振;振売札;小間物屋;荒物屋;煙草屋;蕎麦屋|利益;行商|収入;貨郎;小販;小本生意|利;店鋪|盈餘;peddler|earn;hawker|profit;shopkeeper|income"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504c-2 Q="what did a fishing household and a sailor on a coastal ship earn in a year, and what share went to the boat owner" Q_JA="網元と網子の配分、漁師の一年の収入、廻船の水主の給金はいくらか" Q_ZH="漁戶一年的收入，船主與漁夫分成，水手舵工的工食銀" TERMS="網元|網子;代分け;地曳網|給;鰹|船|配分;鯨組|給;水主|給金;水主|給銀;切出;帆待;漁戶|銀;水手|工食;舵工|工食;漁船|分;fisherman|share;sailor|wage"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504c-3 Q="what did a miner, a woodcutter or a charcoal burner earn a day and a year" Q_JA="佐渡・生野・別子の鉱山の大工・水替の賃銭、杣・木挽・炭焼の賃銭はいくらか" Q_ZH="銅廠砂丁礦工的工錢，樵夫燒炭工人的收入" TERMS="佐渡|水替;生野|銀山|賃;別子|銅山|賃;石見|銀山|賃;金掘|賃;山師|稼;杣|賃;木挽|賃;炭焼|賃;砂丁|工;礦工|工錢;銅廠|工;燒炭|工;樵|錢;miner|wage;charcoal burner"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=504c-4 Q="what did a woman earn at piecework spinning, weaving, reeling silk or sewing, and what share of the household's income was it" Q_JA="賃機・賃織・糸取り・仕立の女の賃銭は一日いくらか、農間余業の家計に占める割合" Q_ZH="婦女紡紗織布繅絲做針線一天賺多少，佔家庭收入多少" TERMS="賃機;賃織;賃糸;糸取|賃;糸引|賃;綿打|賃;仕立|賃;洗濯|賃;女工|賃;農間余業|収入;防長風土注進案;紡紗|日;織布|工錢;繅絲|工;針線|錢;spinning|earnings;weaving|women|income"
```
