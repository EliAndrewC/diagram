# Feature 514's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 514's three page queues (`make page-session BRIEF="<write> ... <check>"`), or a brief of 514 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Starts |
|---|---|---|---|---|
| B | diagram#50 Q2 and Q3, collecting a debt, default and cancellation | `s2-write.md`, `c2-check.md` | READY | first, in any free page tree |
| C | diagram#51, the care of clothes | `s3-write.md`, `s4-write.md`, `c3-check.md` | READY | at once, beside B, in any other free page tree; waits on nothing |
| A | diagram#50 Q1 and Q4, interest, and who was in debt | `s1-write.md`, `c1-check.md` | READY | once B has LANDED, in any free page tree synced since; or behind B in B's own tree |

All seven read `shared.md` first. **Why A follows B**: A rests on two sources B registers (`kasuya-2008-saiken`, `chonin-koken-roku-ndl`); while B's tree is defining a key, `make reserve` refuses it to another. If a tree would stand empty, A may start beside B: what rests on the two goes under its handoff's `WAITS ON:` for T04. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **What waits on another feature** (2026-12-23): feature 507's queue C, not landed, writes what a loan cost (diagram#38 Q4) and what small trades charged (#38 Q3). Feature 507's queue A (`pages10`, not landed) holds the keys `koda-1928-nihon-keizaishi-kenkyu` and `nagoya-shishi-seiji-2-ndl`. No queue here waits for either: a part that needs one goes under `WAITS ON:`, and T04 (#50) or T06 (#51) writes it in once it has landed.
- **The archive searches owed: all eight** (observed 2026-12-23, method: the passes' last files read; no pass ran one).
  - **HOLD: ON since 1:47 PM Eastern on 2026-12-22**, when the container's memory filled and the search program was killed. **No session runs one until the coordinating session writes OFF on this line**; only it changes the line, and files it onto staging, where the queues read it.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, each ALONE, one at a time across every tree, in the background, as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T08 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T04 for #50, T06 for #51); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 514a-1 | #50 Q1 | owed |
| A | 514a-2 | #50 Q4 | owed |
| B | 514b-1 | #50 Q2 | owed |
| B | 514b-2 | #50 Q3 | owed |
| C | 514c-1 | #51 Q1 | owed |
| C | 514c-2 | #51 Q2 | owed |
| C | 514c-3 | #51 Q3 | owed |
| C | 514c-4 | #51 Q4 | owed |

**Use these commands, not the passes'** (the passes spell the keys otherwise). In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514a-1 Q="interest charged on loans to domains, villages and townsmen by period, legal caps, and the rule that interest may not exceed the principal" Q_JA="大名貸・村方貸付・家質の利率の推移と利息制限" Q_ZH="民間借貸利率的變遷、每月三分與一本一利" TERMS="大名貸|利;利足|割;利息|制限;質屋|利足;家質|利;頼母子|利;祠堂|利;一本一利|三分;借貸|利率;Goldsmith|Tokugawa;interest|daimyo"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514a-2 Q="how deep in debt were domains, samurai households, villages, soldiers and the state, and who lent to them" Q_JA="藩債、旗本・藩士の借財、村の先納金と借金、御用金、十人両替" Q_ZH="旗人負債、官員京債、農民稱貸完糧、會票" TERMS="藩債|両;借財|旗本;借財|家中;先納|借;御用金|大坂;十人両替|貸;為替|手形;京債|官;旗|債;稱貸|糧;domain|debt;samurai|debt"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514b-1 Q="how did a creditor collect a debt: pledge, guarantor, seizure of goods, installments, dunning, notices at the gate, service for debt" Q_JA="借金の取り立て、身代限、切金、相対済し、請人、質物奉公、居催促、門前の札" Q_ZH="討債、違約不還、准折人口、典妻、中保、坐索" TERMS="身代限|切金;相対済|訴訟;質物|奉公;居催促|借金;借金|門前;准折|私債;典妻|價;坐索|債;debtor|creditor"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514b-2 Q="bankruptcy, the share paid to creditors, debt cancellation edicts, rice brokers' loans, failed shops and the Hong merchants' debts" Q_JA="分散、割賦、棄捐令、札差、徳政、分一、大名貸の焦げ付き" Q_ZH="倒帳、折還、攤還、商欠、免除私債" TERMS="分散|債;棄捐|札差;徳政|借;大名貸|町人;倒帳|還;商欠|行商;私債|免;bankrupt|creditor"
```

Queue C:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-1 Q="what a tailor or seamstress charged to sew a garment from the customer's cloth, and days of work in one" Q_JA="仕立賃、仕立代、仕立屋、お針、袴や上下の縫賃" Q_ZH="裁縫、成衣匠做衣服的工錢與工日" TERMS="仕立|賃;仕立|代;縫|手間;裁縫|工錢;成衣|工;tailor|garment;seamstress|sewing"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-2 Q="the price of mending clothes: a tear patched, a hem, a collar, a lining replaced" Q_JA="繕い、継ぎ当て、綻び、裾直し、襟の掛け替え、裏の取り替え" Q_ZH="縫窮婆、縫補、補丁、織補的價錢" TERMS="衣類|繕;継|当;仕立直|代;縫窮|錢;縫補|衣;mending|clothes;patch|garment"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-3 Q="washing, stretching, resewing and re-dyeing a kimono, its price and how often it was done" Q_JA="洗張、洗濯賃、染直し、色揚、悉皆屋、紺屋の染賃" Q_ZH="漿洗、洗衣、染坊、染舊衣的價錢" TERMS="洗張|代;洗濯|賃;染|賃;色揚|染;悉皆|京都;漿洗|錢;染坊|衣;kimono|dyeing"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=514c-4 Q="the price of a used garment against new, and the share of clothing bought used" Q_JA="古着、古手、古着屋、富沢町、柳原、質流れの衣類の値段" Q_ZH="估衣、故衣、當鋪滿貨衣服的價錢" TERMS="古着|値段;古手|木綿;富沢町|古着;質流|衣類;估衣|價;當鋪|衣;secondhand|clothes;used|garment"
```
