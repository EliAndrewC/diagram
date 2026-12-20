# DISK_SWEPT_BY_AGE: the build cache and the scratch are swept by idle age and by free disk

## The decision

The build cache, the review snapshots and the sessions' scratch are taken by `make cache-clean` and the scratch sweep once idle past their ages, and a share of the disk free below a floor starts the cache's eviction at the next prompt, never a directory a live process or build holds (449 T103, FR-013; 451 T245, T246, T515). What a tree's Cargo.lock proves no code there can use goes at once, whatever its age, and a build unit never goes by age (494 T97). Past the cache's budget, or while the disk is short of `FREE_PCT`, where the dead builds and idle profiles do not free enough, a crate kind's units past its newest few go whole, oldest written first, until the shortfall is met (497 T29).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `IDLE_HOURS`, `L7R_CACHE_IDLE_HOURS` (guard `guards/scratch_sweep_hooks/disk.rs`) | 12 h | GUESS | the longest builder run (closing run 601 s, 451 T55) and the cache's growth |
| `STALE_HOURS`, `L7R_CACHE_STALE_HOURS` (same file) | 48 h | GUESS (451 T515) | what the prune takes by idle age (2026-11-27: 30 h 111.6 GB, 48 h 85.0 GB, 72 h 76.5 GB) |
| `RETRY` (`sweep/dead.rs` beside it) | 10 min | GUESS (494 T97) | trees left due because a build held a profile at every start |
| `FREE_PCT`, `L7R_DISK_FREE_PCT` (same file) | 20% free | GUESS (451 T245) | cold builds' sizes (14 GB a trial, 31 GB a full coverage build) against the 461 GB disk |
| `SNAPSHOT_DAYS`, `SCRATCH_SWEEP_SNAPSHOT_DAYS` (same file) | 7 days | GUESS (451 T246) | the oldest review snapshot read (10.6 h over 245 dispatches, 2026-11-25) |
