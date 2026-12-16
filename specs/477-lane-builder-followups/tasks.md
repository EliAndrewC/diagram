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
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T646 [detection] [kind: local/tooling] a lane attempt whose runner died is never ended by the lane (477 T625's first half, left by its arbiter fix): memguard killed lane-551's runner at 2026-12-16 14:24Z, its gate ended red 14:53Z with no run line written, the batch deadlocked until make lane-end at 15:18Z - the restarted runner adopts an orphaned attempt (its attempt log ended, the pid that started it gone: the last lane start line before the attempt's lines): reads its result from the attempt log and writes the run line itself, or re-runs the gate; in rust/gate/crates/lane/src/runner/; with a test that kills the runner mid-gate. T625 (later.rs running()) only stopped the fix-up hand-in waiting on it
      research: rendering
- [ ] T640 [perf] [kind: local/tooling] [benefit: 60 min/day, GUESS] make queue takes 37-46 s and make builder-next 76 s (measured 2026-12-16 at load ~36 on 22 cores; user time 20 s for 477, 19 s for 483, so not the feature's size) - both run on the session's and the runner's every scheduling decision and feed the Stop hooks - profile where the time goes (whole-tree reads of every feature's tasks and queues, git calls per task) and bring each under 2 s, measured before and after
      research: rendering
- [ ] T643 [kind: local/tooling] a lane repair whose hand-in the feature's open arbiter tooling fix refuses is re-briefed in a loop: repair r576 (477 T620) was briefed 3 times on 2026-12-16 (16:28, 16:48, 17:0x), each run building nothing new and refused at the tick for 477's open fix ask:lane-551-dead-attempt (477 T625), while T625 itself got no tree (the stepped builder count 2, the trees held by 477 builders whose hand-ins the same rule refuses) and make pool-hold does not hold a repair - a repair (and a task) whose hand-in an open arbiter tooling fix would refuse is not briefed until that fix is built, and the fix's task is briefed past the builder count as a repair is, with a test
      research: rendering
- [ ] T644 [kind: local/tooling] an eject of a change develop already holds freezes the correctness tier until a repair re-lands it: twice on 2026-12-16 (485 T141 at ~07:4xZ, 477 T620 at ~14:4xZ) the lane ejected a hand-in whose change develop had already taken; staging's revert then made every tier snapshot red in reverts-develop ('reverts on staging what develop holds'), the tier froze (T620's: 16:19Z onward) and promotion waited on the repair (r565, r576), which itself waited on trees and rules - measure how often since 2026-12-01, then change the design so an eject never reverts on staging what develop holds: the lane fixes the red on top (an integrate repair at staging's tip) instead of reverting, or the eject's revert is skipped where develop already holds the change; with a test on T620's shape
      research: rendering
- [ ] T648 [perf] [kind: local/tooling] [benefit: 40 min/day, GUESS] the Stop's non-LLM work under ONE SECOND in total, every turn (the GM, 2026-12-16, request.md 'the Stop hooks under one second'): after 477 T627 (per-check timing, its budget from a quiet machine) the Stop still ran 4.6 s median over 15 turns (max 9.9 s); the budget is fixed at 1 s for all Stop entries together (the project guard and the user-level hooks), enforced by the guard's tests and reported per turn; any Stop check that dispatches an LLM (none does today) has its own separate budget - from T627's per-check timings, remove, defer (to the watchdog, the hourly check or an async hook) or rewrite each check until the sum fits, under today's load as well as a quiet machine, measured before and after
      research: rendering
- [ ] T649 [kind: local/tooling] a measurement class in the scheduling policy, ranked right after the showstoppers (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'measurement tasks rank right after showstoppers'): the order becomes owed lane repairs, [detection], [blocking], then class measurement (every KIND=measurement task and any box tagged [measurement]), then class perf by benefit, then class bugfix, then the features' forms; docs/settings/builder-policy.txt gains the 'class measurement note=<his words>' line (only his words set it) and rust/guard/shared/src/builder_queue/policy.rs ranks it; make builder-next, the runner and the pool-idle walk all ask the one ranked(); tested on a measurement task ranking above a [perf] and a [bugfix] task and below a [blocking] one
      research: rendering
- [ ] T651 [perf] [kind: local/tooling] [benefit: 200 min/day, GUESS] a map-work switch, set OFF now (the GM, 2026-12-16, specs/489-lane-builder-followups-2/request.md 'the map code switched off while the process work runs'): with map-work off, make builder-checks, the correctness tier and the lane gate skip compiling, linting and testing the map code (the engine's Rust crates - rust/phases, rust/mode_a and whichever of rust/browser, rust/embed are map-only -), and the map-only static checks, pool renders and render-sync; comment-only edits there still pass the house-style and citation checks; on restores everything as it was. FIRST measure which crates and checks are map-only and which shared code the process tooling depends on (nothing the tooling builds or runs is switched off), then the switch in docs/settings/switches.json with his words (make switches lists it), each skip naming it, with a test that a map-only change runs no map build or test while off; no reviewer note (his words) - CORRECTED 2026-12-16 ~18:1xZ: there is no Python engine (l7r/ and tests/ hold no .py; the engine is Rust since 444); the root CLAUDE.md's engine-code path list still names l7r/**/*.py - drop that stale path in the same change - AND (the GM, 2026-12-16 ~18:2xZ, specs/489.../request.md 'map code kept apart from the process tooling'): the measurement's map-only / process-only / shared split is written as its own section (each crate, module and check, and each place map and process code depend on each other) - the inventory for the process tooling's later extraction into its own project; nothing is moved or decoupled in this task
      research: rendering
- [ ] T652 [kind: local/tooling] the lane files two repairs for one take-main conflict: on 2026-12-16 r577 (staging-side) and r578 (develop-stall, 477 T476's 15-minute rule) both named origin/main 19b2472aa2's take, and r578's builder found nothing it could hand in or close (its report main-r578.md: it closes only when the tier promotes staging, which holds c5321af0b1) - one conflict files one repair; the develop-stall rule names the open staging-side repair instead of filing a second, with a test
      research: rendering
- [ ] T650 [kind: local/tooling] request.md lacks the GM's words that 477 T589's ALSO quotes (2026-12-16 ~16:2xZ 'won't that cause the same issue? ... should the plan itself perhaps be split into multiple files?' and ~16:3xZ 'do we need the task numbers if we have unique IDs?'), so make decide on T589 refuses its box (the quote rule, 451 T308); also the T589 amendments 8dff008b2a and ffc4cc7c7c appended that text to all 63 lines of tasks.md and its parts (stripped by repair r577) - append the GM's words verbatim to specs/477-lane-builder-followups/request.md, and find the amendment step that edited every line
      research: rendering
- [ ] T635 [perf] [kind: local/tooling] [benefit: 66 min/day, docs/records/measurements/2026-12-16/test-speed/] reviews' test wait_reply::tests::a_resumed_agents_earlier_reply_is_owed_until_a_new_one_follows_it waits out the real 160 s WAIT three times (cli() at rust/gate/crates/reviews/src/reviews/wait_reply/tests.rs:249, WAIT in wait_reply.rs:24): 480 s of the crate's 481 s run (477 T624, docs/records/measurements/2026-12-16/test-speed/); at the correctness tier the reviews crate ran 94 times 2026-12-09..16, 31,110 s of the 52,136 s test-step wall (60%), p50 486 s - call await_new_reply with a short wait and step as the crate's other owed cases do (lines 119/124), and pin the test under 1 s
      research: rendering
- [ ] T642 [perf] [kind: local/tooling] [benefit: 5 min/day, GUESS] lane's test runner::run::tests::fixup::a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end runs a stand-in gate of a real 'sleep 6' (rust/gate/crates/lane/src/runner/run/tests/fixup.rs:381) past stream::EVERY_S: 30.2 s alone at load 6-25, the workspace's second slowest test and the lane crate's long pole (477 T624, docs/records/measurements/2026-12-16/test-speed/); the lane crate ran 122 times at the correctness tier 2026-12-09..16 - make EVERY_S a seam the test sets to a fraction of a second so the pause it proves costs well under 1 s
      research: rendering
- [ ] T647 [perf] [kind: structural/tooling] [benefit: 40 min/day, docs/records/measurements/2026-12-16/test-speed/] A fast-unit-test tier (477 T624's proposal, docs/records/measurements/2026-12-16/test-speed/results.md): a test is fast when its serial time alone (libtest --report-time, --test-threads=1, load under 30) is under 100 ms - 6,538 of 9,507 Rust tests, 125 s or 4% of the 2,790 s serial sum - and the correctness tier (make rust-changed) runs the fast tests alone, each held to a 1 s ceiling in its parallel run (the measured contention: parallel/serial per-test p90 2.1x at load 12-29, 8.0x at load 50-100), a test over it reported by name, not failed; the 2,969 tests at >=100 ms (lane, land, task, checks' git-and-make worlds) move to validation (make land's gate); tooling: a measure subcommand under rust/gate/crates/measure/ that does what T624's run-binaries.sh and tests-tsv.sh did, and a per-test kind list the rustc crate reads (libtest name filters, as kept/readers.rs passes); GM decision owed first: what the tier gives up (a slow test's red is met at validation, by ejection, not at promotion)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
