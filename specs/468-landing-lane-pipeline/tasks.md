# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T205 Measure 468 T203's partial re-run on the first fix-up batches at land-tier-checks fixup-partial (after make tiers SET=land-tier-checks=fixup-partial): for each, the attempt after the fix-up's wall minutes, its 'kept across fix-up' lines (rust-checks and hooks-test) and guard suites run, against the fix-up attempts before it (lane-196-1: 7.9 min, 0 kept, 36 suites run, cover over 5 crates for a one-file fix of rust/gate/crates/measure); and whether the next landing's gate went red in a kept crate or suite (dev/audits/land-tier-checks.md)
      research: rendering
- [ ] T223 Measure 468 T203's partial re-run again once 6 or more fix-up batches have run at land-tier-checks fixup-partial with T222 fixed: T205 (dev/measurements/2026-12-05/468-t205-partial-rerun/results.md) found none yet that exercised the reach rule - lane-214's fix-up touched the Makefile and tests/hooks/hookrun.sh (reach everything, 0 kept, re-run 3.4 min), lane-215 and lane-216 kept by the class table's lint row through T222's first-red read (re-runs 4.5 and 2.1 min), against a median 3.7 min for the 15 lint fix-up re-runs at full that day (1.3 to 11.9); compare each re-run's minutes, kept lines and suites run, and whether the next gate went red in a kept crate or suite; the analysis becomes a measure subcommand (rust/gate/crates/measure/), the record's method its spec
      research: rendering
- [ ] T228 [benefit: ~11 min/day, from 468 T220 2026-12-05] a red appended to a running fix-up stops its builder and starts a fresh one in the tree (rust/gate/crates/lane/src/dispatch/builder.rs, AFTER THE START; owed lines 'that builder stopped and restarted'): on 2026-12-05 6 sessions were killed so (r236, r241, r255, r256 twice, r258), 10.5 builder minutes thrown away and each successor re-reading the brief; let the hand-in name the appended reds instead (rust/gate/crates/land/src/land/hand_in/fixup/later.rs already refuses a hand-in that leaves them) (dev/measurements/2026-12-05/468-t220-fixup-time/results.md)
      research: rendering
- [ ] T231 validation's wide lint (468 T225, rust/gate/crates/rustc/src/rustc/lint/wide.rs, L7R_LINT_WIDE default 3) showed no saving in one warm run a side: lint span 76.8 s in the lane (load 21) against 70.2 s (load 26) and 94.1 s (load 38) wide on a 7-crate own lint, each place re-checking a changed dependency (rust/gate 56 compiled against 28) - measure it against the lane under matched load at a lane landing (several runs, the static group's wall), and keep the width or set it 0
      research: rendering
- [ ] T234 the tier review of batch lane-219: finding f276 (edge, on 60dd48165c, 468 T217; carried, not fixed in place, 468 T165) - The task line says to decide red "as `review::reply_units` does". The runner's version (`snapshot/review.rs` `unejected`) answers a finding by an ejection anywhere in the lane log (`lane_log::ejected` over the whole log). `reply_red` reads only the batch's own lines (`tier_review::ejected_from(own, id)`), and the new test pins the difference (`red(&[eject("lane-8")], &on_c1)` is true). Example: a change ejected in one batch, then mooted and carried again under the same hash. The segment reads `fix-up` while the runner pushes. Fix: read ejection over the lane log as the runner does (the segment can parse just the eject and landed lines), or record the difference as a deliberate exception against the task line.
      research: rendering
- [ ] T235 measure 468 T229's fix-up coverage pre-warm on the next fix-ups: each fix-up's first make crate-checks cover-build Phase line (crates compiled, seconds) against the 11 cold ones of 2026-12-05 (20-38 crates, 218-432 s), and the prewarm.log's 'its coverage build is warm' lines (rust/gate/crates/rustc/src/rustc/prewarm.rs, builder_tree.rs)
      research: rendering
- [ ] T237 [benefit: 30 min/day, GUESS from 468 T236's record 2026-12-05: 12 of 27 fix-ups compiled while their pre-warm still ran, 6.4 against 3.9 compile min] a pool tree's pre-warm base never advances once a builder's run cuts it short, so every later pre-warm is cut short too: warm_at (rust/gate/crates/rustc/src/rustc/prewarm.rs) writes prewarm-built only when every build it was asked ended green, and in b3, b4, b5 and b6 each pre-warm since 2026-12-02 counted 35 crate(s) and 76 lint passes moved since 454d97c622 and stopped at 'a run of the checks started' (prewarm.log; 38, 20, 9 and 2 pool-log prewarm lines on 2026-12-05 all 'since 454d97c622', while b1 and b2 advanced through 6 and 4 bases) - advance the base by what was built (per crate at head, or to head once the builder's own checks run ends green on it) and start the pre-warm early enough to end before the builder's first compile (dev/measurements/2026-12-05/468-t220-fixup-time/results.md of fix-up 4fcbeaf152, review f277; its coverage-build lever is 468 T229, measured by T235)
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
