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
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T731 [kind: docs/tooling] ROUND_ARBITER_RULES_AT_TRIPWIRE's card (docs/process/ROUND_ARBITER_RULES_AT_TRIPWIRE/CLAUDE.md) reversal_tripped still reads 'an Edit putting back text an earlier Edit of the file replaced ... holds' - since 477 T726 the Edit wire trips only on a file some check has rounds on (a page's or pop-up's subject with a dispatch in checks-open.json, reversal::has_rounds); reword the rule and its history.md, through process-format
      research: rendering
- [ ] T727 [kind: speed/tooling] make queue and make builder-next still take 3.0-4.0 s after 477 T640 (from 45-124 s; measured 2026-12-17 at load 10-16, this tree's build timed directly), the 2 s bar T640 set unmet: the rest is CPU, 5.3 billion instructions a builder-next (callgrind 2026-12-17), 1.65 billion of them lane_log::objects parsing the lane's 11.6 MB, 31,709-line log into serde_json values on 101 part-threads (about 12 whole parses a run, its callers inlined past callgrind's reach: repairs::runner::runner_held, l7r_gate_lane::moves::before_next, moot::on_main::held_by_main, repairs::open_in, policy::passed::held_over, board_in), and the other 3.65 billion spread past the log: by self cost malloc and free 14%, memcpy 7.3%, String::from_utf8_lossy's Utf8Chunks 6.4%, memchr 6.1%, SipHash hashing 9.2% (hash_one, sip::Hasher::write), fancy_regex 3.3%, serde_json's other parses (the pool's log, sched-pass, the switches) and by inclusive cost policy::gather_passed 645M, board_in 571M, repairs::runner::runner_held 635M, repairs::open 489M (measured 2026-12-17, method: valgrind --tool=callgrind on this tree's l7r-gate builder-next) - carry the WHOLE remaining gap, both commands, to the task line's 2 s bar (the GM 2026-12-10: "no matter what"; a Stop hook "a fraction of a second", 2026-12-16): find each reader of the whole lane log (rust/guard/shared/src/lane_log.rs, lane_log/kept.rs, builder_queue/repairs/) and read it once a run (the ranking's memo, builder_queue/memo.rs) or through lane_log::kept's index, then profile again (callgrind, inclusive by caller with debug line tables) and cut the next largest until make queue and make builder-next each answer under 2 s, timed by /usr/bin/time over three runs of the same build and load before and after; a bar found unreachable is ruled through make arbiter-ask
      research: rendering
- [ ] T732 [kind: local/tooling] the lane runner's malloc arenas bounded: l7r-gate lane --work (rust/gate/crates/lane/src/runner.rs work_cli, dispatch/run.rs with_beside) holds 847 MB resident, 779 MB of it anonymous maps outside [heap] - eleven glibc per-thread arena heaps of 64 MB each, fully resident - while one make lane state read peaks 218 MB and the 2-thread check-tier runner doing the same reads holds 184 MB with none (T730, docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md); cap the arenas (mallopt M_ARENA_MAX 1-2 at work_cli's start, or MALLOC_ARENA_MAX in the spawn's env) and malloc_trim(0) after each poll and each sweep; done when an A/B over a batch (rss-sample.sh in the record) holds the runner under 400 MB VmHWM, below every rustc the census sees
      research: rendering
- [ ] T733 [kind: structural/tooling] the lane runner reads its logs once a poll, not each callee: l7r-gate lane --work's main thread read 1,102.7 MB and spent 24.2 s CPU in 30 s (about 11 whole reads a 5 s poll of lane.jsonl, 11.66 MB, and builder-pool.log, 4.49 MB), its run-list sweep thread (dispatch/run.rs beside) 100.5 MB and 21.2 s CPU - together 1.5 cores and 49 GB read in the runner's first 30 minutes; 162 whole-log read sites (log::read, lane_log::lines_of, builder_queue::LOG) across rust/gate/crates/lane/src (T730, docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md); a tail reader keeping the parsed rows and taking only the bytes appended since (file id and offset), shared by the step and the sweep; done when the per-thread /proc io counters show under 20 MB read and 1 s CPU a poll
      research: rendering
- [ ] T734 [kind: structural/tooling] lane.jsonl parsed to what the scheduler needs: 11.66 MB and 31,792 rows since 2026-11-28, growing about 1 MB a day (0.94 to 1.55 MB a day 2026-12-13..16), each read parsed whole into serde_json Values (one make lane read peaks 218 MB); owed rows are 4.10 MB of it (35%) - archive the rows of landed batches to a dated segment, or read them into typed rows, so the runner's resident set stops growing with the lane's history (T730, docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md)
      research: rendering
- [ ] T735 [measurement] [kind: local/tooling] did T691's workspace opt-level 0 slow the CPU-bound crates' test runs (2026-12-17 ~13:4xZ: tier test seconds then/now - guard/shared 12.7 -> 47-50 s, guard 18.6 -> 47 s, checks 9.9 -> 39-41 s, while code-changing promotions fell to a 6.4 min median; T661 measured opt 0 only on the lane, land and task suites): run guard, guard/shared and checks tests warm at opt-level 0 and 2 (and 1) on one quiet machine, each crate's test-run and its incremental build; if a crate's test run is the larger cost, set [profile.dev.package.<crate>] opt-level per crate (as T691 kept the map crates at 2) and measure the tier snapshot minutes before/after; the then-figures' own caveat (per-run means that may cover a subset) checked first
      research: rendering
- [ ] T736 [measurement] [kind: local/tooling] the correctness tier's tool rebuild is now the second cost of a code-changing promotion (2026-12-17 ~14:3xZ breakdown, median 5.1 min: tool rebuild 0.7 median, 1.4 min check-3020 and 2.8 min check-3021; compile 1.7; tests 0.7 wall; slot-wait 0 after check-3017's 9.1): measure when the tier rebuilds l7r-gate/l7r-guard at the fully optimized tool profile (every snapshot that changes the gate or guard crates?) and price: skipping it when the tool's own crates are unchanged, building the tier's own tool at a cheaper profile (it runs a few checks per snapshot, not thousands of hook calls), or reusing develop's good build once it is current; measured, nothing changed
      research: rendering
- [ ] T737 [kind: structural/tooling] after T703's two-way split lands, re-split l7r_gate_lane and l7r_gate_measure by their module graphs into cohesive crates of about 10-20k lines each (the GM, 2026-12-17 ~14:5xZ, on T703/T704's 'in two': 'that's still >40k lines of code each, which seems like a lot!' - T703 was already building a two-way split, kept): the module graph measured first (modules' lines, imports, which dependents use which), the split along subsystems, each piece's compile peak, a typical edit's incremental rebuild and the dependents rebuilt, before and after - CRITERIA (research 2026-12-17 ~15:0xZ, sources quoted to the GM: no standard crate size exists; the guidance is structural): split by dependency shape, not lines - a small vocabulary-only common crate, independent feature crates, a leaf tying them (matklad, https://matklad.github.io/2021/09/04/fast-rust-builds.html: 'The most important property of a crate is which crates it doesn't (transitively) depend on'); find the seams with cargo-modules and the serializing crates with cargo build --timings (perf book: 'any large crates that serialize compilation should be broken up'); keep generics off the new boundaries; the 10-20k figure is dropped (it was the session's guess)
      research: rendering
- [ ] T741 [measurement] [kind: local/tooling] where a builder's wall time goes, now that compiles are faster (the GM, 2026-12-17 ~15:3xZ: 'how soon do you think we should be able to see massively faster compile times, and thus ... significantly faster builders'): over the builders that ran since 2026-12-17T12:30Z (the token pool, opt-level 0 and pre-warm yielding live) and a like sample from 2026-12-16, each builder's wall minutes split into compiling (build phases), waiting on tokens/slots, running tests and checks (builder-checks, guard-messages, crate-checks), plan review and other review waits (make wait-reply), the hand-in (builder-done incl. the tick), and the rest (the model's own turns); the median split before and after, and the next lever named by its share; measured, nothing changed
      research: rendering
- [ ] T742 [kind: local/tooling] tests' poll loops 477 T679's search missed (it read only until/deadline names and elapsed() <), now to call l7r_shared::poll::until: rustc tests/critical_wait.rs 40, tests/prewarm.rs 90, 241, 361, tests/ceiling.rs 57; task builder_tree/tests.rs 482, builder_tree/tests/prewarm_cover.rs 15, prewarm_idle.rs 21, prewarm_built.rs 17, task_add/tests.rs 572, 865 (several with no bound at all); observed 2026-12-17, method: every file holding thread::sleep and Instant::now()/elapsed(), its while/loop heads read
      research: rendering
- [ ] T744 [bugfix] [kind: local/tooling] the heartbeat stall measures develop and promotion, not origin/main (the GM, 2026-12-17 ~15:4xZ: 'you keep referring to validation as the bottleneck, but it's not actually bottlenecking anything because we don't actually care what is on main ... Things only need to reach develop in order to unblock further work ... the bottleneck is how long builders are taking and how long promotion is taking'): rust/guard/src/guards/pool_idle_hooks/lane.rs's Lane::Stalled (shared::lane_wake::heartbeat, 464 T160) holds the Stop and wakes the session when origin/main has not moved while develop is ahead; count the stall from develop not moving with staging ahead (promotion stuck) instead, and report main unmoved as a plain report line, never a held Stop or a watchdog wake; the watchdog's hand-ins-waiting and validation-queued lines the same; tested
      research: rendering
- [ ] T743 [kind: mechanism/tooling] lane-568's base check blamed origin/main c084d42354 for engine-freeze-hooks.sh's red (22 of 41), yet T697 (721d4c3c16, .py dropped from delta.rs ENGINE_DIRS) is not its ancestor and its delta.rs still lists .py - find why the lane's base-alone run saw the batch's red (a binary built from the batch's tree, L7R_GUARD_TARGET keyed on the tree's name?), so a red that is the batch's is ejected and not filed as an integrate repair (r601)
      research: rendering
- [ ] T745 [kind: local/tooling] the status line's 'N / M builders active' undercounts (2026-12-17 ~14:55Z: it read 2 / 5 while 5 builders worked - b1 477 T698 a session's in-process builder, b3 T735, b4 T703, b6 repair r601 and b7 repair r602, both 'main r60x'; the GM watches this figure to judge whether the scheduler works): rust/gate/crates/lane/src/segment/active.rs counts a held tree only when its task wrote an event-log line within 900 s, so it misses (a) a repair tree whose holder is 'main r<n>' (its lines filed under another feature's log or none), (b) a session's in-process builder agent, (c) a long quiet compile or test; count live builders by the tree's process cwd (as the session's check does) or by the pool's launched.jsonl plus an in-process agent's heartbeat; flow test of each case
      research: rendering
- [ ] T746 [kind: local/tooling] make task-time books the lane runner's headless run-list builders to no task (2026-12-17: SINCE=24h named builder minutes for 2 of 52 landed tasks, while ten sampled runner builders alone carried ~716 min in their per-worktree session transcripts ~/.claude/projects/-diagram--worktrees-bN/<session>.jsonl): attribute each headless builder session to its task from its brief's first line (BUILDER-BRIEF <feature> <task>) or the pool's launched.jsonl, and book its phases (checks, slot waits, review, hand-in, thinking) as the session's are; tested
      research: rendering
- [ ] T747 [kind: local/tooling] a session's own subagents have no stuck check, and the status line showed one as running 18 h after it completed (the GM, 2026-12-17 ~15:0xZ: 'I see that you have a spec amend subagent running ... running since yesterday afternoon, according to the status line ... Do we have anything that, like, checks for stuck subagents?' - ListAgents had it completed 18 h ago, only the T698 builder running): (1) find what draws that agent entry (the project's status segment, usage_cap.py's statusline, or Claude Code's own panel) and, if ours, drop an agent once its transcript records its end; (2) a stuck check for a session's in-process agents, as the runner has for its headless builders (transcript silent past a bound -> a line naming it, its last tool and minutes silent), surfaced by the watchdog; tested
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
