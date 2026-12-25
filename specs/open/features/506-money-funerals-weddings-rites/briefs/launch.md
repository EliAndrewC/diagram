# Feature 506's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 506's two page queues (`make page-session BRIEF="<write> <check>"`), or a brief of 506 sends you here for the state of the archive searches.

| Queue | Issue | Briefs | Starts |
|---|---|---|---|
| A | diagram#34, a death | `s1-write.md`, `c1-check.md` | in any free page tree, before, after or beside the other |
| B | diagram#35, a life | `s2-write.md`, `c2-check.md` | in any free page tree, before, after or beside the other |

All four read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's two briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.

## State to fill in

- **Other trees' questions** (`git -C /diagram worktree list`; the newest files of each `pages*` tree's `research/questions/`). On 2026-12-22, about 2 PM Eastern: `pages2` 0369 to 0372 (horses), `pages` 0373 to 0376 (swords, armor), `pages3` 0377 to 0379 (street food, fruit), all of feature 488; `pages4` 0380 to 0382 (servants, 504's queue A); `pages5` runs 504's queue B (carriers). None landed. `make reserve` keeps the numbers of every tree apart.
- **The archive searches owed: all nine** (observed 2026-12-22, method: both passes' last files read; neither pass ran one).
  - **The word half ran 2026-12-24**: one pass of every key's TERMS over all 7,175 archived texts (a set's words within 120 characters of each other). The hits beside a sum of money in sources the pages do not cite were skimmed, two to a source; three finds are on the pages: a betrothal gift fixed by custom in Penghu (0417), what a stranger's burial cost in Xiamen (0416), a samurai house's gifts at a seventh night (0393). **The meaning half has not run**: the brief of this close forbade it, for memory (observed 2026-12-24, method: the pass's log and hit file).
  - **HOLD: OFF for running queues since 2026-12-22, 1:40 PM Eastern** (the coordinating session). One at a time across every tree, by the lock below. Only the coordinating session changes this line; a session killed for memory, or told to stop, runs no more and says so in its handoff.
  - **Memory was short again that afternoon** (observed 2026-12-22, 1:47 PM Eastern, method: the memory watch's notice): the container stood at its 11 GB cap and the search program was killed in two trees. Before starting a queue the coordinating session looks at the container's memory.
  - **The queue's first session runs its own queue's searches FIRST**, one at a time, in the background, each as `export L7R_GATE_STALE_OK=1; flock /home/agent/.cache/l7r-archive-search.lock <the command below>` (the export stops a rebuild of the search program while the lock is held). It reads the result and settles each "nothing found" verdict of that question; it may write other questions meanwhile. One not ended when it stops is its continuation's; the check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it: the two queues never both write this file. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T06 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 506a-1 | #34 Q1, funerals | word half read 2026-12-24; meaning half owed |
| A | 506a-2 | #34 Q2, graves | word half read 2026-12-24; meaning half owed |
| A | 506a-3 | #34 Q3, names and services | word half read 2026-12-24; meaning half owed |
| A | 506a-4 | #34 Q4, temple dues | word half read 2026-12-24; meaning half owed |
| A | 506a-5 | #34 Q1 and Q2, China's charity coffins | word half read 2026-12-24; meaning half owed |
| B | 506b-1 | #35 Q1, weddings | word half read 2026-12-24; meaning half owed |
| B | 506b-2 | #35 Q2, dowries | word half read 2026-12-24; meaning half owed |
| B | 506b-3 | #35 Q3, the other rites | word half read 2026-12-24; meaning half owed |
| B | 506b-4 | #35 Q4, prayers, amulets, diviners | word half read 2026-12-24; meaning half owed |

**Use these commands, not the passes'.** In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED; the passes wrote alternatives with `|`, which would find almost nothing. The words are both passes', set right.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506a-1 Q="what did a funeral cost a household: priests, coffin, cremation, procession, meal" Q_JA="葬式の費用、布施、棺、火葬料、葬列、斎、香典はいくらか" Q_ZH="喪葬費用，棺木價、僧道、抬槓、酒席、白事銀多少" TERMS="葬式|入用;葬礼|入用;葬儀|費用;葬式|布施;香典|文;香典|匁;棺|代|匁;早桶;火葬|匁;荼毘;隠亡;三昧聖;火屋;龕|匁;坂非人;棺木|文;棺木|兩;coffin|taels;coffin|dollars;funeral|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506a-2 Q="price of a grave plot, grave marker, gravestone and the mason's work" Q_JA="墓石、石塔、墓地の値段、石工の手間賃はいくらか" Q_ZH="墳地、墓碑價銀，石匠工價多少" TERMS="石塔|代;墓石|代;墓石|両;墓地料;墓地|文;穴掘|文;土かけ;石工|手間;石切|匁;墓碑|兩;石匠|工;墳地|兩;坟地|两;義塚;义冢;埋葬|文;gravestone|price;mason|wage"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506a-3 Q="fee for a posthumous Buddhist name and for memorial services" Q_JA="戒名、院号、居士号の官金や冥加料、年忌、四十九日、盆、彼岸の布施はいくらか" Q_ZH="做七、超度、道場、經懺的價錢，僧道工錢多少" TERMS="戒名|両;戒名|文;院号|両;院居士|料;居士|冥加;年忌|布施;年忌|文;四十九日|布施;施餓鬼|文;盆|布施;彼岸|布施;道場|僧|文;經懺|錢;经忏|钱;超度|兩;道士|錢;posthumous name|fee;memorial service|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506a-4 Q="a parishioner household's yearly dues to its temple, and the parishioners' share of the temple's income" Q_JA="檀家一軒が一年に寺へ納めた付届、檀徳、再建の割当、寺院収入の割合はいくらか" Q_ZH="施主給寺院的錢，寺院收入、香火錢、攤派多少" TERMS="檀家|収入;檀家|一軒;檀家|付届;檀徳;檀那|布施;寺院|収入|割合;寺納;再建|檀家;普請|檀中;勧化|割当;宗門改|寺|文;香火錢;寺院|攤派;parishioner|income"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506a-5 Q="charity coffins and burial in China: the price of a coffin, the burial fee, lime, porters" Q_JA="中国の善堂の施棺、義塚、埋葬の費用はいくらか" Q_ZH="施棺、賒棺、掩埋、義塚，善堂章程的棺價、工錢、石灰、抬夫" TERMS="施棺;赊棺;賒棺;棺木|掩埋;掩埋|文;掩埋|两;善堂|棺;石灰|棺;抬夫|文;charity|coffin"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506b-1 Q="What did a wedding cost each family: betrothal gifts, go-between, feast, procession, any fee to marry?" Q_JA="江戸時代の婚礼費用、結納金、仲人への礼、祝言の入用はいくらか" Q_ZH="明清婚禮費用、聘禮、媒人謝禮多少" TERMS="婚礼|入用;祝言|入用;祝言|酒代;結納|両;結納金;樽代;帯代;仲人|礼|両;媒人|銀;聘礼;聘禮|兩;聘金;財禮;彩礼|两;婿酒;嫁酒;びん酒;使酒;風呂敷嫁;長持嫁;頼みの祝儀;紅白事;恩賞銀兩;yuino;wedding|cost;betrothal|gift"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506b-2 Q="What did a bride bring, trousseau and dowry in money, and what share of a family's income was it?" Q_JA="持参金、土産金、敷銀、嫁入道具の額と家計に占める割合はいくらか" Q_ZH="清代嫁妝數額、奩田、佔家庭收入比例" TERMS="持参金;土産金;敷銀;嫁入道具;嫁入|箪笥;嫁入|長持;嫁入|衣類;化粧田;持参田;化粧料;嫁妝;嫁妆;奩田;奁田;妝奩;dowry;trousseau;jisankin"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506b-3 Q="What did birth, naming, first shrine visit, coming of age and the sixtieth birthday cost a household?" Q_JA="出産、七夜、宮参り、髪置、袴着、元服、還暦の祝いの費用はいくらか" Q_ZH="滿月、洗三、冠禮、做壽的花費多少" TERMS="七夜|祝;宮参り;袴着;髪置;帯解;七五三;元服|両;元服|祝儀;加冠;烏帽子親;前髪執;還暦|祝;六十賀;年賀|祝儀;内祝;初幟;赤飯|祝;滿月|銀;洗三;添盆;做壽;genpuku;birthday|feast"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=506b-4 Q="What did a prayer, an amulet, an exorcism or a diviner's reading cost?" Q_JA="祈祷料、護摩料、御札、御守、初穂、狐憑き落とし、占いの見料、山伏への布施はいくらか" Q_ZH="祈禳、符籙、驅邪、算命、卜卦的價錢多少" TERMS="祈祷料;祈禱料;祈祷|布施;護摩料;護摩|両;初穂|文;御札|文;御守|文;御祓|初穂;狐憑;狐を付;能勢|黒札;百座祓;千巻|読経;七日詣;修験|布施;山伏|祈祷;陰陽師|銀;見料;売卜;易者;八卦見;観相;卦金;命金;算命|錢;符籙;打醮;經錢;kito;amulet|price;diviner|fee;exorcism"
```

**HOLD: ON since 2026-12-22, 1:47 PM Eastern** (the coordinating session; it overrides anything above that says the archive searches may run): the container hit its memory cap and searches were killed. No session starts one until the coordinating session writes OFF here; go on without, the verdicts that rest on one provisional.
