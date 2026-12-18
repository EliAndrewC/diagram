# 489 T24: the lane runner's per-thread reads and CPU with 477 T733's tail reader

Measured 2026-12-18, 04:10:56Z to 04:29:26Z, on the live lane runner `l7r-gate lane --work /diagram/.git` (pid 1093757). It was
exec'd at 03:43:01Z onto `bce8f27ad7`, which holds 477 T733's tail reader (`git merge-base --is-ancestor b13be170ce bce8f27ad7`:
yes) and T732's arena cap. The window held batch lane-571: its fix-up r611 ended at 04:11:43Z, then gate attempt 2 ran from
about 04:11:55Z to 04:18:19Z and attempt 3 from 04:18:49Z on. Beside it ran 2 to 3 run-list builders and the check tier's
snapshots. No source was changed.

T733's done bar (its task line) is under 20 MB read and 1 s CPU a poll. It was set against 477 T730's figures per 30 s: the main
thread at 1,102.7 MB and 24.2 s, the sweep thread at 100.5 MB and 21.2 s
(`docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md`).

## The figures

The threads were read from `/proc/1093757/task/<tid>/io` (`rchar`, `syscr`) and `/proc/1093757/task/<tid>/stat` (fields 14 and
15, utime and stime, in ticks of 1/100 s). The main thread is tid 1093757 and the run-list sweep thread is tid 4137224. The other
three threads, one waiter per run-list builder, read 0 bytes and used 0 CPU throughout, as in T730.

| window (UTC) | thread | read | CPU | log |
| --- | --- | ---: | ---: | --- |
| 04:11:18 to 04:13:55 (156 s) | main | 889.67 MB | 24.59 s | `thread-io.log` |
| 04:11:18 to 04:13:55 (156 s) | sweep | 173.90 MB | 40.83 s | `thread-io.log` |
| 04:18:23 to 04:21:02 (159 s) | main | 1.5 MB | 1.1 s | `fd-tight-1.log` |
| 04:18:23 to 04:21:02 (159 s) | sweep | 293.3 MB | 92.2 s | `fd-tight-1.log` |
| 04:23:51 to 04:26:36 (165 s) | main | 0.0 MB | 0.1 s | `fd-tight-2.log` |
| 04:23:51 to 04:26:36 (165 s) | sweep | 209.3 MB | 113.4 s | `fd-tight-2.log` |
| 04:26:41 to 04:29:26 (165 s) | main | 0.0 MB | 0.1 s | `fd-tight-3.log` |
| 04:26:41 to 04:29:26 (165 s) | sweep | 186.0 MB | 122.5 s | `fd-tight-3.log` |

Per 30 s, against T730:

| thread | T730 (2026-12-17) | now, gate running | now, the step's burst |
| --- | ---: | ---: | ---: |
| main (the step) | 1,102.7 MB, 24.23 s | 0.1 to 0.3 MB, 0.02 to 0.2 s | about 1,670 MB, about 46 s (889.67 MB and 24.59 s in 16 s) |
| sweep (`beside`) | 100.5 MB, 21.24 s | 34 to 55 MB, 17 to 22 s | (the same) |

Resident set: VmRSS was 314,792 to 378,916 kB and VmHWM 1,091,468 kB throughout. That VmHWM is the in-step peak 489 T19 measured
at 04:01:53Z and filed as 489 T29.

**T733's bar is met for the two logs it keeps.** It is not met for the runner as a whole:

- The tail reader works for `lane.jsonl`. The fast fd sampler caught it open 9 times (`fd-tight-1.log`). In those seconds the
  main thread read 0.5 MB, which is the appended bytes and not the file's 11.94 MB.
- The main thread reads almost nothing while it waits on a gate: 1.6 MB and 1.3 s CPU over 489 s across 3 windows. It does still
  burst. From 04:11:18Z to 04:11:34Z it read 325.4, 330.1 and 228.7 MB in three 5-s intervals (140, 142 and 524 read syscalls)
  at 5.0 s CPU each, then went quiet at 04:11:39Z. That was the end of fix-up r611 and the start of attempt 2.
- The sweep thread runs a cycle of about 18 s: one sweep, then a 5 s sleep. Over the 3 windows it ran 24 cycles in 489 s, for
  688.6 MB and 328.1 s CPU in all: 28.7 MB and 13.7 s CPU a sweep, about 42 MB and 20 s per 30 s. Its CPU is near T730's 21.2 s,
  and both figures are well over the bar.

## What the sweep does, second by second (`fd-tight-1.log`)

A typical cycle, from 04:19:41Z:

1. One read of 4.7 MB in 9 syscalls (04:19:41). This is `builder-pool.log` whole (4,648,367 bytes), caught open at 04:18:25 by
   the fd sampler. 7 to 9 of these came in each 160 s window, one a cycle.
2. 10 to 22 s at one full core with no reads (04:19:42 to 04:19:52; 0.98 to 1.03 s CPU each second, 0 bytes).
3. About 37 MB in about 10,000 read syscalls over 3 s (04:19:53 to 04:19:56). These reads average 3 KB, so they are pipe reads
   and not file reads. The child sampler (`children-60s.log`) saw `git -C /diagram/.worktrees/coordinator cat-file --batch` as
   the runner's only short-lived command, and the fd sampler saw `l7r-cache/pool-idle-ranking.json` and its
   `.1093757.tmp` written. Together they point to the scheduling policy's ranking and its git reads (`pick` ->
   `wake::offer::free_verdict`).
4. 5 s asleep (`dispatch/run.rs` `beside`, `poll_s` 5).

### Who reads what

- **`builder-pool.log`, whole, every sweep, bypassing the tail:** `withdrawals` (`rust/gate/crates/lane/src/dispatch/run.rs:743`)
  calls `std::fs::read_to_string(common.join(builder_queue::LOG))`. The tail serves only `lines_of`, `lines_with`,
  `kept::lines_kept` and `tail::rows`.
- **The no-read CPU (step 2), not attributed by file:** `strace`, `perf` and `/proc/<pid>/task/<tid>/syscall` are refused in
  this container (the last: "Operation not permitted"), so there is no profile.
  - Control: the same ranking in a fresh process, `make builder-next`, with the tail off and so every log parsed whole, took
    wall 2.6 to 3.1 s, user 2.36 to 2.87 s and sys 0.88 to 1.02 s over 5 runs (`builder-next-time.txt`; load average 14 to 18).
    The sweep spends 4 to 6 times that a cycle.
  - So the extra is not the parse. The candidates are the task line's copies: `tail::lines` and `lines_holding` return a fresh
    `Vec<Value>` cloned from the kept rows, at 31 to 62 ms each in the test build, called from `builder_queue::policy::on_main`,
    `wait_for` and `handout::idle`. Another candidate is that `dispatch_all` runs `held_back(&log::read(..))` and a whole pick for
    each free tree (up to `builder_pool::read(common).len()`).
  - The kept ranking (`builder_queue/policy/kept.rs`, 477 T335) is no help here. Its print holds `lane.jsonl` and
    `builder-pool.log`, which the check tier and the pool write every few seconds.

### The main thread's burst

Each 5-s interval of the burst read about 2.3 MB a syscall and spent a full core, which is the shape of whole reads of large files.
`lane.jsonl` (11.94 MB) and `builder-pool.log` (4.65 MB) are served by the tail. The runner's other whole parses are of a
feature's event log, `l7r-events/<feature>.jsonl`. That is not one of `tail::KEPT_LOGS`, and batch lane-571's features were
477 and 489: `477-lane-builder-followups.jsonl` is 116,365,291 bytes and `489-lane-builder-followups-2.jsonl` 17,568,146.
Six sites parse it whole with `log::lines_of`:

- `runner/run/stream.rs:310` `so_far`, every `EVERY_S` (5 s) while an attempt is watched (`Reading::Watching` or `Appending`);
- `runner/run/attempt.rs:168`;
- `runner/run/orphan.rs:126`;
- `runner/run/snapshot/red.rs:622`;
- `runner/run/snapshot/alone.rs:248`;
- `runner/run/snapshot/review.rs:595`.

The burst is attributed by its sizes and by the code. The fd sampler was not running at 04:11Z, so no file was caught open.
Attempts 2 and 3 were not watched (the main thread had 0 reads while they ran), so no later burst came to catch. 489 T29's
in-step peak, 876 to 910 MB at 03:52 to 04:01Z, came while attempt 1 (03:43 to 04:01Z) was watched with its reds streamed
(`owed` rows at 04:01:22Z, "its gate still running"). A `serde_json::Value` tree of a 116 MB log, parsed every 5 s, fits that
peak. That is inferred, not measured.

## The levers, priced and filed

- **`withdrawals` through the tail** (local/tooling): saves 4.7 MB read and one 4.65 MB parse each sweep, 24 of them in 489 s
  here, or about 15 MB a minute. Filed as 489 T32.
- **A feature's event log read by its span, not whole** (structural/tooling): the 6 sites above. Read from the attempt's `t0`
  onward (a kept offset, or `tail` extended to `l7r-events/`), or use `lines_with` tokens. Priced at the main thread's burst:
  about 300 MB read and 5 s CPU each 5-s reading of a 116 MB log, and very likely 489 T29's peak. Filed as 489 T33, which names
  T29.
- **Account for the sweep's 13.7 s CPU a cycle** (local/tooling): time each phase of `sweep` (`outlived`, `ended`, `landed`,
  `dispatch_all` and its picks), count the kept-row copies, then cut the largest. The bar is T733's 1 s a poll. Priced:
  20 s CPU per 30 s now, against 3.3 s for one whole ranking in a fresh process. Filed as 489 T34.
- **This sampler as a `measure` subcommand** (tooling): per-thread `rchar`, `syscr` and utime+stime every second, plus a tight
  fd sampler and a child sampler, so the next measurement of the runner runs one command. Filed as 489 T35.

## Reproduce

These were run inline; there is no script, and the sampler is filed as T35.

- `thread-io.log`: every 5 s for 160 s, for each `/proc/1093757/task/*`: `rchar`, `syscr`, utime and stime, then a line with
  VmRSS and VmHWM.
- `fd-tight-{1,2,3}.log`: 160 to 165 s each. `C` lines give the main and sweep threads' `rchar`, `syscr` and utime+stime once a
  second. `F` lines give each absolute path open under `/proc/1093757/fd`, `ls -l` in a loop with no sleep, leaving out
  `/dev/`, `*.lock` and `attempts/`.
- `fd-sample.log`: the same fd listing every 0.02 s with `fdinfo` `pos`, 160 s (04:14 to 04:17Z).
- `children-60s.log`: `pgrep -P 1093757` cmdlines in a loop for 60 s.
- `builder-next-time.txt`: bash `time` (`TIMEFORMAT`) over `make builder-next F=489` three times and `make builder-next` twice.
  `/usr/bin/time` is not installed.
