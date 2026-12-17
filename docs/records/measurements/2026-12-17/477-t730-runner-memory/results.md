# 477 T730: what the lane runner holds resident, and the fix

Measured 2026-12-17, 13:26Z to 13:40Z, on the live lane runner `l7r-gate lane --work /diagram/.git` (pid 1178382, built
from 4fba495c28). That window held one batch's open state (lane-568, resumed), 2 to 3 run-list builders and the check-tier
runner beside it. memguard killed this runner's predecessors at ~10:03Z (1.2 GB) and ~13:00Z (1.1 GB). This record shows
what the runner holds and names the fix. No source was changed.

## The kills, from the lane's log

`jq 'select(.event=="start" or .event=="stop")' /diagram/.git/l7r-lane/lane.jsonl`, today's main-tier lines:

- 10:04:05Z `start` pid 994254 `resume lane-567`: pid 721396 is gone with no `stop` line (memguard's kill at ~10:03Z).
- 12:46:47Z / 12:47:11Z: 994254 replaced its image by `exec` (461 T153), which resets its memory and VmHWM.
- 13:01:02Z `start` pid 1178382 `resume lane-568`: 994254 is gone with no `stop` line (the kill at ~13:00Z, 1.1 GB). It
  reached 1.1 GB in under 14 minutes from its 12:47:11Z exec.
- 13:12:48Z: 1178382 `exec`s onto 4fba495c28. By 13:27Z, 15 minutes later, VmHWM read 1,145,612 kB.

So the runner reaches its peak within minutes of a start. It is not a slow leak over hours.

## What it holds (`/proc/1178382/smaps`, `status`, 13:27Z)

| figure | kB |
| --- | ---: |
| VmRSS | 832,340 to 850,516 over the window (`rss.log`) |
| VmHWM | 1,145,612 |
| Anonymous (private dirty) | 818,824 |
| `[heap]` (main arena) | 57,840 |
| anonymous maps outside `[heap]` | 778,892 |
| of those, maps of exactly 65,536 kB fully resident | 11 (720,896) |
| file-backed (binary, libc) | 13,664 |

The eleven fully resident 64 MB maps, aligned on 64 MB boundaries, are glibc's per-thread malloc arena heaps
(`HEAP_MAX_SIZE` on 64-bit). The process has 5 threads: the main loop, the run-list sweep thread (`dispatch/run.rs`
`with_beside`, 477 T453), and one waiter per run-list builder. The waiters read 0 bytes and used 0 CPU over 30 s. Child
output is not buffered: each builder's stdout and stderr go to files under `l7r-lane/agents/` (`/proc/<claude>/fd/1`).

What the memory is: every poll, the step and the sweep each parse whole logs into `serde_json::Value`s. Each thread does
it in its own glibc arena. Freed memory stays resident in each arena at its high-water mark.

Controls:

- One read of the same state is `make lane` (`l7r-gate lane status`, one thread), measured with `/usr/bin/time -f %M`:
  **218,328 kB peak**, 2.99 s user. With `MALLOC_ARENA_MAX=2` it was 217,516 kB, and with `=1` 215,432 kB. One thread
  needs only one arena, so the cap cannot change it.
- The check-tier runner (`l7r-gate lane --work --tier check`, pid 1420788, 2 threads) reads the same logs. After 6 h 50 min
  it held **184,212 kB** (VmHWM the same), with **no** 64 MB arena heap.

## How much it reads and computes (`/proc/<pid>/task/<tid>/io` rchar, `/proc/<pid>/task/<tid>/stat` utime; 30 s)

| thread | read in 30 s | CPU in 30 s |
| --- | ---: | ---: |
| main (the step) | 1,102.7 MB | 24.23 s |
| sweep (`beside`) | 100.5 MB | 21.24 s |
| 3 builder waiters | 0 | 0 |

Process-wide, `rchar` went from 48.75 GB to 51.68 GB in 61 s (`io-65s.log`), about 48 MB/s, or 49 GB in the runner's
first ~30 minutes. Logs read whole on each poll:

- `l7r-lane/lane.jsonl`: 11.66 MB, 31,792 rows since 2026-11-28.
- `builder-pool.log`: 4.49 MB.

The main thread's 1,102.7 MB over six 5 s polls is about 184 MB a poll, about 11 whole reads of the pair. The crate's
non-test code holds 162 whole-log read sites (`grep -rn "log::read(\|lane_log::lines_of(\|lines_of(&\|builder_queue::LOG"
rust/gate/crates/lane/src | grep -v tests`). Together the two busy threads take about 1.5 cores.

`lane.jsonl` grows, so every one of those costs grows too. Bytes a day by `.utc`:

| day | bytes |
| --- | ---: |
| 2026-12-13 | 940,899 |
| 2026-12-14 | 1,332,666 |
| 2026-12-15 | 1,547,670 |
| 2026-12-16 | 945,043 |

Its `owed` rows hold 4,099,454 bytes (35%), `run` rows 1,213,420 and `snapshot` rows 976,860.

## The census window

`make census SECONDS=1500`, started at 13:29Z.

The window was cut at 13:39:00Z by the harness's 10-minute background limit: 299 looks, from 13:29:02Z. `rss.log`
was cut at the same limit (13:29:00Z to 13:39:00Z, 292 lines, VmRSS 844 to 884 MB, VmHWM 1,145,612 kB throughout).
`make census REPORT=/diagram/.git/l7r-census/census-2026-12-17T132902Z.jsonl` gives this lane-process table, in RSS MiB
(first / max / last):

| process | RSS MiB |
| --- | --- |
| `lane --work` (the runner, 1178382) | 827 / 863 / 863 |
| `lane --work --tier check` (1420788) | 185 / 185 / 176 |
| `lane watchdog` (1839185, then 3179578) | 313, then 129 / 311 / 311 |
| `lane --supervise lane` and `check` | 153 and 83 |
| `lane status` (`make lane`, 4 runs) | 205 to 215 max |
| `lane segment --refresh` (about 2 a minute, each a second or two) | 23 to 158 |
| compilers (`prewarm`, `tool-rebuild`, `checks:test`) | 2.21, 2.05 and 2.08 GiB max for a tree's rustc group |

The runner was the largest single `l7r-*` process throughout. The watchdog (302 to 313 MiB) and each `segment --refresh`
(about 152 MiB) parse the same log, which is where T733 and T734's savings land beyond the runner.


The task line's other suspects were the snapshot's tree state and cached builds. Neither has a figure of its own here. Together with any other live structure, they are bounded by the controls: one full state read, 218 MB; the check tier, which holds the snapshot, 184 MB; and the main heap, 57.8 MB. Measured 2026-12-17 by the same methods.

## What a scheduler needs

The step needs four things:

- the open batch and its state;
- the hand-ins not yet landed;
- the repairs open;
- the run list's in-flight builders.

All of them come from the log's tail, and from rows the runner has already seen. None of them needs the 19 days of
history parsed again each poll, still less 11 times a poll on one thread and once more on another.

## The fix, priced (filed)

- **T732 (local/tooling), the cheapest and the one that stops the kills.** Cap the runner's malloc arenas: set
  `mallopt(M_ARENA_MAX, 1 or 2)` at `work_cli`'s start, or put `MALLOC_ARENA_MAX` in the env of the spawn that starts it.
  Then call `malloc_trim(0)` after each poll and each sweep.
  - Priced: 720.9 MB of the 832 to 850 MB is the eleven arena heaps.
  - The same reads in one arena peak at 218 MB (`make lane`), and the 2-thread check tier holds 184 MB.
  - Expected: under about 400 MB VmHWM (GUESS until its A/B), below the rustc processes memguard should pick instead. The
    `ps` saw single rustc processes at 0.5 to 1.2 GB at 13:27Z.
- **T733 (structural/tooling).** Read the logs once a poll, as a tail reader shared by the step and the sweep. The reader
  keeps its parsed rows and parses only the bytes appended since its last offset.
  - Priced: 1,102.7 + 100.5 MB read and 45.5 s CPU every 30 s. It would fall to the appended bytes, on the order of KB a
    poll.
  - It lowers the peak too, since one parsed copy stays live and is not rebuilt.
- **T734 (structural/tooling).** Parse `lane.jsonl` into what the scheduler needs. Either move landed batches' rows to a
  dated segment, or read typed rows instead of `Value`s.
  - Priced: about 1 MB a day of growth, which the resident set and each read follow today. One parse is 218 MB peak for
    16.1 MB of logs.

T732 alone would keep memguard off the runner. T733 and T734 take away the 1.5 cores and the growth.

## Reproduce

- `rss-sample.sh 1500 > rss.log`: VmRSS and VmHWM every 2 s, with the runner's children.
- `awk` over `/proc/<pid>/smaps`, splitting `[heap]`, anonymous and file maps, and counting the maps with Rss >= 60,000 kB.
- Per-thread `/proc/<pid>/task/<tid>/io` (`rchar`) and `stat` (field 14, utime): read twice, 30 s apart.
- `/usr/bin/time -f "maxrss_kB=%M" make lane`, plain and with `MALLOC_ARENA_MAX=2` and `=1`.
- `make census SECONDS=1500`, then `make census REPORT=<its jsonl>`.

`strace` and `perf` are refused in this container (no ptrace, `perf_event_paranoid` 4), so there is no heap profile. The
arena reading is from the map layout, and from the two controls above.
