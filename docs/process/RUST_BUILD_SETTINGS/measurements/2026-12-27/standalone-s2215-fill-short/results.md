# Why did promotion's fill of the compiler cache come short, and are staging's libraries served? (S2215)

2026-12-27. **Answer**: the cache was not short; the fill's book was, in three ways, all in `fill.rs`. Libraries that `staging` had and `develop` not yet
cost by the trees that start at `staging`: 54 minutes from S2048's landing to the day's end. Why they started there was kept for 24 of 61; now it is kept (S2226).

## The share served

| | S1811's day, to 17:43:05Z | 17:43:05Z to 02:00Z, a quiet time |
|---|---|---|
| unchanged libraries served, by unit (`split.py`) | not split so | 542 of 576, 94% |
| all the cache was asked for (`served.py`; to 03:00Z) | 5,407 of 6,928, 78% | 611 of 720, 85% |
| minutes compiling a library `staging` had and `develop` not yet | 117 | 0 (5 libraries) |
| minutes compiling a library `develop` had | 73 | 1 (29 libraries) |
| compile minutes a task, all causes | 6.7 (247 tasks) | 1.6 (31 tasks) |

## Where the trees stood that compiled `staging`'s libraries

| | S1811's day | after |
|---|---|---|
| tasks' trees started at `staging`, and at `develop` | 141, 241 | 6, 45 |
| started at `staging` by `WORK_COMPARED_WITH_DEVELOP.staging_start` | 842 crates, 105 min | 0 |
| moved onto `staging` in the task (a conflict, a refused hand-in) | 193, 22 min | 5, 0.2 min |
| started at `develop`, or not known | 40, 3 min | 1, 0.1 min |

So S1774, which took out a setting that already stood at `develop`, did not bring the minutes down: few trees started at `staging` in those hours.

S2048 narrowed the rule at 2026-12-26T23:01:39Z. From then to 17:43:05Z: 66 of 183 starts at `staging`, 438 crates, 54 minutes; moved onto it 3.6 minutes.

## Which case started them (`why_staging.py`, 2026-12-26T23:01:39Z to 2026-12-28T02:00Z, 61 starts)

| case | starts |
|---|---|
| names a task `staging` alone held, and changed a file of that hand-in | 7 |
| names one, and changed none of its files, handed in no code, or the hand-in named held none | 10 |
| `[blocking]`, names a commit, its own earlier hand-in | 7 |
| none the record shows | 37 |

The 37 cannot be counted: the brief a runner sends leaves out the line that says why, and nothing else kept it. A branch left where a named task had begun
explains none of them. So the pool's log now keeps the reason (`staging-start`, `why`), and S2226 narrows the rule by a day of it.

## The fill

| what | seen |
|---|---|
| what a red run, or one with no fill, compiled went into the cache and not into the book | the shortfall follows it: 54 short with 41 such libraries at 01:00Z, 42 with 32 at 07:55Z, 73 with 59 at 17:03Z; 0 short with 0 at 18:07Z |
| 93 of the book's 106 libraries were named by cargo's link, `debug/lib<name>.rlib`, which has no hash | notes stood of 13 libraries out of 108; 505 of the 555 own copies in builders' trees were of a library never noted, so never given up |
| the same link was what "asked again" took away | cargo made the link again and asked nothing: `asked` 2 in every run since 01:11Z, `l7r_embed`'s file still of 2026-12-26T22:13Z |

## How it was got

`python3 ../standalone-s1811-share-served/served.py /diagram/.git/l7r-events 2026-12-27T17:43:05Z 2026-12-28T03:00:00Z`; `python3
../standalone-s1811-share-served/split.py /diagram/.git 2026-12-27T17:43:05Z 2026-12-28T02:00:00Z <out.json>`; `python3 copies.py`;
`python3 by_start.py /diagram/.git <since> <until> <out.json>` for each window; `python3 why_staging.py /diagram/.git <since>
<until>`. The shortfall: the
`check` tree's `build` lines, the libraries last compiled in runs with no `shared-fill` line, against the next line's `standing`.

**Not sure**: the second window is 8 hours of 31 tasks, few of them large, so neither its share nor its minutes a task show a mend. The fix's own effect
is not in these figures: they are all from before it landed.
