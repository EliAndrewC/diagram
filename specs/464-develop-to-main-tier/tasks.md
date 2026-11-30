# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T71 the correctness tier starts the tools' refresh (scripts/hooks/lib/tool-source.sh) right after it moves develop, not at the next gate call or runner query (464 T62's candidate); take_main::verified's failure text names staging, not origin/main, for a file-staged merge; the root CLAUDE.md's stop-work sentence says make file-staged under the staged tiers (464 T61's notes)
      research: rendering
- [ ] T124 [bugfix] a tier review's scope finding that only a restated task line answers has no route: lane-34's f56 (T228's box still claimed part (3), split to 461 T232) stayed OPEN through its fix-up, whose brief forbids reopening or editing a task, and the fix-up check (lane-34-fixup.reply.md, 2026-11-30 ~07:30Z) printed no stops: line (464 T64); the session restated the box and landed by the direct route. Let the fix-up restate a task line a finding names (constitution XIV: a claim the code does not match, the behavior fine, is fixed by restating the claim), and have the check always print stops:
      research: rendering
- [ ] T130 [bugfix] under the staged tiers the prompt hook's auto sync-in merges origin/main into the coordinator's clone as a commit staging lacks, and every make builder-brief then refuses ('the clone's HEAD holds 1 commit(s) refs/heads/staging lacks') until the session runs make file-staged by hand (2026-11-30: three times, ~07:40Z, ~09:00Z, ~09:35Z): the sync files its own merge onto staging, or builder-brief does so itself before handing out
      research: rendering
- [ ] T136 [bugfix] the backup push (rust/gate/crates/land/src/land/backup.rs, 461 T145) runs a bare git push with no GIT_ASKPASS token, so it depends on <git dir>/github-credentials in whichever tree swapped the branch: all 15 backup pushes of 2026-11-29 from 08:36Z failed 'could not read Username' (lane.jsonl) while every main push went through sync-with-main.sh's GIT_ASKPASS with l7r-gate github-token (codebuild_pat, which a dry-run push still accepts 2026-11-30); hand the backup push the same token as sync-with-main and state-sync do, never on a command line. Found by 464 T60
      research: rendering
- [ ] T139 [bugfix] A repair's handout (r77, 464 T129) did not leave the ejected change applied uncommitted, though its brief said it did: the tree's base 0628c0e4bd (develop with origin/main merged in) held c6aeed6c54 committed, and the hand-in base, staging ebe2f1cb56, held it reverted. So make builder-done carried only the fix's delta, which failed to build there (lane_log::own missing), and conflicted in rust/guard/shared/src/lane_log/tests.rs. Fixed by hand with git apply --3way of c6aeed6c54. builder_tree's repair handout should check the ejected change against the hand-in base, or apply it uncommitted as the brief promises
      research: rendering
- [ ] T141 [perf] [benefit: 5 min/day, GUESS: plan-file reads and merges over files 10x their live size] a closed task's plan section moves to the archive at its tick, as its task line does: 461's plan.md is 323 KB (3,766 lines) with 4 tasks open and 464's 240 KB (3,082 lines) with 11, and 464's tasks-done.md (196 KB) is not folded into archive parts as 461's is - every plan-section, decide, plan-delta and plan review bundle reads the whole file (the GM 2026-11-30: 'since we're once again at over 100 tasks in a feature, does it make sense to retire the feature and move its open tasks to a new feature because of the size of the files?')
      research: rendering
