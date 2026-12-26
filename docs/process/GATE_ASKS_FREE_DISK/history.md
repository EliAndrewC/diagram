## 2026-11-22: a floor before the gate (451 T158)

- **Weighed**: the disk at 100%, every builder's coverage run failing on it, and what a gate writes: 4.56 GB for a warm landing gate,
  31 GB for a cold build of every crate's test, coverage and tool sets (both measured 2026-11-22, 451 T158's plan section).
- **Taken**: `asked_first` at 15 GB, with `refusal_says_what_to_clear` and `unread_disk_passes`; a cold build is left to what the listing frees.
- **Reopens**: a gate that passed the floor fails for want of space, or the `DISK_OK` escapes in the
  span of the last 500 landed tasks pass 2% of them (a GUESS; a bound from above, each escape taken as a task of its own).

## 2026-11-27: the floor waits for its guard (451 T286)

- **Weighed**: a new tree's first closing checks died twice at the floor, its guard's build past the hook's 45 s at load 56 (seen 2026-11-26),
  and took four calls to finish.
- **Taken**: `floor_waits_for_guard`, for the floor's own call alone.
- **Rejected**: the same wait for a hook's call (451 T286's plan section, its constraints): a hook killed by its own timeout records
  nothing, so it waits 45 s at most for a build it starts and not at all for one another call is making.
- **Reopens**: a gate dies at the floor with its guard still building after the 600 s.

## 2026-12-19: what is freed before a refusal (494 T61, 494 T97)

- **Weighed**: batch lane-604 stopped at 14.0 GB free, while three free builder trees held 55 GB of cache; and 105.8 GB of the cache was builds
  that no tree's code could use (494 T97's measurement of that day).
- **Taken**: `runner_frees_or_stops` (494 T61) and `dead_builds_first` (494 T97).
- **Reopens**: a runner stops at the floor while free trees past the cap, or dead builds, still stand.

## 2026-12-25: an ident of its own (S1060)

- **Weighed**: which decision owns the floor, which none did (494 T71 found it): a rule of `DISK_SWEPT_BY_AGE`, of
  `FOREIGN_RED_EJECTS_NOTHING` or of `BUILDER_TREES_FROM_POOL`, or an ident of its own.
- **Rejected**: `DISK_SWEPT_BY_AGE`: its rules remove and refuse nothing, and say so; the floor refuses and has an escape. 500 T60 left it out.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says how a refusal is read once it is given, whatever gave it.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says which trees go, and the floor is one of two moments it is asked.
- **Taken**: this ident, the floor as it stands; no figure and no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T19-13-27Z/` - of 5,947 gate logs kept since 2026-12-02, 9 refused at the floor, in three batches of 2026-12-17 and
    2026-12-19, none since; `DISK_OK` never taken in the guard log, which begins 2026-11-25; none of the 5,947 ran out of space; 85.9 GB free.
- **Reopens**: one of the three takes over the floor's figure, its refusal and its escape together.

## 2026-12-25: two targets ask, not three (503 T105)

- **Taken**: `asked_first` holds for `make done` and `make land`; `make closing-checks` is deleted, its script last run on 2026-11-30.
- **Rejected**: asking the floor of `make builder-checks` in its place: nobody has asked for it, and nothing was measured.
- **Reopens**: a new target that runs the whole gate.
