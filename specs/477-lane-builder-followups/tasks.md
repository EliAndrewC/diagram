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
- `tasks/22-t648.md`
- `tasks/23-t646.md`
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
- [ ] T676 [kind: local/tooling] build slots by priority, the correctness tier and the lane gate first (2026-12-17 ~01:2xZ, the GM: 'Why have we been promoting since 7:45 ?!?! That's nearly 45 minutes!!!'): check-2974's rust test build waited 8+ minutes and more for a slot (/diagram/.git/l7r-lane/attempts/check-2974.log) while the 2 slots T628 left were held by the lane's land build and by a builder tree's speculative pre-warm (cargo test --no-run) and tool-profile rebuilds; a slot's waiters are served tier and lane gate first, then a builder's own build, then a tool rebuild, a pre-warm last - and a pre-warm never takes a slot while a tier or lane build waits (it yields at once, killed or not started); the wait line names the order; measured before and after as the tier's slot-wait minutes per snapshot; tested - AND jobs by priority: T628 caps every build at -j 3 (its report: cold builds about 2.3x as long), and check-2974 then compiled the guard's tests 6+ minutes at that cap - the tier's and the lane gate's builds, on the critical path, take more jobs (L7R_BUILD_JOBS per priority, the memory a build's jobs add measured from T664), a builder's fewer - FIRST STEP (the GM, 2026-12-17 ~01:4xZ: 'Can we reserve a builder slot for the promotion queue?'): one reserved wide slot, beside L7R_BUILD_SLOTS's two (rust/gate/crates/rustc/src/rustc/slot.rs, next to its SMALL and ROOM lanes), that only the correctness tier's and the lane gate's builds take (a knob, L7R_BUILD_SLOTS_CRITICAL, one; told apart the way the tier and gate runners already mark their calls, L7R_GATE_TOOLS or their own) - never a builder, pre-warm or tool rebuild; then the ordering and jobs above if the measurement still shows waits; its memory (a third compile at once) judged against T664's per-crate peaks and the memguard line, and recorded as a knob for RN-205
      research: rendering
- [ ] T677 [kind: local/tooling] a builder-side function-length check (the 100-line bar clippy's too_many_lines holds, no compile) over the delta's changed fns in make builder-checks: too_many_lines was left after the lane's lint-fix in 10 of 30 first-attempt lint reds 2026-12-14..17 (lane-484 485 490 531 534 539 542 559 560 562), 101-157 lines, the only lint left in 6; measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md)
      research: rendering
- [ ] T678 [kind: local/tooling] a builder-side coverage run over the crates its delta changed (make builder-checks, or the hand-in): 28 of 35 first-attempt reds 2026-12-14..17 were cover reds, every one in a crate the batch changed, none run by any builder (451 T308/T381); lane-559's lay in a file outside its diff (snapshot.rs, T644's removed tests), so a delta-file cover would miss it; priced at the lane's warm cover test runs 2-187 s a crate (lane 74, land 48, reviews 187) plus an instrumented build of 1-9 crates, 0.96 GiB a span (T621); measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md) - RELEASED by the session 2026-12-17 (T672: 28 of 35 first-attempt reds were coverage in a changed crate, a fix-up round 15-40 lane minutes against 31-187 s of warm cover per crate; the GM, 2026-12-17: he took builders to run 'a more limited form of coverage'): it amends 451 T381's no-coverage rule - update that decision's card, why and history in the same change (RN-204), with the memory of an instrumented build judged against T664
      research: rendering
- [ ] T679 [kind: local/tooling] tests' poll-until-deadline loops leave their sleep body unreached when the awaited thing is already done, a coverage red by timing: heartbeat/tests.rs 339-342, silent/tests.rs 33-36 (lane-481), pool_idle_hooks/starting/tests.rs 178-181 (lane-513) and 130-131 (lane-527); one shared wait-until helper covered by its own test, the loops replaced; measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md)
      research: rendering
- [ ] T680 [kind: local/tooling] the pedantic lints the lane's lint-fix leaves and a rule could end: format_push_string (5 sites) and format_collect (3) rewritten by a rule in make lint-fix (write! into the String), similar_names (4) and case_sensitive_file_extension_comparisons (3) allowed in rust/Cargo.toml's workspace lints or kept, the session's choice; 15 of 46 distinct sites left after lint-fix 2026-12-14..17; measured by 477 T672 (docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md)
      research: rendering
- [ ] T681 [kind: local/tooling] builder-tree's keep ref for a tree's uncommitted work is an invalid git ref name, so the work is not pinned (2026-12-17 ~02:2xZ, make builder-tree T=T677 F=477 on b1: 'not pinned: git update-ref exited exit status: 128: fatal: update_ref failed for ref refs/l7r/keep/485-485:T137-477:T611-485:T143-...'): the ref joins task keys with ':' (and repeats the feature), which git refuses; build it from a sanitized form (feature-T<n>, '-' joined, no ':'), test that a tree held by several tasks' leftover work is pinned and named, and say the pinned ref in the refusal so a DISCARD is reversible
      research: rendering
- [ ] T685 [kind: local/tooling] the lane gate's builds share T676's reserved build slot with the correctness tier (T676's builder asked whether the landing gate gets one too; the session's ruling 2026-12-17 ~03:0xZ: a second reserved slot would allow 4 compiles at once, and memguard killed a 1.1 GB rustc at 3 compiles and 6 builders, ~02:50Z - so the gate shares the one reserved slot, no added memory): the lane runner's gate builds take the reserved slot when it is free, else a shared slot, tier and gate served in arrival order; the wait line names it; measured as the gate's slot-wait minutes per batch before and after; RN-205's knob list names it; tested
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
