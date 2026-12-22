# Feature 507's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 507's page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 507 sends you here for the state of the archive searches.

| Queue | Issue | Briefs | Starts |
|---|---|---|---|
| A | diagram#36, dues, suits, licenses, fines | `s1-write.md` (with `s1-sources.md`), `c1-check.md` | READY: in any free page tree, whatever the others do |
| B | diagram#37, repairs and upkeep | `s2-write.md`, `c2-check.md` | NOT READY: its second search pass and its briefs are owed |
| C | diagram#38, services in a town | `s3-write.md`, `c3-check.md` | NOT READY: its second search pass and its briefs are owed |

All read `shared.md` first. Each queue is expected to run several continuations (A: five or more) before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.

## State to fill in

**HOLD: ON** (archive searches, since 2026-12-22, 1:47 PM Eastern).

- **What the line above means.** While it says ON, no session of this feature runs an archive search. Only the coordinating session writes OFF there, and FILES it onto staging, where the running sessions read the line (`shared.md`, section 1), once the container's memory allows: it stood at its 11 GB cap that afternoon and the search program was killed in two trees (observed 2026-12-22, method: the memory watch's notice). A queue may start while it is ON.
- **When it says OFF**: the queue's session runs its own queue's searches FIRST, each ALONE, one at a time across every tree, in the background, as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question; it may write other questions meanwhile. One not ended when it stops is its continuation's; the check session runs none. A session killed for memory, or told to stop, runs no more and says so in its handoff.
- **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
- **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: two queues never both write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
- **One still owed when its queue has landed**: before T09 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **Other trees' questions** (`git -C /diagram worktree list`; the newest files of each `pages*` tree's `research/questions/`). On 2026-12-22, about 2:40 PM Eastern: `pages5` 0384 to 0386 (504's queue on carriers; 0386 has the ferries), `pages6` 0387 to 0390 (506, a death), `pages7` 0391 to 0394 (506, a life); lower numbers are 488's and 504's. None landed. `make reserve` keeps the numbers of every tree apart.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 507a-1 | #36 Q1, passes, barriers, bridges | owed |
| A | 507a-2 | #36 Q2, going to law | owed |
| A | 507a-3 | #36 Q3, shares, licenses, dues | owed |
| A | 507a-4 | #36 Q4, fines, service, ward levies in Japan | owed |
| A | 507a-5 | #36 Q4, the same in China | owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED; the passes wrote alternatives with `|`, which would find almost nothing. The words are both passes', set right: the second pass's four (its KEYs 507a2-1 to 507a2-4) are taken into these.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-1 Q="what a commoner paid for a travel pass, at a barrier, and as a bridge or road toll" Q_JA="往来手形、関所手形、女手形の礼金、関銭、橋銭はいくらか" Q_ZH="路引、過關、過橋錢，行人行李被索費多少" TERMS="往来手形|文;往来切手|文;関所手形|文;女手形|礼;関銭;橋銭;橋賃;渡銭|橋;永代橋|文;新大橋|文;関所|礼金;路引|錢;路引|费;過橋錢;过桥钱;崇文門|行李;崇文门|行李;關津|需索;bridge|toll;barrier|toll;travel|pass|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-2 Q="what a lawsuit cost a village or a townsman, with its parts and the days spent" Q_JA="訴訟、出入の入用、公事宿の宿代、訴状の認料、公事師や内済の礼金、江戸滞在の日数はいくらか" Q_ZH="訴訟費用、陋規、差費、紙筆費、代書、訟師的錢多少" TERMS="公事宿|文;公事宿|両;郷宿|入用;訴訟|入用;出入|入用|両;公事銭;公事師|礼金;内済|両;訴状|認料;代書|文;官代書;官代书;戳記;讼师|钱;訟師|銀;陋規|訟;差費;纸笔费;歇家|訟;和息|錢;litigation|cost;lawsuit|fee;yamen|fee;scribe|plaint"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-3 Q="price of a guild share and the yearly thank-money, trade dues or license of a shop" Q_JA="湯屋株、髪結株、質屋株、酒造株、札差株の値段、冥加金、運上はいくらか" Q_ZH="牙帖、牙稅、當稅、行規入行錢多少" TERMS="湯屋株;髪結株;髪結床|両;質屋株;酒造株;札差|株;株代金;株仲間|両;冥加金;冥加銀;運上|両;酒運上;役米|酒;旅籠屋|冥加;牙帖;牙稅;牙税;當稅;当税;帖費;入行|錢;guild|share|price;broker|license;pawnshop|tax"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-4 Q="fines for common offenses, labor service paid in coin, and a town house's yearly ward levies in Japan" Q_JA="過料、過銭、公役銀、国役金、助郷の代銭、町入用、軒役、棟別銭はいくらか" Q_ZH="日本江戶時代罰金、徭役折銀、町費多少" TERMS="過料|貫文;過銭|貫;公役銀;町夫銀;国役金;国役|高百石;助郷|代銭;助郷|文;町入用;小間割;軒役|匁;家役|匁;七分積金;火消|入用;棟別銭;段銭;ward|expenses;corvee|commuted"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507a-5 Q="buying off a beating or penal servitude, service turned into silver, and ward or shop levies in China" Q_JA="中国の贖罪銀、丁銀、火甲、鋪戸の負担はいくらか" Q_ZH="納贖、收贖、丁銀、均徭折銀、火甲、總甲、鋪行、更夫攤派多少" TERMS="納贖;纳赎;收贖;收赎;贖銀;丁銀|兩;丁银|两;均徭|銀;火甲;總甲|錢;鋪行|銀;铺户|摊派;更夫|錢;門牌|錢;保甲|費;九則|錢;redemption|taels;poll|silver;night watch|China"
```
