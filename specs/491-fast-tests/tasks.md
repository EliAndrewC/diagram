# Tasks - feature 491, fast tests: the slowest modules first, decided from a description of the repository

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-16 round 3, 09eb550aeb); `plan.md` (CLEAR, 63182d7f48), its decisions D1 to D12 and its parts `plan/m1-runner-run.md` to `plan/m4-snapshot.md`.

**What is filed now** (plan D12, D10, D11): the feature form that ranks this feature's tasks (D12, filed first), the first
census with the tier's baseline split (D2, D3), and lane `runner::run`'s tasks, the module the record puts first (D6), each
split along its part's group order, slowest group first (D2). Land `hand_in`, land `file_staged`, lane `snapshot` and the
suites get their tasks when a census picks them ("a module's tasks are filed when the census picks it", D12; a suite's plan
section first, D10). No compile-lever task yet: 477 T655 has not reported, and a lever is filed with FR-009's amendment once
its saving is measured (D11).

**The order**: T01 first (D12, "the form's task is filed first"); T02 after T01; T03 after T02 (the census picks the module);
T04 to T08 one after another, in the part's group order (snapshot's review, the rest of snapshot, fixup, stream, then
halving, flaky and the rest), each extending the one decider; T09 after T08; T10 after T09, its after-window `WINDOW_D` days
past the landing. Each line carries its wait as its `(waits: ...)` clause after its `[kind: ...]` tag.

**Each task's queue line** (`make queue-add F=491 T=<id> ...`, written by the session): T01 `KIND=fix CRATE="rust/guard/shared"`;
T02 `KIND=measurement MEASURES=1 WAITS="T01"`; T03 `KIND=fix CRATE="rust/gate/crates/lane" WAITS="T02"`; T04 to T08 each `KIND=fix
CRATE="rust/gate/crates/lane" WAITS="T<n-1>"`; T09 `KIND=fix CRATE="rust/gate/crates/lane" WAITS="T08"`; T10
`KIND=measurement MEASURES=1 WAITS="T09"`.

**Benefit and effort** (plan D12): each `[benefit: <n> min/day, ...]` is the group's serial seconds in 477 T624's record
(`docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`) times 15.25 tier runs a day that held the lane crate
(122 runs 2026-12-09..16, 477 T642's line), provisional until T02's census; each `[effort: <n> builder-hours, GUESS]` is the
drafter's guess, written ahead of 477 T659 (open), which will read it.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file
(`rust/guard/shared/src/**` but its tests, `scripts/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t09-to-t29.md`
- `tasks/02-t30-to-t40.md`
- `tasks/03-t41-to-t52.md`
- `tasks/04-t53-to-t64.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T65 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 9 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] the builder queue and its policy (rust/guard/shared/queue): 114 tests of 100 ms or more, 31 s run one at a time, and 101 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T66 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 8 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] process_checks' other tests, archive and author (rust/gate/crates/archive, rust/gate/crates/author, rust/gate/crates/process_checks): 92 tests of 100 ms or more, 22 s run one at a time, and 66 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv; process_coverage reads the real notes and ledger (13 s) - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T67 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 7 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] the measure crates (rust/gate/crates/measure, rust/gate/crates/measure_lane, rust/gate/crates/measure_session, rust/gate/crates/measure_time): 94 tests of 100 ms or more, 35 s run one at a time, and 187 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T68 [perf] [effort: 4 builder-hours, GUESS] [kind: speed/tooling] [benefit: 6 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] cohort, arbiter, uncited, pages, research, downloads and semantic (rust/gate/crates/arbiter, rust/gate/crates/cohort, rust/gate/crates/downloads, rust/gate/crates/pages, rust/gate/crates/research, rust/gate/crates/semantic, rust/gate/crates/uncited): 124 tests of 100 ms or more, 28 s run one at a time, and 161 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T69 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] owed (rust/gate/crates/owed): 97 tests of 100 ms or more, 40 s run one at a time, and 15 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T70 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] trials, tree and diffrun (rust/gate/crates/diffrun, rust/gate/crates/tree, rust/gate/crates/trials): 110 tests of 100 ms or more, 40 s run one at a time, and 55 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T71 [perf] [effort: 3.5 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] bundle and record (rust/gate/crates/bundle, rust/gate/crates/record): 111 tests of 100 ms or more, 33 s run one at a time, and 48 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T72 [perf] [effort: 3 builder-hours, GUESS] [kind: speed/tooling] [benefit: 4 min/day, 491 T24 census serial s x the crates' check-tier and land test runs a day] claims (rust/gate/crates/claims): 103 tests of 100 ms or more, 26 s run one at a time, and 79 of 10 to 99 ms (491 T24's census, 2026-12-21, on a loaded host), each named with this task's id in docs/records/measurements/2026-12-21/test-census/tests.tsv - every one of 100 ms or more rewritten to take its files, git output and clock as values, those of 10 ms or more too where the fix is mechanical, a kept one named with its reason, by docs/records/measurements/2026-12-21/test-census/results.md 'How each task does its modules'
      research: rendering
- [ ] T73 [perf] [measurement] [kind: speed/tooling] [benefit: unknown, GUESS] (waits: T09 lands) not before the map-work switch of make tiers is on again: the tests of rust/mode_a and rust/phases timed as 491 T24 timed the rest (docs/records/measurements/2026-12-21/test-census/results.md, its scripts), and every one of 100 ms or more filed as T24's follow-ups are: the Rust checks skip both crates while map-work is off (477 T697), so T24's census of 2026-12-21 holds neither; 491 T02's of 2026-12-17 has mode_a's pool_sweep at 16.5 s and parse::check_fixtures at 11.4 s
      research: rendering
- [ ] T82 [kind: docs/tooling] the per-module record FR-006, FR-002 and SC-003 ask, taken once for the census follow-ups T27 to T72 after they land, as T10 takes it for lane runner::run: the check tier's test-side minutes and its split by the steps its Phase lines carry, before and after with each run's load, and the branch figure of each module's decision code (plan D5, RUSTC_BOOTSTRAP=1 cargo llvm-cov --branch), builder_queue, pool_hold and tree_tests of rust/gate/crates/task_brief first (491 T36's plan review, 2026-12-22): a builder's first tier runs no coverage (489 T69) and a tier's minutes exist only after the landing
      research: rendering
- [ ] T77 [bugfix] [kind: local/tooling] no-poll's bracketing of a pgrep pattern takes the closing parenthesis of a command substitution into the quotes: a pgrep -f of an unquoted 1.87.0 inside a for loop's substitution came back with the bracketed pattern and the parenthesis quoted together, which shell-check then refused as a command that does not parse (491 T58, 2026-12-22; bracket_pattern in rust/guard/run_state/src/guards/no_poll_hooks.rs)
      research: rendering
- [ ] T78 [perf] [kind: speed/tooling] [benefit: 0.1 min/day, 0.37 s of the 48 s results.md counts at 19 min/day (T58)] two guard tests that start nothing stay over 100 ms, 491 T58 having taken the processes out of the rest: guards::main_tree_hooks::tests::a_python_program_run_from_stdin_is_judged_by_its_body (rust/guard/tree_rules, 194 ms) and guards::case_tables::house_style_cases_hold (rust/guard, 174 ms), measured 2026-12-21 at load 44 to 75, the least of five passes - find what each guard's judging repeats and bring both under 100 ms (observed 2026-12-22, a probe: the first house-style row alone was 173 of 451 ms)
      research: rendering
- [ ] T79 [kind: local/tooling] FR-002's branch figure for the modules whose tests 491 T58 moved off real git, never measured - cargo llvm-cov --branch over the unit tests, by 491 T21's method, of conflict_marker_hooks and feature_approval_hooks (rust/guard/shared/hooks), check_bundle_hooks, discard_hooks, ledger_hooks, no_branch_hooks, record_edit_hooks and spec_commit_hooks (rust/guard/tree_rules), suite_tools/messages.rs and suite_tools/trace.rs (rust/guard), and testkit/git (rust/guard/shared/base) - each decider arm no unit test reaches tested on values, or named with its reason
      research: rendering
- [ ] T83 [bugfix] [kind: local/tooling] reviews::tier_review::tests::a_carrying_records_lock_reads_live_until_it_is_dropped (rust/gate/crates/reviews/src/reviews/tier_review/tests.rs:807) went red once in a run of 72 crates' tests at load 85 and passed alone after, 2026-12-22 (491 T58): the batch still read live after its lock was dropped - cause unproven; a child another test thread forked holding the flock's descriptor is the unmeasured candidate
      research: rendering
- [ ] T85 [kind: local/tooling] A test's hand-in, landing and filing look for a logged pass's costs in the machine's own ~/.claude/projects, since ledger_passes' Env::of_process takes HOME from the process: rust/gate/crates/land_hand_in/src/hand_in/rows.rs (ask), rust/gate/crates/land_hand_in/src/closing_report.rs:30, rust/gate/crates/land_run/src/inproc.rs:41, rust/gate/crates/land_filing/src/file_staged/plan_rows.rs:19; give each its HOME by value, as hand_in/used.rs takes it through the hand-in's var. Gaps of 0.99 s and 0.51 s with no git running stand there in the flow cases accepted and moved (that the scan is their cause is inferred, 491 T27)
      research: rendering
- [ ] T86 [kind: speed/tooling] [benefit: unknown, GUESS] a guard process builds anew each pattern it reaches, the shared command-position pattern POS (rust/guard/shared/base/src/make.rs) inside most of them: over the 97 commands of the make-only refusal corpus, one test process, the nine patterns classify_at and doubled_var build in rust/guard/command_rules/src/guards/make_only_hooks.rs took 1.10 G of the test's 2.42 G instructions (callgrind, 2026-12-23, 491 T76), 90 to 175 M each on average - a hook is a process of its own, so a live command naming make, cargo or l7r pays for those it reaches at every call - measure the live call first, then find why the patterns are dear (unmeasured candidate: POS's one lookahead, in the time options, breaks it into many small patterns each built apart) and make them cheap with no guard reading a command differently
      research: rendering
- [ ] T93 [kind: speed/tooling] [benefit: unknown, GUESS] the builder pool's record and the lane's log are parsed again at every read in one step of the tier: l7r_base::builder_pool::read_all (rust/guard/shared/base/src/builder_pool.rs) 92 parses, 42.4 of 138.0 million instructions, and lane_log::objects (rust/guard/shared/lane/src/lane_log.rs) 463 lines, 24.6 million, in lane_tier's test another_change_s_case_in_the_same_red_output... (callgrind, 2026-12-24, after 491 T88): keep the parse for the text it came from, as T88's knobs::kept does, or say why not
      research: rendering
- [ ] T87 [perf] [kind: speed/tooling] [benefit: unknown, GUESS] the gate's test fixture repo() (rust/gate/crates/core/src/ci/fixtures.rs) makes each repository with 7 git starts: write it with none, by copying a repository made once a process or its files written as bytes, so every crate's git tests (491 T34 to T72's among them) lose them; seen by T33
      research: rendering
- [ ] T91 [bugfix] [kind: local/tooling] make plan-delta F=491 writes no bundle: tasks_without_approach (rust/gate/crates/plan/src/plan/lint.rs) refuses the whole feature for 39 open tasks whose sections in specs/491-fast-tests/plan/ (T25, T30 to T72) have no Approach block, none of them the asking builder's; it should ask only the sections the delta changes (seen 2026-12-24 by T29 repair r706 and 2026-12-23 by T75 repair r703; make decide T= still writes a bundle)
      research: rendering
- [ ] T89 [perf] [kind: speed/tooling] [benefit: unknown, GUESS] the knob list compiled into l7r_lane (rust/guard/shared/lane/src/tiers/knobs.rs, built_in.json, 2,232 bytes) is parsed again at every knob read (Knobs::of): reading knobs (tiers::value) is 42% of the instructions of a pool test of four handouts (callgrind of count::a_ticked_task_s_tree_is_named_held_before_the_count_refuses, unoptimized, 2026-12-24), in every suite that asks a pool verb; parse it once a process, landing by itself since most of the workspace builds on its crate
      research: rendering
- [ ] T92 [kind: structural/tooling] One git in memory for the gate's tests: rust/gate/crates/task_tree/src/told (T36, a described repository, 82 tests on it) and rust/guard/shared/held_git (T37, a repository that commits, merges and picks) answer the same questions twice; move told's tests onto held_git where it answers them and drop told's own answers
      research: rendering
- [ ] T94 [kind: local/tooling] process_idents/refs.rs:126 starts git grep -w -E by a bare Command::output, outside l7r_base::spawn: start it through spawn::output and answer grep -w -E in rust/guard/shared/held_git, so take_main::tests::e2e's refs.json test (219 ms) leaves the real git and take_main::tests::untested starts none (3 now)
      research: rendering
- [ ] T95 [perf] [kind: speed/tooling] [benefit: 1 min/day, 491 T34's report: 19.0 to 61.4 s under load each run of the crate] told::tests::e2e::the_described_repository_answers_as_git_does is task_tree's slowest test (rust/gate/crates/task_tree/src/told/tests.rs; 19.0 to 61.4 s under load, 491 T34's report): split by what is compared so its parts run side by side, or ask git for many answers in one start
      research: rendering
