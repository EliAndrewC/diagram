# Feature 515's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 515's two page queues (`make page-session BRIEF="<write> ... <check>"`), or a brief of 515 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Starts |
|---|---|---|---|---|
| A | diagram#52, small metal goods | `s1-write.md`, `s2-write.md`, `c1-check.md` | READY | first, in any free page tree; waits on nothing |
| B | diagram#53, light and heat | `s3-write.md`, `s4-write.md`, `c2-check.md` | READY | at once, beside A, in any other free page tree; waits on nothing |

All six read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them.

## Before each launch

1. The tree starts from the base that holds this feature's briefs and passes (`scripts/sync-with-main.sh sync-in`).
2. Put the tree's path in place of `@TREE@` in that queue's briefs, and commit it.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (below).

## State to fill in

- **What waits on another feature** (2026-12-23): feature 507's queue C, not landed, writes what small trades charged (diagram#38 Q3), a mender of pots among them; its passes hold no price for a mended pot and no hire of a lantern, so those are searched here at once. No queue here waits for it: a figure its passes do hold goes under `WAITS ON:`, and T03 (#52) or T05 (#53) writes it in once it has landed.
- **Keys other page trees were defining** (2026-12-23), which queue A's briefs name: `inari-jinja-shiryo-7-ndl`, `aomori-shi-enkakushi-2-ndl-763194`, `zhihe-zouji-shu-2`, `gongbu-changku-xuzhi-4`, `rinseishi-9-ndl-1242708`, `chikkyo-yohitsu-ndl` (features 507, 510, 512 and 514). Neither queue waits for them: a tree synced after they land uses them; otherwise the part goes under `WAITS ON:`, for T03 or T05.
- **The archive searches owed: all eight** (observed 2026-12-23, method: the passes' last files read; no pass ran one).
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T07 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T03 for #52, T05 for #53); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEY | Question | State |
|---|---|---|---|
| A | 515a-1 | #52 Q1 | word half run and read 2026-12-24 (0492, 0507: two villages' nails and a sword hall's); meaning half not run |
| A | 515a-2 | #52 Q2 | word half run and read 2026-12-24 (nothing further); meaning half not run |
| A | 515b-1 | #52 Q3 | word half run and read 2026-12-24 (nothing further); meaning half not run |
| A | 515b-2 | #52 Q4 | word half run and read 2026-12-24 (0514, 0515: iron pots by weight on the river works, a stage tinker's 300 mon, a smith's bail); meaning half not run |
| B | 515c-1 | #53 Q1 | run whole 2026-12-24 (f1-handoff.md) |
| B | 515c-2 | #53 Q2 | run whole 2026-12-24 (f1-handoff.md) |
| B | 515d-1 | #53 Q3 | run whole 2026-12-24 (f1-handoff.md) |
| B | 515d-2 | #53 Q4 | run whole 2026-12-24 (f1-handoff.md) |

**Use these commands, not the passes'** (the passes spell the keys otherwise). In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED.

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515a-1 Q="what iron nails cost by size, by the hundred or by weight, and how much they were used against wooden pegs and joinery" Q_JA="和釘の値段、五寸釘・三寸釘の百本の代、釘代、普請入用と釘の使用量" Q_ZH="鐵釘每斤價銀、工程用釘、物料價值" TERMS="釘|代;釘|百本;五寸釘|匁;和釘|価格;鐵釘|斤;釘|物料;nails|price;nails|pegs"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515a-2 Q="what a padlock, chest lock, storehouse lock, hinge, latch or key cost, and the mending of a lock" Q_JA="錠前、海老錠、土蔵錠、箪笥錠、蝶番、肘坪、掛金、鍵の値段と錠直し" Q_ZH="鐵鎖、銅鎖每把價銀、合扇、鑰匙" TERMS="錠|代;錠|匁;錠前|直;海老錠|代;蝶番|代;鎖|每把;padlock|price;hinge|cost"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515b-1 Q="price of sewing needles, scissors, tweezers, awls and fishhooks" Q_JA="縫針、木綿針、鋏、毛抜、錐、釣針の値段" Q_ZH="針、剪刀、鑷子、錐、釣鉤的價錢" TERMS="針|百本;縫針|代;鋏|匁;毛抜|匁;釣針|代;剪刀|價;鐵針|價;needles|price;scissors|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515b-2 Q="price of iron cooking pots and kettles by size, and the tinker's charge for mending a pot" Q_JA="鍋、釜、鉄瓶の値段、鋳掛屋の鋳掛賃" Q_ZH="鐵鍋、廣鍋的價銀、補鍋匠的工錢" TERMS="鍋|匁;釜|匁;鍋|直段;鋳掛|代;鋳懸|鍋;鉄瓶|代;鐵鍋|價;補鍋|錢;iron|kettle;tinker|pot"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515c-1 Q="what did lamp oil cost by the sho, rapeseed, fish and sesame, and how many hours or nights did a measure burn in a dish lamp" Q_JA="灯油・水油・魚油は一升いくらで、行灯で一合は何時間、幾夜もったか" Q_ZH="燈油每斤多少錢，一斤可點多少夜" TERMS="水油|一升;水油|一合;種油|一升;魚油|一升;燈油|一夜;行灯|一合;有明|半夜;灯心|時間;燈油|每斤;lamp oil|sho;lamp oil|hours;rush wick|oil"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515c-2 Q="what did a wax candle cost by its weight, who burned candles, how long did one burn, and how did it compare with lamp oil" Q_JA="蝋燭は目方ごとにいくらで、誰が使い、何時間燃え、灯油と比べてどうか" Q_ZH="蠟燭每斤每枝多少錢，可點多久，與燈油相比如何" TERMS="蝋燭|匁掛;蝋燭|百文;百目|蝋燭;蠟燭|一挺;和蝋燭|燃焼時間;櫨|蝋;蝋燭|灯油;油燭|每斤;牛油|燭;白蠟|燭;candle|monme;candle|hours"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515d-1 Q="what did a paper hand lantern, a standing paper lamp and a small stone garden lantern cost, new, re-papered or hired" Q_JA="提灯・行灯・石灯籠は一ついくらで、張替や損料はいくらか" Q_ZH="燈籠每個多少錢，租賃多少，石燈籠價銀" TERMS="提灯|張替;挑灯|張替;弓張|挑灯;箱提灯|匁;行灯|代銀;行燈|代銀;石灯籠|代銀;石燈籠|代金;提灯|損料;燈籠|每個;燈籠|賃;paper lantern|price;stone lantern|price"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=515d-2 Q="what did a brazier cost, plain and fine, and flint, steel, tinder and sulfur kindling for making fire" Q_JA="火鉢は並と上等でいくら、火打石・火打鎌・火口・附木はいくらか" Q_ZH="火盆、火鐮、火石、火絨、取燈每個多少錢" TERMS="火鉢|代銀;箱火鉢|匁;土火鉢|匁;唐金|火鉢;火打石|文;火打鎌|文;火口|文;附木|把;付木|把;火盆|每個;火鐮|火石;取燈|硫磺;brazier|price;flint|steel"
```
