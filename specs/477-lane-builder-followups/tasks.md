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
- [ ] T661 [measurement] [kind: speed/tooling] workspace opt-level 0 (dependencies kept at 2 via [profile.dev.package."*"]) trialled over the whole process workspace (map crates off): 477 T655 measured a clean test build of l7r_shared, l7r_guard and l7r_gate_reviews 1,149 s to 414 s (-64%, unit time -79%) and their tests 31 s to 53-61 s (about 2x), with no gain on a comment-edit incremental rebuild (docs/records/measurements/2026-12-16/rust-compile-time/results.md); measure the lane, land and task suites (752, 630, 218 s serial in 477 T624) at 0 against 2, and a signature edit of l7r_shared rebuilt warm, before rust/Cargo.toml's [profile.dev] opt-level moves
      research: rendering
- [ ] T664 [measurement] [kind: local/tooling] each workspace crate's peak compile memory, the part of 477 T655 its builder did not measure (briefed at 18:28Z, before the GM's 19:2xZ memory words; its report /diagram/.git/l7r-reports/477-T655.md has no peak RSS): one crate at a time at -j 1 (fits beside the builders), each crate's rustc peak RSS (/usr/bin/time -v) at opt-level 2 and 0, ranked, with each crate's LOC and dependents; which crates a split would lower the per-rustc peak for, and what each split would cost; the GM: 'saving RAM is our biggest bottleneck ... break up crates into smaller crates' may be bigger than it seemed (specs/491-fast-tests/request.md); measured, nothing changed
      research: rendering
- [ ] T665 [kind: local/tooling] the git pre-commit hook T658 measured first (docs/records/measurements/2026-12-16/477-t658-format-reds/record.md: 0 formatting-only lane reds or fix-up rounds in 7 days, 1 format red of 160 gate runs from a commit made by hand past make builder-done, 180 builder edits rewritten by builder-checks, 209 hand make format runs): core.hooksPath set for every worktree by the setup and builder-tree scripts, the hook formatting the staged .rs files alone with each crate's edition and re-staging them in milliseconds, for builders, the session, file-staged's replays and the lane's commits; make format's check over the workspace once, one formatting commit if anything is unformatted; its process decision recorded; tested - the gate's rust format --check kept (docs/process/audits/format-check-kept.md)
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
- [x] T687 [kind: local/tooling] rust/gate's test tests::the_lane_is_a_subcommand (gate/src/lib.rs:486) asserts the live lane status opens 'lane: ', red whenever a detection task is open: lane status now prints a 'detection: 1 open ...' line first (477 T626; seen 2026-12-17 with 477 T684 open, in 477 T677's builder-checks test --dependents); read past the detection line or assert on a fixture Withdrawn 2026-12-17: already built - fd9b51e678 (477 T676): the_lane_is_a_subcommand asserts any line opens 'lane: ', past the detection line; on develop and staging
      research: rendering
- [ ] T689 [kind: local/tooling] the correctness tier's and lane gate's builds run with more compile jobs in the reserved slot (measured 2026-12-17 ~03:4xZ, 32 tier snapshots check-2950..2981: code-changing promotions 13-52 min, compile 76% of their time, slot-wait 0% median, tests 3%, hooks 3%; check-2981 after T676 31.4 min, ~25 in rust-changed): T628 caps every build at -j 3 (its report: cold builds ~2.3x as long) and the tier's are on everyone's critical path - the reserved slot's builds take L7R_BUILD_JOBS_CRITICAL jobs (a knob, start at 8) with their memory judged against T664's per-crate peaks and memguard's line; measured as the tier's compile minutes per code-changing snapshot before and after; RN-205's knob list names it; tested - AND the develop tool refresh (scripts/hooks/lib/tool-source.sh refresh: cargo build --profile tool of l7r_gate and l7r_guard after each develop move) is on the critical path too: at ~03:31Z the lane's runner held its batch 6+ minutes on the tools lock while that refresh compiled at -j 3 (3 hand-ins waiting, main unmoved 32 min) - it takes the critical jobs as well, and the measurement reports refresh minutes per develop move and the lane minutes spent waiting on it
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
