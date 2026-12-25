# Feature 513's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 513's three page queues (`make page-session BRIEF="<write> ... <check>"`), or a brief of 513 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Starts |
|---|---|---|---|---|
| A | diagram#48 Q1 and Q4, London in the 1820s and the method | `s1-write.md`, `c1-check.md` | READY | first, in any free page tree |
| C | diagram#49, The Complete Servant | `s3-write.md`, `s4-write.md`, `c3-check.md` | READY | at once, beside A, in any other free page tree; waits on nothing |
| B | diagram#48 Q2 and Q3, Tuscany, Provence and the other cities | `s2-write.md`, `c2-check.md` | READY | once A has LANDED, in any free page tree synced since; or behind A in A's own tree |

All seven read `shared.md` first. **Why B follows A**: B prices every basket on a table of Allen's paper of 2001 (`allen-2001-great-divergence`), which A registers; while A's tree is defining the key, `make reserve` refuses it to another. Queues A and B are expected to run one continuation or more before their checks (the ten-key cap); C's S4 one or more for the still-room. The runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **What waits on another queue**: the laborer's day of the 1820s (A) beside #49's pay and fares (C), and A's London beside B's grid. Each is left under the handoff's `WAITS ON:`; the reply on that issue names the file once it stands (T04, T05). No queue of this feature waits on another feature.
- **The archive searches owed: all eight** (observed 2026-12-23, method: the passes' last files read; no pass ran one).
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, two to a source; nothing was added. **The meaning half has not run**: the brief of this close forbade it, for memory (observed 2026-12-24, method: the pass's log and hit file).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY. One of #49 that says the BOOK is silent rests on the book, and is not.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T06 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue; what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 513a-1 | #48 Q1 | word half read 2026-12-24; meaning half owed |
| A | 513a-2 | #48 Q4 | word half read 2026-12-24; meaning half owed |
| B | 513b-1 | #48 Q2 | word half read 2026-12-24; meaning half owed |
| B | 513b-2 | #48 Q3 | word half read 2026-12-24; meaning half owed |
| C | 513c-1 | #49 Q1 | word half read 2026-12-24; meaning half owed |
| C | 513c-2 | #49 Q2 | word half read 2026-12-24; meaning half owed |
| C | 513c-3 | #49 Q3 | word half read 2026-12-24; meaning half owed |
| C | 513c-4 | #49 Q4 | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'** (the passes spell the keys otherwise). In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513a-1 Q="cost of a laborer's year of goods, day wages, coins and cottage rent in London and southern England 1815-1835" Q_JA="一八二〇年代ロンドンの労働者の生計費と日当、貨幣、家賃" Q_ZH="1820年代伦敦劳工的生活费、日工资、货币与房租" TERMS="London|wage;basket|respectability;subsistence|oats;shilling|silver;sovereign|gold;cottage|rent;bricklayer|laborer"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513a-2 Q="comparing European and Asian consumption baskets, and linking historical price indexes into a modern consumer price index" Q_JA="欧州とアジアの消費バスケットの比較と物価指数の接続" Q_ZH="欧洲与亚洲消费篮子的比较及价格指数的链接" TERMS="basket|calorie;bread|rice;index|splice;index|chain;CPI|1913;RPI|1947;welfare|ratio"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513b-1 Q="What did the gold florin pass for in soldi, and what did a laborer earn a day, in Florence, Lucca and Marseille in the 1300s?" Q_JA="14世紀のフィレンツェ・ルッカ・マルセイユでフィオリーノ金貨は何ソルドで、日雇いの日当はいくらか" Q_ZH="十四世纪佛罗伦萨、卢卡、马赛的弗罗林金币值多少索尔多，小工日工资多少" TERMS="florin|soldi;florin|sous;Marseille|wage;Lucca|florin;フィレンツェ|賃金;佛罗伦萨|工资"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513b-2 Q="What did a year's basket and a laborer's day cost in silver in European cities about 1500, 1650, 1750 and 1820?" Q_JA="1500・1650・1750・1820年頃のヨーロッパ諸都市で生活費バスケットと日雇い賃金は銀何グラムか" Q_ZH="1500、1650、1750、1820年前后欧洲各城市的生活篮子与小工日工资值多少克白银" TERMS="Allen|basket;welfare|ratio;Amsterdam|wage;silver|laborer;実質賃金|ヨーロッパ;实际工资|欧洲"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513c-1 Q="what a sedan chair, a porter, a ferry boat and a letter cost by distance" Q_JA="駕籠・人足・渡し舟・飛脚の距離ごとの賃銭" Q_ZH="轎子、腳夫、渡船、遞信按里程的價錢" TERMS="sedan|fare;porter|load;ferry|fare;駕籠|賃;人足|賃銭;渡し|船賃;飛脚|賃;轎|價;腳夫|錢"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513c-2 Q="servants' board, livery, perquisites, tips and notice beyond the wage" Q_JA="奉公人の扶持・仕着せ・祝儀・年季と暇" Q_ZH="僕役的飯食、衣服、賞錢與辭退" TERMS="servant|board;servant|perquisite;奉公人|仕着せ;奉公人|給金;奉公人|扶持;僕|工食;僕|賞錢"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513c-3 Q="daily fodder of a horse, milk of a cow, salt and time to cure meat, weight lost in cooking" Q_JA="馬の一日の飼料、牛の乳量、塩漬けの塩と日数" Q_ZH="馬每日草料、牛乳產量、醃肉用鹽與日數" TERMS="horse|hay;horse|oats;cow|milk;meat|salt;馬|飼料;馬|大豆;塩漬|日;馬|草料;醃|鹽"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513c-4 Q="an estate steward's accounts, rents, loans to tenants and apprenticeship terms" Q_JA="地主の帳簿・小作料・貸付利息・徒弟奉公の年季" Q_ZH="田莊帳簿、地租、借貸利息與學徒年限" TERMS="steward|account;rent|tenant;apprentice|term;小作|帳;徒弟|年季;丁稚|年季;地租|帳;學徒|年"
```
