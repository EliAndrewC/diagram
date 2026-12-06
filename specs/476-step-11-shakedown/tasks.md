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

- [ ] T01 (463 T034) (carry into step 11's tasks, from 463 T164's report /diagram/.git/l7r-reports/463-T164.md: the docs/session-clones.md pointer and CLAUDE.md's 'Session clones' phrase go once step 11 rewords the guards' messages - the claude_md_quotes check will tell; the sync lock and render-runner files still under /diagram/.clones/ are named in docs/worktrees.md 'The layout' as staying until step 11 - update that bullet if step 11 or 12 moves them; from 463 T171's report: if step 11 renames the CLONE= key in coordinator_hooks.rs, .claude/agents/spec-cycle.md changes to match; from 463 T174's report: rust/gate/crates/pages/src/runner.rs's page-session prompt, scripts/pages/page-session.sh's header and the comment at rust/gate/crates/task/src/task_add/tests.rs:826 still say clone - reword to tree, as page-session-rules.md; from 463 T185's report: the lane's moot.rs gate message 'no commit this clone holds') Write step 11's tasks when step 11's precondition stands (step 13 landed - steps 12 and 13 run before step 11 since 2026-12-05, plan.md Step 12; nothing reads the parked or deleted clone, diagram-backlog and its old trees, shown by `make layout-check` - restated 2026-12-05 at the session's ruling, plan.md Step 11; the entries of /diagram/.clones/ that have a live reader - .tools/, .session-clones/, .render-sync.log, .render-sync.running, .render-sync.status, .sync.lock and RESEARCH-CLAIMS.md with its lock - left standing by step 12's job (2) until step 11, are what step 11 moves, each in the unit that moves its last reader, plan.md Step 12): units R-G1 to R-G8, R-H1 to R-H15, R-T1 to R-T28, R-S1 to R-S6, R-X1 to R-X10, and R0 last, the old shape's arms removed. Pipeline after: unchanged. Rollback: a revert (step 8's restore no longer works, step 13 having deleted the clone). Its wait on 463 T193 (step 13, unit V4) is met: T193 is ticked (463 tasks-done.md, read 2026-12-06). Each unit is filed with `make task-add F=476 SECTION=<file>`, the short section of plan.md's "The units T01 writes" (`{T}` the id), not the default stub: about 68 units add about 20K to plan.md, not about 165K.
      research: rendering
- [ ] T02 (waits: T01 lands) (463 T94) step 11, 463 T81's second part (its builder, 2026-12-01: 'its tick won't show it'): author's claim.rs 'is the MIRROR' refusal still names only the old layout's mirror; name the new layout's .worktrees/ trees in it too, when step 11 removes the old shape's arms
      research: rendering
