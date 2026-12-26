A change to the engine is proven on one map first, and is not done until its whole tier has run

- `one_map_first`: a change is tried on the one map that shows it before a sweep of any kind.
- `tier_before_done`: a rule tuned on one map is a guess until a cohort, a run of many seeds, has passed it.
- `baseline_first`: the same seeds are run on the unchanged engine first, and both counts go in the commit message or the
  feature's notes.
- `pool_before_kept`: a speed change that moves maps is kept only once the whole pool passes.
- `reference_then_pool`: a step of a feature that changes the generator is two tasks: working on the tier's reference map, then, checked
  apart, across the pool. `TIERS` in `rust/gate/crates/pool/src/maps.rs` names the reference; a tier that gains a generator gains a row there.
- `one_command_picks_scope`: one command draws maps and picks its own scope; no second one leaves the choice to memory.
- `batch_checked_once`: a batch of rules is verified once at its end, not once a rule.
- `rule_tried_on_every_map`: a new rule of placement is settled by one dry run that prints, for every map and each form of the rule, what it
  would drop and keep.

**Asked, not refused**, so there is no escape:

- `each_value_shown`: question 8 of `docs/process/map-work-checklist.md` asks, of a knob, that each of its values be shown to do
  the job.

Kept by hand, cited nowhere: `pool_before_kept`, by whoever makes the speed change; the four from `reference_then_pool` on, by whoever
plans the feature.
