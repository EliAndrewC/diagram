# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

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
- [ ] T135 scripts/take-tip.sh (sync-in's take of main over the clone's uncommitted sectioned files) does not finish a merge stopped on a feature's archive by 464 T133's rule (l7r-gate land --merge-archive / l7r_shared::speckit::archive::merge::resolve); sync-in's plain pull, the push's locked pull, land-tooling's merge_main, the lane's onto_main and every take_main merge (resolve_all) do; wire it where take-tip merges, with a test on T133's case
      research: rendering
- [ ] T134 [bugfix] a repair's hand-in of an ejected change files its task lines again: the eject's revert keeps specs/ (land/eject_revert.rs), so repair r70's re-application of bc9b5655b5 (393e7566a1, git cherry-pick -n via land/carry/apply.rs, a clean text merge) added 464 T126's box a second time after T128 while the first stood (the duplicate 464 T131 now stops at file-staged and the correctness tier): drop from a carried change's specs/*/tasks.md hunks each task line the base already holds by id
      research: rendering
- [ ] T136 [bugfix] the backup push (rust/gate/crates/land/src/land/backup.rs, 461 T145) runs a bare git push with no GIT_ASKPASS token, so it depends on <git dir>/github-credentials in whichever tree swapped the branch: all 15 backup pushes of 2026-11-29 from 08:36Z failed 'could not read Username' (lane.jsonl) while every main push went through sync-with-main.sh's GIT_ASKPASS with l7r-gate github-token (codebuild_pat, which a dry-run push still accepts 2026-11-30); hand the backup push the same token as sync-with-main and state-sync do, never on a command line. Found by 464 T60
      research: rendering
- [ ] T137 [bugfix] the carry's COMMIT form (make carry, land/carry.rs carry()) still files a task line the base holds again: 464 T134's drop (land/carry/taken.rs again) runs in the no-commit form (apply.rs) alone, since a clean committed pick has already committed; run it before the commit form commits (a -n pick then its own commit, or an amend-free second pass)
      research: rendering
- [ ] T138 [blocking] [bugfix] after the lane ejects the change a tier review faulted (lane-41 attempt 1: f71 on 464 T129, ejected as r77), the batch's review stays red, so attempt 2's first pass refuses '(tier-review-red)' and the runner stops (2026-11-30 ~11:05Z, .git/l7r-lane/attempts/lane-41-2.log): a finding whose change was ejected is answered by the ejection - the batch's review state reads only findings on changes still in the batch, and an all-answered review passes
      research: rendering
