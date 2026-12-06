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
- [ ] T231 validation's wide lint (468 T225, rust/gate/crates/rustc/src/rustc/lint/wide.rs, L7R_LINT_WIDE default 3) showed no saving in one warm run a side: lint span 76.8 s in the lane (load 21) against 70.2 s (load 26) and 94.1 s (load 38) wide on a 7-crate own lint, each place re-checking a changed dependency (rust/gate 56 compiled against 28) - measure it against the lane under matched load at a lane landing (several runs, the static group's wall), and keep the width or set it 0
      research: rendering
- [ ] T235 measure 468 T229's fix-up coverage pre-warm on the next fix-ups: each fix-up's first make crate-checks cover-build Phase line (crates compiled, seconds) against the 11 cold ones of 2026-12-05 (20-38 crates, 218-432 s), and the prewarm.log's 'its coverage build is warm' lines (rust/gate/crates/rustc/src/rustc/prewarm.rs, builder_tree.rs)
      research: rendering
- [ ] T244 a fix-up hand-in's refusal for appended reds names a tier review finding by its unit alone (review f<n> <class>), not its text: since 468 T228 a builder at work learns of an appended finding only there, where T100's restart handed it the finding whole in its Mend list (rust/gate/crates/land/src/land/hand_in/fixup/later.rs held; rust/gate/crates/lane/src/dispatch/builder.rs mend_folding)
      research: rendering
- [ ] T248 the tier review of batch lane-221: the fix-up 0049df0507's own finding f285 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The new `fixup`-line rule in `runner_owned_in` (`rust/guard/shared/src/builder_queue/repairs.rs`) has no liveness check and no end other than a `linted` or `owed` line naming the repair. Case: a fix-up asked at the attempt's end (`fixup.rs` `owed` -> `ask` writes the `fixup` line naming the repair -> `head::start`, minutes of clippy -> `builder::owe`), where the runner dies or is stopped with `NOW=1` during the head start. Nothing ever gives that repair back. `unbriefed::brief` recovers early `fixup` lines only. The 45-minute `stuck::reowe` UNBUILT `owed` line carries no `repair` field. So the repair stays the runner's for as long as `lane-dispatch=runner`: pool-idle passes it over, and `make builder-brief` refuses it unless `REPAIR_HAND_OK` is given, even though the UNBUILT wake tells the session to brief it. Before this commit it was the session's. The T153 rule beside it (RUNNER_DUE) asks `lock_held(common, CHECK_LOCK)` for this reason. Fix: count a `fixup` line as the runner's only while the lane runner lives (`lane_wake::lock_held(common, RUNNER_LOCK)`, asked once), and not after an UNBUILT `owed` line of its batch. Add a test case for each.
      research: rendering
- [ ] T249 make builder-done's integrate-repair refusal reads a lane-made repair base as a hand commit: r266's tree stood on refs/l7r/base/main-r266 (a7998b022c, take main merged into develop 07e9224c93, not on staging ffafd3a4ea) and was refused 'a commit made by hand stands there'; its suggested reset --soft ffafd3a4ea alone would have left staging's 32 spec lines (dev/review-ledger.md, specs/470-builder-throughput/plan.md, tasks.md) as uncommitted deletions; answered by hand with a restore of those 3 files from staging (rust/gate/crates/task/src/builder_done)
      research: rendering
- [ ] T250 the early owed line still waits on the beside head start's lint proper (rust/gate/crates/lane/src/runner/run/fixup.rs early, fixup/head.rs beside; left by 468 T243, which kept land-head's build directory): lane-220's r264 linted 62 s after its tool came; saying the line first or threading the head start must keep a held whole head start from starting a builder and get the commit to a builder already briefed (the brief reads linted lines at brief time) - design before building
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
