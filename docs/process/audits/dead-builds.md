---
kind: adopted
title: the build cache drops what its tree's code can no longer use
for: in every build cache, a unit whose package, or a workspace crate it was built on, is no longer in its own tree's Cargo.lock, and the incremental directory tied to it, taken in the background after a Cargo.lock change and at the disk floor
covers: 494 T97's exact rule for dead builds; the one-time removal of 2026-12-19
measured: 2026-12-19
measurement: 105.8 GB of the cache dead at 16:13Z (27.8 in deps/, 78.0 in incremental/), 2,845 of 10,800 units, none built since its tree's Cargo.lock last changed (docs/records/measurements/2026-12-19/dead-builds/results.md)
command: python3 -I docs/records/measurements/2026-12-19/dead-builds/map.py b1
falsifier: a live unit rebuilt because the rule took it, or a dead one standing a day after its tree's Cargo.lock changed
threshold: one live unit taken, or 20 GB dead in all trees a day after a crate split
cost: one background scan a tree for each Cargo.lock change (40 s for b1's largest profile by the script), and one rebuild of the crates where a split is undone
last-audited: 2026-12-19
cadence-days: 30
---

The GM's go-ahead: `specs/494-lane-builder-followups-5/request.md`, "the build cache drops what nothing can use any more". Declined:
wiping a tree's cache after a split (a full rebuild each); age alone (days late, and on a disk that records no reads it can take a
library still in use). The age rule (`cache-prune-stale.md`) keeps what cannot be proven dead, a settings change's old copies among it.
