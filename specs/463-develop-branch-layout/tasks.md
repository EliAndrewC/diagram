# Tasks - feature 463, a develop branch: a standard layout in place of the session-named clone

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `plan.md` (FAITHFUL at round 4 on `ccf5c0b9a7`), `spec.md`, and `request.md` (the GM's words; its section "The GM's request (2026-12-01)": "let's definitely do the develop branch layout, with the ten open bug fixes interleaved beside it").

**A rolling task list - the session's own measure, not the GM's** (plan, Summary, "From steps to tasks"). The plan's rule: "step N's tasks are written when step N's precondition stands, and every step not yet due has one task line, 'write step N's tasks when step N's precondition stands'". Written in full here: step 1 and step 2 (U1, L0, G1 to G8, H1 to H15: 25 tasks, the plan's count). Steps 3 to 13 have one line each. The plan stays whole: each step's units are named in `plan.md`'s "The steps", and its tasks are written from there when its line comes due. The cap of about 30 open tasks is the session's figure (a GUESS knob, as the plan labels it), and it yields where a precondition allows more, as at L0's landing. This form limits how many of 463's tasks are open at once. It does not answer whether 463 is too many tasks for one feature: that is Q2, put to the GM.

**Ids.** Task ids are three digits (`T001`), so that they cannot be read as the plan's unit ids, which step 3 also writes as `T1` to `T28` (written "unit T<n>" here). Each line names the plan's step and unit, the files it touches, its verification and its rollback, all in the plan's words.

**Waits.** Each `(waits: ...)` clause encodes a precondition the plan states, and nothing more: L0 waits on U1 (step 2: "step 1 landed. L0 first"); G1 to G8 and H1 to H15 wait on L0; H13 waits on H3 and H14 on H13 (the plan: "H3, H13, H14 (the sweep, one suite) land in that order"); the step 3 and step 4 lines wait on L0. **The drafter's choice, not the plan's**: steps 5 to 13 have preconditions on units that have no box yet. Each of those lines waits on the line before it (step 5's on step 2's boxes and the step 3 and step 4 lines), and whoever writes step N's tasks also repoints the clause of the next step's line from step N's line to step N's own task ids. Until then the clause is weaker than the plan's precondition, so the precondition as written on each line is the one that governs.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Each task is one unit of the plan: at most three files (with those files' own tests) and at most three jobs, sized for one builder. Every task writes prose or code: American spellings, hyphens only. No task carries a `[perf]`, `[bugfix]` or `[blocking]` tag. Whether 463 ranks above the scheduler's class lines is Q3, the GM's to rule (plan D9).

The rollback of every code unit, unless its step names another, is the plan's rule: "a revert filed onto `staging` (`make file-staged`), never a rewrite; a guard that passes its self-check but refuses good work is stood aside by its escape (`MAIN_TREE_OK`, `NO_BRANCH_OK`, each with a reason) until the revert lands" (written "rollback: the steps' rule" below).

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

### Step 1 - the baseline and the inventory (one unit, records only)

- [ ] T001 Step 1, unit U1 (three jobs), records only, writing `specs/463-develop-branch-layout/migration.md`. Precondition: FR-008's, met (the hand-in `7409c9b13b` passed `staging`, `develop` and `main`; the unit writes that trace in `migration.md`, SC-006). There is no precondition on 467 T28 (landed at `74f7853c7d`). Jobs: (1) the XIII baselines (the `make rust-test` and `HOOKS_ALL=1` counts) taken in a detached worktree, and all four of FR-004's commands (plan, "FR-004's list") re-run with their counts recorded. Before step 2 starts, every hit in no unit of steps 2 to 4 is given either a unit (a new one, or a file added to a unit with room) or a reason named with it, as FR-004's list names the 47 git calls'. (2) The inventory: every entry of the clone's git directory and of `/diagram/.clones/`'s dot entries with its rule (FR-007), every cache's size, the disk free, and each census document classed current or history. (3) The other clones (D8), each with its finding. Measure: the four FR-004 commands `| wc -l`, `du -sh` for each cache, `df` for the disk, each figure in `migration.md` with its date and method. Verify: `migration.md` holds each figure with its date and method, and each of the four commands' hits in no unit with the unit it was given or its reason. The plan's lists of steps 2 to 4 hold every unit so given (an edit of `plan.md`, in this unit). The spec lint is clean, and one `make quick` runs after the whole diff is re-read for convention misses. Pipeline after: unchanged. Rollback: a revert (a record).
      research: rendering

### Step 2 - the resolver, and the guard on it (D2, D3)

- [ ] T002 (waits: T001 lands) Step 2, unit L0: `rust/guard/shared/src/layout.rs` (D2, the one resolver: the main checkout, the git common directory, the coordinator's tree, the switch record's home, the tree the carry runs in, and where a tree of a role is made), with its tests in both shapes, and the reserved holder `coordinator` among the registry's holders (D3). It writes no entry: until step 8 writes one, the resolver's fallback (the common directory's parent) answers today's clone. Verify: `make rust-test CRATE=rust/guard` against step 1's counts, today's cases unchanged and green; one `make quick` after the whole diff is re-read. Pipeline after: unchanged on disk; the guards answer as before. Rollback: the steps' rule.
      research: rendering
- [ ] T003 (waits: T002 lands) Step 2, unit G1: `rust/guard/shared/src/session.rs`, `rust/guard/shared/src/tiers.rs`, their derivations switched to the resolver and their tests' new-shape cases red first. The guard's name routing (`Session::clone_dir`) answers the registry's coordinator tree first and the claim map only where the registry has none (D3), and `tiers::clone_of` reads the switch record from the coordinator's tree, not the common directory's parent (Constitution Check XIV). Verify: `make rust-test CRATE=rust/guard` and the unit's guard suites (`tests/hooks/test-<guard>.sh`) against step 1's counts, today's cases unchanged and green. Pipeline after: unchanged. Rollback: the steps' rule.
      research: rendering
- [ ] T004 (waits: T002 lands) Step 2, unit G2: `rust/guard/shared/src/builder_pool.rs`, its derivations switched to the resolver, its tests' new-shape cases red first (`builder_pool::across` reads `<dir>/.git/builder-pool.json`, a file in a worktree, Constitution Check XIV). Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T005 (waits: T002 lands) Step 2, unit G3: `rust/guard/shared/src/tree.rs`, `rust/guard/shared/src/tree/verdict.rs`, `rust/guard/shared/src/tree/written.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T006 (waits: T002 lands) Step 2, unit G4: `rust/guard/shared/src/builder_queue.rs`, `rust/guard/shared/src/builder_queue/facts.rs`, `rust/guard/shared/src/builder_queue/policy.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T007 (waits: T002 lands) Step 2, unit G5: `rust/guard/shared/src/guards/event_log_hooks.rs`, `rust/guard/shared/src/guards/event_log_hooks/fields.rs`, `rust/guard/shared/src/guards/set_down_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T008 (waits: T002 lands) Step 2, unit G6: `rust/guard/shared/src/lane_wake.rs`, `rust/guard/shared/src/parked.rs`, `rust/guard/shared/src/records.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T009 (waits: T002 lands) Step 2, unit G7: `rust/guard/shared/src/checks.rs`, `rust/guard/shared/src/consulted.rs`, `rust/guard/shared/src/usage.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T010 (waits: T002 lands) Step 2, unit G8: `rust/guard/shared/src/builder_queue/repairs.rs`, `rust/guard/shared/src/speckit/marks.rs` (`main_top`). Each takes the common directory's parent for the clone, and each is switched to the resolver, its tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T011 (waits: T002 lands) Step 2, unit H1, HELD files: `rust/guard/src/guards/main_tree_hooks.rs`, `rust/guard/src/guards/no_branch_hooks.rs`, `rust/guard/src/guards/no_branch_hooks/main_push.rs` (the clone taken as the script's grandparent, and its `--git-common-dir` read; `main_tree_hooks` takes the tree itself for the mirror, Constitution Check XIV). Their derivations are switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003; until a revert lands, `MAIN_TREE_OK` and `NO_BRANCH_OK` (each with a reason) stand aside a guard that refuses good work.
      research: rendering
- [ ] T012 (waits: T002 lands) Step 2, unit H2, HELD files: `rust/guard/src/guards/clone_sync_hooks.rs`, `rust/guard/src/guards/clone_sync_hooks/settings.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T013 (waits: T002 lands) Step 2, unit H3, HELD files: `rust/guard/src/guards/builder_pool_hooks.rs`, `rust/guard/src/guards/scratch_sweep_hooks/sweep/evict.rs`, `rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo.rs`. The sweep keeps the trees and caches `/diagram`'s registry names, as it keeps the clone's (`evict.rs`'s `kept` and `active` read the registries under `.clones/` only today), so step 7's warm caches are not taken before step 8. The first of the sweep's chain, H3, H13 and H14 in that order. Derivations switched to the resolver, tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T014 (waits: T002 lands) Step 2, unit H4, HELD files: `rust/guard/src/guards/agent_model_hooks.rs`, `rust/guard/src/guards/archive_first_hooks.rs`, `rust/guard/src/guards/blocked_fetch_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T015 (waits: T002 lands) Step 2, unit H5, HELD files: `rust/guard/src/guards/builder_brief_hooks.rs`, `rust/guard/src/guards/builder_stop_hooks.rs`, `rust/guard/src/guards/case_tables/repo_safety.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T016 (waits: T002 lands) Step 2, unit H6, HELD files: `rust/guard/src/guards/check_bundle_hooks.rs`, `rust/guard/src/guards/context_cap_hooks.rs`, `rust/guard/src/guards/coordinator_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T017 (waits: T002 lands) Step 2, unit H7, HELD files: `rust/guard/src/guards/engine_freeze_hooks.rs`, `rust/guard/src/guards/escalation_hooks.rs`, `rust/guard/src/guards/escalation_hooks/promise/defer.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T018 (waits: T002 lands) Step 2, unit H8, HELD files: `rust/guard/src/guards/finished_run_hooks.rs`, `rust/guard/src/guards/finished_run_hooks/runs.rs`, `rust/guard/src/guards/gate_write_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T019 (waits: T002 lands) Step 2, unit H9, HELD files: `rust/guard/src/guards/gm_tree_hooks.rs`, `rust/guard/src/guards/guard_file_hooks.rs`, `rust/guard/src/guards/idle_tests_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T020 (waits: T002 lands) Step 2, unit H10, HELD files: `rust/guard/src/guards/pair_hooks.rs`, `rust/guard/src/guards/pair_hooks/dropped.rs`, `rust/guard/src/guards/measure_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T021 (waits: T002 lands) Step 2, unit H11, HELD files: `rust/guard/src/guards/new_file_hooks.rs`, `rust/guard/src/guards/phase_source_hooks.rs`, `rust/guard/src/guards/pool_idle_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T022 (waits: T002 lands) Step 2, unit H12, HELD files: `rust/guard/src/guards/readme_hooks.rs`, `rust/guard/src/guards/research_switch_hooks.rs`, `rust/guard/src/guards/review_round_hooks.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T023 (waits: T013 lands) Step 2, unit H13, HELD files: `rust/guard/src/guards/scratch_sweep_hooks.rs`, `rust/guard/src/guards/scratch_sweep_hooks/sweep/trees.rs` (with its test fixture `sweep/trees/fixture.rs`), `rust/guard/src/guards/scratch_sweep_hooks/sweep/leftovers.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. The sweep's chain, second: it lands once H3 (T013) has landed. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T024 (waits: T023 lands) Step 2, unit H14, HELD files: `rust/guard/src/guards/scratch_sweep_hooks/disk.rs`, `rust/guard/src/guards/scratch_sweep_hooks/disk/audit.rs`, `rust/guard/src/guards/stall_watchdog_hooks/pass.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. The sweep's chain, third: it lands once H13 (T023) has landed. Verify, pipeline after and rollback as T003.
      research: rendering
- [ ] T025 (waits: T002 lands) Step 2, unit H15, HELD files: `rust/guard/src/guards/workflow_hooks.rs`, `rust/guard/src/suite_tools/messages/worst.rs`, their derivations switched to the resolver, their tests' new-shape cases red first. Verify, pipeline after and rollback as T003.
      research: rendering

### Steps 3 to 13 - one line each, written in full when the step's precondition stands

- [ ] T026 (waits: T002 lands) Write step 3's tasks when step 3's precondition stands (L0 landed; the units need no other unit of step 2): units T1 to T28, the resolver in the gate's crates, one task each as the plan lists them, with the chain unit T10, unit T11, unit T12 (the lane's `runner/run`, one test module) landing in that order. Verify: `make rust-test CRATE=<the unit's crates>`, red first for each new-shape case; the lane crate's `switch.rs` world unchanged and green. Pipeline after: unchanged. Rollback: the steps' rule. Comes due with T027 (34 tasks together).
      research: rendering
- [ ] T027 (waits: T002 lands) Write step 4's tasks when step 4's precondition stands (L0 landed): units S1 to S6, the scripts and the Makefile (HELD: the root `Makefile` and `scripts/hooks/*.sh` among them), one task each as the plan lists them. Verify: the scripts' suites (`tests/hooks/test-sync-with-main.sh`, `test-land-tooling.sh`, `test-state-sync.sh`, `test-l7r-gate.*.sh`) in both shapes; `make static`. Pipeline after: unchanged. Rollback: the steps' rule.
      research: rendering
- [ ] T028 (waits: T002-T027 land) Write step 5's tasks when step 5's precondition stands (every unit of steps 2 to 4 landed): unit E1 (two jobs), the new shape end to end on a scratch world. Verify: the new test fails at the commit before step 2's first unit and passes after step 4's last. Pipeline after: unchanged. Rollback: the steps' rule.
      research: rendering
- [ ] T029 (waits: T028 lands) Write step 6's tasks when step 6's precondition stands (step 5 landed): units M1, M2, M3, the migration's command (`make layout-check`, `layout-move`, `layout-restore`, the handout pause) on a scratch world (D6, D7). Verify: `make rust-test CRATE=rust/gate/crates/task`; the parked-clone refusal's guard suite. Pipeline after: unchanged (the command is unused until step 7). Rollback: the steps' rule.
      research: rendering
- [ ] T030 (waits: T029 lands) Write step 7's tasks when step 7's precondition stands (step 6 landed; S1's `.gitignore` line and H3's sweep rule on `main`; `make layout-check` clean for `trees`; the record's line stating each tree's expected cold builds and disk, D4, landed first): unit V1 (three jobs), the new trees made and warmed, additive. Pipeline after: the old pipeline, unchanged; the new trees stand idle. Rollback: `make layout-restore STEP=trees`.
      research: rendering
- [ ] T031 (waits: T030 lands) Write step 8's tasks when step 8's precondition stands (D7's, each shown by `make layout-check`; handouts paused and the drain complete): unit V2 (three jobs), the cutover, the one pause. Pipeline after: the new layout. Rollback: `make layout-restore STEP=cutover`, under D7's precondition mirrored.
      research: rendering
- [ ] T032 (waits: T031 lands) Write step 9's tasks when step 9's precondition stands (step 8 done and a hand-in landed through it): units B1, B2, B3, task branches in place of the done refs (D5), in the order B2, B3, B1, each landing alone (B3 HELD: `no_branch_hooks.rs`). Pipeline after: builders on task branches. Rollback: `make tiers SET=hand-in-ref=done-ref REASON="<why>"`, then a revert if wanted.
      research: rendering
- [ ] T033 (waits: T032 lands) Write step 10's tasks when step 10's precondition stands (step 9 landed): units D1 to D13 and D14 onward (the `dev/audits/` files step 1 classes current, three to a unit), the documents (US1), only those step 1 classed current. Verify: the narrow census finds no current document; `make static`'s document checks. Pipeline after: unchanged. Rollback: the steps' rule.
      research: rendering
- [ ] T034 (waits: T033 lands) Write step 11's tasks when step 11's precondition stands (step 10 landed; nothing has read the clone since step 8, shown by `make layout-check`): units R-G1 to R-G8, R-H1 to R-H15, R-T1 to R-T28, R-S1 to R-S6, R-X1 to R-X10, and R0 last, the old shape's arms removed. Pipeline after: unchanged. Rollback: a revert (step 8's restore then works again).
      research: rendering
- [ ] T035 (waits: T034 lands) Write step 12's tasks when step 12's precondition stands (step 11 landed; for each old tree and each clone D8 parks, `make layout-check` shows it clean and its every commit reachable from a ref of `/diagram` or `origin`; a clone the GM has not ruled on is left standing): unit V3 (three jobs), the clone and the old trees parked. Pipeline after: the new layout alone (SC-002). Rollback: `make layout-restore STEP=park`.
      research: rendering
- [ ] T036 (waits: T035 lands) Write step 13's tasks when step 13's precondition stands (a day of landing on the new layout since step 12, GUESS: 24 hours, `PARK_DAYS` = 1 in `layout.rs`; `make layout-check` shows every ref and commit of the park reachable from `/diagram`'s refs or `origin`): unit V4 (two jobs), the park deleted, the point of no return. Pipeline after: unchanged. Rollback: none.
      research: rendering
