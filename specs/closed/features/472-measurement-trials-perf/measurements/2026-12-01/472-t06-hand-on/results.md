# 472 T06 - handing the prefilter's streamed bytes on to `Part::read`: not built

**The finding.** The task's premise does not hold. Under a plan hold, `checks::scan::holds` does read the whole file, but it keeps
none of it: each 64 KiB chunk is searched, checked for UTF-8 and dropped (`buf.drain`), and the key sits at byte ~2.0 M of 2.6 M.
So there are no bytes to hand on. To have them, the stream would have to keep every chunk on every call. It cannot know it is
under a hold until it reaches the key. Keeping the whole file costs 2.3 to 2.7 ms more than streaming on each call (below). That
cost falls on every Bash call outside a hold, which is nearly all of them. The hand-on would save at most route C's 0.45 to 0.83 ms
on a call under a hold (`docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-11-27/t508-prefilter-stream/results.md`, runs 3 and 4). So the change would cost more than it
saves, and it is not built.

## Method

- **The reads.** `472-t06-read.rs`, built `rustc -O`, reads one file in one of four ways, then counts its `"` bytes:
  - `none`: open only;
  - `stream`: 64 KiB reads into one reused buffer, as `scan` reads;
  - `keep`: `read_to_end` into one `Vec` sized from `metadata`, as a stream that kept its bytes would at best;
  - `map`: `mmap` of the file, read-only, `MAP_POPULATE`.
- **The file.** A copy of the clone's `checks-open.json`, 2,619,013 bytes, copied 2026-12-01 21:38. It has a non-empty
  `plan_holds`.
- **The timing.** `472-t06-time.py` runs each mode as its own process, interleaved, 400 rounds a run. It takes the CPU time from
  `RUSAGE_CHILDREN` and reports the median. Two runs at load 31 to 32 (`472-t06-runs.txt`).

## Results (CPU median ms a process)

| run | none | stream | keep | map |
|---|---|---|---|---|
| 1 | 1.53 | 2.65 | 5.34 | 2.14 |
| 2 | 1.17 | 2.02 | 4.34 | 1.53 |

- **Keep over stream:** +2.69 and +2.32 ms. A first, shorter run (300 rounds, not kept) gave +1.53.
- **The trade:** keeping the bytes costs 1.5 to 2.7 ms on every call outside a hold. It saves 0.45 to 0.83 ms under a hold. It
  would pay only if more than about 65% to 85% of Bash calls ran under a hold.

## What is left: `mmap`

- **The idea.** A mapping of the file costs about what the stream costs (+0.4 to 0.6 ms over `none`, against the stream's +0.85 to
  1.1). One mapping could serve both the prefilter and `Part::read`, which would get back C's saving under a hold. A clean build of
  it would hand `Part::parse` the mapped text. `Part` would then need to borrow that text (today it owns a `String`), or pay the
  copy, which is the `keep` cost.
- **Why it is not built here.** It needs `unsafe` and the C `mmap`. It also needs a ruling on SIGBUS: a writer that truncates the
  file in place would kill the hook. Every writer known renames atomically (`checks::save`), but that is not proved for all of them.
  That is a new mechanism, not a fix. Its benefit is the task line's own 0.1 min/day GUESS at most, so it is not filed as a task.
