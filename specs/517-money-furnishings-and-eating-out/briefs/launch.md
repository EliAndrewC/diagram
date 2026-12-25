# Feature 517's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 517's three page queues (`make page-session BRIEF="<write> ... <check>"`), or a brief of 517 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Starts |
|---|---|---|---|---|
| A | diagram#54 Q1, Q2: floor mats, bedding, window paper | `s1-write.md`, `c1-check.md` | READY | first, in any free page tree; waits on nothing |
| B | diagram#54 Q3, Q4: chests, umbrellas, sandals and clogs | `s2-write.md`, `c2-check.md` | READY | at once, beside A, in any other free page tree; waits on nothing |
| C | diagram#55, eating out by grade | `s3-write.md`, `s4-write.md`, `c3-check.md` | READY | at once, beside A and B, in any other free page tree; waits on nothing |

All seven read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **What waits on another feature** (2026-12-23): questions written in the page trees and not landed, each brief naming its own: 0476 and 0485 (`pages`, feature 514), 0494 (`pages2`, 515), 0497 (`pages10`, 507), 0503 and 0505 (`pages4`). No queue waits for them: a figure of theirs goes under `WAITS ON:`, and T04 (#54) or T06 (#55) names it once it has landed.
- **Keys other page trees were defining** (2026-12-23) stand in each brief, "Keys other trees held". No queue waits for them: a tree synced after they land uses them; otherwise the part goes under `WAITS ON:`. The one that weighs most is `morisada-manko-21-ndl` (`pages7`, feature 515's queue B): every Kyoto and Osaka fee of S4's rests on it, so where the queues start one after another, C goes last.
- **The archive searches owed: all eight** (observed 2026-12-23, method: the passes' last files read; no pass ran one).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The word half of 517a-1, 517a-2, 517b-3 and 517b-4 ran 2026-12-24** (method: one scan of each key's TERMS, and some sixty pairs of words more, over the archive's texts, two words of a set within 120 characters of each other and a sum of money beside them; every hit in a source the page did not cite was read). Written in: 0517, 0518, 0522 and 0523. The meaning half has not run: that session was forbidden it, for memory.
  - **The word half of 517c-1 and 517c-2 ran 2026-12-24** (method: one scan of each key's TERMS with some thirty pairs of words more, two words of a set within 120 characters of each other and a sum of money beside them; 79 and 15 sources hit). Written in: 0526 (a retainer's soba, about 1860; a cookshop's bowl at Kaifeng) and 0535 (noon meals on the road, 1419 and 1563). Read and left out: a rice brokers' New Year feast at Edo at "gold 8 monme 2 bu" a head (`kikkoman-kuramae-fudasashi`: the unit cannot be told, nor whether a restaurant served it). 517d-3 and 517d-4 had their word half the same day, on 0536 to 0538.
  - **Why the meaning half of all eight is not run at the close (T08)**: the page sessions of 2026-12-24 were forbidden any search by meaning, the machine being short of memory. So each "nothing found" on the pages keeps its provisional mark in the page's own comment, and one is run again by whoever next works on that question.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T08 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T04 for #54, T06 for #55); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 517a-1 | #54 Q1 | word half read 2026-12-24; meaning half not run, for the reason below |
| A | 517a-2 | #54 Q2 | word half read 2026-12-24; meaning half not run, for the reason below |
| B | 517b-3 | #54 Q3 | word half read 2026-12-24; meaning half not run, for the reason below |
| B | 517b-4 | #54 Q4 | word half read 2026-12-24; meaning half not run, for the reason below |
| C | 517c-1 | #55 Q1 | word half read 2026-12-24; meaning half not run, for the reason below |
| C | 517c-2 | #55 Q2 | word half read 2026-12-24; meaning half not run, for the reason below |
| C | 517d-3 | #55 Q3 | word half read 2026-12-24; meaning half not run, for the reason below |
| C | 517d-4 | #55 Q4 | word half read 2026-12-24; meaning half not run, for the reason below |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517a-1 Q="what a new tatami mat cost by grade, what re-covering it with a new facing cost, and how many years passed between re-coverings" Q_JA="畳の新調、畳表、表替の値段と、何年ごとに表替をしたか" Q_ZH="草席、蘆席、蒲席的價銀，幾年更換" TERMS="畳表|匁;表替|畳;畳|代銀;琉球表|壱枚;畳刺|手間;疊|面替;席|價銀;tatami|price;mats|re-covered"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517a-2 Q="what a cotton-stuffed futon, sleeping robe, quilt or bedding set cost, and re-papering a shoji screen" Q_JA="木綿の夜着・蒲団の値段、障子の張替の代" Q_ZH="棉被、被褥、鋪蓋的價銀，糊窗紙" TERMS="夜着|蒲団;蒲団|代;布団|匁;障子|張替;障子|代;棉被|錢;鋪蓋|兩;quilt|tael;futon|price;shoji|paper"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517b-3 Q="what a chest of drawers, long chest, wicker clothes box, traveling box, hide chest and oiled paper umbrella cost" Q_JA="箪笥・長持・葛籠・挟箱・柳行李・番傘・蛇の目傘の値段" Q_ZH="衣箱、皮箱、木箱、雨傘的價銀" TERMS="箪笥|代;長持|代;葛籠|代;挟箱|代;傘|壱本;傘|匁;皮箱|每個;雨傘|每把;umbrella|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517b-4 Q="what straw sandals, zori and wooden clogs cost a pair, and how many days or how far a pair of straw sandals lasted on the road" Q_JA="草鞋・草履・下駄・雪踏は一足いくらで、草鞋は何日、何里もったか" Q_ZH="草鞋、木屐每雙價錢，草鞋穿幾日" TERMS="草鞋|一足;わらじ|文;草履|一足;下駄|一足;雪踏|匁;草鞋|里;草鞋|雙;木屐|雙;sandals|pair"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517c-1 Q="what a bowl of soba or udon and a cheap set meal cost at a noodle shop, eating house or roadside teahouse, and what came with it" Q_JA="蕎麦屋・饂飩屋・一膳飯屋・茶屋の昼飯の値段と献立" Q_ZH="麵館、飯鋪、茶館一碗麵、一頓飯的價錢" TERMS="蕎麦|一膳;そば切|文;饂飩|文;一膳飯|文;百膳|料理;昼飯|文;中食|代;茶漬|文;弁当|一人前;soba|mon;noodles|cash;麵館|每碗;飯鋪|文"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517c-2 Q="what a meal for one person cost at an ordinary restaurant or a teahouse with food, with and without sake" Q_JA="料理屋・料理茶屋の一人前の値段、酒の有無" Q_ZH="酒樓、酒館每人每席的價錢" TERMS="料理屋|匁;料理茶屋|一人前;一人前|匁;酒肴|代;居酒屋|文;restaurant|monme;teahouse|meal;酒樓|每席;酒館|銀;飯館|每人"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517d-3 Q="what a meal for one person cost at a fine restaurant such as Yaozen, and what made it expensive" Q_JA="八百善のような高級料理茶屋の一人前の値段と、高価だった理由" Q_ZH="飯莊、酒樓上等筵席每席的價銀，為何昂貴" TERMS="八百善|料理;平清|料理;会席|一人前;會席|匁;料理茶屋|高価;燕菜席|兩;魚翅席|兩;飯莊|每席;Yaozen|restaurant;restaurant|expensive"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=517d-4 Q="what a banquet with hired geisha or musicians cost per guest, and how the entertainers were paid" Q_JA="芸者を呼んだ宴席の費用と、線香代・玉代・祝儀・見番の取り分" Q_ZH="宴客叫局、侑酒、堂會的費用，伶人歌妓的賞錢" TERMS="芸者|線香;藝者|一席;芸者|祝儀;藝子|花代;見番|芸者;太鼓持|代;叫局|銀;侑酒|賞;堂會|戲;geisha|fee;musicians|banquet"
```
