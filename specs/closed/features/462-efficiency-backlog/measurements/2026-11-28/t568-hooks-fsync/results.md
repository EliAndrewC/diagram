# 462 T568: the hook suites' git without fsync, on a small sample

Measured 2026-11-28, 16:55-17:09 UTC, in the pool tree `diagram-backlog-b1`, by `t568-trial.sh` (in this directory). Four of
the git-heaviest hook suites, chosen by their count of `git ` lines (sync-with-main 137, review-gate 102, clone-sync-hooks 70,
land-tooling 49; feature-approval-hooks, 71, left out to keep the sample at four). Each ran ALONE, one suite at a time, as
`tests/hooks/hookrun.sh` runs it: its own fresh TMPDIR on the disk, an empty stdin.

- **The arms.** off: git's default fsync. on: `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none`, the
  environment `hookrun.sh` gives a suite since this task.
- **The order.** One warm-up run of each suite (round 0, off, left out of the means), then three rounds, each suite run in both
  arms back to back, the first arm alternating by round (off-on, on-off, off-on).
- **The load.** No load of the trial's own: the other sessions' beside it. The 1-minute load at a run's start was 16.2-40.3 and
  IO pressure (`some avg10`) 6.4-56.3 (`runs.tsv`, columns 6 and 7).

| suite | off: mean s (its three runs) | on: mean s (its three runs) |
|---|---|---|
| test-sync-with-main.sh | 21.6 (23.6, 23.9, 17.3) | 29.1 (37.7, 37.8, 11.7) |
| test-review-gate.sh | 39.5 (17.7, 34.7, 66.2) | 33.5 (33.1, 21.9, 45.4) |
| test-clone-sync-hooks.sh | 6.2 (5.9, 7.8, 4.9) | 20.8 (24.3, 9.6, 28.6) |
| test-land-tooling.sh | 35.8 (62.1, 18.3, 26.9) | 18.5 (16.2, 19.7, 19.6) |
| all twelve runs, summed | 309.3 | 305.6 |

The journal's commits requested over the runs (jbd2 `requested` deltas, the whole container's): 930 off, 956 on.

## Findings

- **Wall time: no difference this sample can show.** The twelve runs summed to 309.3 s off and 305.6 s on, 1.2% apart. Two suites
  came out faster on and two slower, and one suite's runs within ONE arm spread wider than any gap between the arms (review-gate
  off 17.7-66.2 s; clone-sync-hooks on 9.6-28.6 s). The spread is the other sessions' load, not the lever.
- **The journal: no difference.** 930 commits requested off against 956 on, counted over the whole container, as T563 found for
  the Rust suites (its windows ran at the ambient rate in every arm).
- **Not counted: the fsync calls themselves.** `strace` cannot attach in this container (`PTRACE_TRACEME: Operation not
  permitted`), so the calls removed were not counted here. T562's 40-fixture loop, alone, forced 26-32 journal commits with
  git's default against 2-3 with `core.fsync=none`: the lever does remove the fsyncs, and at this load they are not what a
  suite's wall time is made of.
- **What it is consistent with.** T563's 8% on the Rust suites was "about the noise's size" with 16 runs an arm; three runs an
  arm here cannot see an effect that small. The change is built because it is harmless and removes work, not on this sample.
- **The warm-up's one red** (`warmup-clone-sync-red.log`): round 0's clone-sync-hooks run failed with "no good guard binary has
  ever been built" - the tree's guard binary was built by the warm-up runs, which is what the warm-up was for. All 24 measured
  runs were green.
- **Not trialled.** `make hooks-test` whole (155 s, and it holds build slots the landing lane needs), and the suites run at
  once as its fan-out runs them.
