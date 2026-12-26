# 470 T66: what holds a pool tree past the stepped builder count

Decision: `docs/process-decisions.md`, "The stepped builder count bounds the trees held, at the handout (470 T66 ...)".

Run: `python3 replay.py /diagram/.clones/diagram-backlog/.git/builder-pool.log > replay.out` (the pool's log as of 2026-12-02
about 14:10Z). Window 2026-12-01T00:00Z to 2026-12-03T00:00Z. The count in force is each pool log line's `builders`, the count
the handout read (`l7r_shared::builder_queue::builders`: recorded, lowered to the sampler's stepped count).

## Findings

- 478 takes; 325 (68%) found the builders' trees already held at or past the count: ordinary 150 of 196, `SCHED_OK` 137 of 204,
  repair or fix-up 34 of 68, measurement 2 of 8, no brief 2 of 2. By the count read: 2 -> 311, 3 -> 12, 4 -> 2.
- Held past hand-in: none. 1,016 `done` lines, each followed by its release within the same second.
- The cause: `builder_tree.rs`'s `take` refused only a NEW tree past `env.cap` (the recorded count, unlowered); a free warm tree
  was handed out whatever `env.builders` said. So none of the brief's three paths was the bound's gap - every handout was.

## Trees held, time-weighted

| count in force | hours | actual | under the rule |
|---|---|---|---|
| 2 | 19.7 | 3.90 | 2.13 |
| 3 | 12.1 | 3.80 | 2.96 |
| 4 | 6.2 | 1.51 | 1.68 |
| 5 | 1.2 | 2.30 | 2.46 |
| 6 | 8.9 | 1.12 | 1.17 |
| all | 48.1 | 3.01 | 2.11 |

The rule as replayed: a take past the count waits until a tree frees under the count, then holds as long as it did; a repair or
fix-up never waits. 369 takes were deferred, median wait 600 min (mean 590, max 1,116). That backlog is an upper bound: holds
keep their recorded length though fewer builders wait less on build slots, and a session at the count briefs nothing new.
Under the rule the mean at count 2 stays above 2 (2.13) only by the repairs and fix-ups let past it.
