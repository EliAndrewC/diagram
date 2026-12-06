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
- [ ] T257 Measure 468 T254's coverage pre-warm once it is on main and 3 or more fix-ups have run after it: how many coverage builds each fix-up's pre-warm warmed (the pool log's prewarm lines, --cover named by 468 T255, and prewarm-<repair>.log), against 0 of 2 before (468 T235, dev/measurements/2026-12-06/468-t235-*), and the fix-up builder's coverage minutes against T220's figures
      research: rendering
- [ ] T262 lint --fix skips a crate whose strict lint already stands green on its kept key (rust/gate/crates/rustc/src/rustc/lint/fix.rs, the plain lint's told/kept key in lint.rs), and records the green it reaches, so make crate-checks' first step and a repeated make lint-fix stop re-linting unchanged crates: lane-224's fix-up r273 (2026-12-06, 81.6 min) spent 41.1 min in 5 make lint-fix runs and 20.7 min in crate-checks' lint step, of which 14.4 min re-linted crates unchanged since their last clean lint (land in runs 2, 3 and 5, measure in run 5 and the 2nd crate-checks), 6.9 min more in the repeated 3rd crate-checks (dev/measurements/2026-12-06/468-t252-partial-rerun/results.md)
      research: rendering
- [ ] T269 lint --fix writes each crate's verdict on a Phase line (clean, red, or kept by T262's skip), so measure fixup-builders reads a crate clean in a red lint-only run and sees T262's skips: today only the run's own ending or a 'lints clean' line the builder happened to show tells it (rust/gate/crates/rustc/src/rustc/lint/fix.rs; rust/gate/crates/measure/src/measure/fixup_builders/transcript.rs; 468 T266: r273's land at run 2, 1.7 min, read 'first' where 468 T252 read it clean from the log; dev/measurements/2026-12-06/468-t266-fixup-lint-unchanged/results.md); lands after T262
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
