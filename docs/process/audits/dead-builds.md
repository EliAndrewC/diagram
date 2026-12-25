---
kind: adopted
title: the build cache drops what its tree's code can no longer use
for: in every build cache, a unit whose package, or a workspace crate it was built on, is no longer in its own tree's Cargo.lock, or which was built without a crate its Cargo.toml now asks for (501 T89), and the incremental directory tied to it, taken in the background after a Cargo.lock or Cargo.toml change and at the disk floor
covers: 494 T97's exact rule for dead builds; the one-time removal of 2026-12-19
measured: 2026-12-19
measurement: 105.8 GB of the cache dead at 16:13Z (27.8 in deps/, 78.0 in incremental/), 2,845 of 10,800 units, none built since its tree's Cargo.lock last changed (docs/process/DISK_SWEPT_BY_AGE/measurements/2026-12-19/dead-builds/results.md)
command: make cache-clean DRY=1 (its lines "only the builds in it that its tree's Cargo.lock")
falsifier: a live unit rebuilt because the rule took it, or a dead one standing a day after its tree's Cargo.lock changed
threshold: one live unit taken, or 20 GB dead in all trees a day after a crate split
cost: one background scan a tree for each Cargo.lock or Cargo.toml change (every tree in 43 s at idle priority, 2026-12-20), and one rebuild of the crates where a split is undone
last-audited: 2026-12-19
cadence-days: 30
covers: RETRY
---

The GM's go-ahead: `specs/494-lane-builder-followups-5/request.md`, "the build cache drops what nothing can use any more". Declined:
wiping a tree's cache after a split (a full rebuild each); age alone (days late, and on a disk that records no reads it can take a
library still in use). The age rule (`cache-prune-stale.md`) takes old incremental directories it cannot tie to a unit; a settings
change's old units stay until their profile is evicted. Built in `rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/dead.rs`;
RETRY (10 min, GUESS) is how soon a prompt starts it again where a build held a profile.

2026-12-22 (501 T89): the threshold was met, 95.7 GB dead in all trees, because the rule asked only what had left a Cargo.lock. It now asks
each crate's Cargo.toml too. One real run freed 82.2 GB, and the build after a sweep compiled none of the units taken
(`docs/process/DISK_SWEPT_BY_AGE/measurements/2026-12-22/501-t89-dead-units/results.md`).
