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
- `tasks/15-t627-to-t629.md`
- `tasks/16-t630-to-t633.md`
- `tasks/17-t636.md`
- `tasks/18-t637.md`
- `tasks/19-t640.md`
- `tasks/20-t643.md`
- `tasks/24-t641-to-t658.md`
- `tasks/25-t659-to-t662.md`
- `tasks/26-t663-to-t684.md`
- `tasks/27-t682-to-t683.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T685 [kind: local/tooling] the lane gate's builds share T676's reserved build slot with the correctness tier (T676's builder asked whether the landing gate gets one too; the session's ruling 2026-12-17 ~03:0xZ: a second reserved slot would allow 4 compiles at once, and memguard killed a 1.1 GB rustc at 3 compiles and 6 builders, ~02:50Z - so the gate shares the one reserved slot, no added memory): the lane runner's gate builds take the reserved slot when it is free, else a shared slot, tier and gate served in arrival order; the wait line names it; measured as the gate's slot-wait minutes per batch before and after; RN-205's knob list names it; tested
      research: rendering
- [ ] T690 [kind: local/tooling] rust/gate's test tests::the_lane_is_a_subcommand (rust/gate/src/lib.rs ~line 484) reads the live lane from the working directory and asserts lane status's stdout starts with 'lane: ', but since 477 T626 the real status opens with a 'detection: N open' line whenever a detection task is open - red in every pool tree's builder-checks over a crate rust/gate builds on while one is (observed 2026-12-17, 477 T665's builder-checks over the task crate: 11 passed, 1 failed); the test runs against a scratch lane, or asserts a 'lane: ' line anywhere in stdout
      research: rendering
- [ ] T691 [kind: speed/tooling] move rust/Cargo.toml's [profile.dev] opt-level 2 to 0 with [profile.dev.package."*"] opt-level = 2, the map crates l7r_phases and l7r_mode_a kept at 2 by their own [profile.dev.package.<name>] entries, the profile's comment citing the record: 477 T661 measured the lane, land and task set's clean test build 792 s to 159 s (unit time -85%), their suites no slower (serial 1.02, 1.02, 1.09) and a warm signature edit of l7r_shared no faster (docs/records/measurements/2026-12-16/rust-opt-level-0/results.md); its cost l7r_shared's and l7r_guard's own tests about 2-3x (477 T655)
      research: rendering
- [ ] T692 [detection] [kind: local/tooling] lane flow tests stall together under parallel cargo test: in 477 T661's opt-level 2 round a (2026-12-16 ~22:00Z, --test-threads=4, load 25) flow::tests::eject's three cases and flow::tests::fix's hand-in case ran past 60 s at once and l7r_gate_lane's binary took 774 s against 124-235 s in 7 other rounds; each takes 1.3 s serially (rust/gate/crates/lane/src/flow/tests/, docs/records/measurements/2026-12-16/rust-opt-level-0/parallel-binaries.txt) - find what they wait on
      research: rendering
- [ ] T693 [kind: local/tooling] the runner's handout picks a tree a live launched builder still works in, releases it after two refused launches, and repeats (2026-12-17 03:46-03:51Z on b2, four times: 477 T687 withdrawn at 03:45 but its pid 2920611 lived until the 04:00:50 reap; T689 slipped 03:46 -> 04:08; the investigation of the GM's 'why are only three active when there are five'): the handout's pick skips a tree whose launched.jsonl builder is alive (rust/gate/crates/lane launch.rs and the pool pick), and a withdrawal reaps its builder at once; flow test of a withdrawn builder still alive at the next pick
      research: rendering
- [ ] T695 [detection] [kind: local/tooling] a process ident's history.md cannot pass the 20,000-byte md-size bar: check-md-size refuses it (no baseline row) while check process-idents (ident.rs REQUIRED, format.rs file set, history_gaps.rs, measurement.rs, review.rs) and decision_quiz.rs read history.md alone, so no split is accepted - POOL_TREES_KEPT_BUSY/history.md 21,606 bytes after 477 T633's required entry (19,939 at base), COORDINATOR_ONLY_ORCHESTRATES 19,995; 477 T633's hand-in refused on it (filed from T633's tree, where its builder's task-add left it uncommitted as T688, 2026-12-17; T633's hand-in waits on it)
      research: rendering
- [ ] T696 [kind: local/tooling] a task a builder files while its hand-in is refused never reaches staging (2026-12-17: T633's builder filed T688 with make task-add in /diagram/.worktrees/b5, reported 'filed: T688', but the task rode its uncommitted hand-in, which md-size refused; the session prioritized a task that existed nowhere, and T633 waited 2.5 h on it - refiled as T695): a builder's make task-add files onto staging at once, as the session's does (477 T542), or builder-done files its owed tasks before any refusal; its report says where each filed task stands; flow test of a refused hand-in whose builder filed a task
      research: rendering
- [ ] T694 [measurement] [kind: local/tooling] 477 T689's critical -j 8 measured: the correctness tier's compile minutes per code-changing snapshot (check-<n> Phase lines, make task-time) before (check-2950..2981, 2026-12-17: compile 76% of 13-52 min) and after T689 lands; the develop tool refresh's minutes per develop move (tool-build l7r-tools Phase lines, owner 464 T62) and the lane minutes spent waiting on the tools lock, before and after; the shared slice's anon peak with the critical slot or the refresh held at -j 8 (holds.jsonl beside mem-samples.jsonl) against T621's fit (17 rustc 7.8 GiB, 22 rustc 9.0) and memguard's ~9.3 kill, with T664's per-crate peaks; moves L7R_BUILD_JOBS_CRITICAL (rust/gate/crates/rustc/src/rustc/slot/critical.rs, scripts/hooks/lib/tool-source.sh)
      research: rendering
- [ ] T698 [kind: local/tooling] a tree held with no live builder (a task's finished work waiting on another task) counts against the builder count, so the count's last slot can deadlock on the very task the held tree waits for (2026-12-17 ~05:0xZ: b5 held 477 T633's uncommitted work waiting on T695; 5 of 5 counted while 4 built; T695 first on the run list refused 'no tree handed out: 5 builders' trees are held'; the GM: 'Is the scheduler not assigning new tasks as they free up?!'): a held tree with no live builder and a recorded wait counts 0 against the count (its build cache still kept), it counts again when its task is briefed; the pool line and builder-next say which trees are held-idle; flow test of a held-idle tree beside a full count
      research: rendering
- [ ] T697 [perf] [kind: mechanism/tooling] [benefit: 60 min/day, docs/records/measurements/2026-12-16/477-t651-map-split/results.md] the map-work switch T651 measured, built (the GM 2026-12-16, specs/489-lane-builder-followups-2/request.md 'the map code switched off while the process work runs'; docs/records/measurements/2026-12-16/477-t651-map-split/results.md): a 'map-work' row in docs/settings/switches.json with his words, set off; while off, the Rust checks (rustc crate's crates(), builder-checks' built-on compile, the tree pre-warm, the lane's tiers) leave out rust/mode_a and rust/phases alone - never rust/browser, rust/embed or the gate crates pool, registry, research, core, which l7r-gate builds or runs; make quick's 'mode-a building-programs --check', land's budget_run and the push's work-budget-review (sync-with-main.sh), and render-sync skip, each skip printing the switch's name; a delta of only those crates' comments still runs house-style and the citation checks; on restores all; a test that a map-only change runs no map build or test while off; and the stale Python paths dropped in the same change: the root CLAUDE.md's 'l7r/**/*.py', tree crate delta.rs ENGINE_DIRS' l7r/ .py, stamp.rs's '*.py' and its browser area's two .py patterns (0 tracked .py under l7r/ or tests/); no reviewer note
      research: rendering
- [ ] T699 [measurement] [kind: local/tooling] 477 T694's after half: 477 T689's critical -j 8 once 8+ code-changing check snapshots and 3+ develop tool refreshes over 30 s have run past 2026-12-17T04:39Z (T689 on staging; develop 04:47Z) - compile minutes per code-changing snapshot against T694's before (check-2951..2985: 19 snapshots, 273.3 wall / 192.1 compile min, 70%; per-crate critical-slot builds lane 132-138 s, rustc 51-63 s, task 64-84 s at -j 3), refresh minutes against 10 refreshes 35-394 s (28.1 min), the shared slice's peak with the critical slot held at -j 8 against T621's 7.8/9.0 GiB fit and memguard's ~9.3 kill (T694's after window: 7.85 GiB at most, 8 rustc); method and script docs/records/measurements/2026-12-17/477-t694-critical-jobs/; moves L7R_BUILD_JOBS_CRITICAL (rust/gate/crates/rustc/src/rustc/slot/critical.rs)
      research: rendering
- [ ] T700 [kind: local/tooling] one machine-wide compiler token pool (a GNU make fifo jobserver) in place of T628's build slots with a fixed -j per build (the GM, 2026-12-17 ~05:2xZ: 'Why do we have a limit on the number of compilers per builder when the thing that we're trying to throttle is the total number of simultaneously running compilers? ... making it so that only a safe number of compilers are running at a time by doing just whatever locking we need to do seems like the obvious thing'): today total rustc = slots x jobs, so a lone build (the tier's promotion) gets 3 while 19 cores idle (warm builds 3-5x slower since T628) and raising jobs raises the worst case (T689: ~22 rustc ~9.0 GiB); instead a long-lived jobserver with N tokens (a knob, start 8, judged against T664's per-crate peaks and memguard's line) that every cargo call joins via MAKEFLAGS=--jobserver-auth=fifo:<path> (cargo 1.87's jobserver supports fifo; verify), a lone build taking all N; the tier's and lane gate's builds keep k reserved tokens (a knob, start 2); the slot locks and L7R_BUILD_JOBS* retired or set to N; measured before/after: total rustc at once (sampler), memguard kills, tier compile minutes per code-changing snapshot, builders' build minutes; supersedes T685 and T689's per-slot jobs; its process decision updated (RN-204); RN-205 names N and k; tested
      research: rendering
- [ ] T701 [measurement] [kind: local/tooling] what the plan review and the tier review catch for their cost (the GM, 2026-12-17 ~05:4xZ, after RN-206: 'if we are already doing all of that and then it doesn't help in this kind of most straightforward of circumstances ... is the answer a small tweak ... or ... ripping out the plan reviewer because in practice it's just not doing much good' - spitballing, decide from data): over the plan-review.json records and tier-review records since 2026-12-01, each review's findings by class (fidelity narrowing, figures/labels, format, substance that changed the built code, none), how many changed an outcome a later stage would not have caught (lint, tests, coverage, tier gate), rounds and arbiter tripwires, and each review's tokens and wall minutes (the ledger); the share of builder time spent on plan review; what dropping or narrowing each would cost; measured, nothing changed
      research: rendering
- [ ] T705 [measurement] [kind: local/tooling] what each hook's output costs the session, to make the hooks terse (the GM, 2026-12-17 ~05:5xZ: 'five lines of text with a fairly significant amount of tokens being output every time the hook fires. Do we actually need all of that? ... our hooks should probably produce relatively little output ... refer to ... a process decision ident ... a pass on our hooks and then making them output terser text, which nonetheless maintains the level of fidelity'): from the guard log (make guard-log, make audit) since 2026-12-10, per guard and message: firings per day, tokens per message, and the extra full-context turns its blocking forced (a Stop block or refusal that led to no change vs one that did); ranked by tokens a day including the forced turns; for the top 15, a terse rewrite proposal that keeps every concrete fix command (the GM's 'tips live in error output' rule) and cites the process ident in place of explanation; the next step named: retire or quiet the low-yield ones (as 477 T633), and a message-check brevity wave on the rest; measured, nothing changed
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
