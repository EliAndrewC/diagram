# 477 T339: the pool-idle Stop's ranking when its inputs moved - where the time goes and how often a finer key would serve it

Measured 2026-12-10, 12:12-12:40Z, by 477 T339's builder. No code changed: the two levers the task line named were priced and
declined (`docs/process/audits/declined-pool-idle-ranking-parts.md`).

## 1. How often each input class moved between two coordinator Stops

Method: the coordinator's pool-idle rows of `~/.claude/guard-log/stop-timing.tsv` (cwd `/diagram/.worktrees/coordinator`), each
consecutive pair's window set against the times of every line of `l7r-lane/lane.jsonl`, `builder-pool.log`, `l7r-lane/repairs.jsonl`
and `set-downs.jsonl`, and the reflog entries of `staging`, `develop`, `main` and the coordinator tree's `HEAD` (a scratch script,
`477-t339-sim.py` in the session's scratchpad). Task-branch refs made and deleted leave no reflog; their writes come with a pool
`take` or `done` line, so the pool column covers them.

| window | pairs | nothing moved (today's print can serve) | lane housekeeping lines left out | pool log moved | a ref moved | lane log moved | coordinator HEAD moved | pool or a ref moved | HEAD or set-downs moved |
|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09 12:00-24:00Z | 258 | 84 | 87 | 131 | 116 | 121 | 62 | 155 | 62 |
| 2026-12-09 06:00Z-12-10 00:30Z | 311 | 95 | 98 | 165 | 151 | 155 | 79 | 197 | 79 |

"Lane housekeeping lines" are the runner's `rebuild`, `rebuilt`, `knob`, `backup-push`, `declines`, `probe` and `tree-held` lines
carrying no `batch` field: their event names appear in the guard crates only in the writer's list (`lane_log/write.rs`), so no
ranking reader asks them by name. Leaving them out of the key serves 3 more pairs of 258 (84 to 87). The median gap between two
Stops was 54 s.

## 2. Where a fresh ranking's time goes

Method: timing marks between `ranked_in`'s steps (`rust/guard/shared/src/builder_queue/policy/ranked.rs`), a temporary probe run
as a test (`make rust-test CRATE=rust/guard/shared ONLY=...`, the test profile: opt-level 2, not the hooks' `tool` build) over the
coordinator's tree and `/diagram/.git`, 8 rankings in a row, load 31-41 on 22 cores; reverted before the hand-in. Raw marks:
`ranking-marks.txt` beside this file (each line the seconds since the ranking began).

| step | its seconds over the 8 runs | what it reads, and which moved class feeds it |
|---|---|---|
| the logs' reading (`Reads::over`) | 0.05-0.24 | the pool and lane logs, the done refs |
| the spec preload (`spec_reads::first`) | 0.30-0.80 | the spec files at `staging` (a ref) for the queues and the held trees (the pool) |
| the boards | 0.21-1.04 | each queue's files, the held trees (the pool), the done refs |
| `on_main::read_from` | 0.20-0.88 | the pool and lane logs, `origin/main` |
| the open repairs (`repairs::offer_in`) | 0.33-3.50 | the held trees (the pool), the lane log, the ledger at its refs |
| `open_unqueued` | 0.21-0.80 | `set-downs.jsonl`, the specs in the coordinator tree (its HEAD), a landing's event log |
| the ground and the gather | 0.19-0.45 | the held trees (the pool) |
| the whole ranking | 1.93-5.71, median 3.24 | |

No step is most of it: six reads of 0.2-0.8 s each (one outlier of 3.5 s), and every step but `open_unqueued` reads the pool's
held trees or a ref. Those moved in 155 of 258 pairs, so a ranking kept in parts would rank those steps afresh on 60% of Stops.
`open_unqueued` alone, kept apart, could be served on the 196 of 258 pairs where neither the coordinator's HEAD nor the set-downs
moved (less where a landing's event log is read, which is never kept), for 0.2-0.8 s of a 1.9-5.7 s ranking.

## 3. The real Stops now

Method: the same rows since 2026-12-10 00:00Z, and the guard log's pool-idle firings. All 40 pool-idle Stops since then took
0.001-0.039 s but one (8.5 s at 00:xxZ, before the pause): the pool is paused ("the weekly soft cap (60%) is reached"), and the
paused Stop reads no ranking. The kept ranking `l7r-cache/pool-idle-ranking.json` still carries 477 T335's probe's print
(2026-12-09 23:04Z), so no real Stop has ranked since T335 reached develop: its served share is not yet observable.
