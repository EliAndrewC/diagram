# Tasks - feature 476, step 11, the shakedown: feature 463's step 11 as its own feature

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); `spec.md`; `plan.md`.

**Moved from 463 on 2026-12-06**: 2 boxes, 463 T034 and T94, renumbered by `make task-add`. Each names its 463 id, `(463 T<n>)`, first after its own id; its 463 box closed with the pointer `moved to 476 T<n>`. **A bare `T<n>` or "plan.md Step <n>" in a moved line means 463's**, but a `(waits: ...)` clause, which names this feature's; this feature's own tasks are its boxes' ids, `476 T<n>` where the two could be confused. T034's `(waits: T193 lands)` is dropped: 463 T193 is ticked. **The start of the run waits on the GM's go**, question 463#1: the first box's line in `queue.txt` holds it (`waits=GM:463#1`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

**Shakedown run start (the measures' zero)**: 2026-12-06T16:17:52Z - the GM's go 463#1 (2026-12-06), started once 477 T02 and T05-T10 were on origin/main (lane-243 landed T08, T10); the measures are taken from this time (docs/process-decisions.md, "How a shakedown run is measured").

- [ ] T02 (waits: T01 lands) (463 T94) step 11, 463 T81's second part (its builder, 2026-12-01: 'its tick won't show it'): author's claim.rs 'is the MIRROR' refusal still names only the old layout's mirror; name the new layout's .worktrees/ trees in it too, when step 11 removes the old shape's arms
      research: rendering
- [ ] T05 step 11 unit R-G3 (twin of 463 step 2's G3), HELD files: rust/guard/shared/src/tree.rs, rust/guard/shared/src/tree/verdict.rs, rust/guard/shared/src/tree/written.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T06 step 11 unit R-G4 (twin of 463 step 2's G4), HELD files: rust/guard/shared/src/builder_queue.rs, rust/guard/shared/src/builder_queue/facts.rs, rust/guard/shared/src/builder_queue/policy.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T07 step 11 unit R-G5 (twin of 463 step 2's G5), HELD files: rust/guard/shared/src/guards/event_log_hooks.rs, rust/guard/shared/src/guards/event_log_hooks/fields.rs, rust/guard/shared/src/guards/set_down_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T08 step 11 unit R-G6 (twin of 463 step 2's G6), HELD files: rust/guard/shared/src/lane_wake.rs, rust/guard/shared/src/parked.rs, rust/guard/shared/src/records.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T09 step 11 unit R-G7 (twin of 463 step 2's G7), HELD files: rust/guard/shared/src/checks.rs, rust/guard/shared/src/consulted.rs, rust/guard/shared/src/usage.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T10 step 11 unit R-G8 (twin of 463 step 2's G8), HELD files: rust/guard/shared/src/builder_queue/repairs.rs, rust/guard/shared/src/speckit/marks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T11 step 11 unit R-H1 (twin of 463 step 2's H1), HELD files: rust/guard/src/guards/main_tree_hooks.rs, rust/guard/src/guards/no_branch_hooks.rs, rust/guard/src/guards/no_branch_hooks/main_push.rs - their old-shape test cases removed, their test worlds built in the new shape (NOTE, from 476 T63: no_branch_hooks.rs's refusal message still says `.clones/<session-name>` - reword it here)
      research: rendering
- [ ] T12 step 11 unit R-H2 (twin of 463 step 2's H2), HELD files: rust/guard/src/guards/clone_sync_hooks.rs, rust/guard/src/guards/clone_sync_hooks/settings.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T13 step 11 unit R-H3 (twin of 463 step 2's H3), HELD files: rust/guard/src/guards/builder_pool_hooks.rs, rust/guard/src/guards/scratch_sweep_hooks/sweep/evict.rs, rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T14 step 11 unit R-H4 (twin of 463 step 2's H4), HELD files: rust/guard/src/guards/agent_model_hooks.rs, rust/guard/src/guards/archive_first_hooks.rs, rust/guard/src/guards/blocked_fetch_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T15 step 11 unit R-H5 (twin of 463 step 2's H5), HELD files: rust/guard/src/guards/builder_brief_hooks.rs, rust/guard/src/guards/builder_stop_hooks.rs, rust/guard/src/guards/case_tables/repo_safety.rs, rust/guard/src/guards/repo_safety_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T16 step 11 unit R-H6 (twin of 463 step 2's H6), HELD files: rust/guard/src/guards/check_bundle_hooks.rs, rust/guard/src/guards/context_cap_hooks.rs, rust/guard/src/guards/coordinator_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T17 step 11 unit R-H7 (twin of 463 step 2's H7), HELD files: rust/guard/src/guards/engine_freeze_hooks.rs, rust/guard/src/guards/escalation_hooks.rs, rust/guard/src/guards/escalation_hooks/promise/defer.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T18 step 11 unit R-H8 (twin of 463 step 2's H8), HELD files: rust/guard/src/guards/finished_run_hooks.rs, rust/guard/src/guards/finished_run_hooks/runs.rs, rust/guard/src/guards/gate_write_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T19 step 11 unit R-H9 (twin of 463 step 2's H9), HELD files: rust/guard/src/guards/gm_tree_hooks.rs, rust/guard/src/guards/guard_file_hooks.rs, rust/guard/src/guards/idle_tests_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T20 step 11 unit R-H10 (twin of 463 step 2's H10), HELD files: rust/guard/src/guards/pair_hooks.rs, rust/guard/src/guards/pair_hooks/dropped.rs, rust/guard/src/guards/measure_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T21 step 11 unit R-H11 (twin of 463 step 2's H11), HELD files: rust/guard/src/guards/new_file_hooks.rs, rust/guard/src/guards/phase_source_hooks.rs, rust/guard/src/guards/pool_idle_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T22 step 11 unit R-H12 (twin of 463 step 2's H12), HELD files: rust/guard/src/guards/readme_hooks.rs, rust/guard/src/guards/research_switch_hooks.rs, rust/guard/src/guards/review_round_hooks.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T23 (waits: T13 lands) step 11 unit R-H13 (twin of 463 step 2's H13), HELD files: rust/guard/src/guards/scratch_sweep_hooks.rs, rust/guard/src/guards/scratch_sweep_hooks/sweep/trees.rs, rust/guard/src/guards/scratch_sweep_hooks/sweep/trees/fixture.rs, rust/guard/src/guards/scratch_sweep_hooks/sweep/leftovers.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T24 (waits: T23 lands) step 11 unit R-H14 (twin of 463 step 2's H14), HELD files: rust/guard/src/guards/scratch_sweep_hooks/disk.rs, rust/guard/src/guards/scratch_sweep_hooks/disk/audit.rs, rust/guard/src/guards/stall_watchdog_hooks/pass.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T25 step 11 unit R-H15 (twin of 463 step 2's H15), HELD files: rust/guard/src/guards/workflow_hooks.rs, rust/guard/src/suite_tools/messages/worst.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T32 step 11 unit R-T7 (twin of 463 step 3's T7): rust/gate/crates/land/src/land.rs, rust/gate/crates/land/src/land/carry.rs, rust/gate/crates/land/src/land/eject_revert.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T33 step 11 unit R-T8 (twin of 463 step 3's T8): rust/gate/crates/land/src/land/parity.rs, rust/gate/crates/land/src/land/route.rs, rust/gate/crates/land/src/land/hand_in.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T35 step 11 unit R-T10 (twin of 463 step 3's T10): rust/gate/crates/lane/src/runner/run.rs, rust/gate/crates/lane/src/runner/run/bring.rs, rust/gate/crates/lane/src/runner/run/eject.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T36 (waits: T35 lands) step 11 unit R-T11 (twin of 463 step 3's T11): rust/gate/crates/lane/src/runner/run/fixup/stuck.rs, rust/gate/crates/lane/src/runner/run/held.rs, rust/gate/crates/lane/src/runner/run/other_route.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T37 (waits: T36 lands) step 11 unit R-T12 (twin of 463 step 3's T12): rust/gate/crates/lane/src/runner/run/snapshot.rs, rust/gate/crates/lane/src/runner/run/snapshot/alone.rs, rust/gate/crates/lane/src/runner/run/snapshot/filings.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section) (NOTE, from 476 T53 d6c004762a: retire runner/run/tests/layout.rs, the twin of crate::layout_world::coordinator_tree, once T36 and this unit no longer use it)
      research: rendering
- [ ] T38 step 11 unit R-T13 (twin of 463 step 3's T13): rust/gate/crates/lane/src/tiers.rs, rust/gate/crates/lane/src/tiers/switch.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T40 step 11 unit R-T15 (twin of 463 step 3's T15): rust/gate/crates/measure/src/measure/gatecost.rs, rust/gate/crates/measure/src/measure/maps_moved.rs, rust/gate/crates/measure/src/measure/sampler.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T41 step 11 unit R-T16 (twin of 463 step 3's T16): rust/gate/crates/measure/src/measure/task_time.rs, rust/gate/crates/measure/src/measure/tool_yield/records.rs, rust/gate/crates/measure/src/measure/where_time/columns.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T43 step 11 unit R-T18 (twin of 463 step 3's T18): rust/gate/crates/pages/src/research_claims.rs, rust/gate/crates/pages/src/runner.rs, rust/gate/crates/pages/src/runner/work.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T44 step 11 unit R-T19 (twin of 463 step 3's T19): rust/gate/crates/plan/src/plan/approach.rs, rust/gate/crates/pool/src/maps.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T45 step 11 unit R-T20 (twin of 463 step 3's T20): rust/gate/crates/record/src/record/reserve.rs, rust/gate/crates/record/src/record/sources.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T46 step 11 unit R-T21 (twin of 463 step 3's T21): rust/gate/crates/reviews/src/reviews/gm_review/listing.rs, rust/gate/crates/reviews/src/reviews/ledger_passes/trace.rs, rust/gate/crates/reviews/src/reviews/snapshot.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T47 step 11 unit R-T22 (twin of 463 step 3's T22): rust/gate/crates/reviews/src/reviews/owed.rs, rust/gate/crates/reviews/src/reviews/owed/discharged.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T48 step 11 unit R-T23 (twin of 463 step 3's T23): rust/gate/crates/task/src/builder_tree.rs, rust/gate/crates/task/src/builder_tree/standing.rs, rust/gate/crates/task/src/set_down.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T49 step 11 unit R-T24 (twin of 463 step 3's T24): rust/gate/crates/task/src/builder_done.rs, rust/gate/crates/task/src/builder_done/whole.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T50 step 11 unit R-T25 (twin of 463 step 3's T25): rust/gate/crates/task/src/task_add.rs, rust/gate/crates/task/src/task_add/held.rs, rust/gate/crates/task/src/task_add/released.rs - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T51 step 11 unit R-T26 (twin of 463 step 3's T26): rust/gate/crates/tree/src/stamp.rs, rust/gate/crates/tree/src/state.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T52 step 11 unit R-T27 (twin of 463 step 3's T27): rust/gate/crates/trials/src/measure/model_trial.rs, rust/gate/crates/trials/src/measure/model_trial/case.rs, rust/gate/crates/trials/src/measure/popup_rounds.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T53 step 11 unit R-T28 (twin of 463 step 3's T28): rust/gate/crates/lane/src/end.rs, rust/gate/crates/lane/src/snapshot.rs, rust/gate/crates/lane/src/runner/clone_of.rs - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T54 step 11 unit R-S1 (twin of 463 step 4's S1), HELD files: Makefile, scripts/container/builder-brief.md, scripts/container/setup-dev-env.sh - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T55 step 11 unit R-S2 (twin of 463 step 4's S2): scripts/gates/l7r-gate.sh, scripts/gates/review-tree.sh, scripts/hooks/lib/failed-open-log.sh - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T56 (waits: T40 lands) step 11 unit R-S3 (twin of 463 step 4's S3): scripts/hooks/lib/tool-source.sh, scripts/land-tooling.sh, scripts/sync-with-main.sh, tests/hooks/test-sync-with-main.sh - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T57 step 11 unit R-S4 (twin of 463 step 4's S4): scripts/git-askpass-token.sh, scripts/take-tip.sh, scripts/state-sync.sh - their old-shape test cases removed, their test worlds built in the new shape
      research: rendering
- [ ] T58 step 11 unit R-S5 (twin of 463 step 4's S5), HELD files: scripts/hooks/l7r-guard.sh, scripts/records-move.sh, scripts/pages/page-session.sh - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T59 step 11 unit R-S6 (twin of 463 step 4's S6): scripts/pages/pull-queue.sh, scripts/gates/verify_wait.sh, tests/hooks/test-queue-and-wait-layout.sh - their old-shape test cases removed, their test worlds built in the new shape (notes in its section)
      research: rendering
- [ ] T60 (waits: T12 lands) step 11 unit R-X1 (the tests no unit owns): tests/hooks/test-clone-sync-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T61 step 11 unit R-X2 (the tests no unit owns): tests/hooks/test-readme-hooks.sh, tests/hooks/test-state-sync.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T62 step 11 unit R-X3 (the tests no unit owns): tests/hooks/test-land-tooling.sh, tests/hooks/test-l7r-guard.sh, tests/hooks/test-main-tree-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed (NOTE, from 476 T55 b82b676d7f: test-l7r-guard.sh's failed-open cases are already rebuilt - do the remaining files only)
      research: rendering
- [ ] T63 step 11 unit R-X4 (the tests no unit owns): tests/hooks/test-no-branch-hooks.sh, tests/hooks/test-claims-file-hooks.sh, tests/hooks/test-make-only-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T64 step 11 unit R-X5 (the tests no unit owns): tests/hooks/test-blocked-fetch-hooks.sh, tests/hooks/test-context-cap-hooks.sh, tests/hooks/test-gm-tree-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T65 step 11 unit R-X6 (the tests no unit owns): tests/hooks/test-idle-tests-hooks.sh, tests/hooks/test-pair-hooks.sh, tests/hooks/test-escalation-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T66 step 11 unit R-X7 (the tests no unit owns): tests/hooks/test-finished-run-hooks.sh, tests/hooks/test-pool-idle-hooks.sh, tests/hooks/test-review-tree.sh - their old-shaped worlds built in the new shape, their old-shape cases removed (NOTE, from 476 T55 b82b676d7f: test-review-tree.sh is already rebuilt - do the remaining files only)
      research: rendering
- [ ] T67 step 11 unit R-X8 (the tests no unit owns): tests/hooks/test-workflow-hooks.sh, tests/hooks/test-new-file-hooks.sh, tests/hooks/test-l7r-gate.3.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T68 step 11 unit R-X9 (the tests no unit owns): tests/hooks/test-builder-brief-hooks.sh, tests/hooks/test-builder-pool-hooks.sh, tests/hooks/test-check-bundle-hooks.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T69 step 11 unit R-X10 (the tests no unit owns): tests/hooks/test-gate-hooks.sh, tests/hooks/test-l7r-gate.4.sh, tests/hooks/test-l7r-gate.6.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T70 step 11 unit R-X11 (the tests no unit owns): tests/hooks/test-review-gate.sh, tests/hooks/test-engine-freeze-hooks.sh, tests/hooks/test-parts.3.sh - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T71 step 11 unit R-X12 (the tests no unit owns): tests/hooks/test-layout-world.sh, tests/hooks/test-static-run.sh, tests/tooling/fixtures/brief_load/g1-check-a.md, tests/tooling/fixtures/brief_load/owed-buildings-1.md, tests/tooling/fixtures/brief_load/s-write.md - their old-shaped worlds built in the new shape, their old-shape cases removed
      research: rendering
- [ ] T72 (waits: T03-T71 land) step 11 unit R0, LAST, HELD files: rust/guard/shared/src/layout.rs's old-shape answers and the claim map's routing deleted (an old-shape path then refused, naming the migration), with their old-shape cases; rust/gate/src/layout.rs's old-shape names; the claim map's last readers and /diagram/.clones/'s .session-clones/ and sealed RESEARCH-CLAIMS.md retired; CLAUDE.md's 'Session clones' sentence and docs/worktrees.md's docs/session-clones.md pointer dropped (notes in its section) (KEEP, from 476 T46: the gm-review listing's `.clones` arm (`where_`) - four features' recorded gm-review rows name .clones paths and reading them needs it) (NOTE, from 476 T58: `layout shape` may go once its last callers move - sync-with-main.sh (T56) and pull-queue.sh (R-S6) still ask it) (NOTE, from 476 T64: the blocked-fetch guard's clone_of `.clones/` arm may go - no shell suite exercises it; KEEP the gm-tree guard's `.clones/` exception, gm-assistant's own route) (NOTE, from 476 T71: the `.clones` in test-layout-world.sh (a comment on old behavior) and the three brief_load fixtures (dated briefs) stay on purpose - not work owed) (NOTE, from 476 T69 and its T94: tool-source.sh's old-shape arms - tools_holds' layout-parked-pending marker and tools_clone_of's common-directory fallback - are untested now; cut them here)
      research: rendering
- [ ] T74 old-shape claudeMdExcludes glob left in .claude/settings.json: "/diagram/.clones/*/CLAUDE.md" (line 7) beside the worktrees' glob; no tree stands under .clones/ in the new shape, so drop it once step 12 retires /diagram/.clones (found by T27, whose one_root_claude_md.rs tests no longer need it)
      research: rendering
- [ ] T73 step 11: core's mirror_of (rust/gate/crates/core/src/record/repo.rs, its textual old-layout fallback for a path with no .git above it, 9 lines) and its path-only case (repo/tests.rs, the_mirror_and_the_polled_lock's first assertion) deleted once the other units' path-only old-shaped worlds that lean on it have moved - archive store/tests.rs's bare case (R-T1, T26), and any of archive testkit, author claim/trial tests, measure gatecost tests that do; kept by T31 so those crates stay green; lands with or before R0
      research: rendering
- [ ] T75 speckit-todo's session-clone rows (rust/gate/crates/cohort/src/speckit_todo/report.rs in_clones, active) read <checkout>/.clones/<name> session clones, none standing since 463 step 13 (/diagram/.clones/ holds only dot entries and RESEARCH-CLAIMS.md, 2026-12-06), and active() takes a clone as its own coordinator through layout.rs's old-shape fallback (coordinator() = the common dir's parent with no registry entry); before R0 deletes that arm: remove in_clones and its test (a_clone_holding_a_feature_differently_is_shown_as_it_holds_it), or keep the answer - found by T30
      research: rendering
- [ ] T76 (waits: T72 lands) rust/guard/shared/src/session.rs main()'s fallback for a .git naming no common directory still cuts the top at /.clones/ (the map_or_else closure, ~lines 101-106), an old-shape arm R0 (T72, layout.rs only) does not name: drop the cut so the answer is the tree's top, as 476 T03's test now pins for a .worktrees/ tree; the claim map and the name routing (canonical() -> <main>/.clones/<kebab>) in the same file are R0's
      research: rendering
- [ ] T77 step 11, author's old shape left by R-T1 (476 T26): rust/gate/crates/author/src/claim.rs's collect still scans <mirror>/.clones/ beside .worktrees/ (layout::CLONES, its 'a root outside .clones/' comment, its 'clones=' source label), and author/src/trial/tests.rs's a_trial_claims_its_number_and_writes_its_brief builds its tree at <m>/.clones/t, which stands on the resolver's /.clones/ cut that R0 (T72) deletes - move that world under .worktrees/ and drop the CLONES scan; lands before T72 (NOTE, from 476 T02 45791da7e7: also drop the MIRROR refusal's "(or your session clone under <m>/.clones/)" part and its test assertion)
      research: rendering
- [ ] T78 make switches' tiers heading still says 'the clone's dev/switches.json' (rust/guard/shared/src/tiers.rs line 619, asserted by rust/gate/crates/ci/src/ci/switches/tests.rs line 248): reword to the switch home, the coordinator's tree, with its test - found by T29
      research: rendering
- [ ] T80 step 11 old-shape leftover found by 476 T04: rust/guard/shared/src/builder_pool.rs across() (lines ~331-357) still walks <checkout>/.clones/* and its comments name them, because its callers still pass the .clones path; no unit (T13 or R0) owns this file's code - switch the last caller and drop the walk once R0 lands
      research: rendering
- [ ] T79 the measure crate's session-clone log readers (rust/gate/crates/measure/src/measure/events.rs CLONES, event_logs and lines_of; audit/runs.rs Runs::read; feature_report.rs Ask.clones; their callers measure.rs, task_time, where_time, tier_counts and land's closing_report) still read each repository under /diagram/.clones/<name>, none standing since 463 step 13 (that directory holds only dot entries and RESEARCH-CLAIMS.md, 2026-12-06): drop the clones parameter and read the root's common directory alone, before R0 - found by T39
      research: rendering
- [ ] T81 step 11, owed's answer stores left by R-T17 (476 T42): rust/gate/crates/owed/src/record/owed/answers.rs siblings_given (~lines 413-438) still walks <checkout>/.clones/ (layout::CLONES) for other session clones' stores and adopt() copies their answers, and its Shape::Clone arm stands on layout.rs's old shape; no session clone stands since 463 step 13, so the walk finds none in the new layout - drop sibling_stores/siblings_given/adopt (and their cases in owed/tests.rs and tests/layout.rs) or keep them named a migration aid; lands before T72 (R0)
      research: rendering
- [ ] T83 step 11 old-shape wording left by 476 T05 in rust/guard/shared/src/tree/verdict.rs: explain()'s clone-unresolved lines (a claim under .clones/.session-clones, work in .clones/<kebab-name>), clone-missing's 'git clone <main> <clone>', the None placeholder '<your clone under .clones/>' (pinned by tree/tests.rs) and context_line's/explain's 'your clone' words describe the routing R0 (T72) retires - reword them with or after R0's routing change, the main-tree-hooks suite's messages re-reviewed
      research: rendering
- [ ] T84 step 11 old-shape test paths outside 476 T05's held files: rust/guard/shared/src/tree/py_c/tests.rs (lines 7, 35) and rust/guard/shared/src/tree/program/tests.rs (lines 321, 361, 368) walk recorded commands naming /diagram/.clones/diagram-<name> clones, classed 'clone' only through TREE_DIRS' layout::CLONES arm - move them to /diagram/.worktrees/<role> or keep them as dated replays, before any change drops CLONES from TREE_DIRS (tree/class.rs)
      research: rendering
- [ ] T82 (lands before T72) the land crate's test worlds no step-11 unit owns read the old shape: under R0 simulated (layout.rs's Clone arms panicking, 476 T32's census, its patch l7r-reports/476-T32-r0-sim.patch in the git common directory) 27 tests fail in rust/gate/crates/land/src/land/{file_staged (22), carry_done (1), fast_track (2), backup (1), inproc (1)}/tests - each world writes no coordinator entry, so the switch home and the carry tree fall back to the common directory's parent; build them in the new shape (T32's land/tests/layout.rs coordinator() is the fixture's; hand_in's 106 are T33's)
      research: rendering
- [ ] T85 step 11, measure test worlds no unit owns, left by R-T16 (476 T41): 17 tests build an old-shape world (a plain root/.git, no coordinator in the registry) and reach T41's seams task_time::repos and tool_yield::records::git_dirs - task_time/progress/tests.rs and tests/{live,paged}.rs (14), task_time/held.rs's tests (1), tool_yield.rs's tests (2); a probe asserting Shape::Layout at those seams reddens exactly these 17; name the coordinator in each world (crate::layout_world::coordinator_of) before T72 (R0)
      research: rendering
- [ ] T86 step 11 old-shape test worlds in the task crate no unit owns, left by 476 T48: under T48's probe (builder_tree.rs pool() asserting Shape::Layout) 102 tests outside the unit and T49/T50 still build the today's-clone world (builder_tree::tests::world, crate::tests::repo) - builder_brief/tests (28), builder_queue/tests (23), pool_hold/tests (4), builder_tree/pushed/tests (2), tests::the_binary_s_three_verbs_are_dispatched (1), and builder_tree/layout/{tests 8, trees 9, park 15, cutover 8, cutover/restore 4} (the layout-move tool's own, some cases moving FROM the old shape by design); move each to builder_tree::tests::layout_world (476 T48) or keep it as the migration's dated case, before R0
      research: rendering
- [ ] T87 Makefile's comments and help lines still say 'the clone' for the coordinator's tree or the repository (about 15 lines: 153, 190-193, 288, 494, 509, 522, 769, 806-808, 839, 956, 1423, 1560-1563, hooks-test's 'a commit or branch of this clone'); reword to the develop branch layout's words, the --clone flag names left (found by 476 T54)
      research: rendering
- [ ] T88 step 11: tests/hooks/test-l7r-gate.5.sh's sections 10-13 (tool-source.sh refresh and check, 464 T62/T71) build their world as a plain repo $TMP/clone with no registry naming a coordinator - the old shape by D3; build it in the new shape (a checkout, the coordinator's tree under .worktrees/, registered) with or after R-S3 (T56, tool-source.sh's unit); no R-X unit names the shard (found by 476 T55)
      research: rendering
- [ ] T89 step 11: task-add's refusals still name the coordinator's tree 'the clone' as they print - rust/gate/crates/task/src/task_add/held.rs line 49 ('the session files it from the clone <tree>') and released.rs line 50 ('or from the clone: make task-add ... in <tree>'), with their module docs (held.rs 10, released.rs 25, 30) and the pins in task_add/tests/released.rs; the tree named is Layout::coordinator(), so say the coordinator's tree (left by 476 T50, tests-only unit)
      research: rendering
- [ ] T90 scripts/state-sync.sh still names its unit 'the clone' (usage '[<clone name>]', header 'PER-CLONE TOOLING STATE', the log line's 'clone' field read by dev/audits/tooling-state.md, about 15 comment lines): reword to the coordinator's tree and the branch name, the log field kept or renamed with its reader - found by T57, which reworded only the both-shapes lines (lands after T61, which rebuilds tests/hooks/test-state-sync.sh)
      research: rendering
- [ ] T91 record merge-answers' wording names its retired caller: rust/gate/crates/record/src/record/merge_answers.rs line 1's doc (a queue's answers at pull-queue.sh's pull) and its usage '<queue-clone> <root>' (line 128), and rust/gate/crates/record/src/lib.rs line 2 - since 476 T59 its one caller is scripts/state-sync.sh's restore (line 124), so the doc and usage say a tree or fetched store, not a queue clone
      research: rendering
- [ ] T92 [blocking] [bugfix] builder-tree handed a ROLE tree to a builder: at 18:59:58Z make builder-brief T=T65 F=476 held /diagram/.worktrees/review (the map reviews' tree, docs/worktrees.md's table) for 476 T65 and prewarmed it; the session released it at 19:01:08Z. The pool's registry (/diagram/.git/builder-pool.json) carries review and pages as free entries beside b1-b6, so make builder-trees counts '8 of 5' and the handout takes either when it is the first free. Only b<N> trees (plus the reserved coordinator, check and land entries) may be handed out: the handout must refuse a tree whose name is a role (review, pages, tooling), and the registry should not list review or pages as pool trees (find what adopted them - pages since 2026-12-02T16:35:39Z). Red-first: a registry with a free review entry first must hand out b<N>
      research: rendering
- [ ] T93 pair guard's fallback disclosure names the old shape's remedy: rust/guard/src/guards/pair_hooks/review.rs line 175 says a session's clone could not be resolved (an unnamed session, or a clone claimed but never created) and tells it to /rename the session or run from its clone - in the develop branch layout a named session resolves by the registry's coordinator tree, so the residual is an unnamed session or a registered coordinator tree that does not exist, and /rename is no remedy; reword it (one string, pinned by tests/hooks/test-pair-hooks.sh case_15's 'names the remedy' grep for rename, which moves with it) and give it its guard-messages review
      research: rendering
- [ ] T94 scripts/hooks/lib/tool-source.sh's old-shape arms untested since T69: tools_holds' layout-parked-pending marker arm (its parked-clone case removed from tests/hooks/test-l7r-gate.4.sh) and tools_clone_of's common-directory's-parent fallback (a silent registry; only test-l7r-gate.4.sh case 9's coordinator-beside-a-task case reaches it) - drop with R0's layout.rs old arm, which tool-source.sh mirrors
      research: rendering
