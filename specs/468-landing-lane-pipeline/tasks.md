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
- [ ] T271 the tier review of batch lane-226: finding f295 (edge, on cceae2bd0b, 468 T267; carried, not fixed in place, 468 T165) - `land::lay`'s `fresh` takes lines back from an already-laid box and can drop a line that belongs to the box before it. The case is a session that committed the carry's second box first. The base is `T166, research, GM`, onto is `T166, research, T169, research, GM`, and the run is `T168, research, T169, research`. The lookback matches the run's `research` line against T166's `research` line in onto and drops it, so T168 is laid without its `research: rendering` line. I confirmed this by running a line-for-line Python port of `fresh`, which returned `['- [ ] T168 f293\n']`. Fix: extend backward only over blank lines (the plan stub's separators), never over a non-blank line. Add that case to `lines_the_other_text_already_inserted_at_the_place_are_not_inserted_twice`.
      research: rendering
- [ ] T272 the tier review of batch lane-226: finding f296 (edge, on 49b900cf53, 468 T270; carried, not fixed in place, 468 T165) - The task line asks to detect a byte-identical block (an item's whole body) anywhere in the file and leave it out. `whole` judges the whole hunk instead, and the decisions say a hunk inserting several items, of which staging holds only some, is carried whole. In that case the held item is laid a second time, which is the same E0428 the task exists to stop. The decision admits this known defect but it was neither fixed nor filed. Fix: split a pure-insertion hunk into its whole items and turn back each item staging holds and the base does not. Otherwise file it as an open task.
      research: rendering
- [ ] T273 the tier review of batch lane-226: finding f297 (edge, on e277152f57, 468 T264; carried, not fixed in place, 468 T165) - The `window:` line of `measure fixup-builders` adds up minutes and run counts by target over every builder in the window, unfinished ones included (r274). Its "dispatch to fixed" total (142.5) and the model's rest cover finished builders only. So a share read off that one line is wrong, and T264's results.md had to take r274 out by hand (lint-fix 58.2 (13) down to 52.2 (9)). T266's added `window lint --fix by crate` line (481c33a335) mixes the two groups the same way. Fix: add up the by-target and lint-mark totals over finished builders only, or say on the line which builders each figure covers.
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
