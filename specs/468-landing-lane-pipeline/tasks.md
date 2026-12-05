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
- [ ] T210 [bugfix] 468 T208's hook paths leave out the gate: 135 of the 146 tests/hooks/*.sh suites run l7r-gate or make targets (grep, 2026-12-05), so a change under rust/gate/** or scripts/gates/** can break a hook suite, yet T208 (98a16cd01c) skips hooks-test for it; add rust/gate/** and scripts/** (the tools the suites call) to the hook paths, keeping the skip for batches that touch only the engine and its records (l7r/, pool/, research/, specs/, docs/) - the GM's line 'I am not concerned about map generation code breaking our hook tests'; red-first on a batch touching only rust/gate: hooks-test runs
      research: rendering
- [ ] T213 measure one compile for lint and coverage (the GM, 2026-12-05): whether RUSTC_WORKSPACE_WRAPPER=clippy-driver on rust cover's instrumented test build reports the same clippy findings as rust lint's passes (a seeded lint red in one crate, and a clean tree), and its cost against cover-build plus rust lint apart - wall time, CPU, peak memory, 3 runs each, warm and cold; what the every-features and self-dev-dependency passes still need alone; a verdict with figures in dev/measurements/
      research: rendering
- [ ] T217 the tier review of batch lane-216: finding f264 (edge, on 38e625311c, 468 T214; carried, not fixed in place, 468 T165) - `reply_red` (rust/gate/crates/lane/src/segment.rs) treats any `reviewed` verdict other than CLEAR, and any non-empty `findings` on a `fixed` line, as owing a fix-up. The runner reads red by `tier_review::state` (rust/gate/crates/reviews/src/reviews/tier_review.rs), where a carried `edge` finding is answered by its `deferred` line and draws no fix-up. So after an edge-only FINDINGS reply (47 in findings.jsonl, among them lane-213 on 2026-12-05) with an unread green beside, the segment reads `fix-up` while the runner takes that gate and pushes. Fix: decide red by `tier_review::state` (`State::Red` with its findings on unejected changes, as `review::reply_units` does), and add a replay case of an edge-only reply that reads `pushing`.
      research: rendering
- [ ] T218 the lane names an empty red unit and ejects a change when make land's own stamp re-check refuses after green gates: lane-216 run 1 (code 2, red []) logged 'red in  on 468 T210' and ejected 068f7e80e9 as r259, the red being hooks-test keeping 35 suites across fix-up 5871c8ef87 with no hooks stamp (mended by r259) - a stamp refusal after green gates should read as the lane's own red (rust/gate/crates/lane attribute, land/long_runs.rs 'still refuses'), not a bisect to a change
      research: rendering
- [ ] T219 the lane's fix-up and repair builders start outside the builder count (the GM, 2026-12-05): a runner-started fix-up or repair builder (lane-dispatch runner, dispatch/builder/tier.rs and the lane's fixup dispatch) no longer counts toward L7R_BUILDERS and is never refused for the count - it still passes the memory line like any brief and its compiles and tests still take the build slots (the wide slots, the small lane), so a busy machine holds it at its first compile, not at its start; the GM: the builder's start and non-compile work are light, its CPU and RAM go to compiles and tests that are already rationed; red-first on a full pool: a fix-up builder still starts
      research: rendering
- [ ] T220 measure where a validation fix-up builder's time goes (the GM, 2026-12-05: 27 fix-ups today, median 11.0 min start to hand-in, 346 min in all, against 1.7 min median to start): from the runner-started fix-up builders' own transcripts (l7r-lane/agents/*.log) and the Phase events of their trees, split each into the agent's startup and reading of the brief and findings, its thinking and edits, its compiles (warm or cold tree), its checks (make builder-checks and others), and its hand-in; per class of red (lint, coverage, review prose or edge, test); the 3 largest shares with figures, and the levers they point to, each filed
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
