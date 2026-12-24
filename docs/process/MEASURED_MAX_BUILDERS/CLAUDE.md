The number of builders at once is a recorded setting, moved on what the machine is measured to carry and what lands

- `count_recorded`: the builder count is the setting `builders`, 4 where none is recorded (a GUESS). Every reader takes it from the
  record; no environment variable stands over it. To change it: `make builders-set N=<count> REASON="<why>"`.
- `filled_to_count`: free builder trees are filled up to the count and none past it. The count kept filled is the recorded one,
  lowered while the sampler steps it down, never raised past it.
- `cap_follows_count`: the pool's cap is built on the recorded count, never the stepped one, and on 4 (a GUESS) where none is recorded.
- `light_counted_apart`: the light builders, who compile nothing, have a count of their own, the setting `builders-light`, 2 where
  none is recorded (a GUESS); neither count takes from the other. A light task is one of kind `docs`, a process-decision conversion by
  its `[procedure]` tag, or a measurement; every other is a Rust builder's, and a bundle is light only where each of its tasks is. At
  it, `make builder-tree` refuses a light tree, but for an owed lane repair, a task that builds its feature's open tooling fix and a
  close-out's fix round. To change it: `make tiers SET=builders-light=<n> REASON="<why>"`; 0 gives no task a light tree.

**Escape**: none for any rule. Instead: wait for a hand-in, which frees a tree, or change the setting.

Owners: what fills a free tree and what passes a count `POOL_TREES_KEPT_BUSY`; the spare trees and the shedding past the cap
`BUILDER_TREES_FROM_POOL`; the ranking `BUILDER_SCHEDULING_POLICY`; the lane hold `LANE_HOLD_RELEASED`. The sampler's steps
and the handout's refusal at the builder count: none yet.
