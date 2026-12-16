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
- `tasks/12-t621.md`
- `tasks/13-t620-to-t623.md`
- `tasks/15-t627-to-t629.md`
- `tasks/16-t630-to-t633.md`
- `tasks/17-t636.md`
- `tasks/18-t637.md`
- `tasks/19-t640.md`
- `tasks/20-t643.md`
- `tasks/21-t644-to-t645.md`
- `tasks/22-t648.md`
- `tasks/23-t646.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T641 [kind: local/tooling] staging's 477 task parts carry one GM ALSO clause (2026-12-16 ~16:2xZ, plan.md stubs: plan split into files, plan-review.json per task, unique task ids) appended to unrelated box and research lines: 34 in tasks.md, 7 in tasks/13, 6 in 14, 6 in 15, 8 in 16, 2 in 17 (counted 2026-12-16 by grep -c 'plan itself perhaps'), so make decide refuses each such task for GM words request.md lacks (477 T620 r576 met it and stripped T620's two lines) - keep the clause on the one task it was filed for, take it off the rest, record the GM's words in request.md, and find the writer that spread it (a filing or roll-over appending to every line), with a test
      research: rendering
- [ ] T649 [kind: local/tooling] a measurement class in the scheduling policy, ranked right after the showstoppers (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'measurement tasks rank right after showstoppers'): the order becomes owed lane repairs, [detection], [blocking], then class measurement (every KIND=measurement task and any box tagged [measurement]), then class perf by benefit, then class bugfix, then the features' forms; docs/settings/builder-policy.txt gains the 'class measurement note=<his words>' line (only his words set it) and rust/guard/shared/src/builder_queue/policy.rs ranks it; make builder-next, the runner and the pool-idle walk all ask the one ranked(); tested on a measurement task ranking above a [perf] and a [bugfix] task and below a [blocking] one - AND update the process decision it changes (its card, why and history) in the same change, or create one (the GM, 2026-12-16, RN-204)
      research: rendering
- [ ] T651 [perf] [kind: local/tooling] [benefit: 200 min/day, GUESS] a map-work switch, set OFF now (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'the map code switched off while the process work runs'): with map-work off, make builder-checks, the correctness tier and the lane gate skip compiling, linting and testing the map code (the engine's Rust crates - rust/phases, rust/mode_a and whichever of rust/browser, rust/embed are map-only -), and the map-only static checks, pool renders and render-sync; comment-only edits there still pass the house-style and citation checks; on restores everything as it was. FIRST measure which crates and checks are map-only and which shared code the process tooling depends on (nothing the tooling builds or runs is switched off), then the switch in docs/settings/switches.json with his words (make switches lists it), each skip naming it, with a test that a map-only change runs no map build or test while off; no reviewer note (his words) - CORRECTED 2026-12-16 ~18:1xZ: there is no Python engine (l7r/ and tests/ hold no .py; the engine is Rust since 444); the root CLAUDE.md's engine-code path list still names l7r/**/*.py - drop that stale path in the same change - AND (the GM, 2026-12-16 ~18:2xZ, specs/489.../request.md 'map code kept apart from the process tooling'): the measurement's map-only / process-only / shared split is written as its own section (each crate, module and check, and each place map and process code depend on each other) - the inventory for the process tooling's later extraction into its own project; nothing is moved or decoupled in this task
      research: rendering
- [ ] T652 [kind: local/tooling] the lane files two repairs for one take-main conflict: on 2026-12-16 r577 (staging-side) and r578 (develop-stall, 477 T476's 15-minute rule) both named origin/main 19b2472aa2's take, and r578's builder found nothing it could hand in or close (its report main-r578.md: it closes only when the tier promotes staging, which holds c5321af0b1) - one conflict files one repair; the develop-stall rule names the open staging-side repair instead of filing a second, with a test
      research: rendering
- [ ] T650 [kind: local/tooling] request.md lacks the GM's words that 477 T589's ALSO quotes (2026-12-16 ~16:2xZ 'won't that cause the same issue? ... should the plan itself perhaps be split into multiple files?' and ~16:3xZ 'do we need the task numbers if we have unique IDs?'), so make decide on T589 refuses its box (the quote rule, 451 T308); also the T589 amendments 8dff008b2a and ffc4cc7c7c appended that text to all 63 lines of tasks.md and its parts (stripped by repair r577) - append the GM's words verbatim to specs/477-lane-builder-followups/request.md, and find the amendment step that edited every line
      research: rendering
- [ ] T642 [perf] [kind: local/tooling] [benefit: 5 min/day, GUESS] lane's test runner::run::tests::fixup::a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end runs a stand-in gate of a real 'sleep 6' (rust/gate/crates/lane/src/runner/run/tests/fixup.rs:381) past stream::EVERY_S: 30.2 s alone at load 6-25, the workspace's second slowest test and the lane crate's long pole (477 T624, docs/records/measurements/2026-12-16/test-speed/); the lane crate ran 122 times at the correctness tier 2026-12-09..16 - make EVERY_S a seam the test sets to a fraction of a second so the pause it proves costs well under 1 s
      research: rendering
- [ ] T647 [perf] [kind: structural/tooling] [benefit: 40 min/day, docs/records/measurements/2026-12-16/test-speed/] A fast-unit-test tier (477 T624's proposal, docs/records/measurements/2026-12-16/test-speed/results.md): a test is fast when its serial time alone (libtest --report-time, --test-threads=1, load under 30) is under 100 ms - 6,538 of 9,507 Rust tests, 125 s or 4% of the 2,790 s serial sum - and the correctness tier (make rust-changed) runs the fast tests alone, each held to a 1 s ceiling in its parallel run (the measured contention: parallel/serial per-test p90 2.1x at load 12-29, 8.0x at load 50-100), a test over it reported by name, not failed; the 2,969 tests at >=100 ms (lane, land, task, checks' git-and-make worlds) move to validation (make land's gate); tooling: a measure subcommand under rust/gate/crates/measure/ that does what T624's run-binaries.sh and tests-tsv.sh did, and a per-test kind list the rustc crate reads (libtest name filters, as kept/readers.rs passes); GM decision owed first: what the tier gives up (a slow test's red is met at validation, by ejection, not at promotion)
      research: rendering
- [ ] T656 [kind: local/tooling] paperwork agents get their own lightweight worktree, so the coordinator never waits (the GM, 2026-12-16 ~18:4xZ: 'shouldn't the orchestrator's work be able to always move forward immediately if what we're doing is just, like, filing stuff ... Is this a procedural change that we should make?'): spec-cycle, spec-amend, the close-out workflow and the coming task-move run in the coordinator's tree by design (their briefs name TREE=/diagram/.worktrees/coordinator), so the session keeps out while they commit (a git lock collision and commits lost to a tree move on 2026-12-16) and filings, his words and reviewer notes wait - a make target makes a cache-less worktree off staging's tip for one paperwork dispatch (no cargo target, seconds to make), the dispatch's brief names it, it commits and files with make file-staged from there, the tree is removed when it reports; the worktree guards admit it (session-made, paperwork-only, named for its dispatch); measured: the session's waits for its tree before and after
      research: rendering
- [ ] T657 [kind: local/tooling] an arbiter ask naming no feature is recorded in the newest feature, not the one it concerns: on 2026-12-16 the session's asks about 477's repairs (ask:r576-land-from-ref, ask:r576-apply-plan-conflict, ask:r576-moot-after-apply, ask:r578-duplicate, ask:r578-moot, ask:r576-t653-deadlock) were recorded in specs/490-task-procedures-by-kind-2/arbiter.jsonl - a feature with no spec then - which tied every later filing to 490's spec (held back until it was FAITHFUL) - make arbiter-ask takes F= (or reads the feature from the repair, task or trigger its WHY names) and refuses an ask it cannot place, naming F=; the misfiled rows copied to 477's arbiter.jsonl
      research: rendering
- [ ] T658 [kind: local/tooling] a git pre-commit hook that formats every commit's staged Rust files (the GM, 2026-12-16 ~19:1xZ, on cargo fmt: 'basically on every commit, and certainly like not in a way where we have to remember to run it'): today the formatter is only checked (make static, the lane gate) and applied by make lint-fix in fix-ups, so an unformatted edit reaches the lane as a red batch and a fix-up round, and no pre-commit hook is set - (1) measure first, from the lane's attempt logs since 2026-12-09: how many batch reds and fix-up rounds were formatting-only, and their minutes; (2) the hook (core.hooksPath set for every worktree by the setup and builder-tree scripts) formats the staged .rs files alone with each crate's edition and re-stages them, in milliseconds, for builders, the session, file-staged's replays and the lane's commits alike; (3) make format's check over the workspace once, one formatting commit if anything is unformatted; (4) its process decision recorded or updated; tested
      research: rendering
- [ ] T659 [kind: local/tooling] the scheduling policy ranks perf work by measured saving per effort, not saving alone (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'big savings for little effort first, on principle'): a [perf] line carries its effort beside its benefit ([effort: <n> builder-hours, <source>]), the policy orders the perf class by benefit per effort, an unestimated effort after every estimated one; a measurement task's report prices each lever's saving and effort, and a lever with a big saving for small effort is filed at once and ranked right after the measurement class; update BUILDER_SCHEDULING_POLICY's card, why and history in the same change (RN-204); tested
      research: rendering
- [ ] T660 [kind: local/tooling] tests/hooks/test-l7r-guard.sh:379 'a ceiling under the call's limit: the call's limit stands' is load-timed: its fake build of SLOW_SECS=1 took 7.4 s against L7R_GUARD_BUILD_SECS=5 in lane-555's gate (2026-12-16 19:07Z, /diagram/.git/l7r-hooks-failed/20261216T190716.878239918Z-l7r-guard.sh-p1109578.log), so the call returned v26 not v27 and hooks-test went red on no code change - hold the build on an event (the HOLD file the 474 T49 cases use) in place of the wall-clock margin, with the case run under load
      research: rendering
- [ ] T662 [kind: local/tooling] a repair's round-cap trigger reuses its archived task's key, so the plan review demands a ruling the arbiter dispatch refuses as already ruled (r580's builder, 2026-12-16, report /diagram/.git/l7r-reports/485-T176-r580.md): the repair heading's round-3 trigger is #T176@3, the same key the archived T176 was ruled on; key a repair's round trigger by its repair (r<n>) so it gets its own ruling, and either make handle.rs's round-arbiter branch (rust/guard/shared/src/checks/handle.rs:392-406) read the FREEZE_OK escape the refusal names or drop it from the message; the builder passed with ARBITER_OK, which the fix makes unnecessary; flow test of a repair reaching round 3 of a task already ruled at 3
      research: rendering
- [ ] T663 [kind: local/tooling] a builder resuming a hand-in whose base dropped one of its changes has no way to say drop it except MOVED= or RULED= (r580's builder removed the hand-in's scratch ref and state files by hand twice, 2026-12-16, report /diagram/.git/l7r-reports/485-T176-r580.md): builder-done's resume names a change the new base no longer holds and offers DROP=<sha> (recorded, the change named in the hand-in's report), so no builder edits the hand-in's state by hand; tested
      research: rendering
- [ ] T661 [measurement] [kind: speed/tooling] workspace opt-level 0 (dependencies kept at 2 via [profile.dev.package."*"]) trialled over the whole process workspace (map crates off): 477 T655 measured a clean test build of l7r_shared, l7r_guard and l7r_gate_reviews 1,149 s to 414 s (-64%, unit time -79%) and their tests 31 s to 53-61 s (about 2x), with no gain on a comment-edit incremental rebuild (docs/records/measurements/2026-12-16/rust-compile-time/results.md); measure the lane, land and task suites (752, 630, 218 s serial in 477 T624) at 0 against 2, and a signature edit of l7r_shared rebuilt warm, before rust/Cargo.toml's [profile.dev] opt-level moves
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
