---
kind: adopted
title: the landing lane's detached runner and its idle stop
for: make lane-start (and, from phase 2's base, every hand-in) starts one detached l7r-gate lane --work a clone, held by flock on l7r-lane/lane.lock; it polls every LANE_POLL_S, ends LANE_IDLE_S after the last new hand-in it saw (never while its open batch awaits the session: its tier review, fix-up or fix-up check, 464 T59), and a start waits START_WAIT_S for it, a stop STOP_WAIT_S (461 plan D2, T12)
measured: 2026-11-27
measurement: none yet of the knobs - 461 T23 reads the lane's log over a real batch of this feature's tasks (how often a hand-in finds the runner stopped and restarts it, against how long a runner sits idle). Live on a scratch repository, 2026-11-27: a start read through a pipe returned at once with the runner's pid (its pid, process group and session one number); a second start named it; LANE_IDLE_S=3 ended it with a stop line `idle` within one poll; make lane-stop and NOW=1 each ended one with its line; an open batch in the log was named `resume <batch>` on the next start's line
command: make rust-test CRATE=rust/gate/crates/lane_runner ONLY="runner::tests"
falsifier: a hand-in that waits on a stopped runner more than once a day (the idle stop too short), or a runner idle more than half the hours it runs (too long); a start or stop that times out on a healthy runner
threshold: either, over a week of phase 2's landings (GUESS)
cost: one sleeping process a clone while the lane has had a hand-in in the last hour; each poll reads the pool's log, the done refs and the lane's log (no fetch); a restart (under a second) at the first hand-in after an idle stop
last-audited: 2026-11-27
cadence-days: 30
covers: LANE_IDLE_S
covers: LANE_POLL_S
covers: POLL_S
covers: POLL_MIN_S
covers: START_WAIT_S
covers: STOP_WAIT_S
covers: TAKE_S
covers: ARENA_MAX
covers: M_ARENA_MAX
---

461 T12 (`rust/gate/crates/lane_runner/src/runner.rs`). LANE_IDLE_S = 3600 is the plan's GUESS (D2): a stopped runner costs one restart
at the next hand-in, a running idle one a sleeping process. The idle clock runs from the newest hand-in the runner saw (or a
batch it ran), never from "nothing waiting", so a runner over a hand-in it cannot yet batch (before T14) still idles out. POLL_S
= 5 s bounds how long a hand-in waits to be seen, against gates of minutes. START_WAIT_S = 5 s and STOP_WAIT_S = 10 s are bounds on
a wait for a lock to change hands. Since 461 T51 START_WAIT_S covers the spawn to the lock alone: a start through the lane tree's
`scripts/gates/l7r-gate.sh` first runs it as `L7R_GATE_PRINT_FRESH=1` in the foreground and waits for that build whole (2.2 s and
15.0 s across single landed commits, 112 s across a day's, 102 s for a tree whose every source was new; a scratch clone with a copy
of the lane tree's build cache, load 27 to 46 on 22 cores, 2026-11-27), a failed build's words returned and no runner spawned. Since 461 T120 a runner also ENDS IDLE OVER AN OPEN BATCH: one awaiting its fix-up builder's commit is passed by at a start and polled
by a live runner each POLL_S (`fixup::poll`: one `git rev-parse` of the batch's ref and of its parent a poll, no fetch), and the
idle stop runs as over an empty lane, so the runner can end while the builder works and the fix-up's hand-in must start it again;
that wait's own bound is `docs/process/audits/lane-fixup.md`'s (`FIXUP_STALL_S`), not a knob of this entry. Weighed in the plan (D2) and not taken: the Workflow tool and a loop of the coordinator's turns
(each step a turn); Gas Town's Refinery (a standing agent).

THE RUNNER'S RESIDENT SET, MEASURED (477 T730, 2026-12-17; `docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md`):
the `cost:` above ("one sleeping process") no longer holds. memguard killed the runner twice on 2026-12-17 (~10:03Z, 1.2 GB;
~13:00Z, 1.1 GB). Its successor reached 1,145,612 kB VmHWM within 15 minutes of its start and held 832 to 851 MB. Of that,
720.9 MB is eleven 64 MB glibc per-thread arena heaps, filled by the step thread and the run-list sweep thread (477 T453).
Each poll, those two threads parse `lane.jsonl` (11.66 MB) and `builder-pool.log` (4.49 MB) whole into `Value`s:

- the step's thread: 1,102.7 MB read and 24.2 s CPU per 30 s;
- the sweep's thread: 100.5 MB read and 21.2 s CPU per 30 s.

Controls for the same reads:

- `make lane`, one thread: peaks at 218 MB;
- the 2-thread check-tier runner: holds 184 MB, with no arena heap.

The fix, filed:

- T732: cap the arenas and trim after each poll;
- T733: read each log once a poll, as an incremental tail;
- T734: parse the lane's log into what the scheduler needs.

T732, BUILT (2026-12-17): `arena.rs` (in `l7r_base` since 502 T26, `rust/guard/shared/base/src/arena.rs`) caps the runner's malloc arenas at `ARENA_MAX` (2, a GUESS knob; `M_ARENA_MAX` is glibc's
`mallopt` parameter) before the sweep's thread starts, and calls `malloc_trim(0)` after each step and each sweep. Its test counted 10
arenas in a child run with no cap and at most 2 with it, measured 2026-12-17 (`malloc_info`). Its falsifier is the live A/B
(489 T19): the runner's VmHWM over a batch above 400 MB (GUESS, T730's), or a step or sweep slowed by the shared arenas' locks.

T732'S A/B, THE FALSIFIER FIRED (489 T19, 2026-12-18; `docs/records/measurements/2026-12-18/489-t19-runner-arena-ab/results.md`):
the live runner, exec'd at 03:43:01Z onto `bce8f27ad7` (T732 and T733's tail reader both), reached VmHWM 1,091,468 kB within
9 minutes, over batch lane-571's red attempt and fix-up r611. That is 2.7 times the 400 MB bar, against T730's 1,145,612 kB.
The trim does give memory back between steps: 178 to 187 MB resident there, against T730's 832 to 884 MB held for hours. But
one step still climbs to 0.9 to 1.1 GB (876 MB until 03:52:15Z, 910,852 kB at 04:01:53Z), most of it in the main arena's
`[heap]` (416,788 kB, against T730's 57,840). Kept: T732 stays. The peak inside a step is filed as 489 T29.

T733'S TAIL READER, MEASURED LIVE (489 T24, 2026-12-18; `docs/records/measurements/2026-12-18/489-t24-runner-thread-io/results.md`):
the runner on `bce8f27ad7` reads `lane.jsonl` by its appended bytes alone, and its step thread read 1.6 MB with 1.3 s CPU over
489 s of gate waits. T733's bar, under 20 MB and 1 s CPU a poll, is met for the two logs it keeps. It is not met for the runner:

- The run-list sweep still reads 28.7 MB and spends 13.7 s CPU a cycle, about 20 s CPU per 30 s (T730: 21.2 s). One
  `builder-pool.log` read a sweep bypasses the tail (`dispatch/run.rs` `withdrawals`, filed as 489 T32). The CPU is
  unattributed (489 T34).
- The step thread burst to 889.67 MB and 24.59 s CPU in 16 s at a fix-up's end. By size and code, that is a feature's event log
  (477's is 116 MB), which 6 runner sites parse whole outside the tail (489 T33, likely 489 T29's peak).

THE LOGS HELD THROUGH A WAIT (502 T26, 2026-12-23; `docs/records/measurements/2026-12-23/502-t26-waiting-memory/results.md`): T733's
kept rows are 185 MB on today's logs.

- The lane's runner held them twice, 372 MB live. Its batch step kept the lane's rows, every batch's lines and a copy of the pool's rows
  until the batch ended, and a line appended meanwhile copied the lane's rows again. The step now drops all three before it runs a
  batch. The one kept copy stays, because the runner's sweeps read it every poll.
- The correctness tier's runner has no sweeps, so nothing reads the logs while a check runs. It drops the kept rows before each check
  (`tail::release`), 185 MB to 23 in the measurement. The cost is one whole parse of both logs after each check.
- A red's bisection still holds them (filed as 511 T38).
- Neither has been measured in a live runner yet. Falsifier: after this lands, the correctness tier's runner above 100 MB `RssAnon`
  during a check, or the lane's runner above 300 MB during a batch (GUESS, both bars).

THE PEAK A WEEK ON (S844, 2026-12-25; `docs/records/measurements/2026-12-25/standalone-s844-runner-peak/results.md`): red, narrowly. One
address space of the live runner reached VmHWM 415,192 kB (425 MB) against the 400 MB bar, and the two after it 294,776 and 343,968 kB. The runner
sampled is the check tier's, the only one running since 2026-12-22, and no red check or fix-up fell in the window. T732 stays, the bar stays,
and S847 holds what is left; S844 waits on it.

THE SWEEPS' LEAST PAUSE (`POLL_MIN_S`, 0.1 s, a GUESS; `rust/gate/crates/lane_dispatch/src/dispatch/run/beside.rs`, 491 T57, 2026-12-24): the
threads that read the builders' ends and start the next ones wait the runner's poll between two runs, and never less than this, so a poll
of 0 does not run them without a pause. At the runner's own 5 s it changes nothing.
