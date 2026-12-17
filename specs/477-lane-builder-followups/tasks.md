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
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T663 [kind: local/tooling] a builder resuming a hand-in whose base dropped one of its changes has no way to say drop it except MOVED= or RULED= (r580's builder removed the hand-in's scratch ref and state files by hand twice, 2026-12-16, report /diagram/.git/l7r-reports/485-T176-r580.md): builder-done's resume names a change the new base no longer holds and offers DROP=<sha> (recorded, the change named in the hand-in's report), so no builder edits the hand-in's state by hand; tested
      research: rendering
- [ ] T664 [measurement] [kind: local/tooling] each workspace crate's peak compile memory, the part of 477 T655 its builder did not measure (briefed at 18:28Z, before the GM's 19:2xZ memory words; its report /diagram/.git/l7r-reports/477-T655.md has no peak RSS): one crate at a time at -j 1 (fits beside the builders), each crate's rustc peak RSS (/usr/bin/time -v) at opt-level 2 and 0, ranked, with each crate's LOC and dependents; which crates a split would lower the per-rustc peak for, and what each split would cost; the GM: 'saving RAM is our biggest bottleneck ... break up crates into smaller crates' may be bigger than it seemed (specs/491-fast-tests/request.md); measured, nothing changed
      research: rendering
- [ ] T666 [kind: local/tooling] 477 T655's hand-in 5ff15bc9a3 deleted open T652's plan sections (28 lines of plan/113-t651-to-t652.md) while archiving T655: find whether the archive/rollover or the builder dropped them, and make the hand-in refuse a delta removing an open task's section, with a test
      research: rendering
- [ ] T667 [kind: local/tooling] since 477 T644 no landing-batch eject writes a built-on-refused 'at eject' line (rust/gate/crates/lane/src/runner/run/snapshot/red.rs: built_on_refused removed with the staging revert), so hand_ins_built_on answers only older lines - decide whether a held-out, fixed-on-top change should still tell trees started on it, else retire hand_ins_built_on and BUILT_ON_REFUSED with their test
      research: rendering
- [ ] T668 [kind: speed/tooling] 477 T628's slot -j measured after a day landed: the shared slice's p99 and max and the machine's rustc peaks (mem-samples.jsonl) against T621's 37.8 h (p99 7.94 GiB under 10 rustc; 19 rustc / 9.05 GiB at 2026-12-16T14:22:52Z), and the cover-build, test-build and tool-build Phase-line medians and make task-time's compile plus slot-wait minutes before and after - a cold rustc-crate build cost 2.2-2.4x at -j 3 (docs/records/measurements/2026-12-16/477-t628-jobs/results.md); moves L7R_BUILD_JOBS / _ROOM / _SMALL (rust/gate/crates/rustc/src/rustc/slot/jobs.rs)
      research: rendering
- [ ] T669 [kind: mechanism/tooling] the correctness tier's revive waits on the retired memory line: rust/gate/crates/lane/src/runner/check/revive.rs restarts a killed tier runner only under memuse handout_line less memuse::reserve, the instant reading 477 T631 retired from the handout (a reading's next 5 min rose up to 6.02 GiB, 477 T621); restart it on its supervisor's own rules and retire REFUSE_FRAC, handout_line and reserve with it
      research: rendering
- [ ] T670 [kind: local/tooling] the stall watchdog still reads memory-refused lines no handout writes since 477 T631: rust/gate/crates/lane/src/watchdog/stall.rs memory() and MEMORY_S, Lane.memory and its tests in stall/tests.rs - remove them
      research: rendering
- [ ] T671 [kind: docs/tooling] 477 T631's after: throughput (hand-ins a day), memguard kills and the cap's stalls (count-refused) over a window of days once the memory gate's retirement is on every tree, by docs/records/measurements/2026-12-16/477-t631-memory-gate/before.py against its before.txt (memory refusals 105 in 7 days, 60 on 12-16; memguard kills 7 on 12-16)
      research: rendering
- [ ] T678 [kind: local/tooling] a builder-side coverage run over the crates its delta changed (make builder-checks, or the hand-in): 28 of 35 first-attempt reds 2026-12-14..17 were cover reds, every one in a crate the batch changed, none run by any builder (451 T308/T381); lane-559's lay in a file outside its diff (snapshot.rs, T644's removed tests), so a delta-file cover would miss it; priced at the lane's warm cover test runs 2-187 s a crate (lane 74, land 48, reviews 187) plus an instrumented build of 1-9 crates, 0.96 GiB a span (T621); measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md) - RELEASED by the session 2026-12-17 (T672: 28 of 35 first-attempt reds were coverage in a changed crate, a fix-up round 15-40 lane minutes against 31-187 s of warm cover per crate; the GM, 2026-12-17: he took builders to run 'a more limited form of coverage'): it amends 451 T381's no-coverage rule - update that decision's card, why and history in the same change (RN-204), with the memory of an instrumented build judged against T664
      research: rendering
- [ ] T679 [kind: local/tooling] tests' poll-until-deadline loops leave their sleep body unreached when the awaited thing is already done, a coverage red by timing: heartbeat/tests.rs 339-342, silent/tests.rs 33-36 (lane-481), pool_idle_hooks/starting/tests.rs 178-181 (lane-513) and 130-131 (lane-527); one shared wait-until helper covered by its own test, the loops replaced; measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md)
      research: rendering
- [ ] T680 [kind: local/tooling] the pedantic lints the lane's lint-fix leaves and a rule could end: format_push_string (5 sites) and format_collect (3) rewritten by a rule in make lint-fix (write! into the String), similar_names (4) and case_sensitive_file_extension_comparisons (3) allowed in rust/Cargo.toml's workspace lints or kept, the session's choice; 15 of 46 distinct sites left after lint-fix 2026-12-14..17; measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md)
      research: rendering
- [ ] T681 [kind: local/tooling] builder-tree's keep ref for a tree's uncommitted work is an invalid git ref name, so the work is not pinned (2026-12-17 ~02:2xZ, make builder-tree T=T677 F=477 on b1: 'not pinned: git update-ref exited exit status: 128: fatal: update_ref failed for ref refs/l7r/keep/485-485:T137-477:T611-485:T143-...'): the ref joins task keys with ':' (and repeats the feature), which git refuses; build it from a sanitized form (feature-T<n>, '-' joined, no ':'), test that a tree held by several tasks' leftover work is pinned and named, and say the pinned ref in the refusal so a DISCARD is reversible
      research: rendering
- [ ] T673 [perf] [kind: local/tooling] [benefit: 0.75 min/day, 477 T648] the user-level Stop entries' share of the one-second Stop budget (477 T648, the GM 2026-12-16): ~/.claude/hooks/tab-title.sh stop starts two Pythons (0.05-0.08 s its first alone, dry run, load ~10) and issue_watch.py hook stop one (0.11-0.18 s, load ~10), measured 2026-12-16 by hand (/usr/bin/time, 3 runs), ~0.27 s with wakeup-guard's 0.045 s, against the project guard's 0.32-0.35 s (stop-timing.tsv's coordinator Stops 00:44-00:51Z); stand each aside in shell before Python where it has nothing to do (as T627 did wakeup-guard), and record each entry's seconds a turn beside the guard's (all) row - user-level files, so the GM's leave to change them is asked first
      research: rendering
- [ ] T674 [perf] [kind: speed/tooling] [benefit: 0.3 min/day, 477 T648] escalation-hooks' Stop pays its patterns' first builds each turn end: 0.126 s its first Stop in a process against 0.025 s after (an in-process probe on the coordinator's transcript, 2026-12-16, load ~10), its rows 0.15-0.28 s on the coordinator's Stops (stop-timing.tsv 00:37-00:51Z, parts filter/kept/promise/turn/detect timed since 477 T648); build only the patterns a text can match (shared::regex::Lazy, 451 T97) - rust/guard/src/guards/escalation_hooks.rs, escalation_hooks/promise.rs
      research: rendering
- [ ] T675 [perf] [kind: speed/tooling] [benefit: 0.3 min/day, 477 T648] pool-idle-hooks' Stop part queue (judge_in: the pool rule's run list, queue and pool reads) takes 0.10-0.13 s of its 0.14-0.19 s on every coordinator Stop (stop-timing.tsv pool-idle-hooks/queue rows, 2026-12-17T00:37-00:51Z, load ~10-13): name its reads by parts and cut the slowest, rust/guard/src/guards/pool_idle_hooks.rs (477 T648's budget)
      research: rendering
- [ ] T684 [detection] [kind: local/tooling] a plan review's round 3 deadlocks: the Agent dispatch of spec-fidelity for 477 T648 round 3 is refused 'a tripwire is owed its ruling first' while the round-arbiter dispatch for the same trigger is refused 'already ruled' - the ruling (accept, 2026-12-17T02:17:28Z) stands only in the coordinator's tree's uncommitted specs/477-lane-builder-followups/arbiter.jsonl, and copied into the builder's tree it still did not clear the dispatch guard; the tick then refuses the hand-in for no current CLEAR review (the section revised after round 2's BLOCKED as round 2's fix said). Observed 2026-12-17 ~02:30Z, method: the three refusals by hand, tree b4. Also: that ruling's reasons read one CLEAR round in its bundle where rounds 1 and 2 were BLOCKED (/tmp/sfv-477-T648, /tmp/sfr-477-T648 verdicts)
      research: rendering
- [ ] T682 [measurement] [kind: local/tooling] 477 T676's critical build slot measured: the correctness tier's slot-wait minutes per snapshot (make task-time's waiting on a build slot, the check-<n> attempts' slot-wait Phase lines) over a working window before 2026-12-17 and after T676 lands, and the shared slice's anon peak with the critical slot held (holds.jsonl slot critical beside the memory samples) against 477 T621's p99 9.09 GiB at 10-14 rustc and memguard's ~9.3 kill, judged with T664's per-crate peaks; L7R_BUILD_SLOTS_CRITICAL=0 backs it out (rust/gate/crates/rustc/src/rustc/slot/critical.rs)
      research: rendering
- [ ] T683 [kind: mechanism/tooling] 477 T676's remaining steps, should T682 still show tier or lane-gate slot waits past the critical slot: waiters served by priority (tier and lane gate, then a builder's own build, then a tool rebuild, a pre-warm last; a pre-warm yielding at once while a critical build waits), the wait line naming the order, and jobs by priority (L7R_BUILD_JOBS per priority against T664's per-crate memory) - rust/gate/crates/rustc/src/rustc/slot.rs, prewarm.rs, scripts/hooks/lib/build-slot.sh
      research: rendering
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
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
