# Tasks - feature 475, the layout's follow-ups: feature 463's open tasks not tied to a migration step

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 463's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 463 on 2026-12-01**: 9 boxes, renumbered T01 to T09 in 463's order (463 T76, T83, T84, T85, T106, T109, T110, T111, T124). Each names its 463 id, `(463 T<n>)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 463 box ticked with the pointer `moved to 475 T<n>`. **A bare `T<n>` in a moved line or section means 463's task of that number**; this feature's own tasks are its boxes' ids, `475 T<n>` where the two could be confused. No moved line carries a tag, a `[benefit: ...]` or a `(waits: ...)`. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (463 T76) layout::common_dir (rust/guard/shared/src/layout.rs) leaves a dangling commondir un-normalized (<tree>/../g/nowhere where event_log_hooks::common_git_dir gives <clone>/g/nowhere, pinned by event_log_hooks/tests.rs the_edges_of_a_value_and_a_path); normalize it (canonicalize the gitdir before joining commondir), then common_git_dir delegates to it for a .git file (463 T007 measured)
      research: rendering
- [ ] T02 (463 T83) scripts/container/setup-dev-env.sh has no test suite: its git-config section's main checkout, now read from l7r-gate.sh layout main-checkout with a fallback to its own tree (463 T069), runs untested in either shape; a seam to run that section alone (no apt, no sudo) and a case for each shape
      research: rendering
- [ ] T03 (463 T84) verify-gate.log's writers read where verify_wait.sh now does: scripts/gates/review-tree.sh (ln -sfn at $ROOT/.git/verify-gate.log, line 219; T070's file) and one-gate.sh's message write the link in `l7r-gate.sh layout common`, the dir T074's verify_wait.sh reads - same place in the clone, but a worktree's .git is a file in the develop branch layout; check at T070's landing, else file the writer's switch
      research: rendering
- [ ] T04 (463 T85) scripts/records-move.sh and scripts/pages/page-session.sh have no suite: make hooks-test runs only tests/hooks/test-<x>.sh of its roster (the Makefile's hooks-test list), so T073's two-shape cases for them were run by hand on a stub gate (both shapes, page-session's missing pages tree refused, exit 2) and not pinned; a suite for each, and the roster naming them, would pin them
      research: rendering
- [ ] T05 (463 T106) the claims-file guard (rust/guard/src/guards/claims_file_hooks.rs) fires on a mention: a make task-add whose quoted TITLE named the sheet's file and the word cp was refused (463 T102's builder, 2026-12-01), against the root CLAUDE.md's match invocations, not mentions; a red test of that command first, then read the sheet's path only outside a quoted argument
      research: rendering
- [ ] T06 (463 T109) coverage left red by lane-72's fix-up r112 (d76da9541d): rust/gate/crates/task's git-not-starting and tree_git_dir-error paths (builder_done.rs 358-366, builder_done/rest.rs 73-75, builder_queue.rs 542-545, builder_tree.rs 351-355/408/564-566, builder_tree/credentials.rs 26, env.rs 77-82, pushed.rs 39, lib.rs 105/114, task_start.rs 230, task_withdraw.rs 149, tick/refusal.rs 147-148) need a seam, an injectable git program, to reach
      research: rendering
- [ ] T07 (463 T110) coverage left red by lane-72's fix-up r112 (d76da9541d): lane fixup.rs 673, snapshot/review.rs 404, stream.rs 122/177/186 (let-else early returns reached only through the runner's integration worlds) and arbiter home.rs 179 (a test asserting mirror_of(root) == None still leaves the let-else return listed, unexplained)
      research: rendering
- [ ] T08 (463 T111) layout-resolver fallback closures are reached by tests only depending on where the scratch directory sits (r113's coverage reds, 2026-12-01): guard stall_watchdog_hooks/pass.rs 360, checks one_root_claude_md.rs 136, measure tool_yield/records.rs 88, reviews owed.rs 286, trials model_trial/case.rs 492 - give each a test whose tree is outside any layout
      research: rendering
- [ ] T09 (463 T124) check first: possibly done by 463 T125, which carries lane-78's fix-up r124 (02c17b77dc), whose commit covers this lint (T125's line: 'covers 463 T124'); clippy naive_bytecount red in rust/gate/crates/task/src/builder_tree/layout.rs:322 (body.iter().filter(|b| **b == b'\n').count(), 463 T115's 60ffca6a2b) fails make crate-checks CRATE=rust/gate/crates/lane at lint (seen by main r123), so its cover step never reports; use bytecount or an #[expect] with reason
      research: rendering
