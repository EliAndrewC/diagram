# 477 T631: the memory gate retired - the "before" figures

Measured 2026-12-16 ~18:50Z by 477 T631's builder, read-only (`before.py` -> `before.txt`), over the pool's log
(`builder-pool.log`) from 2026-12-10 and memwatch's notices (`~/.claude/memwatch/events/*.txt`). The task asks throughput,
memguard kills and the cap's stalls before and after; the "after" is a window of days once this change is on every tree, so it
is filed as its own task (FOR THE SESSION in the builder's report), to be read with this same script.

## Before (2026-12-10 to 2026-12-16, UTC days)

| day | takes | hand-ins | count refused | memory refused (line / yield) | memguard kills |
|---|---|---|---|---|---|
| 12-10 | 47 | 39 | 2 | 6 (6 / 0) | 0 |
| 12-11 | 7 | 6 | 0 | 2 (0 / 2) | 0 |
| 12-12 | 95 | 70 | 8 | 5 (1 / 4) | 0 |
| 12-13 | 129 | 105 | 28 | 11 (11 / 0) | 0 |
| 12-14 | 64 | 33 | 0 | 2 (2 / 0) | 1 |
| 12-15 | 124 | 85 | 6 | 19 (16 / 3) | 0 |
| 12-16 | 139 | 89 | 12 | 60 (55 / 5) | 7 |

- Throughput: hand-ins a day 6-105, 89 on 12-16 (part day). The cap's stalls: memory refusals 105 in 7 days, 60 of them on 12-16,
  the day memguard killed 7 times - the instant line refused handouts and the containers still reached the kill, the two not tied
  (477 T621: a reading's next five minutes rose up to 6.02 GiB).
- memwatch warned 9.0 and 9.2 of 10.0 GB in use at 18:23-18:24Z on 12-16, during this task's own test builds, with T628's fixed
  -j landed on `staging` but not yet on every tree's build.

## What retires (this change)

- The handout's refusal past `memuse::REFUSE_FRAC` less the runners' reserve, its yield to a lane repair (470 T28) and a
  measurement's share (470 T47) - `make builder-tree`, `make builder-next`, the lane's offer and the pool-idle Stop alike
  (`l7r_shared::handout`).
- An idle tree's pre-warm's memory room (468 T240, `idle_room`).
- The sampler's two memory steps of the builder count (461 T257 shared room, 470 T38 handout reading) and their mirrored up
  (470 T61); a memory step a record owes is given back at once.
- The room slot's reading (472 T11): it is open, at its fixed -j 1 (477 T628) part of the 9 rustc.

Kept: the sampler's `mem_use` row field, `REFUSE_FRAC` and the reserve for the correctness tier's revive
(`runner/check/revive.rs`), and the stall watchdog's reading of old `memory-refused` lines - each filed for its own task.

## Limits

- memwatch's notices are kept by file; a notice rewritten later dates by its last write.
- 12-11 and 12-14 are light days (7 and 64 takes); a day's count is no rate. The after window should match its hours.
