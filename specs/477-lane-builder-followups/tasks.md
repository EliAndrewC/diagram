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
- `tasks/24-t641-to-t658.md`
- `tasks/25-t659-to-t662.md`
- `tasks/26-t663-to-t684.md`
- `tasks/27-t682-to-t683.md`
- `tasks/28-t685-to-t701.md`
- `tasks/29-t705.md`
- `tasks/30-t703-to-t724.md`
- `tasks/31-t723.md`
- `tasks/32-t731-to-t744.md`
- `tasks/33-t743.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T746 [kind: local/tooling] make task-time books the lane runner's headless run-list builders to no task (2026-12-17: SINCE=24h named builder minutes for 2 of 52 landed tasks, while ten sampled runner builders alone carried ~716 min in their per-worktree session transcripts ~/.claude/projects/-diagram--worktrees-bN/<session>.jsonl): attribute each headless builder session to its task from its brief's first line (BUILDER-BRIEF <feature> <task>) or the pool's launched.jsonl, and book its phases (checks, slot waits, review, hand-in, thinking) as the session's are; tested
      research: rendering
- [ ] T747 [kind: local/tooling] a session's own subagents have no stuck check, and the status line showed one as running 18 h after it completed (the GM, 2026-12-17 ~15:0xZ: 'I see that you have a spec amend subagent running ... running since yesterday afternoon, according to the status line ... Do we have anything that, like, checks for stuck subagents?' - ListAgents had it completed 18 h ago, only the T698 builder running): (1) find what draws that agent entry (the project's status segment, usage_cap.py's statusline, or Claude Code's own panel) and, if ours, drop an agent once its transcript records its end; (2) a stuck check for a session's in-process agents, as the runner has for its headless builders (transcript silent past a bound -> a line naming it, its last tool and minutes silent), surfaced by the watchdog; tested
      research: rendering
- [ ] T739 [kind: structural/tooling] split l7r_gate_lane (83k lines, test harness 1.23 GB peak rustc, 477 T664) for compile memory - left by T703, which split measure alone: lane's modules are one dependency cycle (lane, runner, dispatch, snapshot, review, moot, moves, end, wake, watchdog, hold, segment, tiers, tripwire each reach runner or lane::git/cli, non-test code; e.g. dispatch -> runner::start/on_hand_in/work_cli, snapshot -> runner::run::ask_in, review -> runner::run::snapshot::review, end -> runner::run::fixup::of_ended, wake -> runner::supervise::held; tests call lane::cli), only attribute, batch, detection, halve, log, repairs, tree_lock (~5k) outside it; a cut needs the shared items moved below runner (runner/run/snapshot 5.2k, fixup 2.7k, supervise 1.3k, lane::git, common_dir) first, a design of its own
      research: rendering
- [ ] T748 [kind: local/tooling] lane's coverage red at the base, found by 477 T703's make builder-checks CRATE=rust/gate/crates/lane on 2026-12-17: rust/gate/crates/lane/src/end/fixup_tree.rs line 136 (scratch's spawn-error map_err) and end/fixup_tree/tests.rs lines 60, 86, 113, 139 (the never closures' unreachable!() bodies) reached by no test (477 T636's code); and a test comment in lane/src/attribute/tests.rs still names rust/gate/crates/measure/src/measure/ for a module T703 moved to measure_time
      research: rendering
- [ ] T749 [kind: local/tooling] an express lane for short checks: a check that compiles little or nothing (one test, an already-built test binary, a no-compile check) never queues behind a long compile (the GM, 2026-12-17 ~15:4xZ: 'this is like the express lane at the grocery store ... a 0.1-second test does not need to wait nine minutes on a really slow compile'; the builder sample: slot waits at least 33% of ten builders' 716 min, T716's 0.10 s red test took 560 s, four checks hit the 590-600 s ceiling): a check whose test binary is current runs without taking a compile token, and short compiles (one crate's incremental rebuild under a size estimate) draw from a small reserved express share of T700's token pool that the long builds (cover, full builder-checks, pre-warm) may not take; measured as builders' slot-wait minutes and the p50/p90 of a single-test check's wall time before and after; tested
      research: rendering
- [ ] T738 [kind: local/tooling] the runner's refused launch (477 T693's double launch) leaves the pool tree held for its task with no builder and no run-ended line, so 477 T698's held-idle rule counts it against the builder count until a hand re-brief (b1 held for 477 T698 on 2026-12-17 ~13:42Z, the runner's brief failed): the refused launch releases the hold or re-briefs it at once (rust/gate/crates/lane dispatch/run.rs, dispatch/alone.rs)
      research: rendering
- [ ] T750 [bugfix] [kind: local/tooling] the pool-idle Stop guard and the watchdog treat a deliberate stop as a stall (the GM, 2026-12-17 ~16:2xZ: 'the stop hook itself does not have a way to detect the difference between something that has been deliberately stopped for a reason and is currently stopped correctly, versus something that is not functioning'): with the lane HELD (make lane-hold, its reason recorded) and the pool PAUSED (make pool-pause) for the GM's wind-down, rust/guard/src/guards/pool_idle_hooks/lane.rs's Lane::Stalled still held the Stop ('the lane has stalled ... Act on what it waits on, and start the watchdog') while printing 'the lane is HELD', and demanded LANE_WAIT_OK each turn; a recorded hold or pause (or the soft cap's set-down) is a deliberate stop: the guard prints one line naming it and its reason and age, and holds no Stop, demands no watchdog and no escape while it stands; a hold or pause older than a bound (a knob) gets one reminder line; T744 (stall measured on develop, not main) is the companion; tested
      research: rendering
- [ ] T751 [kind: local/tooling] make lane-hold has no wind-down mode: a held lane's runner still finishes its batch in flight - new fix-up builders (r605 dispatched 16:24Z, ~10 min after the hold) and further gate attempts that compile the workspace - so a hold for the GM's filesystem cutover was not quiet (2026-12-17): a hold that names a wind-down (or a pause of the pool) parks the in-flight batch at its next safe point - no new fix-up dispatched, no new gate attempt - keeping its state for the next lane-start; T750's deliberate-stop lines name it; tested - AND a pool pause stops pre-warms too: at 17:1xZ, with the pool paused for the wind-down, b3's release after T735 started an idle pre-warm (l7r-rust prewarm, cargo test --no-run) that had to be killed by hand
      research: rendering
- [ ] T752 [kind: local/tooling] rust/guard/shared's cover red on lines no change of 477 T744 touched: builder_queue/policy/closed.rs 121, 154, policy/run.rs 147, 162, repairs/set_aside.rs 129 (measured 2026-12-17, make builder-checks and rust cover --crate rust/guard/shared in pool tree b4, twice, the same lines); closed.rs came with 477 T640 (05395d9301) - drive each with a test or delete it unreached
      research: rendering
- [ ] T753 [kind: local/tooling] leaked processes nobody reaps (found 2026-12-17 ~16:5xZ before the cutover): (1) a session shell's pipeline 'awk ... index($2,p)==1{s+=$3} | head -40' orphaned for 20 h reading a socket (pids 158319/158313, parent bash 157862 under the session's claude), which kept the spec-amend subagent (491 plan: label three figures, completed) showing 'waiting on one shell' in the GM's panel; (2) a test's lane runner '/tmp/l7r-tmp/l7r-check-runner-heeds-p2577624-41/clone/l7r-gate-heeds.sh lane --work --tier check' alive 3 d 18 h (pid 2578358), its test long finished: the test harness kills its runners on exit (a guard or a drop handler), and the watchdog (or 477 T747's stuck check) names any process older than a bound under a session or /tmp/l7r-tmp with its age; tested
      research: rendering
- [ ] T754 [kind: local/tooling] rust/Cargo.toml: keep l7r_shared at opt-level 2 by [profile.dev.package.l7r_shared] (as T691 kept the map crates, r595 l7r_guard), then measure the correctness tier's snapshot test seconds and minutes before/after (rust/guard/shared, rust/guard, rust/gate/crates/checks lines over 3 s; checks' 8 -> 27 s rise read as contention, untested) - 477 T735 measured warm test runs s2 vs HEAD: l7r_shared 6 s wall / 19 s user against 20-24 / 55-58, l7r_guard 6 / 18 against 19-24 / 36-43, checks unchanged 13-15 user; cost a clean build of the three about +100 s wall / +700 CPU-s, warm edits unchanged (docs/records/measurements/2026-12-17/477-t735-opt-level-cpu-crates/results.md)
      research: rendering
- [ ] T755 [kind: local/tooling] the disk floor's refusal read as no red at the lane's other gates too - the snapshot prefix gate (runner/run/snapshot/red.rs gate), the gate alone (snapshot/alone.rs, which files a red repair on it) and the gate beside a tier review (snapshot/review.rs), as 477 T664 r604 reads it at runner/run/attempt.rs's land; lane-569 halved 24 changes on four floor refusals 2026-12-17 and ejected T664's 93e0d72ace
      research: rendering
- [ ] T757 [kind: local/tooling] the take-main merge runs git's rename detection over specs/*/archive/, where main and staging number their own parts: in repair r606 (origin/main f01d6c6a9a into staging 9d666a2ce7) about 40 of staging's 477 archive parts were renumbered (plan-done/469-T691-T691.md to 468, 506-T735 to 540, 477-T630-T691 to 511, tasks-done 548 to 579), and carry/sections/archived.rs then found no part holding '### T691 repair r595' under its own name; the archive side should be taken by part name (no renames) or settled before the merge
      research: rendering
- [ ] T756 [kind: local/tooling] flaky: rust/gate/crates/lane/src/dispatch/builder/tests.rs's the_builder_launch_carries_the_prompt_cache_s_flags failed once in 1229 (2026-12-17 ~19:40Z, 477 T745's builder-checks, green on rerun): its second send() into pool-t5 refused 'a builder already works ... pid 1529421 (lane-9)' - the first send's fake builder not yet gone when alone::start checks agent::lives (tests.rs:616); wait for the first launch's pid to end before the second send
      research: rendering
- [ ] T758 [detection] [kind: local/tooling] the status line's builders active still misses a session's in-process builder between make runs (477 T745 left it): rust/gate/crates/lane/src/segment/active.rs counts a held tree by its task's line, a line naming it as clone (make runs' Phase lines) or a process whose cwd is in it, but an in-process builder's tool lines may be filed under the session's own task and its claude process works in the session's tree, so b1 (477 T698) at ~14:55Z 2026-12-17 may still read as idle for up to LIVE_S (900 s, GUESS) between its make runs; give an in-process builder a sign the refresh can read by tree (a heartbeat written by the event-log hook keyed by the builder's tree from its brief, or its lines carrying the tree), flow or unit test of the case
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
