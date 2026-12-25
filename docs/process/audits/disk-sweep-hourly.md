---
kind: adopted
title: the hourly disk sweep, which builds elsewhere do not hold up
for: the build output, /tmp and .git/l7r-tmp-kept kept from filling their disks on a day when a build always runs
measured: 2026-12-24
measurement: a dry run on the live folders, 2026-12-24 16:20Z, 104 s at idle priority beside running builds - incremental folders 31.31 GB, builders' tool/ state 5.94 GB, replaced artifacts 0.66 GB, gone trees 0 and moved scratch past its days 0, seven trees passed over for their own builds; 6.59 GB of /tmp to move
command: make disk-sweep; tail .git/l7r-lane/disk-sweep.jsonl
falsifier: a warm tree's build slowed because the sweep took what it used, or the disk short although the sweeps end on time
threshold: a builder's first build slowed by more than a minute by a sweep, twice in a month; or free space below FLOOR_GB (15 GB) once with the sweep running each hour
cost: the walk of every build directory each hour at idle priority, at most SECS, and one compile of each crate whose incremental directory or replaced unit was still wanted
last-audited: 2026-12-24
cadence-days: 14
covers: INCREMENTAL_HOURS
covers: OLD_HOURS
covers: SCRATCH_HOURS
covers: KEPT_DAYS
covers: SECS
covers: PAUSE_MS
covers: LOCK_SECS
covers: SLACK_SECS
covers: LOOSE
covers: EVERY_S
covers: LOW_GB
covers: STALE_S
covers: CHECK_S
covers: SWEEP_LITTLE_GB
covers: SIZING_SECS
covers: LISTED
covers: TMP_LOW_GB
covers: FALL_GB
covers: PASSES
---

Built in `rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly.rs` and `old.rs`, started by
`rust/gate/crates/lane_dispatch/src/dispatch/disk.rs`, its absence said by `rust/gate/crates/lane_watch/src/watchdog/disk.rs`. Every
number is a GUESS. Why each rule is as it is: `docs/process/DISK_SWEPT_BY_AGE/why.md`, from `swept_hourly` on. Each knob is an
environment variable named beside its constant; the runners' own (`L7R_SWEEP_EVERY_S`, 0 for no sweep, and `L7R_SWEEP_LOW_GB`) are read
from the environment the runner was started with.
