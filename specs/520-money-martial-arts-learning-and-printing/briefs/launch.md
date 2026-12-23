# Feature 520's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 520's three page queues, or a brief of 520 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Tree | Starts |
|---|---|---|---|---|---|
| A | diagram#59, martial training and sword care | `p1-search.md`, `s1-write.md`, `s2-write.md`, `c1-check.md` | READY | `pages8` | at once; waits on nothing |
| B | diagram#60, arts and learning | `p2-search.md`, `s3-write.md`, `s4-write.md`, `c2-check.md` | READY | the next page tree to come free (`pages4` was clean and idle at 3:20 PM Eastern) | as a tree comes free; waits on nothing, and best after feature 517's queue A (`pages3`, 0518 on papered doors) has landed |
| C | diagram#61, writing and printing | `p3-search.md`, `s5-write.md`, `s6-write.md`, `c3-check.md` | READY | the page tree to come free after that | as a tree comes free; waits on nothing, and best after feature 515's queues A and B (`pages2`, `pages7`) have registered their Nara keys on staging |

All twelve read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. Where the queues start one after another: A, then B, then C.

The commands, each run once from any directory, when the coordinating session decides, `<n>` the number of the free page tree (they bring the tree to staging, fill in `@TREE@`, commit it and start the queue):

```
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh 8 specs/520-money-martial-arts-learning-and-printing A p1-search s1-write s2-write c1-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> specs/520-money-martial-arts-learning-and-printing B p2-search s3-write s4-write c2-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> specs/520-money-martial-arts-learning-and-printing C p3-search s5-write s6-write c3-check
```

## Before each launch

1. This feature stands on staging: the command merges `refs/heads/staging` into the tree and stops where a brief is missing.
2. The tree is still free: the command refuses one that is not clean or where a session runs.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (`free -g`): one queue at a time where it is near its limit.

## State to fill in

- **What waits on another feature** (2026-12-23): questions written in the page trees and not landed: 0497 and 0511 (`pages10`, feature 507), 0515 (`pages2`, feature 515), 0518 (`pages3`, feature 517). No queue waits for them: a figure of theirs goes under `WAITS ON:`, and T04 (#59), T06 (#60) or T08 (#61) names it once it has landed.
- **Keys other page trees were defining** (2026-12-23) stand in each brief, "Keys other trees held". No queue waits for them. The ones that weigh most are queue C's: `dai-nihon-komonjo-14-ndl-1909013` (`pages2`) and `todaiji-bukka-shokko-ndl-2552103` (`pages7`), Nara's scripture-copying office.
- **The archive searches owed: all twelve.**
  - **HOLD: ON since 1:47 PM Eastern on 2026-12-22**, when the container's memory filled and the search program was killed. **No session runs one until the coordinating session writes OFF on this line**; only it changes the line, and files it onto staging, where the queues read it.
  - **When it says OFF**: the queue's search or write session, or its next continuation, runs its own queue's searches FIRST, each ALONE, one at a time across every tree, in the background, as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T10 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T04, T06, T08); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEYS | Questions | State |
|---|---|---|---|
| A | 520a-1, 520a-2, 520a-3, 520a-4 | #59 Q1 to Q4 | all owed |
| B | 520b-1, 520b-2, 520b-3, 520b-4 | #60 Q1 to Q4 | all owed |
| C | 520c-1, 520c-2, 520c-3, 520c-4 | #61 Q1 to Q4 | all owed |

In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED. The Japanese and Chinese words are what is searched for; the search briefs give the reading and meaning of the chief ones.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520a-1 Q="what entering a sword school cost, and its monthly tuition" Q_JA="剣術道場の入門料・束脩・謝儀・月々の稽古料" Q_ZH="拳師教拳、武館學費、拜師禮" TERMS="道場|束脩;剣術|入門;剣術|謝儀;武芸|謝礼;稽古料|剣術;教拳|錢;拜師|武;fencing|fee;swordsmanship|tuition"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520a-2 Q="what each grade of a sword school's license cost, up to full transmission" Q_JA="剣術の切紙・目録・免許・皆伝の伝授料、礼金、振舞" Q_ZH="武師出師謝禮" TERMS="免許|礼金;目録|両;皆伝|金;切紙|剣術;伝授|謝礼;起請文|剣術;menkyo|ryo;license|swordsmanship"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520a-3 Q="what polishing a sword cost by its quality, and a new scabbard, hilt wrapping and guard" Q_JA="刀の研ぎ代、鞘・柄巻・鍔・拵の代金" Q_ZH="磨刀、修理腰刀、刀鞘價銀" TERMS="研代|刀;研屋|匁;鞘|代;柄巻|匁;鍔|代;拵|両;腰刀|修理;polish|sword;scabbard|monme"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520a-4 Q="what relacing, re-lacquering and repairing a suit of armor cost, and how often it was done" Q_JA="具足・甲冑の修復、縅し直し、塗り直しの費用と年数" Q_ZH="修理盔甲價銀、年限" TERMS="具足|修復;甲冑|修理;縅|直;具足|塗直;鎧|代;盔甲|修理;盔甲|年限;armor|repair;armour|lacing"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520b-1 Q="what a month of lessons cost in tea, flowers, poetry, koto, shamisen and calligraphy, and the seasonal gifts" Q_JA="茶の湯・生花・俳諧・和歌・琴・三味線・書の稽古料と盆暮の謝礼" Q_ZH="學琴、學畫、學書的束脩、節禮" TERMS="三味線|月謝;三味線|稽古;茶の湯|謝礼;生花|入門;俳諧|点料;琴|稽古;束脩|節禮;shamisen|lessons;tea|pupils"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520b-2 Q="what each grade of a head school's license cost by art, and how much reached the head of the school" Q_JA="家元の許状・免許の料金と、家元への上納" Q_ZH="家元制度、傳授費" TERMS="家元|許状;家元|免許料;池坊|門弟;千家|許状;検校|官金;当道座|両;謡|免許;iemoto|license;iemoto|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520b-3 Q="what a painting or a calligraphy from a known artist cost, by the artist's standing" Q_JA="絵師・書家の潤筆料・画料、町絵師から名のある画家まで" Q_ZH="書畫潤筆、潤格、畫價" TERMS="潤筆|両;画料|両;絵師|代;揮毫|料;書画|値段;潤筆|兩;潤格|書畫;painter|taels;painting|commission"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520b-4 Q="what mounting a hanging scroll or a folding screen cost" Q_JA="掛軸の表具代、屏風の仕立代" Q_ZH="裱畫、裝潢工價、屏風價銀" TERMS="表具|匁;表具師|代;表装|両;経師|代;屏風|両;屏風|仕立;裱|工價;裝潢|銀;scroll|mounting;screen|mounter"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520c-1 Q="what an ordinary and a fine ink stick, a brush and an inkstone cost" Q_JA="墨一挺・筆一本・硯一面の値段" Q_ZH="墨一錠、筆一枝、硯一方的價錢" TERMS="筆|一本;墨|一挺;硯|一面;筆墨|代;唐墨|値段;筆|每枝;墨|每錠;硯|價;inkstone|price;brush|cash"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520c-2 Q="what carving a personal seal cost in wood, stone and ivory, and a registered seal for business" Q_JA="印判の彫賃、木・石・象牙の印の値段、実印・印鑑帳" Q_ZH="刻圖章每字價錢、牙章、石章" TERMS="印判|彫;印判師|文;印形|代;実印|改印;印鑑|帳;圖章|每字;刻印|錢;seal|carving;seal|engraver"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520c-3 Q="what carving the blocks cost per leaf, and printing and binding per copy" Q_JA="板木の彫賃一丁、摺賃、製本代" Q_ZH="刻書工價每百字、每葉，刷印、裝訂工價" TERMS="彫賃|丁;板木|代;摺|代;板木|匁;刻工|百字;刻|每葉;刷印|工價;woodblock|cost;blocks|characters"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=520c-4 Q="what a copyist charged by the thousand characters or per volume, and how many characters one wrote in a day" Q_JA="筆耕料一丁・一枚、写本の写し代、写経の布施と一日の枚数" Q_ZH="傭書、鈔書每千字、每萬字的工價，一日寫幾字" TERMS="千字|工價;鈔書|每千字;傭書|錢;抄寫|工價;筆耕|一枚;写本|代;写経|一日;copyist|characters;copying|cash"
```
