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

- [x] T204 the tier review of batch lane-213: finding f259 (edge, on 920331aba5, 468 T200; carried, not fixed in place, 468 T165) - `tier.rs` `owe`'s ride copies the live builder's `pid` onto the joined line, but `alive()` checks it against the marker made from the joined line's own `id`, so `running()` reads a live builder as ended and `wake` alerts the session while it still runs; fix: keep the builder's own marker (`AGENT`) on the riding line and have `alive()` read it - already done by ca20cfe436 (468 T201), so the carried task can be closed against that commit. Withdrawn 2026-12-05: already built - ca20cfe436 (468 T201, on develop and staging): tier.rs owe() keeps the builder's marker AGENT on the ridden line and alive() reads it; pinned by tier::tests::a_joined_ejection_rides_a_builder_handing_in
      research: rendering
- [ ] T205 Measure 468 T203's partial re-run on the first fix-up batches at land-tier-checks fixup-partial (after make tiers SET=land-tier-checks=fixup-partial): for each, the attempt after the fix-up's wall minutes, its 'kept across fix-up' lines (rust-checks and hooks-test) and guard suites run, against the fix-up attempts before it (lane-196-1: 7.9 min, 0 kept, 36 suites run, cover over 5 crates for a one-file fix of rust/gate/crates/measure); and whether the next landing's gate went red in a kept crate or suite (dev/audits/land-tier-checks.md)
      research: rendering
- [ ] T209 ask the landing's first pass of the lane's own head start commit so an engine crate's red is taken whole too (an owed claim, a placement declaration, as land/hand_in/fixup.rs step 3 asks) - rust/gate/crates/lane/src/runner/run/fixup/head.rs whole_ok; 468 T207 took only a format red fixed by whitespace alone; T93 counted 4 engine lines (rust/mode_a) of the lane log's red lines to 2026-12-02
      research: rendering
- [ ] T210 [bugfix] 468 T208's hook paths leave out the gate: 135 of the 146 tests/hooks/*.sh suites run l7r-gate or make targets (grep, 2026-12-05), so a change under rust/gate/** or scripts/gates/** can break a hook suite, yet T208 (98a16cd01c) skips hooks-test for it; add rust/gate/** and scripts/** (the tools the suites call) to the hook paths, keeping the skip for batches that touch only the engine and its records (l7r/, pool/, research/, specs/, docs/) - the GM's line 'I am not concerned about map generation code breaking our hook tests'; red-first on a batch touching only rust/gate: hooks-test runs
      research: rendering
- [ ] T211 the tier review of batch lane-214: finding f260 (edge, on ca20cfe436, 468 T201; carried, not fixed in place, 468 T165) - `grow` writes a new `take` line for the grown hold, and on its failure path it writes another for the old holder. Since T202 (c65894ca7a, an ancestor of this commit), `pool_log::handed` counts as handed in only the `done` lines after the tree's last take. After a partial hand-in, `Found::stays` leaves the registry holding every task. So if a builder briefed for T01,T02 hands in T01 and a third ejection then joins and restarts it, `grow` keeps T01 in the hold while `handed()` no longer sees T01's done line. T01 then counts as owed: the builder can hand it in a second time, and the last hand-in of T02,T03 leaves `rest` = [T01], so the tree never releases and the pool loses that tree slot for good. The fix is to keep the hold's hand-in history across a grow: either leave tasks already handed in out of the grown hold, or mark the grow's take line so `since_taken`/`handed()` reads past it. Red-first: hand in T01, join T03, restart, hand in T02 then T03, and the tree releases with T01 refused as already handed in. (The pool log since 18:24Z shows no second take of a held tree, so no grow has happened yet.)
      research: rendering
- [ ] T212 [benefit: 20 min/day, from 2026-12-05: rust lint median 203 s whole against 44.5 s --own over 13 runs, on the static group's critical path] validation lints only the crates its batch changed (the GM, 2026-12-05): the landing gate's static step runs rust lint --own <the batch's base, origin/main> (LINT_OWN, scripts/gates/static-run.sh:51) in place of the whole-workspace lint - and the whole lint where the batch changes the toolchain (rust-toolchain*), clippy.toml or rust/clippy.toml, a Cargo.toml's [lints] or [workspace.lints], or Cargo.lock; red-first on a batch touching one crate: lint runs that crate (and what --own already adds) alone; the time on the next batches reported
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
