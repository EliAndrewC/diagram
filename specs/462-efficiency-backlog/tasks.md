# Tasks - feature 462, the efficiency backlog: feature 451's deferred tasks, carried on after it closes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-005), `request.md`; feature 451's `tasks.md`, `plan.md` and `request.md`, which these tasks came from.

**Moved from 451 on 2026-11-27** (spec FR-002): every open 451 task outside its closing set (FR-001) and outside what feature 461
takes over (FR-003), 100 boxes, each keeping its 451 id as its own id here and naming it in its text, `(451 T<n>)`, its plan
section(s) moved unchanged into this feature's `plan.md` (but 451's own `plan-archive` markers, which stay in 451's). Each 451 box was
closed there at the move with a pointer here. **A bare `T<n>` in a moved line or section means 451's task of that number**: a moved
task here keeps that number, and one still in 451 (ticked, in `tasks-done.md`, or in its closing set) is read there; a D-number, an
FR or an SC a moved section names is 451's (its `plan.md`, `spec.md`). 451 T302 moved for its parts 2 and 3 only: its part 1 is closed
by 461 T03, its part 4 taken over by 461 T30.

**New filings** go here (spec FR-001: the closing set is fixed), through `make task-add F=462`, which gives the next id past this
file's highest box (T535 on, the moved boxes ending at T534): the bare-`T<n>` rule above covers the moved text, and a task filed here
from T535 on is 462's own, never 451's closing-set task of that number. A task that belongs to the
process-reviewer feature moves there once that feature is filed (FR-005).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

**Moved to 467-474 on 2026-12-01** (462 T645; the GM 2026-12-01: "split out 466 into 8 different features, one for each of those categories"): every box open here but the ten `[bugfix]` tasks in flight (T607, T630, T631, T635-T641) and T645 itself, each whole - its line, continuation lines and plan section(s) - renumbered T01.. in its feature's `tasks.md` and `plan.md`, its box here ticked with the pointer `moved to <feature> T<n>`; 451's duplicates T329 (= T326) and T330 (= T327) moved once, the other withdrawn. 467 guard and hook correctness, 468 the landing, lane and tier pipeline, 469 flaky and red tests, 470 builder throughput, 471 the measurement and reporting tools, 472 measurement trials and performance, 473 disk and scratch hygiene, 474 docs, records, wording and small bugs. New filings go to those features.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T637 [bugfix] flaky lane test runner::run::tests::snapshot::alone::a_gate_the_tree_s_lock_refused_is_waited_out_and_the_same_candidate_gated_again_and_landed (rust/gate/crates/lane/src/runner/run/tests/snapshot/alone.rs:369): red 2 of 16 whole-crate runs at 4 copies at once (2026-12-01, T635's stress loop) - left Err('make done was refused by the lane's tree's gate lock ... no live gate holds it now ... (pid 1, ...)'), right Ok(true): the fixture's gate holder (pid 1) read as dead under load
      research: rendering
- [ ] T639 [bugfix] flaky lane test runner::tests::a_runner_deaf_to_term_is_killed_and_one_that_reads_the_request_ends_after_its_batch (rust/gate/crates/lane/src/runner/tests.rs:161, assertion failed: !held(&common)): red 1 of 16 whole-crate runs at 4 copies at once, load average 160-196 (observed 2026-12-01, method: T638's scratchpad t638-loop.sh over the test binary); make the lock's release deterministic to the assertion (wait on it, not a sleep)
      research: rendering
- [ ] T640 [bugfix] git starts outside the lane crate still read a passing start failure as an answer: under T638's EFAULT shim (scratchpad t638-c/efault.so, every 300th posix_spawnp of git returns EFAULT) the lane tests stay red 8 of 8 runs, 15-25 tests a run, 27 of them 'builder-tree: not in a git repository' (rust/gate/crates/task/src/builder_tree.rs:675, a failed start read as no repository) and the rest the lane tests' own git helpers and the tree bring (observed 2026-12-01, method: t638-loop.sh 2 rounds x 4 copies with LD_PRELOAD); route the task crate's git starts and the lane tests' helpers through l7r_gate_core::spawn
      research: rendering
- [ ] T645 move 462's open tasks into features 467-474 by category (the GM 2026-12-01: 'split out 466 into 8 different features, one for each of those categories'): 467 guard and hook correctness, 468 landing/lane/tier pipeline, 469 flaky and red tests, 470 builder throughput, 471 measurement and reporting tools, 472 measurement trials and performance, 473 disk and scratch hygiene, 474 docs, records and small bugs. Each task moves whole (its line, continuation lines and plan.md section) into its feature's tasks.md and plan.md, renumbered T01.. there, its old box in 462 ticked with a pointer ('moved to 467 T03'); none dropped. The ten [bugfix] tasks in flight (T607, T630, T631, T635-T641) and this task stay in 462. Duplicates (T326 = T329, T327 = T330) move once, the other withdrawn as a duplicate; a task overtaken by later work is moved with a 'check first: possibly done by <commit or task>' note, not withdrawn blind
      research: rendering
- [ ] T647 git starts still unretried and read-as-empty after T640: 16 Command::new("git") starts in rust/guard/shared/src (14 files; T640 routed only speckit::marks::places and speckit::tasks::all_text_at through l7r_shared::spawn), and the task crate's lib.rs git and builder_done.rs git callers that read stdout alone (a start whose 3 tries all failed reads as empty output, though the code is None or ok false); give stdout readers the start's error (lib.rs git_out) where an empty answer steers a write, observed 2026-12-01, method: grep
      research: rendering
- [ ] T641 [bugfix] flaky lane test runner::tests::a_staged_hand_in_starts_the_correctness_tier_s_runner_and_nothing_else_does (rust/gate/crates/lane/src/runner/tests.rs:553, said.stdout not 'handed in\nlane: the correctness tier has no staging and develop branches'): red 1 of 16 whole-crate runs at 4 copies beside 8 busy loops (2026-12-01, T637's after loop, peak load 118 on 22 cores) - likely T635's shape on the hand-in's tier start (a git that cannot answer within its wait now says so, not 'no branches'); the assert prints no stdout, so first make it print said, then measure
      research: rendering
- [ ] T648 [bugfix] 462 T641's task line is open again in tasks.md on staging (line 42) though ticked in tasks-done.md (line 479): repair r105's re-hand of T637 (95972648e6) carried its older base's open T641 box, so the correctness tier refuses every snapshot ('task id T641 is on two task lines'). Remove the open line and its indented lines, keeping the ticked one; and file in 468 why a re-hand's carry can revive a box a later landing ticked (the carry should take staging's tasks.md, not its base's)
      research: rendering
