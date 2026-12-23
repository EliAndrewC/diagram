# Feature 518's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 518's three page queues, or a brief of 518 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Tree (free on 2026-12-23) | Starts |
|---|---|---|---|---|---|
| A | diagram#56, pilgrimage | `p1-search.md`, `s1-write.md`, `s2-write.md`, `c1-check.md` | READY | `pages` | at once; waits on nothing |
| B | diagram#57, medicines | `p2-search.md`, `s3-write.md`, `s4-write.md`, `c2-check.md` | READY | `pages5` | at once; waits on nothing, and best after feature 507's queue C (`pages10`) has landed |
| C | diagram#58, gambling and the quarters | `p3-search.md`, `s5-write.md`, `s6-write.md`, `c3-check.md` | READY | `pages11` | at once; waits on nothing, and best after feature 517's queue C has registered its keys |

All twelve read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. Where the queues start one after another: A, then B, then C.

The commands, each run once from any directory, when the coordinating session decides (they bring the tree to staging, fill in `@TREE@`, commit it and start the queue):

```
PS=1b bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh "" specs/518-money-pilgrimage-medicine-and-pleasure-quarters A p1-search s1-write s2-write c1-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh 5 specs/518-money-pilgrimage-medicine-and-pleasure-quarters B p2-search s3-write s4-write c2-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh 11 specs/518-money-pilgrimage-medicine-and-pleasure-quarters C p3-search s5-write s6-write c3-check
```

## Before each launch

1. This feature stands on staging: the command merges `refs/heads/staging` into the tree and stops where a brief is missing.
2. The tree is still free: the command refuses one that is not clean or where a session runs.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (`free -g`): on 2026-12-23 at 1:50 PM Eastern its guard killed a process at 8.3 of 10 GB in use. One queue at a time where it is near that.

## State to fill in

- **What waits on another feature** (2026-12-23): questions written in the page trees and not landed: 0495, 0497, 0498, 0511, 0516 and 0521 (`pages10`, feature 507), 0505 (`pages4`, 514), 0522 and 0523 (`pages6`, 517), and feature 517's question on a banquet with entertainers, not written yet. No queue waits for them: a figure of theirs goes under `WAITS ON:`, and T04 (#56), T06 (#57) or T08 (#58) names it once it has landed.
- **Keys other page trees were defining** (2026-12-23) stand in each write brief, "Keys other trees held". No queue waits for them. The ones that weigh most are queue C's: `morisada-manko-21-ndl` (`pages7`) for Kyoto's and Osaka's charges and `nightless-city-1899` (517's queue C) for contracts.
- **The archive searches owed: all twelve.**
  - **HOLD: ON since 1:47 PM Eastern on 2026-12-22**, when the container's memory filled and the search program was killed. **No session runs one until the coordinating session writes OFF on this line**; only it changes the line, and files it onto staging, where the queues read it.
  - **When it says OFF**: the queue's search or write session, or its next continuation, runs its own queue's searches FIRST, each ALONE, one at a time across every tree, in the background, as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T10 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T04, T06, T08); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEYS | Questions | State |
|---|---|---|---|
| A | 518a-1, 518a-2, 518a-3, 518a-4 | #56 Q1 to Q4 | all owed |
| B | 518b-1, 518b-2, 518b-3, 518b-4 | #57 Q1 to Q4 | all owed |
| C | 518c-1, 518c-2, 518c-3, 518c-4 | #58 Q1 to Q4 | all owed |

In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED. The Japanese and Chinese words are what is searched for; the search briefs give the reading and meaning of the chief ones.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518a-1 Q="what a commoner pilgrim spent in a day on the road, on lodging, meals, sandals, ferries, tolls and tips" Q_JA="庶民の道中日記にみる一日の費用、旅籠代・昼飯代・草鞋代・渡し賃" Q_ZH="香客朝山進香每日盤費、店錢、飯錢" TERMS="道中日記|旅籠;旅籠代|昼飯;参宮|入用;道中|小遣;巡礼|木銭;進香|盤費;香客|店錢;pilgrim|mon;pilgrimage|expenses"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518a-2 Q="what a whole pilgrimage from Edo to Ise and back cost one person, how many days it took, and how it was paid for" Q_JA="伊勢参宮の総費用と日数、餞別や講による路銀の調達" Q_ZH="朝山進香往返共費銀若干，幾日" TERMS="伊勢参宮|費用;参宮|路銀;参宮|餞別;道中|総費用;路用|両;進香|銀;pilgrimage|total;Ise|ryo"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518a-3 Q="what the pilgrimage guides (oshi) of Ise and other shrines charged for lodging, sacred dances, prayers and amulets, by grade" Q_JA="御師の宿泊料・神楽料・御祓・初穂の額、等級別" Q_ZH="香客住持房、香稅、祈禱銀" TERMS="御師|神楽;太々神楽|両;坊入|料;御師|初穂;宿坊|料;御祓|代;香稅|錢;oshi|fee;kagura|ryo"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518a-4 Q="what members of a pilgrimage club paid in a year and how the club chose who went" Q_JA="伊勢講・代参講・富士講の掛金と代参者の選び方" Q_ZH="香會、香社每月會錢，如何輪流" TERMS="伊勢講|掛;代参|鬮;代参講|講金;富士講|掛金;講田|伊勢;香會|會錢;pilgrimage|club;confraternity|dues"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518b-1 Q="what a packet of patent or peddled medicine cost, and what a household spent on medicine in a year" Q_JA="売薬・置き薬・寺社の薬の一包の値段と、家の一年の薬代" Q_ZH="成藥、丸散膏丹每服每包的價錢，一家一年藥費" TERMS="売薬|一包;富山|売薬;反魂丹|文;万金丹|文;懸場帳|薬;薬代|一ヶ年;丸藥|每丸;膏藥|文;medicine|packet;patent medicine|mon"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518b-2 Q="what Korean ginseng cost by weight against silver, and the common Chinese drugs" Q_JA="朝鮮人参一匁・一斤の値段と、甘草・大黄など薬種の値段" Q_ZH="人參每兩每斤的價銀，甘草、大黃等藥材價" TERMS="朝鮮人参|匁;人参|一斤;薬種|値段;甘草|斤;大黄|斤;人參|每兩;藥材|價銀;ginseng|silver;ginseng|catty"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518b-3 Q="what a session of moxa, acupuncture or massage cost as a treatment" Q_JA="灸・鍼・按摩の一回の料金" Q_ZH="針灸、艾灸、推拿每次的價錢" TERMS="灸|文;灸治|代;鍼|療治;針治|代;按摩|文;針灸|錢;推拿|錢;moxa|mon;acupuncture|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518b-4 Q="what a week's course of a physician's medicine cost a townsman, apart from the visit" Q_JA="町人が払った医者の薬代、七日分・一貼の値段" Q_ZH="醫生開方，每帖藥、一療程的藥錢" TERMS="薬代|七日;薬|一貼;薬礼|日分;煎薬|一服;藥錢|帖;藥資|文;medicine|days;physician|packets"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518c-1 Q="what was staked at commoners', merchants' and samurai's games, and what share the gambling house took" Q_JA="博奕の賭金と、胴元・貸元の寺銭の割合" Q_ZH="賭場的賭注，抽頭幾分" TERMS="博奕|寺銭;博奕|賭金;丁半|文;貸元|寺銭;博奕|両;賭場|抽頭;賭|頭錢;gambling|stakes;gambling|percent"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518c-2 Q="what an evening with a courtesan cost by rank in the licensed quarters, with the house's and the teahouse's charges" Q_JA="吉原・島原の遊女の揚代、格付けごとの値段、茶屋・祝儀" Q_ZH="妓院纏頭、夜度資，按等第的價銀" TERMS="揚代|匁;遊女|揚代;太夫|匁;吉原細見|分;揚屋|代;妓|纏頭;夜度|兩;courtesan|fee;Yoshiwara|bu"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518c-3 Q="what it cost to buy out a courtesan's contract, by rank" Q_JA="遊女の身請の金額、格付けごと" Q_ZH="妓女贖身的價銀" TERMS="身請|両;身請金|遊女;身受|金;贖身|兩;贖身|金;courtesan|ransom;redeemed|courtesan"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=518c-4 Q="what a brothel or broker paid a family for a daughter's term, for how many years, and how debt kept the term from ending" Q_JA="遊女奉公・飯盛女の年季証文、身代金の額と年数、借金による年季の延長" Q_ZH="賣女為娼、典身文契的身價銀與年限" TERMS="遊女奉公|年季;飯盛女|年季;身代金|年季;身売|両;年季奉公|借金;賣身|契;典身|兩;indenture|brothel;daughter|sold"
```
