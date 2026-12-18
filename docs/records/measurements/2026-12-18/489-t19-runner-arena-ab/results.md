# 489 T19: the lane runner's VmHWM with its arenas capped (477 T732's A/B)

Measured 2026-12-18, 03:51:50Z to 04:04:30Z, on the live lane runner `l7r-gate lane --work /diagram/.git` (pid 1093757). It
exec'd at 03:43:01Z (`lane.jsonl` `stop`/`start` on the same pid) onto `bce8f27ad7` (`/proc/1093757/exe` ->
`good.bce8f27ad7.../l7r-gate`). An exec starts a new address space, so VmHWM counts from 03:43:01Z. That commit holds:

- 477 T732 (`29885e67d0`): `runner/arena.rs`, arenas capped at 2 and `malloc_trim(0)` after each step and sweep;
- 477 T733 (`bd530abc16`, `b13be170ce`): the logs' tail reader.

Both were checked by `git merge-base --is-ancestor <commit> bce8f27ad7`. So this A/B is T730's uncapped runner against one
with both T732 and T733, not T732 alone.

The window held batch lane-571 (opened 2026-12-17 22:26Z):

- its red attempt;
- its fix-up r611, dispatched 03:51:50Z, linted 04:00:34Z;
- the fix-up's re-run, from 04:01:54Z.

Beside the batch ran 2 to 3 run-list builders and the check-tier runner. The batch had not landed when the window closed.

## The verdict

**Red: VmHWM 1,091,468 kB, against the 400 MB bar (T730's GUESS) and T730's 1,145,612 kB.** It was read at 03:51:19Z,
within 8 minutes 18 seconds of the exec. It stayed the same to the end of the window. VmHWM only rises, so the rest of
the batch cannot bring it under the bar. T732's done-measure is not met.

## What changed, and what did not

| figure | T730, uncapped (2026-12-17) | T19, capped and trimmed (2026-12-18) |
| --- | ---: | ---: |
| VmHWM | 1,145,612 kB, within 15 min of an exec | 1,091,468 kB, within 9 min of an exec |
| VmRSS between steps | 832 to 884 MB, held for the whole window | 178,120 to 186,944 kB after 03:52:15Z |
| VmRSS during a peak step | (the same) | 876,124 kB to 03:52:13Z; 910,852 kB at 04:01:53Z |

So the cap and trim do give the memory back. The hold that lasted hours is gone: the resident set falls to about 180 MB
when the step ends. But the step itself still climbs to 0.9 to 1.1 GB:

- 03:43:01Z to 03:52:15Z: the step that carried lane-571's red attempt to its fix-up's dispatch. VmRSS was 874 to 876 MB
  from 03:51:51Z, and 179,904 kB at 03:52:15Z.
- 04:01:42Z to 04:02:01Z: the step that wrote r611's `owed` rows and the batch's re-run `run` and `fixup` rows (04:01:51Z,
  04:01:54Z). VmRSS went from 288,352 kB to 910,852 kB and back to 183,888 kB.

Smaller rises came with the run-list moves (04:00:40Z to 04:01:24Z, 331 to 356 MB). memguard reads the resident set when
it looks, so a look during such a step still finds the runner at 0.9 to 1.1 GB.

## Where it sat (`/proc/1093757/smaps`, 03:51:50Z, inside the first peak step)

| map | size kB | resident kB |
| --- | ---: | ---: |
| `[heap]` (main arena) | 520,664 | 416,788 |
| anonymous, 65,536 | 65,536 | 63,804 |
| anonymous, 131,072 | 131,072 | 120,688 |
| anonymous, 131,072 | 131,072 | 131,072 |
| anonymous, 65,536 | 65,536 | 65,536 |
| anonymous, 65,536 | 65,536 | 65,536 |

The process had 4 threads. The non-main maps sit on 64 MB boundaries: glibc's per-thread arena heaps, 446,636 kB of them.
With the cap at 2 they can belong to one non-main arena, which grows heap after heap. This window cannot tell how many
arenas they are: `malloc_info` cannot be read from outside the process, and ptrace is refused here.

Against T730's 57,840 kB, the main arena's `[heap]` now holds 416,788 kB. The cap moved the step's allocations into the
main arena rather than shrinking them.

## Reproduce

- `docs/records/measurements/2026-12-17/477-t730-runner-memory/rss-sample.sh <seconds> >> rss.log` (`rss.log` here).
  The first run was meant to cover 900 s but ended at 03:58:11Z, when its backgrounded shell was reaped. Two foreground
  runs of 160 s followed, from 03:58:50Z to 04:04:30Z.
- `smaps-start.txt`: `/proc/<pid>/status` and the `smaps` maps over 1,000 kB resident, read at 03:51:50Z.
- The window's events: `jq -c 'select(.utc>"2026-12-18T03:40")' /diagram/.git/l7r-lane/lane.jsonl`.

## What follows

T732 stays: it ended a hold that lasted hours, and between steps the runner is now at the check tier's 184 MB. The peak
inside a step is the open part. It is filed as 489 T29: count what that step allocates and bring it under 400 MB. 477
T734's typed rows is its likely fix.
