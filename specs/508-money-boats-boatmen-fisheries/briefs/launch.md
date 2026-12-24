# Feature 508's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 508's three page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 508 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | Starts |
|---|---|---|---|
| A | diagram#40, boats, gear, shipwrights | `s1-write.md`, `c1-check.md` | in any free page tree, before, after or beside the others |
| B | diagram#41, boatmen and river passage | `s2-write.md`, `c2-check.md` | the same; best once feature 504's ferries question has landed |
| C | diagram#45, fisheries as businesses | `s3-write.md`, `c3-check.md` | the same; best NOT while feature 504's queue C is written and not landed (both cite Koga and Howell, and the second to reserve a key is refused): before it starts, or after it lands |

All six read `shared.md` first. Every queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. The three may run side by side: no page is written by two of them, and the sources two of them cite are named in their briefs.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **Other trees' questions** (`git -C /diagram worktree list`; the newest files of each `pages*` tree's `research/questions/`). On 2026-12-22, about 2:15 PM Eastern: feature 488's 0369 to 0379, feature 504's 0380 to 0386, feature 506's 0387 to 0394, in seven page trees. `make reserve` keeps the numbers of every tree apart.
- **Feature 504's two questions**, for queues B and C:
  - diagram#33 Q4: `0386-what-did-a-ferry-or-river-crossing-cost-and-what-did-boatmen-earn`, written in `pages5`, not landed (observed 2026-12-22, method: that tree's `research/questions/` listed; the file not read). Correct this line as it lands.
  - diagram#39 Q2, fishermen and sailors: not written yet (504's T05).
  - **B and C may start without them.** What they hold waits under the handoff's `WAITS ON 504:`; before the reply on #41 or #45 is written, T04 or T06 puts the file's name in the question, or, where 504's question did not land or is silent on the part, has a page session write that part from 504's pass and searches (FR-009).
- **The archive searches owed: all twelve** (observed 2026-12-22, method: the three passes' last files read; no pass ran one).
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, two to a source; nothing was added; one lead, not written in: the build and repair allowances of state ferries and rescue boats (`daqing-huidian-zeli-135`), for 0399 to 0402. **The meaning half has not run**: the brief of this close forbade it, for memory (observed 2026-12-24, method: the pass's log and hit file).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: no two queues write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T07 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **Sources feature 504 holds, not landed** (observed 2026-12-22, method: the page trees' registries searched by address): `iwashimizu-monjo-4-ndl` (queue B), `oumayagashi-watashi-1865-ndl` (queue A), both in `pages5`.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` because another tree held its source's key, or because another queue of this feature writes it (queue A's Yodo load from B; its great-net outfit, Izu net, seine boats and hemp and whaling nets' share from C), is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue; what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 508a-1 | #40 Q1 | word half read 2026-12-24; meaning half owed |
| A | 508a-2 | #40 Q2 | word half read 2026-12-24; meaning half owed |
| A | 508a-3 | #40 Q3 | word half read 2026-12-24; meaning half owed |
| A | 508a-4 | #40 Q4 | word half read 2026-12-24; meaning half owed |
| B | 508b-1 | #41 Q1 | word half read 2026-12-24; meaning half owed |
| B | 508b-2 | #41 Q2 | word half read 2026-12-24; meaning half owed |
| B | 508b-3 | #41 Q3 | word half read 2026-12-24; meaning half owed |
| B | 508b-4 | #41 Q4 | word half read 2026-12-24; meaning half owed |
| C | 508c-1 | #45 Q1 | word half read 2026-12-24; meaning half owed |
| C | 508c-2 | #45 Q2 | word half read 2026-12-24; meaning half owed |
| C | 508c-3 | #45 Q3 | word half read 2026-12-24; meaning half owed |
| C | 508c-4 | #45 Q4 | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED; pass a wrote alternatives with `|`, which would find almost nothing. The words are the passes', set right and widened.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508a-1 Q="What did a small boat or fishing boat cost to build or buy, how long did it last, what was its yearly repair?" Q_JA="小舟や漁船の新造費、売買価格、耐用年数、修復費はいくらか" Q_ZH="小船、漁船的造價、買賣價格、使用年限與歲修費用" TERMS="漁船|代金;漁船|新造;猟船|両;小舟|代;船壱艘;舟壱艘;船|新造|匁;船|修復|匁;鰹船;舢板|銀;漁船|造價;小船|價銀;歲修|船;fishing boat|cost;sampan|price;skiff|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508a-2 Q="What did a river barge, a passenger river boat, a ferryboat or a grain transport boat cost, and what did it carry?" Q_JA="高瀬舟、三十石船、渡船の建造費と積載量、乗客数はいくらか" Q_ZH="漕船、內河船、渡船的造價與載重多少" TERMS="高瀬舟|代;高瀬船|両;高瀬船|新造;三十石船;渡船|新造;渡船|入用;上荷船|代;茶船|新造;漕船|造價;漕船|料價;漕船|大修;淺船|銀;渡船|造價;river barge|cost;ferry|build;grain boat|taels"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508a-3 Q="What did sails, fishing nets, oars, anchors and rope cost, and what share of a fishery's capital were its nets?" Q_JA="帆、漁網、櫓、碇、綱の値段、漁業資本に占める網の割合はいくらか" Q_ZH="帆、漁網、櫓槳、錨、繩索的價格多少" TERMS="松右衛門帆;木綿帆|匁;莚帆;筵帆;帆|一反|匁;地曳網|両;地引網|代;漁網|代;網|仕立|両;櫓|挺|匁;碇|貫|匁;鉄碇|両;漁網|銀;船帆|銀;鐵錨;sailcloth|price;fishing net|cost;anchor|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508a-4 Q="What did a shipwright earn a day against a house carpenter, how many days went into a boat, how were boatyards run?" Q_JA="船大工の作料、手間賃、船一艘に要する人数、造船所の経営はどうだったか" Q_ZH="船匠工銀、造船工數、船廠經營如何" TERMS="船大工|作料;船大工|手間;船大工|賃;舟大工;船番匠;船大工|仲間;造船|工数;船匠|工銀;船匠|工食;船廠|工;船木作;shipwright|wage;shipwright|day;boatyard"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508b-1 Q="What did a river boatman or boat tracker earn a day, a trip, a year?" Q_JA="川船の船頭、水主、曳き子の給金はいくらか" Q_ZH="船夫、縴夫的工錢多少" TERMS="川船|船頭|給;船頭|給金;船頭|賃銭;水主|給銀;水主|給金;曳子;曳き子;綱引|賃;縴夫|工食;縴夫|文;船工|工價;船戶|工錢;水手|工食;boatman|wage;boatmen|pay;tracker|wage"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508b-2 Q="What did a passenger pay on a river boat, up and down?" Q_JA="川船の乗合の船賃、上りと下りはいくらか" Q_ZH="內河客船的船價多少" TERMS="乗合|船賃;三十石船|賃;三十石|文;早船|船賃;借切|船;夜船|賃;川船|船賃;舟賃|文;高瀬舟|賃;搭船|錢;客船|船價;船錢;river boat|fare;passenger|boat fare"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508b-3 Q="Who could run boats on a river, what did a license or share cost, and how did a boat's owner split the takings with the crew?" Q_JA="川船の株、仲間、船数、角倉の支配、株の値段はいくらか、船主と船頭、水主の配分はどうだったか" Q_ZH="船行、埠頭、牙帖、船幫，牙帖價銀多少，船主與水手如何分賬" TERMS="船主|船頭|配分;船頭|歩合;川船|代分;船戶|水手|分;boat owner|crew|share;過書座;過書船;船株;舟株;高瀬川|角倉;川船|仲間;川船差配;川船役所;河岸問屋|株;伏見船;船行|牙帖;埠頭|船戶;船幫;boat guild;licensed boat"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508b-4 Q="What taxes and tolls did river boats pay?" Q_JA="川船年貢、役銀、運上、船番所の船改め、石銭はいくらか" Q_ZH="船鈔、鈔關、梁頭、船料、船戶的稅多少" TERMS="川船|年貢;川船|役銀;川船|運上;高瀬舟|運上;船役銀;船役|文;船運上;石銭;帆別銭;船鈔;梁頭;船料|鈔關;鈔關|兩;漁船|稅;boat tax;river toll"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508c-1 Q="What did a large net fishery cost to run and what did it return?" Q_JA="地曳網、鰊漁、鰹漁の経営、網主の仕入金と水揚、代分けはどうだったか" Q_ZH="漁網、網船的資本、漁獲、船主與漁夫的分成如何" TERMS="網主|水主;網主|配分;網主|両;地曳網|両;地引網|経営;九十九里|鰯;場所請負|運上金;建網|両;鰊|漁夫|給;鰹船|代分;鰹漁|両;網船|資本;漁船|分成;net owner|share;herring|contractor"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508c-2 Q="What did a whaling group cost, how many whales did it take, what was a whale worth?" Q_JA="鯨組の経費、捕獲頭数、鯨一頭の代銀はいくらか" TERMS="鯨組;捕鯨|貫目;鯨一頭;鯨|代銀;益冨組;益富組;太地|鯨;生月|鯨;鯨油|升;鯨肉|斤;鯨|運上;whaling|oil;whaling|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508c-3 Q="What did dried, salted and fertilizer fish cost and how much of the catch was processed?" Q_JA="干鰯、〆粕、鰹節、昆布、塩魚の値段と、漁獲のうち加工された割合はいくらか" Q_ZH="鹹魚、魚乾、鯗的價格多少" TERMS="干鰯|俵;干鰯|匁;〆粕|両;鰊粕;鰹節|匁;鰹節|両;身欠鰊;昆布|斤;塩鮭|両;塩魚|匁;俵物|斤;鹹魚|斤;鹹魚|錢;魚乾;鯗;hoshika;dried bonito;salted fish|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=508c-4 Q="What did fish cost at the landing and in the city, and what share of food spending was fish?" Q_JA="鰯、鯖、鯛、鰹、塩鮭、貝、海藻の値段、家計に占める魚代はいくらか" Q_ZH="魚價每斤多少文" TERMS="鰯|文;鯖|文;鯛|匁;鯛|文;鰹|文;初鰹;塩鮭|文;蛤|文;蜆|文;海苔|文;魚代;肴代;魚|每斤;魚價;鮮魚|文;fish|price;fish|household"
```
