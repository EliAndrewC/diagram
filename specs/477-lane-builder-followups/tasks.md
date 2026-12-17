# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
- `tasks/11-t567-to-t612.md`
- `tasks/13-t620-to-t623.md`
- `tasks/16-t630-to-t633.md`
- `tasks/19-t640.md`
- `tasks/20-t643.md`
- `tasks/24-t641-to-t658.md`
- `tasks/25-t659-to-t662.md`
- `tasks/26-t663-to-t684.md`
- `tasks/27-t682-to-t683.md`
- `tasks/28-t685-to-t701.md`
- `tasks/29-t705.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T703 [measurement-filed] [kind: structural/tooling] split the gate's two largest leaf crates for compile memory: l7r_gate_lane (83k lines, test harness 1.23 GB peak rustc, 1 dependent) and l7r_gate_measure (68k, 1.14 GB, 3 dependents), each in two by lines, its halves projected at about 0.73 GB each by 477 T664's fit (0.22 GB + 11.8 MB per 1,000 lines, docs/records/measurements/2026-12-16/477-t664-crate-peak-rss/results.md); measured after by the same wrap.sh run; costs a manifest, a testkit feature line and ~10.6 s fixed compile per new crate
      research: rendering
- [ ] T704 [measurement-filed] [kind: structural/tooling] split l7r_shared (103k lines, test harness 1.46 GB peak rustc, 31 dependents, the critical path's gate) and l7r_guard (83k, 1.06 GB, no dependents) for compile memory, each in two by lines or along its own seams: halves projected at 0.85 and 0.57 GB by 477 T664's fit (docs/records/measurements/2026-12-16/477-t664-crate-peak-rss/results.md); l7r_shared's split moves imports in 31 crates (a facade keeps paths but rebuilds every dependent on any edit), l7r_guard's keeps guards() fixed order; measured after by the same wrap.sh run
      research: rendering
- [ ] T702 [kind: local/tooling] make task-time and where-time book the dependents' compile: since 477 T629 the check --dependents run writes a check Phase line a crate, which where_time/columns/ran.rs's kind books to no category, so its compile minutes stay out of every task's breakdown (rust/gate/crates/measure/src/measure/where_time/columns/ran.rs; rust/gate/crates/rustc/src/rustc/phase.rs)
      research: rendering
- [ ] T710 [kind: local/tooling] the round arbiter's bundle for a capped plan review counts the task's past rounds wrong: 477 T648's round-3 ruling (accept, 2026-12-17T02:17:28Z) gave as its reason one CLEAR round where rounds 1 and 2 were both BLOCKED (/tmp/sfv-477-T648, /tmp/sfr-477-T648 verdicts; rust/gate/crates/arbiter/src/arbiter/bundle.rs, reviews.rs); seen by 477 T684, which fixed the dispatch deadlock alone
      research: rendering
- [ ] T712 [kind: local/tooling] a round arbiter's accept on a builder task's capped plan review records its CLEAR in the home (coordinator's) tree's plan-review.json alone (arbiter/commands.rs plan_accept, the d ruling_at returns), so the builder's tree, which holds the section, never sees the verdict and its tick refuses for no current CLEAR review (477 T648, 2026-12-17); since 477 T684 the builder can run the round instead, so the accept is the verdict nowhere the hand-in reads
      research: rendering
- [ ] T714 [kind: speed/tooling] The Stop budget measured where it means something: rust/guard/src/stop_budget.rs's test, ignored by T711 after a loaded correctness tier measured its debug build 4.656 s (3.000 CPU, 1.656 waiting) against the 1 s STOP_BUDGET_SECS while live coordinator Stops took 0.46 s median - measure why its world costs 3.0 s CPU (debug build, a cold first Stop, the 20 MB transcript's readers) and either hold the Stop's own guards' CPU on an optimized build with stated headroom or make it a make stop-budget measurement the lane reports; then remove the ignore
      research: rendering
- [ ] T708 [measurement] [kind: local/tooling] 477 T700's compiler token pool measured before and after: total rustc at once (the sampler's mem-samples.jsonl rustc counts, against T621's 9-at-p99-7.94-GiB and T689's 17-22 worst case), memguard kills, the correctness tier's compile minutes a code-changing snapshot (against 477 T694's before, check-2951..2985: 192.1 compile minutes over 19 snapshots) and builders' build minutes (make task-time), over a working window once T700 is on develop; judges L7R_BUILD_TOKENS (8) and L7R_BUILD_TOKENS_RESERVED (2) for RN-205
      research: rendering
- [ ] T709 [kind: local/tooling] the build slots retired or widened to the token pool's count once 477 T700's pool is measured (its measurement task): since T700 the slots (L7R_BUILD_SLOTS 2, the room slot, the critical slot, the small lane; rust/gate/crates/rustc/src/rustc/slot.rs) bound only the compiling cargo calls, so a call can wait on a slot while tokens stand free; set from the pool's measured per-call peaks and memguard's line, the slot-wait minutes of make task-time before and after; tested
      research: rendering
- [ ] T713 [measurement] [kind: local/tooling] 477 T706's after half: the correctness tier's tool-build slot-wait minutes per snapshot once T706 (build-slot.sh's critical slot under L7R_BUILD_CRITICAL, the pre-warm's yield to critical-wait) has run 10+ snapshots, against the before: check tree slot-wait Phase lines 2026-12-17 03:38Z-06:45Z, 15 snapshots (check-2984..2998), 20 tool-build waits 32.9 min (max 362 s), 0 cargo waits; and the pre-warm builds killed by the yield (prewarm lines 'yielded to a build on the critical path') with any link-heal Phase line that follows one in its tree (451 T336's cost); method docs/records/measurements/2026-12-17/477-t706-slot-wait/slotwait.py (step slot-wait, clone /diagram/.worktrees/check, t0..t1, 'crates' key = cargo)
      research: rendering
- [ ] T715 [kind: local/tooling] make builders-set (and make tiers SET=) leaves its switches.json commit unfiled in the coordinator's tree, and every builder handout is refused until the session runs make file-staged (2026-12-17 ~08:2xZ: the runner's brief of 477 T636 refused - 'the clone's HEAD holds 1 commit(s) refs/heads/staging lacks ... b95f349e95 docs/settings/switches.json'): a tiers knob change files itself onto staging in the same command (as make task-add does since 477 T542), or the handout reads the knob from the coordinator's tree without requiring the commit on staging; tested
      research: rendering
- [ ] T686 [kind: mechanism/tooling] retire the now-unwritten SCHED_OK pass record: since 477 T633 retired the pool-idle Stop's demand nothing writes sched-pass.json (only the Stop passed a non-empty skip) - rust/guard/shared/src/sched_pass.rs, builder_queue/remember.rs, idle.rs idle_walk_in's skip parameter, policy/passed.rs's reading, BUILDER_SCHEDULING_POLICY.pass_kept
      research: rendering
- [ ] T717 [kind: local/tooling] builder-done's archive-rename rule runs git mv on a path still conflicted, so a hand-in whose base moved across a feature's archive rollover sticks (2026-12-17 ~08:4xZ, 477 T706 in /diagram/.worktrees/b4 after the base moved four times: 'git mv -- specs/477-lane-builder-followups/archive/plan-done/482-T651-T684.md .../483-T651-T684.md failed: fatal: conflicted'; left conflicted archive/INDEX.md, archive/index.json, archive/plan-done/482-T651-T684.md, 482-T684-T706.md, plan/138-t684.md; handoff /diagram/.git/l7r-handoffs/d1747a16-72b8-4a04-a47a-9eff0b87d45f.md): the rename rule resolves the archive's conflicted paths (take staging's archive, re-lay the task's own sections) before any git mv, or the hand-in regenerates the archive from staging's after the carry; flow test of a hand-in across an archive rollover
      research: rendering
- [ ] T716 [perf] [kind: local/tooling] [benefit: 160 min/day, 477 T623 (371 min of 477 hand-in tick lines over 2.3 days, 2026-12-15..17)] a 477 hand-in's tick step takes 200-490 s (median 223 s of the 67 hand-ins that lost a swap, 2026-12-15..17, the builder-done Phase lines in .git/l7r-events) while the same tick run alone in a pool tree takes 3-6 s (477 T623, 2026-12-17: develop's and staging's records, HEAD at staging's tip, the coordinator's tool, a cold plan index - every form 3.4-6.4 s); its long window is what loses the swap (38 of 70 hand-ins with a tick of 2+ min lost one, 29 of 175 below). Once 477 T623's tick:stage, tick:index, tick:root, tick:report and tick:tick lines are live (the hand-in runs the coordinator's tool), read which part holds the minutes over a day of hand-ins, then cut it, measured before and after
      research: rendering
- [ ] T718 [blocking] [kind: local/tooling] the correctness tier's check-3001 (feef694179) is red in rust-changed and hooks-changed and not bisected (its chain holds T691, ask:tier-477-T691-stuck): checks measurement_doc::tests::the_real_tree_names_every_measurement_target_and_module (tests.rs:337) and file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths (tests.rs:205), claims carry::tests::a_python_change_is_engine_code_as_any_engine_path_s_is (tests.rs:216), measure preflight::tests::the_clone_s_writes_never_void_the_lane_tree_s_gate (tests.rs:588), and the hooks stage - read /diagram/.git/l7r-lane/attempts/check-3001.log; place each red on the staging change that made it (likely T697's map switch, T700's jobserver, T691's profile, T711, or a measurement doc or file staging added without its target) and mend it on top of staging, as T644's on-top repairs do; promotion of every hand-in waits on this
      research: rendering
- [ ] T720 [kind: structural/tooling] rust/gate/crates/rustc/src/rustc.rs stands at 1002 lines on staging 353b117a74 (main cdf061187c: 1000), past check-file-scale's 1,000-line bar - split it into a directory-module (constitution X clause 13); found red in make builder-checks by integrate repair r597
      research: rendering
- [ ] T721 [kind: local/tooling] docs/process/POOL_TREES_KEPT_BUSY/history/01.md (477 T633's roll-over) is refused by check-process-idents: history/ is not one of an ident's files (plan D10) - move it where the ident layout allows or teach the check the rolled history; found red in make builder-checks by integrate repair r597
      research: rendering
- [ ] T719 [kind: speed/tooling] a builder's first make builder-checks cover is cold since 477 T678: the tree's pre-warm builds no coverage build (rust/gate/crates/rustc/src/rustc/prewarm.rs, 'builders run no coverage'), so the instrumented build of the changed crates is compiled inside the builder's run; measure that build's seconds and memory over a week of builder-checks cover steps (rust-checks cover Phase lines from pool trees) and, if it passes a minute a builder, warm the coverage build of the handout's likely crates beside the test build, its memory judged against 477 T664's per-crate peaks
      research: rendering
- [ ] T725 [kind: local/tooling] a plan block's round-3 trigger fires on a task whose section is still make task-add's unfilled template, costing an arbiter dispatch each time (2026-12-17: T648 ~02:2xZ and T649 ~10:4xZ, both ruled accept - 'the CLEAR round reviewed an empty template', the bundle counting 0 rounds after the 2026-12-16T22:46:13Z epoch while the trigger said 3): the round counter counts no review of an unfilled template, and the trigger and the bundle read the same count; tested
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
