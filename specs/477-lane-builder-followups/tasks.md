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
- [ ] T649 [kind: local/tooling] a measurement class in the scheduling policy, ranked right after the showstoppers (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'measurement tasks rank right after showstoppers'): the order becomes owed lane repairs, [detection], [blocking], then class measurement (every KIND=measurement task and any box tagged [measurement]), then class perf by benefit, then class bugfix, then the features' forms; docs/settings/builder-policy.txt gains the 'class measurement note=<his words>' line (only his words set it) and rust/guard/shared/src/builder_queue/policy.rs ranks it; make builder-next, the runner and the pool-idle walk all ask the one ranked(); tested on a measurement task ranking above a [perf] and a [bugfix] task and below a [blocking] one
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
- [ ] T653 [detection] [kind: local/tooling] the round arbiter's tooling fix for ask:r576-cannot-tick: an ejected task's repair cannot hand in - make builder-next names 'make builder-brief T=T620 F=477 KIND=fix REPAIR=r576', which holds the tree as the ejected task, so builder-done T=T620 F=477 hits the eject refusal ('ticked only by its repair r576's hand-in landing') and T=r576 F=main finds 'holds no pool tree' (4 refused hand-ins, the correctness tier frozen 16:19Z onward) - a hand-in from a tree whose last brief names REPAIR=r<n> is that repair's hand-in, and both refusals print the exact commands that land the repair from where its work is held; its test: an ejected task's repair built in a tree held as the task hands in and ticks the task; then hand r576 in (work at refs/l7r/hand-in/477-T620) - AND the round arbiter's tooling fix of ask:r576-moot-after-apply: make repair-moot takes a repair that carries an arbiter ruling when a commit on staging or main names the repair and cites the ruling it answers (as f33eaec548 does for r576); its test; then make repair-moot R=r576 closes it - r576's work already stands on staging, its moot refused at 18:0xZ, the correctness tier frozen on it since 16:19Z
      research: rendering
- [ ] T655 [measurement] [kind: local/tooling] Rust compile time, measured before any change (external suggestions the GM passed along, 2026-12-16, specs/489-lane-builder-followups-2/request.md - suggestions, not directives): (1) baselines - a clean workspace build and a test --no-run with cargo --timings (total wall, the 10 slowest crates, the critical path and any long linear chain), and two incremental rebuilds (a leaf tooling crate, a low-level shared crate); (2) [profile.dev] opt-level = 2 on the workspace's own crates (dependencies kept at 2 via [profile.dev.package."*"]) against 0 and 1 - builder-checks compile minutes and the test suites' run time each, with the map-work switch's crates excluded; (3) a timed trial of the latest stable toolchain against 1.87 (build and test minutes, the new lints' count); (4) the 2 build.rs files' rerun directives. Report each lever's measured saving against its cost; change nothing
      research: rendering
- [ ] T656 [kind: local/tooling] paperwork agents get their own lightweight worktree, so the coordinator never waits (the GM, 2026-12-16 ~18:4xZ: 'shouldn't the orchestrator's work be able to always move forward immediately if what we're doing is just, like, filing stuff ... Is this a procedural change that we should make?'): spec-cycle, spec-amend, the close-out workflow and the coming task-move run in the coordinator's tree by design (their briefs name TREE=/diagram/.worktrees/coordinator), so the session keeps out while they commit (a git lock collision and commits lost to a tree move on 2026-12-16) and filings, his words and reviewer notes wait - a make target makes a cache-less worktree off staging's tip for one paperwork dispatch (no cargo target, seconds to make), the dispatch's brief names it, it commits and files with make file-staged from there, the tree is removed when it reports; the worktree guards admit it (session-made, paperwork-only, named for its dispatch); measured: the session's waits for its tree before and after
      research: rendering
- [ ] T657 [kind: local/tooling] an arbiter ask naming no feature is recorded in the newest feature, not the one it concerns: on 2026-12-16 the session's asks about 477's repairs (ask:r576-land-from-ref, ask:r576-apply-plan-conflict, ask:r576-moot-after-apply, ask:r578-duplicate, ask:r578-moot, ask:r576-t653-deadlock) were recorded in specs/490-task-procedures-by-kind-2/arbiter.jsonl - a feature with no spec then - which tied every later filing to 490's spec (held back until it was FAITHFUL) - make arbiter-ask takes F= (or reads the feature from the repair, task or trigger its WHY names) and refuses an ask it cannot place, naming F=; the misfiled rows copied to 477's arbiter.jsonl
      research: rendering
- [ ] T658 [kind: local/tooling] a git pre-commit hook that formats every commit's staged Rust files (the GM, 2026-12-16 ~19:1xZ, on cargo fmt: 'basically on every commit, and certainly like not in a way where we have to remember to run it'): today the formatter is only checked (make static, the lane gate) and applied by make lint-fix in fix-ups, so an unformatted edit reaches the lane as a red batch and a fix-up round, and no pre-commit hook is set - (1) measure first, from the lane's attempt logs since 2026-12-09: how many batch reds and fix-up rounds were formatting-only, and their minutes; (2) the hook (core.hooksPath set for every worktree by the setup and builder-tree scripts) formats the staged .rs files alone with each crate's edition and re-stages them, in milliseconds, for builders, the session, file-staged's replays and the lane's commits alike; (3) make format's check over the workspace once, one formatting commit if anything is unformatted; (4) its process decision recorded or updated; tested
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
