# 461 T198, T202: the first LIKE window after the switch, looked for (plan D12); and T202's r34 disagreement traced

Load this file when: you are rerunning 461 T31's after figures or T83's part 2 over a later window, or weighing D12's likeness bands.

Measured 2026-11-30 at about 10:25Z by the 461 T198/T202 builder in diagram-backlog-b2 (at develop 865c5301cb), from the clone's
sources under `/diagram/.clones/diagram-backlog/.git`. The reference is the night, 2026-11-27 04:30Z to 14:29Z
(`dev/measurements/2026-11-27/461-t01-night-tokens/ref-0430-1429.json`: 3.19 trees held, median load 14.1 on 22 cores).

## The verdict: NO 8 h window after the switch is LIKE the night, so neither rerun was run

Every 8 h window starting from the switch (2026-11-29T08:46Z) in 10-minute steps, to the last sample (2026-11-30T10:24:46Z), was
tested: 106 windows, starts 08:46Z to 02:16Z. None passes (observed 2026-11-30, method: `output-scan-from-0846.txt`).

- **Trees held now passes.** 42 windows, starting 2026-11-29T19:26Z to 2026-11-30T02:16Z, hold 2.69 to 3.25 trees, inside the
  band (3.19 +- 0.5). The night the brief named (from ~02:00Z) is among them: 02:06Z-10:06Z held 2.84 trees.
- **The load band now fails, everywhere.** The band is 10.6 to 17.6 (0.75x to 1.25x of 14.1). The lowest median load of the 42
  trees-like windows is 21.2 (20:06Z-04:06Z); 02:06Z-10:06Z read 25.9. The windows whose load is inside the band (08:46Z to about
  17:46Z starts) are the ones T31 already found below the trees band.
- **Why the load moved: the same trees now carry about twice the load.** Median load by trees held, the sampler's own rows
  (`make sampler-report`; `sampler-1926-1016.txt` here against T31's `sampler-night-0430-1429.txt`):

| trees held (all code briefs) | the night, 2026-11-27 04:30Z-14:29Z | 2026-11-29 19:26Z to 2026-11-30 10:16Z |
|---|---|---|
| 1 | 6.5 (0.83 h) | 21.0 (1.09 h) |
| 2 | 9.2 (0.42 h) | 21.3 (2.50 h) |
| 3 | 13.7 (2.67 h) | 26.6 (3.59 h) |
| 4 | 17.1 (3.71 h) | 30.6 (3.20 h) |
| all | 14.1 (9.89 h) | 25.0 (14.43 h) |

  The correctness tier and the lane's batch gates run beside the builders since the switch, and the sampler counts neither as a
  tree held (T31 read the same: 29.2 at three trees on 2026-11-29 afternoon). So at the night's trees the load band cannot be met
  under the three tiers: D12's test, as its knobs stand, passes no window after the switch, now or later, unless the builders run
  fewer trees than the trees band allows. The load band (0.75x-1.25x, a GUESS knob) is the one to restate; T198's line named only
  the trees band.

**T198 and T202 are therefore not completed.** Each line allows the rerun over the first LIKE window or, for T198, the GM
restating the band; the record now says which band: the LOAD band, filed as 461 T242. Neither rerun was run
over a NOT LIKE window: D12 asks for a like window, and the figures over one that is not would repeat T31's caveat.

## T202's second half: r34's one disagreement, traced

T83 part 2 found one brief of 59 where the replay and the live tool disagreed: 464's fix-up r34 at 2026-11-29T09:12:37Z (14 tasks:
`464 T05,T13,T21,T22,T19,T12,T11,T15,T29,T14,T27,T24,T28,T36`), which the replay ranks below the pick 461 T157 and the live brief
passed with no SCHED_OK.

**The cause: the reader changed between the brief and the replay, by 461 T114 (8d835d6dcc, committed 2026-11-29T15:41:32Z).**

- At 09:12:37Z, `policy::asked` read a bundle as ONE piece of work whose class was ANY member's (`perf: any(...)`,
  `bugfix: any(...)`; `git show 8d835d6dcc^:rust/guard/shared/src/builder_queue/policy.rs`, `pub fn asked`).
- At the world's commit 78e17bf54b, r34's T05 is tagged `[perf]` and T22, T27, T28, T36 `[bugfix]` (`r34-members-at-78e17bf54b.txt`).
  The bundle therefore read as class perf, the pick's class: no departure, so no SCHED_OK was asked.
- T114 made `departs_from` ask each member ALONE (its commit: "asked as one piece of work it took the class of any member, so a class
  task bundled beside one of no class hid the other's departure"). Today's binary, which the replay runs, finds T13 (no class) below
  the perf pick: a departure.

So the replay's reading is today's reader's, as T83's method says; the disagreement is the old reader's defect T114 fixed, not a
fault of the replay. It changes none of T83's counts: r34 stays "given to work ranked below a ready one, on none".

## What was run

From the tree's root, `R=dev/measurements/2026-11-29/461-t31-after`, `N=dev/measurements/2026-11-27/461-t01-night-tokens`,
`O=dev/measurements/2026-11-30/461-t198-like-scan`:

    python3 -I $R/after-figures.py scan $N/ref-0430-1429.json 2026-11-29T08:46:00Z > $O/output-scan-from-0846.txt   # exit 1: none passes
    make sampler-report SINCE=2026-11-29T19:26:00Z UNTIL=2026-11-30T10:16:00Z > $O/sampler-1926-1016.txt
    git show 78e17bf54b:specs/464-develop-to-main-tier/tasks.md | grep -E '^- \[ \] T(05|13|...) ' | cut -c1-24 > $O/r34-members-at-78e17bf54b.txt
    git show 8d835d6dcc -- rust/guard/shared/src/builder_queue/policy.rs     # the old and new departs/asked

### The script, extended (not copied)

`$R/after-figures.py` gained two things, both in place, the old subcommands unchanged:

- **`scan REF.json W0`**: `like` anchors the window's START at W0 and grows the end, so it cannot find a like window that starts
  later. `scan` slides a window of exactly LIKE_MIN_H hours from W0 in STEP_S (10-minute) steps, prints each start's trees and
  load, and the first LIKE window or that none passes.
- **A pool-log row with no `tree` is skipped.** From 2026-11-30T04:54:21Z the log holds `moot` rows (9 by 10:24Z, a repair made moot)
  naming no tree; the replay raised `KeyError: 'tree'` on them, so every run made since, whatever its window, failed (the replay reads the log from its first line). They hold no tree, so
  skipping them changes no earlier figure (T31's 08:46Z-16:46Z `like` line reproduces; observed 2026-11-30, method: `diff`
  against `$R/output-like.txt`).
