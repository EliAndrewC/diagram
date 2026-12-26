# A fix-up's `lint --fix`: crate by crate against one call a family (497 T98, 2026-12-20)

Load this file when: you are judging or re-measuring the joined lint fix (`rust/gate/crates/rustc/src/rustc/lint/joined.rs`).

**The answer.** On the one pair measured, joined took 551.7 s where crate by crate took 935.0, and each crate's own strict lint after it
compiled nothing.

## What r662's builder waited for

Its `Phase` lines of `make crate-checks`, 11:30Z to 12:31Z on 2026-12-20: the first call's 14 `lint-fix` lines ran from 11:36:07Z to
12:22:34Z, 46 minutes, 123 to 396 s a crate, for lint reds the gate had named in 5. Its `slot-wait` lines over the hour sum to 945 s.

## The pair

`pairs.sh` (`out.txt`): six crates of the gate (`plan`, `reviews`, `task`, `lane_base`, `lane_batch`, `lane_watch`), a `touch` of `plan`
standing in for the edit, both arms under one slot hold, so no wait for a slot is in either. `lane_batch` and `lane_watch` were red in
lints no machine mended, as a fix-up's crates are.

| arm | the calls s | each crate's own strict lint after s | total s | units the own lints compiled | load |
|---|---|---|---|---|---|
| crate by crate | 935.0 | in the calls | 935.0 | 33 | 34 |
| joined | 504.2 | 47.5 | 551.7 | 0 | 31 |

**Its limits.** One pair, crate by crate first. A second, in the other order, was stopped unfinished near the call's hour. The two joined
warm-ups before it took 728.2 and 679.0 s, at loads 37 and 58. The format and the tool's own readings of the tree are in neither arm, nor
is the waiting, which joined is once a family and not once a call.
