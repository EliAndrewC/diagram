# 470 T51: the workspace coverage build's wall time at 470 T48's -j 10 (measured 2026-12-02)

The question (470 T51): T48 runs the workspace coverage build (`cover.rs` `build()`, 10 or more crates) at `-j 10` holding both
wide slots, a GUESS whose wall-time cost was unmeasured. Read the lane gate's `cover-build` lines after T48 lands against the
-j 22 baseline, beside a rerun of T45's `holders.py`, and retune `L7R_COVER_JOBS`.

**The answer.** -j 10 costs no wall time that the logs can see, and the build's memory is back under a wide slot's 2.0 GiB.
`L7R_COVER_JOBS` stays at 10.

| | builds | median | range |
|---|---|---|---|
| -j 22, every tree, to 2026-12-02T10:19Z (T51's baseline) | 89 | 78.2 s | 9.3-515.1 s |
| -j 22, the lane gate alone, same window | 62 | 92.2 s | 26.2-515.1 s |
| -j 10, the lane gate, 2026-12-02T11:00:52Z to 19:25Z | 9 | 80.3 s | 46.2-542.0 s |

The after builds are all the lane gate's (`diagram-backlog-land`). That tree first held T48's commit (fcd20f60b9) at
11:00:52Z by its reflog, so every build in the window ran at -j 10. One build of 2026-12-02T10:19:29Z (133.7 s) falls between
the baseline's end and that point, and is in neither row.

Memory (`holders.py` rerun, 2026-12-02T11:00 to 20:00, 2,859 samples; `holders-out.txt`). Of the workspace coverage build's 11
spans, 5 had no other wide-classed holder beside it (the NO-WIDE table): in those it added 1.83 GiB at the median and 1.95 at its
maximum (T45 measured 4.85-5.23 at -j 22). The other 6 overlapped a span `holders.py` classes as wide. Over all 11, whatever was
live beside it (the ANY table), it added 1.91 at the median, 3.08 at p90 and 4.09 at its maximum; the output does not say which
holders the excess over the 5 came from. No sample reached 8.0 GiB, and the highest was 7.41 GiB, a small-lane lint with no
coverage build live. No memguard kill fell in the window. The OLS term for a live workspace build is 1.06 GiB.

## Method

```
cd <tree> && python3 -I dev/measurements/2026-12-02/470-t51-cover-jobs/cover_builds.py \
  /diagram/.clones/diagram-backlog/.git/l7r-events 2026-12-02T11:00:52 > out.txt
python3 -I dev/measurements/2026-12-02/470-t45-holder-peaks/holders.py /diagram/.clones/diagram-backlog/.git/l7r-events \
  <samples>/mem-samples.1.jsonl <samples>/mem-samples.jsonl 2026-12-02T11:00 2026-12-02T20 > holders-out.txt
```

A workspace build is a `Phase` line with step `cover-build`, 10 or more crates and 20 or more compiled. Its wall time is t1 - t0.
The slot is taken before t0, so a slot wait is not counted. The script reproduces the task line's baseline exactly (89 lines,
median 78.2 s).

## Retuning

- **Raise -j: declined.** -j 10 shows no wall-time loss to win back, since the lane median is 80.3 s against 92.2 s at -j 22.
  At the measured 0.29 GiB a rustc, T48's priced sum (4.5 base + 0.29 j + the small lane's 1.42) passes memguard's 9.3 GiB
  past j = 11.
- **Lower -j: declined.** Memory is already under the wide slot's 2.0 GiB alone, with no sample at 8 GiB. A lower -j has no
  measurement of its wall time.
- **Kept at 10.** The knob's doc in `cover.rs` now records the measurement and no longer calls the cost unmeasured.

The sample is small: 9 builds, against the baseline's 89, and two of them (281 s, 542 s) ran under load. The spread overlaps
the baseline's (9.3-515 s). Wall time under load is dominated by what else runs, not by -j. **Reopens** if 20 or more -j 10
lane builds give a median past 1.25 times the lane's -j 22 median (115 s), or a memguard kill falls with a workspace build live.
