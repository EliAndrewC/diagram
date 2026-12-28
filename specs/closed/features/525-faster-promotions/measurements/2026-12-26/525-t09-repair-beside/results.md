# What promotion waited on between a failure and its owed line (525 T09, 2026-12-26)

Load this file when: you ask why promotion stood still with no check running, or whether the shorter search for repairs gives the same answers.

**Two causes.** One is the brief of the repair's builder, run inside promotion's step. The other is promotion's own search for the repairs of
ejected changes.

## The brief

`python3 -I repair_waits.py` (its output in `repair_waits.txt`): from a repair's filing to its owed line, 2026-12-21T23Z to 2026-12-26T12Z.

- 39 repairs, 44.4 minutes, median 35 s. The time of a check run between the two (12 repairs) is taken off.
- The longest is check-3728's, 619 s: its brief was refused in the end. What it said was not kept.

## check-3923's 530 seconds

- Its probe's row is of 07:32:02Z and its owed line of 07:40:52Z on 2026-12-25. No builder is started between them. The three `lock-wait` rows
  there carry the runner's pid, but were the waits of builders under it (S110 mended that).
- What runs there is `waits::repaired`. The chain had 31 changes, and 220 ejected changes among what they were built on. Each was looked up again for
  each change built on it, and every look read the whole lane log.
- `replay.rs.txt` ran the old and the new search on the logs as they stood then, one after the other in one process, with the two crates
  built optimized. Load 48 to 54.

| snapshot | chain | ejected | `repaired` old | new | `all` old | new | same answers |
|---|---|---|---|---|---|---|---|
| check-3728 | 24 | 0 | 2.1 s | 2.3 s | 2.2 s | 1.6 s | yes |
| check-3923 | 31 | 220 | 219 s | 3.1 s | 61 s | 2.4 s | yes |
| check-4091 | 3 | 227 | 26 s | 4.0 s | 12 s | 0.7 s | yes |

- The replay's 219 s is less than the 530 s of that morning. The load then was about 80 by a builder's report. The rest is not accounted for.
- It is processor time: 4 min 6 s of the first 4 min 40 s of an unoptimized run of the old search (`ps`), no git standing under it.
- The old search ran here with the new index of `eject` lines under it, so its own figure is if anything low.
- **Not measured**: the time from a repair's filing to its owed line in use. It is read from the lane's log after 20 more repairs, by `repair_waits.py`.
