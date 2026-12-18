---
kind: adopted
title: a git start that failed for a passing reason made again at most three times, 50 ms apart
for: a lane test, or the lane's own git call, read red or read as "no" because the system refused one start of git under load
measured: 2026-12-01
first-audit: the count of starts retried, from the panics and the lane's red attempts that name "started N times"
measurement: before - Os code 14 (EFAULT) at fixtures.rs:19 in 1 of 16 whole-crate runs of the lane tests at 4 copies at once (observed 2026-12-01, method: T635's stress loop); a C probe of 28,800 posix_spawnp starts of git from 72 threads at load average 160-196 failed none (observed 2026-12-01, method: scratchpad t638-c/spawn.c, 6 processes x 12 threads x 400)
command: grep -rn "started [0-9] times" "$(git rev-parse --git-common-dir)"/l7r-lane/attempts/
falsifier: a start that failed with "started 3 times" - three passing failures in a row, the bound too low or the cause not passing
threshold: 1 such failure (GUESS)
cost: at most 2 extra starts and 100 ms of pauses, only on a start that already failed; nothing on a start that succeeds
last-audited: 2026-12-01
cadence-days: 30
covers: SPAWN_TRIES
covers: SPAWN_PAUSE_MS
---
`l7r_shared::spawn` (feature 462 T638; `l7r_gate_core::spawn` its re-export since T640) starts a child again where its start failed with EINTR, EAGAIN, ENOMEM or EFAULT: errors
of the system's state, not of the command, after which no child exists, so a second start repeats nothing. An error after the start
(reading the child's output, waiting on it) is never retried - the child ran, and a `git commit` asked twice is not one asked once.
The test fixture `ci::fixtures::git` and the lane's production git helpers (`lane.rs`, `moot.rs`, `review.rs`, `lane_batch/src/run.rs`,
`lane_runner/src/runner/check.rs`, `lane_batch/src/fixup_carry.rs`, `snapshot/direct.rs`) and the land crate's `unfinished::git` (its take of main, which the lane
runs in process) start git through it.

`SPAWN_TRIES` = 3 and `SPAWN_PAUSE_MS` = 50 are GUESSes: the one failure seen was a single start among thousands in a run, and the
next start in the same run succeeded, so a second start covers it and a third is margin; no record states a number. Weighed: no
retry (a test red, and in the lane a "no" read from git that never ran - T635's shape), and an unbounded retry (a system that
refuses every start would hold the caller forever with nothing said). The root cause was searched and not found: memory.events
`oom 0` and pids.events `max 0` in the container's cgroup rule out a memcg OOM and the pid limit, the code changes no environment
outside std's lock, and the C probe above did not reproduce it at the load of the original failure.
