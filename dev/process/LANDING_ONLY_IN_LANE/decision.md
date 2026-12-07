# LANDING_ONLY_IN_LANE: a landing runs only in the landing lane's tree

## The decision

`make land` runs only in the tree the builder pool holds for the landing lane, so no gate runs in the coordinator's clone and every landing is the lane's; the escape, for the lane's own failure, states its reason and is recorded. Feature 461 T29 (FR-001, FR-003). Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| THE ONE ROUTE TO LAND (feature 461 T29, plan D11 phase 4; FR-001, FR-003): `make land` (and `make land-batch`) is refused before anything runs anywhere but the landing lane's tree - the tree the pool's registry holds under the reserved holder `lane`, matched by canonical path, never by `L7R_LANE_BATCH` or `L7R_LAND_ALONE`, which anyone can export - naming `make builder-done` and `make lane-start`, or `make builder-tree-adopt` where no lane is adopted. The lane's runner runs in that tree and passes; a landing let through elsewhere lands a clean tree, a dirty one refused by the first pass naming each change (461 T30 retired `scripts/land-alone.sh`, which took it alone). Escape `LAND_HERE_OK="<reason>"`, for the lane's own failure (2026-11-28: the coordinator landed by hand while the lane learned to handle failures), held to the reason floor and recorded either way (`make guard-log GUARD=land-here`) | `rust/gate/crates/land/src/land/route.rs` (its tests) |
