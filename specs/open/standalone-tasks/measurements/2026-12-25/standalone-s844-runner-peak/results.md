# S844: the lane runner's VmHWM over a batch, a week after the first A/B

Measured 2026-12-25, 18:25:28Z to 18:50:48Z, on the live runner, pid 3898402 (`l7r-gate lane --work --tier check /diagram/.git`).
Read-only.

## The verdict

**Red, narrowly: VmHWM reached 415,192 kB (425 MB) in one of three address spaces, against the 400 MB bar (489 T730's GUESS).** The other
two peaked at 294,776 and 343,968 kB. The uncapped runner of 2026-12-17 reached 1,145,612 kB, and the capped one of 2026-12-18
1,091,468 kB, so the peak is now a little over a third of either.

## The runner sampled

489 T730 and 489 T19 sampled the lane tier's runner. That tier has had none since `make lane-stop` at 2026-12-22T19:24:16Z. The
check tier's runner now also starts and ends the run list's builders, so it is the one process left to measure. It is not the same work: it
runs correctness checks and promotions, not lane batches and their fix-ups, which is where 2026-12-18's peak was. A "batch" below is
one check (`check-<n>`).

The runner execs itself when its tool moves, on the same pid, and an exec starts VmHWM again. So each image is one address space.
All three hold 477 T732 (arenas capped), 477 T733 (the logs' tail) and the memory work of 2026-12-24 (`2f7e615620`, the kept logs'
rows each at its own size; `f0f87b4dad`, a ranking's texts not copied), by `git merge-base --is-ancestor`.

| image | its life | checks in it | VmHWM kB | highest VmRSS sampled kB |
| --- | --- | --- | ---: | ---: |
| `3841bb677f` | 18:01:26Z to 18:26:40Z | 4011 to 4016, the longest 8.6 min | **415,192** | 211,160 (its last minute alone sampled) |
| `b20040bfed` | 18:26:43Z to 18:28:46Z | 4017, 1.2 min | 294,776 | 293,640 |
| `9b9ebec8ad` | 18:28:47Z to 18:50:48Z, when sampling stopped | 4018 to 4022, the longest 6.5 min | 343,968 | 337,364 |

## Against the compilers

The bar's purpose is that memguard finds a compiler larger than the runner. In 640 samples with a rustc alive, the runner's resident set
was above the largest rustc's in 15, all in the third image, where the runner held 239,888 kB at the median and 294,576 kB at the
95th percentile. The largest rustc seen peaked at 754,072 kB. So the runner is usually the smaller of the two, but not always.

## Where the peak comes

In the third image VmHWM rose mostly between checks: at 18:30:08Z to 18:30:28Z and 18:37:42Z to 18:38:04Z, each time from one check's
end to the next one's snapshot. The first image's peak fell before sampling began, so what it was doing then is not known.

## What this does not show

- No red check, bisection or fix-up fell in the window: every check passed. 2026-12-18's peak came at a fix-up.
- The runs of 2026-12-17 and 2026-12-18 measured another tier's runner, so the fall is not shown to be the memory work's.
- What allocates the last of it: S847's question, still open.

## Reproduce

- `sample.sh 1500 > rss.log`: 489 T730's `rss-sample.sh`, matching either tier's runner, with its image and the largest rustc's VmRSS and
  VmHWM added in place of its children. Columns: UTC, pid, VmRSS, VmHWM, image, `rustc`, VmRSS, VmHWM (kB).
- The first image's VmHWM: `/proc/3898402/status` at 18:25:28Z, and the first 20 lines of `rss.log`.
- The checks and execs: `jq -c 'select(.tier=="check" and .utc>"2026-12-25T18:01")' /diagram/.git/l7r-lane/lane.jsonl`.
