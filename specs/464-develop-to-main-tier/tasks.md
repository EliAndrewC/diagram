# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T60 [bugfix] the diagram PAT's credential files vanished (2026-11-29, between ~17:00Z and 19:58Z: /diagram/.git/github-credentials and the clone's .git/github-credentials gone, the backup push failing 'could not read Username'; restored by hand into the clone's .git and each worktree's from gm-assistant's push_pat, the GM's word): find what removed them (a sweep of .git leftovers, 451 T246's leftovers.rs, the first suspect), keep github-credentials from every sweep, and copy the clone's file into each new pool worktree at its make (a linked worktree's absolute git dir is .git/worktrees/<name>, where the credential helper looks). Paths: rust/guard/src/guards/scratch_sweep_hooks/sweep/leftovers.rs, rust/gate/crates/task/src/builder_tree.rs
      research: rendering
- [ ] T69 the four process mistakes of 2026-11-29 made impossible (the GM: 'Are your process mistakes still things you need to remember not to do ... If not that should be a task'): (1) a build-half brief refused under hand-in-base staged, or its hand-in landed on staging; (2) make tick refused on main while the tiers are live, but by a landing or file-staged; (3) a measurement or record hand-in names only tasks it completes (T31, T83, T92, T148 ticked unbuilt); (4) make lane-end carries the ended batch's fix-up commit onto staging as a hand-in (three hand carries on 2026-11-29)
      research: rendering
- [ ] T71 the correctness tier starts the tools' refresh (scripts/hooks/lib/tool-source.sh) right after it moves develop, not at the next gate call or runner query (464 T62's candidate); take_main::verified's failure text names staging, not origin/main, for a file-staged merge; the root CLAUDE.md's stop-work sentence says make file-staged under the staged tiers (464 T61's notes)
      research: rendering
- [ ] T124 [bugfix] a tier review's scope finding that only a restated task line answers has no route: lane-34's f56 (T228's box still claimed part (3), split to 461 T232) stayed OPEN through its fix-up, whose brief forbids reopening or editing a task, and the fix-up check (lane-34-fixup.reply.md, 2026-11-30 ~07:30Z) printed no stops: line (464 T64); the session restated the box and landed by the direct route. Let the fix-up restate a task line a finding names (constitution XIV: a claim the code does not match, the behavior fine, is fixed by restating the claim), and have the check always print stops:
      research: rendering
- [ ] T129 a repair spanning features (464 T111) is now briefed T=T621,464:T82 F=462, but its hand-in still lands under one feature: the lane's names::tokens (rust/gate/crates/lane/src/runner/run/names.rs) passes a qualified task through bare in a one-feature set (make land F=462 T="T621 464:T82", whose groups::parse takes every task as written, so the tick looks for 464:T82 in 462's tasks.md) and prefixes it again in a mixed set (462:464:T82): read a <feature>:<task> of a hand-in as its own feature's task - its group, its tick and its done line's detail
      research: rendering
- [ ] T130 [bugfix] under the staged tiers the prompt hook's auto sync-in merges origin/main into the coordinator's clone as a commit staging lacks, and every make builder-brief then refuses ('the clone's HEAD holds 1 commit(s) refs/heads/staging lacks') until the session runs make file-staged by hand (2026-11-30: three times, ~07:40Z, ~09:00Z, ~09:35Z): the sync files its own merge onto staging, or builder-brief does so itself before handing out
      research: rendering
- [ ] T131 [bugfix] a duplicated task line (464 T126 twice in develop's snapshot 8ec3d29d88, the same box at lines 26 and 30) passed the correctness tier and was caught only by the landing gate's push-checks (spec-lint 'task id T126 is taken'), ending lane-38 with an integrate repair (r71) whose revert could not be made: run spec-lint's duplicate-id check at file-staged and the correctness tier, and find which merge duplicated the box (a tasks.md merge of two sides each adding T126's line; 461 T240's merge driver may cover it)
      research: rendering
- [ ] T132 lane-38's tier review f64 and f65 (two edge findings, landed by the direct route before a fix-up): each finding and its fix in .git/l7r-lane/reviews/lane-38.reply.md
      research: rendering
- [ ] T133 [bugfix] two ticks on two branches number their archive parts alike: the lane's tick on main (5d4de080dd, 461 T240 and T193 as tasks-done/093 and 094) and the coordinator's tick of 461 T92 on staging (093) collided in archive/INDEX.md and index.json, so no builder tree could be handed out (origin/main would not merge onto develop) until the session renumbered T92's part 095 by hand (2026-11-30 ~09:55Z): give the archive a merge rule (renumber the later side's parts, union both indexes), beside 461 T240's tasks.md merge driver
      research: rendering
- [ ] T138 [blocking] [bugfix] after the lane ejects the change a tier review faulted (lane-41 attempt 1: f71 on 464 T129, ejected as r77), the batch's review stays red, so attempt 2's first pass refuses '(tier-review-red)' and the runner stops (2026-11-30 ~11:05Z, .git/l7r-lane/attempts/lane-41-2.log): a finding whose change was ejected is answered by the ejection - the batch's review state reads only findings on changes still in the batch, and an all-answered review passes
      research: rendering
