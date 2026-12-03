# Tasks - feature 472, measurement trials and performance: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 11 boxes, the long-running measurements and the perf tasks with their benefit estimates, renumbered T01 to T11 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 472 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `472 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T25 [measure] [benefit: unknown, GUESS] the lane's cover step is its five family builds, one after another (rustc/cover.rs covered_each loops families): lane-72..74 builds summed 861.7, 652.4, 507.5 s of 944.1, 731.9, 584.5 s steps, tests and reports 65.9-72.0 s (dev/measurements/2026-12-01/472-t07-cover-binary-hits/472-t07-step-split.txt); every batch rebuilds the 29-crate family because each changes l7r_shared .rs (4-60 files). Measure how much of each build is slot wait (L7R_BUILD_SLOTS) against compile, and price building families side by side or sharing the land tree's check-tier artifacts; not 472 T11's slot waits alone
      research: rendering
- [ ] T35 make task-time booked 805.0 of 1,923.2 min of slot-wait lines over 2026-12-02T06:00Z-12-03T06:00Z: the correctness tier's check-tier waits (528.0 min) and lines naming no make (234.1 min) are among those left out, where 472 T03 found every wait booked - book them or say where (rust/gate/crates/measure/src/measure/where_time/columns.rs; dev/measurements/2026-12-03/472-t15-lane-width/results.md)
      research: rendering
- [ ] T37 [benefit: 20-23 min/day of lane wall, GUESS: ~80 s a five-family cover step x ~16 a day] trial one coverage build for the browser, embed, gate and mode_a families (one cargo test --no-run at -j 10, one cover directory, one slot take) in rust/gate/crates/rustc/src/rustc/cover.rs covered_each/cover_dir, guard kept its own call (its dev-dependency's l7r_shared test-env feature would unify onto every crate's tests under resolver 2); measured by 472 T25 (dev/measurements/2026-12-03/472-t25-cover-family-builds/results.md): since 470 T76 the five builds compile 286.7 s a step at the median (gate 139.4, guard 65.7, browser 34.4, embed 33.1, mode_a 26.2) against 31.5 s of slot wait (10.7%), l7r_shared compiled instrumented in each of five cover dirs and four gate crates in both gate and mode_a; falsifier: the joined build's compile not under the four builds' summed median, any crate's coverage verdict or missed lines changing against separate builds of the same head, or a memory sample past 7.70 GiB with it live
      research: rendering
