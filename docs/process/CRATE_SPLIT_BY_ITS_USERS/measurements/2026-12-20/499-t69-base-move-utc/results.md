# 499 T50's base-move figures, re-run with the build times read as UTC (499 T69, 2026-12-20)

The question (`specs/499-lane-builder-followups-7/tasks.md`, T69): 499 T58 (`../499-t58-manifest-rebuilds/results.md`) found that
T50's `builds.py` read the Phase lines' UTC times (`...Z`) as naive local times. This container runs on `TZ=America/New_York`, so
every build's start came out 18,000 s late. `heads.py` therefore took each tree's HEAD five hours after its build. T50's
classes by base move, its base-move prices (1,573 s and 6,661 s, 499 T56's lever) and its 9,239 s edit/base split
(`../499-t50-gate-build-seconds/results.md`) were wrong. What are they with the times read right?

**Answer:** the base moved under far more builds than T50 counted. Of T50's 208 builds, 113 found over a quarter of the binary to
rebuild for a base move (T50: 69). Their base-move price is **11,625 s** a day (T50: 6,661 s). The modeled cost splits into
7,688 s of edits and **2,879 s** of base move (T50: 7,666 s and 1,573 s). Only 49 builds ran on an unchanged base (T50: 107).

## Method

- **The scripts** are T50's, copied here, with four changes:
  - Each time parse reads UTC: `builds.py`'s and `conc.py`'s `ts()`, the samples in `classes.py` and `asks.log` in `served.py`.
  - The paths point at this task's scratch (`/tmp/499-t69-logs/`, `/tmp/499-t69-work/`) and at this tree.
  - `rows.py` writes `rows.tsv`, which T50 built with no saved script.
  - `price.py` prints the tables below.

  They run in T50's order: `builds.py`, `heads.py`, `moved.py`, `classes.py`, `edits.py`, `model.py`, `conc.py`, `served.py`,
  `rows.py`, `price.py`. Each output is the same-named `.out` file, `price.txt` for `price.py`.
- **The logs** were copied at 2026-12-21T02:45Z: every `.git/l7r-events/*.jsonl`, the sampler's `samples/mem-samples.jsonl` and
  the tool store's `asks.log`. The task commits `edits.py` reads are `git log develop staging --since=2026-12-17`. T50's own
  `commits.txt` was not kept.
- **T50's population.** T50 read 208 builds, the last starting at 22:56:28.710Z (its `rows.tsv`). Copied later, the logs hold
  218 builds that started on 2026-12-20 UTC. `price.py` gives both. The comparison with T50 is on the 208.
- **The reflogs** are the trees still standing.
  - b4 was made again at 2026-12-21T02:33:23Z, so its reflog holds none of the day. Of its 21 builds in the 208, the 17 not failed have no
    base. T50 had none for its builds before 22:39Z.
  - b9 is gone, as it was for T50.

## The 208 builds, by base move (`price.txt`)

| class | builds | cargo s | median | p25 | p75 | slot wait s | expected at -j 4 | of it, the edit | median cargo / expected |
|---|---|---|---|---|---|---|---|---|---|
| base unchanged since the tree's last green build | 49 | 4,638 | 52 | 23 | 84 | 10,089 | 1,543 | 1,538 | 1.71 |
| base moved, under 25% of the binary | 10 | 871 | 89 | 33 | 128 | 266 | 350 | 327 | 2.44 |
| base moved, 25-75% | 12 | 3,309 | 289 | 204 | 316 | 1,397 | 577 | 451 | 5.19 |
| base moved, over 75% | 101 | 27,902 | 244 | 150 | 365 | 7,451 | 6,165 | 3,736 | 3.97 |
| the last build was another tree's (served) | 5 | 1,212 | 264 | 143 | 278 | 416 | 270 | 66 | 4.38 |
| base unknown | 21 | 4,350 | 73 | 44 | 228 | 972 | 1,027 | 1,027 | 3.45 |
| failed | 10 | 1,926 | 209 | 77 | 243 | 157 | 636 | 544 | 3.28 |
| **all** | **208** | **44,208** | | | | | **10,567** | **7,688** | |

- **Builds that found the base unchanged** ran at a median 52 s. T50 had 124 s, with 58 base-moved builds counted in that class.
- **Classes moved** (the bottom of `price.txt`):
  - 62 of T50's 107 "base unchanged" builds had a moved base: 48 over 75%, 5 at 25-75% and 9 under 25%. 5 more are now unknown
    (b4).
  - 9 of T50's "over 75%" builds found the base unchanged.
  - The served, failed and unknown classes are T50's own builds.

## The figures T50 priced, again

| figure | T50 | re-run, the 208 | re-run, the day's 218 |
|---|---|---|---|
| builds over a quarter of the binary moved | 69 | 113 (53 in `builder-done`) | 121 |
| their cargo seconds | 16,752 | 31,211 | 32,353 |
| priced at the base move's share past the edit (499 T56's lever) | 6,661 s | **11,625 s** (194 min) | 12,366 s |
| modeled at -j 4, base and edit | 9,239 s | 10,567 s | 11,036 s |
| of it, the edit alone | 7,666 s | 7,688 s | 7,960 s |
| of it, the base move | 1,573 s | **2,879 s** | 3,076 s |
| builds alone, median cargo / expected | 1.14 | 1.02 | 1.02 |
| crowding priced: cargo past the alone ratio times expected (499 T57's lever) | 33,675 s | **33,453 s** | 34,300 s |

- **The base-move price** is T50's: each over-a-quarter build's cargo seconds times `(all - edit) / all` of its rebuilt lines.
  This reproduces T50's 6,661 s from its own `rows.tsv`.
- **The crowding price** is T50's: total cargo minus the alone builds' median ratio times the total expected. It reproduces 33,678 s
  from T50's rows; T50 gave 33,675.
  - It moves because each build's expected seconds now carry its base move.
  - The crowding bins' counts are T50's. The alone ratio falls from 1.14 to 1.02, and each crowded bin's ratio falls by up to 0.6.
- **The served figures are T50's** (`served.out`): 5 builds, 1,212 s, the same trees and times. Their parse and the build times'
  were both naive in T50 and are both UTC here, so they agree. This is the control.

## What it changes

1. **499 T56's lever** (the pre-warm builds the tool profile's `l7r-gate`) is priced at 11,625 s a day (194 min) on T50's
   population, not 6,661 s (111 min). It is still a ceiling.
2. **499 T65's before** is 113 of 208 builds and 11,625 s. T65's after must be read by these scripts, not T50's, and its line
   now says so.
3. **499 T57's lever** moves little: 33,453 s against 33,675 s.
4. **T50's "What it shows" 1** stands in kind: most of the gap is still past what the crates rebuilt explain at T32's rate, since
   33,641 s of 44,208 s lie outside the 10,567 s modeled.

## Limits

- **b4's 17 builds have no base** (its other 4 failed). Its reflog was lost when the tree was made again after T50 read it. T50 placed 6 of them, so
  the 208's figures above lack those 6 (5 placed "base unchanged" by T50's late times, 1 "over 75%").
- **The task commits are develop's and staging's** as they stand. A hand-in laid on a staging tip later reset would be missed;
  199 of 218 builds found their task's commit.
- **T50's other limits stand**: content-estimated crates, T32's one-line rate, today's crate graph for the whole day.
