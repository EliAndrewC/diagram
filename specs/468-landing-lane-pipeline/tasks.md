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
- [ ] T243 [bugfix] the lane's head start beside the review (rust/gate/crates/lane/src/runner/run/fixup/head.rs beside, 468 T207) builds l7r-gate from nothing in its side tree land-head before its lint fix, and the early owed line waits on it: lane-220's r264 filed 23:48:34Z, slot-wait for a wide slot 23:48:41-23:51:39 (178 s), tool-build 23:51:39-23:55:27 (227 s), the lint fix proper about 62 s, linted 23:56:30Z (476 s in all, 405 s getting the tool) - f262's 'builds warm' does not hold, as ~/.cache/l7r-cargo-target/land-head is gone (the scratch sweep, rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo.rs, removes a build directory named for no live tree, and land-head is removed after each head start; BUILT_INTO names only clone) - keep it (BUILT_INTO) or run the side tree on the lane tree's own build of the same sources, and say the owed line before the head start or start it in a thread
      research: rendering
- [ ] T244 a fix-up hand-in's refusal for appended reds names a tier review finding by its unit alone (review f<n> <class>), not its text: since 468 T228 a builder at work learns of an appended finding only there, where T100's restart handed it the finding whole in its Mend list (rust/gate/crates/land/src/land/hand_in/fixup/later.rs held; rust/gate/crates/lane/src/dispatch/builder.rs mend_folding)
      research: rendering
- [ ] T245 [bugfix] the clone-sync hook's automatic sync-in leaves the coordinator's tree mid-merge on a conflict: twice on 2026-12-05 (stamp.rs ~20:00Z, prewarm.rs ~01:25Z) its merge of main into /diagram/.worktrees/coordinator stopped on the same main-vs-develop conflict promotion's integrate repair was already resolving, and left MERGE_HEAD and conflicted files for the coordinator to abort by hand (git merge --abort under CARRY_HERE_OK); the hook must abort its own merge when it does not finish - the tree left as it was, one line saying which files stopped it and that the repair owns the conflict - never leave a half merge; red-first on a sync-in whose merge conflicts
      research: rendering
- [ ] T247 [blocking] [bugfix] deadlock: a red develop's own repair cannot get a tree while origin/main does not merge onto develop: at 2026-12-06 ~01:30Z check-1313 found develop 4c7b99f06a red alone (468 T241's test a_pre_warm_s_log_still_written_by_an_earlier_run_is_set_aside_whole) and filed repair r266, but every handout - r266's included - is refused ('origin/main could not be merged onto develop's tip ... prewarm.rs') because main's lane-220 fix-up conflicts with develop, and develop cannot move until r266 is fixed; a repair of develop's own red (and a take-main repair) must be handed a tree at staging's tip, where repair r265 already merged main, or the handout must fall back to develop alone without merging main; red-first on that state
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
