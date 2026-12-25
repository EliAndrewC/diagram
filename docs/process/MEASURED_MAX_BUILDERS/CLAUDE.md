The number of builders at once is a recorded setting, moved on what the machine is measured to carry and what lands

- `count_recorded`: the builder count is the setting `builders`, 4 where none is recorded (a GUESS). Every reader takes it from the
  record; no environment variable stands over it. To change it: `make builders-set N=<count> REASON="<why>"`.
  A count the measurements support is set without asking the GM. A new count is judged on the tasks landed an hour alone. Every other
  reading is reported and sends no count back, a kill by the memory guard too: what grew is found and mended with the count kept up.
- `raised_quickly`: a count the machine has carried before is gone back to in one change, not a builder at a time, and then watched.
  A count never reached while tasks wait is a fault, as one that holds work up is.
- `filled_to_count`: free builder trees are filled up to the count and none past it. The count kept filled is the recorded one,
  lowered while the sampler steps it down, never raised past it.
- `stepped_by_sampler`: the sampler steps the count kept filled down by one while another container is busy, while the host's io,
  the build-slot waits or the process slots are past their lines, or while the memory limit is lowered; and back up, as far as no
  step is still owed, once what lowered it has cleared. Never under 2 (a GUESS) nor past the recorded count. The lines, each a
  GUESS: `docs/process/audits/builder-count-auto.md`. A reading measured to tell nothing of how fast the builders work is only
  reported, and the steps it is owed are given back: the knobs `host-io-report-only` and `slot-wait-report-only` do this for theirs.
- `refused_at_count`: `make builder-tree` refuses a new tree, a free warm one too, while the builders' trees held are at or past the
  count kept filled. A tree the tasks already hold is handed back, so a step down stops no builder. An owed lane repair, a task that
  builds its feature's open tooling fix, a close-out's fix round and the lane's runner's own brief pass it.
- `idle_hold_uncounted`: a held tree whose builder has ended counts toward neither count until its task is briefed again. One whose
  restart is under review keeps its place unless the verdict is STOP or SPLIT.
- `repair_tree_uncounted`: a tree held for a lane repair or fix-up is outside the builder count, whoever started its builder.
- `cap_follows_count`: the pool's cap is built on the recorded count, never the stepped one, and on 4 (a GUESS) where none is recorded.
- `light_counted_apart`: the light builders, who compile nothing, have a count of their own, the setting `builders-light`, 2 where
  none is recorded (a GUESS); neither count takes from the other. A light task is one of kind `docs`, a process-decision conversion by
  its `[procedure]` tag, or a measurement; every other is a Rust builder's, and a bundle is light only where each of its tasks is. At
  it, `make builder-tree` refuses a light tree, but for an owed lane repair, a task that builds its feature's open tooling fix and a
  close-out's fix round. To change it: `make tiers SET=builders-light=<n> REASON="<why>"`; 0 gives no task a light tree.

**Escape**: none for any rule. Instead: wait for a hand-in, which frees a tree, or change the setting.

Owners: what fills a free tree and what passes a count `POOL_TREES_KEPT_BUSY`; the spare trees and the shedding past the cap
`BUILDER_TREES_FROM_POOL`; the ranking `BUILDER_SCHEDULING_POLICY`; the lane hold `LANE_HOLD_RELEASED`.
