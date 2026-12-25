# Feature 512's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 512's three page queues (`make page-session BRIEF="<write> [<write>] <check>"`), or a brief of 512 sends you here for the state of an archive search.

| Queue | Questions | Briefs, in order | State | Starts |
|---|---|---|---|---|
| A | diagram#46 Q1 stone, diagram#47 Q2 heavy goods | `s1-write.md`, `c1-check.md` | READY | in any free page tree, beside the others; waits on nothing |
| C | diagram#47 Q1 goods that spoil, Q3 light goods, Q4 a rule, and the comparative question | `s3-write.md`, `s4-write.md`, `c3-check.md` | READY | the same; best once 0413 and 0414 have landed |
| B | diagram#46 Q2 bricks and tiles, Q3 lime and clay, Q4 timber | `s2-write.md`, `c2-check.md` | READY | the same; best last, once 0443 and 0451 have landed |

All read `shared.md` first. Every queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. The three may run side by side: no page is written by two of them, and the sources two of them cite are named in their briefs.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **Questions this feature answers by reference, in other trees** (observed 2026-12-23, method: each `pages*` tree's `research/questions/` listed; 0413, 0443 and 0445 read, none landed):
  - feature 504: 0445 (what woodcutters and charcoal burners earned; `pages3`);
  - feature 507: 0441 (a carpentry repair), 0443 (replastering), 0444 (a house's yearly upkeep), 0451 (reroofing), all in `pages2`;
  - feature 508: 0413 (dried, salted and fertilizer fish, and how far it went), 0414 and 0420 (what fish cost), all in `pages11`;
  - feature 510: 0449 (the fish wholesalers; `pages9`).
  - **Any queue may start without them.** What they hold is left out and waits under the handoff's `WAITS ON:`; before the reply on that issue is written, its task puts the file's name in the question, or, where the other question did not land or is silent on the part, has a page session write the part (FR-009). Correct these lines as they land.
- **The archive searches owed: all nine** (observed 2026-12-23, method: the passes' last files read; no pass ran one).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: no two queues write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T06 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **Sources other trees hold, not landed** (observed 2026-12-23, method: the page trees' registries searched by address), all queue B's: `ryodame-fushin-3-ndl` (NDL 2587637; `pages2`, feature 507), `kujirabune-shirabe-8-ndl` (NDL 2548348; `pages2`), `osaka-shi-shi-2-ndl` (NDL 980476; `pages10`, feature 507), `tosa-rinseishi-ndl-1243025` (`pages9`). Where the tree does not have one, its finding goes under `FOR THE MERGE:`.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue; what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 512a-1 | #46 Q1 | run 2026-12-24 |
| A | 512a-2 | #47 Q2, and #46 Q2's carriage | word half read 2026-12-24; meaning half owed |
| B | 512b-1 | #46 Q2 | run 2026-12-24 |
| B | 512b-2 | #46 Q3 | run 2026-12-24 |
| B | 512b-3 | #46 Q4 | word half read 2026-12-24; meaning half owed |
| C | 512c-1 | #47 Q1, fish | word half read 2026-12-24; meaning half owed |
| C | 512c-2 | #47 Q1, greens, fruit, tofu, seaweed | word half read 2026-12-24; meaning half owed |
| C | 512c-3 | #47 Q3 | word half read 2026-12-24; meaning half owed |
| C | 512c-4 | #47 Q4 | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512a-1 Q="What did a block, slab or load of stone cost at the quarry, by kind and finish, and what did a quarryman or a stonemason earn a day?" Q_JA="切石、敷石、間知石、割栗石の値段と、石切・石工の一日の手間賃はいくらか" Q_ZH="石料每丈價銀多少，石匠每工工價多少" TERMS="石工|匁;石切|匁;石工|手間;石代;切石|銀;敷石|銀;伊豆石|代;大谷石|代;御影石|代;石匠|每工;石料|每丈;石板|價;青石|銀;條石|每丈;stonemason|wage;quarry|price;paving|stone"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512a-2 Q="How far were stone, firewood, charcoal, grain, brick and tile carried by land and by water before carriage cost too much, and what did builders use instead of stone?" Q_JA="石材・薪・炭・米・瓦は陸路と水路でどこまで運ばれ、運賃はいくらで、石の代わりに何を使ったか" Q_ZH="石料磚瓦柴炭米穀水陸運輸多遠，運價多少，何處以磚代石" TERMS="石船|運賃;石材|運賃;石丁場|船;伊豆|石船;石|海上;石料|運價;大石|旱船;以磚代石;採運維艱;薪|舟運;柴|運|里;瓦|船|運賃;stone|freight;brick|carriage;firewood|distance"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512b-1 Q="What did fired bricks and roof tiles cost at the kiln and in the city, how many did a kiln make, and where were bricks used?" Q_JA="瓦や煉瓦は窯元と都市でいくらで売られ、一窯で何枚焼き、煉瓦はどこで使われたか" Q_ZH="磚瓦在窯廠和城市的價格是多少，一窯燒多少，土坯與夯土價多少" TERMS="瓦|直段;瓦|百枚;瓦|壱万枚;瓦師|窯;煉瓦|慶応;磚|價;城磚|銀;臨清|磚;土坯|銀;夯土|銀;磚窯|每窯;brick|price;tile|price;kiln|bricks"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512b-2 Q="What did lime, plaster and wall clay cost by the bale or load, what did a bale weigh, and how much went into a wall?" Q_JA="石灰・漆喰・壁土は一俵一荷いくらで、一俵は何貫、壁一間にどれだけ使ったか" Q_ZH="石灰、灰泥每百斤多少銀，每丈牆用灰多少" TERMS="石灰|俵;漆喰|樽;壁土|荷;荒木田土|荷;蠣灰|俵;石灰|貫目;壁|坪|土;石灰|千斤;石灰|每丈;灰|每丈|牆;lime|price;plaster|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512b-3 Q="What did building timber cost by species and size in the city and near the forest, and what did rafting and shipping add?" Q_JA="材木は木場と山元でいくらで、筏流しと船賃でいくら増えたか" Q_ZH="杉木楠木在城市和產地每根多少銀，放排運費多少" TERMS="材木|直段;杉|四寸角;檜|角;欅|代;松|板|匁;山元|直段|木;川下|賃;海上|運賃|木;杉木|每根;楠木|價;木簰|銀;timber|price;raft|cost"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512c-1 Q="How far and for how many days was fresh sea fish carried inland, and what did salted or dried fish cost there against fresh fish at the coast?" Q_JA="鮮魚は内陸へどこまで何日で運ばれたか、塩魚・干魚の内陸の値段は浜の生魚と比べてどうか" Q_ZH="冰鮮海魚運到內地多遠幾日，醃魚鯗魚在內地價格多少" TERMS="鮮魚|荷;塩鰤;鯖|街道;押送船;無塩|魚;塩魚|値段;活船;冰鮮;鰣魚;白鯗;鹹魚|價;fresh fish|inland;salted fish|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512c-2 Q="How far were fresh vegetables, fruit, tofu and fresh seaweed carried to a city and still sold fresh?" Q_JA="江戸近郊の野菜・果物・豆腐・生の海藻はどこから何里運ばれたか" Q_ZH="城郊蔬菜、鮮果、豆腐、荔枝運多遠，幾日變味" TERMS="前栽物;青物|里;練馬|大根;小松川;下肥|船;豆腐|売;蜜柑|船;荔枝|日;負郭;蔬菜|城;market garden|city;night soil|vegetables"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512c-3 Q="What did incense, medicine, dye, paper or fine cloth cost at the source against the far end, and where did such a trade not reach?" Q_JA="沈香・薬種・人参・紙・染料・織物は産地と遠国でいくら値段が違ったか、届かなかった土地はどこか" Q_ZH="沉香、藥材、人參、紙張、染料產地與遠方價格相差多少，何處不通商販" TERMS="沈香|値;伽羅|代;売薬|越中;人参座;松前|値段;藍玉|値段;紙|産地|値段;沉香|價;人參|價;藥材|販;商賈不至;ginseng|price;aloeswood|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=512c-4 Q="Did anyone state a rule for how much of a price carriage could take, or how far or how many days a good could be carried, before trade stopped?" Q_JA="運賃は価格の何割まで許されたか、荷が軽く価の高い物が遠くへ行くという説はあるか" Q_ZH="百里不販樵之類，腳價占貨值幾成則不販" TERMS="運賃|価格|割合;荷|軽|価|高;百里不販樵;粟行三百里;物輕;腳價|貨;運費|占|價;Thünen;freight|share|price;value-to-weight"
```
