# Feature 510's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 510's three page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 510 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Starts |
|---|---|---|---|---|
| A | diagram#42, a fisherman's living | `s1-write.md`, `c1-check.md` | READY | in any free page tree, beside the others; best once 0425 and 0411 to 0414 have landed |
| B | diagram#43, fishing villages | `s2-write.md`, `c2-check.md` | READY | the same; waits on nothing |
| C | diagram#44, how fishermen were taxed | `s3-write.md`, `c3-check.md` | READY | the same; best once 0398, 0405, 0411, 0413 and 0425 have landed |

All six read `shared.md` first. Every queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. The three may run side by side: no page is written by two of them, and the sources two of them cite are named in their briefs.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **Questions this feature answers by reference, in other trees** (observed 2026-12-22, about 7:00 PM UTC, method: each `pages*` tree's `research/questions/` listed; 0398, 0399, 0401, 0405, 0411, 0413, 0414 and 0425 read, none landed):
  - feature 504: 0425 (what fishermen and sailors earned; `pages3`), 0427 (a woman's piecework; `pages3`);
  - feature 507: 0404 and 0430 (going to law), 0405, 0415, 0421, 0422 (licenses, guild shares and dues), all in `pages10`;
  - feature 508: 0398 (what boats paid; `pages9`), 0399 and 0401 (fishing boats, nets; `pages8`), 0411 to 0414, 0420, 0429 (great nets, whaling, processed fish, fish prices, whaling abroad; `pages11`).
  - **Any queue may start without them.** What they hold is left out and waits under the handoff's `WAITS ON:`; before the reply on that issue is written, its task puts the file's name in the question, or, where the other question did not land or is silent on the part, has a page session write the part (FR-009). Correct these lines as they land.
- **The archive searches owed: all twelve** (observed 2026-12-22, method: the passes' last files read; no pass ran one).
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, two to a source; that report names no find for these pages. **The meaning half has not run**: the briefs of this close forbade it, for memory (observed 2026-12-24, method: the pass's hit file and the report of the session that ran it).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: no two queues write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T07 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **Sources other trees hold, not landed** (observed 2026-12-22, method: the page trees' registries searched by address): `awa-gun-suisan-1914` (NDL 946016; `pages8`, feature 508; queues A and B); `gyoson-ijiho-ndl-1038203` (A and B), `uchiura-gyomin-shiryo-1884975` and `kujukuri-amimoto-chronicle-ndl-1216587` (A), `sakana-osamenin-shirabe-ndl-2587569` (C), all in `pages11`, feature 508; `howell-1995-capitalism-from-within` (A; `pages3`, feature 504); `daqing-huidian-zeli-050` (C; `pages10`, feature 507). A queue whose tree does not have one leaves its finding under `FOR THE MERGE:`. The Hagi survey is cited by all three queues, one key a volume, `suo-fudoki-ndl-<pid>`.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue; what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 510a-1 | #42 Q1 | word half read 2026-12-24; meaning half owed |
| A | 510a-2 | #42 Q2 | word half read 2026-12-24; meaning half owed |
| A | 510a-3 | #42 Q3 | word half read 2026-12-24; meaning half owed |
| A | 510a-4 | #42 Q4 | word half read 2026-12-24; meaning half owed |
| B | 510b-1 | #43 Q1 | word half read 2026-12-24; meaning half owed |
| B | 510b-2 | #43 Q2 | word half read 2026-12-24; meaning half owed |
| B | 510b-3 | #43 Q3 | word half read 2026-12-24; meaning half owed |
| B | 510b-4 | #43 Q4 | word half read 2026-12-24; meaning half owed |
| C | 510c-1 | #44 Q1 | word half read 2026-12-24; meaning half owed |
| C | 510c-2 | #44 Q2 | word half read 2026-12-24; meaning half owed |
| C | 510c-3 | #44 Q3 | word half read 2026-12-24; meaning half owed |
| C | 510c-4 | #44 Q4 | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510a-1 Q="What did a fishing household make in a year, against a farming household of the same province, and how was a catch divided?" Q_JA="漁家の一年の収入はいくらか、農家と比べてどうか、漁獲は船、網、水主にどう分けたか" Q_ZH="漁戶一年收入多少，與農戶相比如何，漁獲如何在船主、網主與漁夫之間分配" TERMS="漁業|収入;漁民|収入;漁師|稼;漁家|年;漁夫|給金;網子|代;代分け;水揚|配分;浦方|銀;漁戶|歲入;漁家|銀;漁船|分;fisherman|income;fishermen|earn;catch|share;魚水揚代銀;漁船|雇工"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510a-2 Q="How many days or months a year did fishermen go to sea, which fish in which season, and what did they do the rest of the year?" Q_JA="漁期は何月か、年に何日出漁したか、漁の合間に農業、塩焼、出稼ぎをしたか" Q_ZH="漁汛在何月，一年出海幾日，漁閒時以何為業" TERMS="漁期;漁|日数;漁|農間;半農半漁;漁間|稼;漁|出稼;漁師|冬;漁汛;漁期|月;漁人|春;黃魚|汛;捕魚|季;fishing season;fishermen|farm;農業之間|漁;石首魚|三水;帶魚|冬"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510a-3 Q="How often were fishing boats and men lost, how did bad years hit fishermen, who helped widows, how deep in debt were they?" Q_JA="漁船の遭難と溺死者、不漁の年、後家の救済、漁民の借金と前貸はどうだったか" Q_ZH="漁船遭風、漁人溺死、歉收、撫恤寡婦、漁戶欠債如何" TERMS="漁船|遭難;漁船|破船;漁師|溺死;漁民|水死;不漁|年;不漁|困窮;漁|後家;漁民|借金;漁|前貸;漁|仕入金;漁船|遭風;漁人|溺;漁戶|債;fishing boat|lost;fishermen|drowned;fishermen|debt;過去帳|溺死;漁船|覆溺;漁師|前借"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510a-4 Q="What did women of fishing villages earn by diving, selling fish and processing?" Q_JA="海女の稼ぎ、鮑や海藻の採取、女の魚行商、干物加工の賃銭はいくらか" Q_ZH="漁村婦女採蠔、織網、賣魚、曬鹽，所得多少" TERMS="海女;海士|鮑;熨斗鮑;鮑|運上;天草|採;海藻|女;魚|行商|女;魚売|女;浜|女|稼;漁婦;織網|婦;採珠;蜑婦;賣魚|婦;ama|diver;abalone|women;women|fish|sell;頭役銀;打蠔;漁村|木綿"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-1 Q="How large was a fishing village in households, inhabitants and boats, and what share of a coastal province fished?" Q_JA="漁村の戸数、人数、船数はいくらか、浦の数と漁家の割合はどうか" Q_ZH="漁村戶數、人口、船數多少，沿海漁戶占幾成" TERMS="漁村|戸数;浦|家数;漁村|人数;浦|船数;浦方|家数;漁船|艘|家数;半農半漁;漁家|割合;漁村|戶;漁戶|戶;漁船|隻;疍|戶;fishing village|households;fishing village|boats"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-2 Q="Who had the right to fish where, and what did leave or a license to fish cost?" Q_JA="漁業権は誰にあったか、磯は地付、沖は入会、漁場の値段、入漁料はいくらか" Q_ZH="漁場歸誰，漁戶、漁船執照、河泊所、湖權，價銀多少" TERMS="磯|地付;沖|入会;漁場|入会;漁場|代金;網代|代;入漁料;請浦;水主浦;御菜浦;漁戶|冊;漁船|照;漁甲;河泊所;湖|契|漁;水面權;fishing right;sea tenure;fishing license;船照|漁;漁船|陋規;網門;課米;菅浦;供御人"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-3 Q="Was overfishing known before modern times and how was it handled?" Q_JA="魚が減ったので網を禁じた例、禁漁期、細目の網の禁止、鮭の種川、殺生禁断はあるか" Q_ZH="禁細網、禁漁期、竭澤而漁、禁捕碑、放生的例子" TERMS="禁漁;漁|停止|減;新規|網|禁止;細目|網;種川;鮭|川|留;殺生禁断;鮑|口開;口明け|海;數罟;細網|禁;竭澤;禁捕|碑;禁漁|碑;放生池;overfishing;closed season|fish;fine mesh;鵜|停止;毒魚;滾鉤;夜縄;取荒|魚"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-4 Q="How did villages fight over fishing grounds, what was ruled and what did a settlement cost?" Q_JA="漁場争論の裁許、内済、訴訟費用、他国漁民の入漁拒否はどうだったか" Q_ZH="爭漁場、爭湖、漁界訴訟、械鬥、判決與費用如何" TERMS="漁場|争論;海境|争論;網|出入|裁許;漁場|内済;漁|訴訟|入用;旅網;他国|漁師;漁場|裁許;爭湖;湖案;漁界;漁場|械鬥;漁戶|訟;fishing ground|dispute;fishing|lawsuit;出入|入用;訴訟|入用;鄱陽湖|漁"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510c-1 Q="How was a fishing village taxed in Japan and what share of the catch did it come to?" Q_JA="海高、浦役、水主役、船役、網役、魚の十分一運上、小物成は漁獲の何割か" TERMS="浦役;水主役;加子役;船役|漁;網役;網|運上;十分一|魚;五分一|魚;漁業|運上;海高;海上高;小物成|漁;肴|上納;御菜|魚;漁|年貢;fishing|tax;catch|tax;口銀|魚;分一|魚;海上石;水主米;加子米;海高;二分口;網地|年貢;供御人|魚;廿分一"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510c-2 Q="How were fishermen taxed in China under the Ming and Qing and what share of the catch did it come to?" Q_ZH="魚課、河泊所、漁船稅、漁鹽，稅額多少，占漁獲幾成" TERMS="魚課;漁課;河泊所;漁戶|課;漁船|稅;漁網|稅;魚稅;漁鹽;漁戶|鹽;魚鮮|課鈔;魚油|翎鰾;蜑戶|課;fish tax|Ming;fishing tax;罾|稅;漁船|規禮;原額|漁;水餉;塭餉"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510c-3 Q="What did fish wholesalers take between boat and buyer, what did they pay the lord, what share of the city price reached the fisherman?" Q_JA="魚問屋の口銭、仕入金と前貸、五十集、冥加金、魚の市中値段と浜値はいくらか" Q_ZH="魚行、牙行抽用、放賬、牙稅，漁民所得幾成" TERMS="魚問屋|口銭;魚問屋|仕入;問屋|漁|前貸;五十集;魚市場|口銭;魚問屋|冥加;魚問屋|運上;生魚|問屋;日本橋|魚;雑喉場;魚行|抽;魚行|牙;鮮魚|行;冰鮮|行;fish wholesaler|commission;fish market|broker;本途|魚;漁師手取;浜値;淀|魚市;塩合物;魚棚;漁行;牙帖|魚;漁牙"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510c-4 Q="How much of a catch was eaten, bartered or sold outside the taxed market, and did the authorities allow for it?" Q_JA="漁獲の自家消費、抜荷、抜売、隠し売り、菜魚、物々交換はどのくらいか" Q_ZH="漁戶自食、私賣、漏稅、以魚易米，多少" TERMS="魚|抜売;魚|抜荷;漁|隠;魚|密売;網|菜魚;浜|貰い;魚|米|交換;漁|自家;魚|漏稅;魚|私賣;以魚易米;漁戶|隱匿;fish|smuggl;fish|barter;fish tithe;抜魚;菜魚;沖売;直売|漁人;Christ's dole;fisketiende"
```
