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
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T370 [kind: speed/tooling] make builder-status takes 4.4 to 11.3 s on its own work with the coordinator's guard fresh (scripts/hooks/l7r-guard.sh --builder-status on the newest ~/.claude/projects/-diagram/*.jsonl, 6 runs, load 17-30, 2026-12-10, 477 T361), and make scratch-sweep DRY=1 3.0 to 62.9 s (6 runs): the coordinator waits on the command, not the launcher, once T361 removed the stale build - find where each spends it
      research: rendering
- [ ] T372 [kind: local/tooling] the fast track's archive index merge (rust/gate/crates/land/src/land/fast_track/spec_files/archive_index.rs, 477 T362) says and leaves a task archived on both sides (465 T05's fold) and a part of one name both sides added (465 T06's split), where the working-tree resolver archive::merge::resolve folds and splits them - none met on the fast track yet; give the tree merge the fold and split on blobs
      research: rendering
- [ ] T374 [kind: speed/tooling] T371 left: repairs::open_in's per-entry passes over the pool's done lines - 271,041 Value lookups (73M of its 165M instructions, callgrind 2026-12-10 after T371) from the later-hand-in, own-commit and repair_of scans an entry; index the done lines once by repair, commit and task, rust/guard/shared/src/builder_queue/repairs.rs
      research: rendering
- [ ] T375 [kind: speed/tooling] T371 left: the ranking's spec-side readings in the free-tree Stop - gather_passed 221M, set_down_hooks open_where/waits/active about 270M, Reads::preload 98M, kept::write 74M of a 1.93G-instruction Stop (callgrind 2026-12-10 after T371), none log-derived; the per-feature ranking split (T346 design point 3) or their own memo, rust/guard/shared/src/builder_queue/policy/, rust/guard/shared/src/guards/set_down_hooks/
      research: rendering
- [ ] T378 [kind: speed/tooling] T377 left: the lane log's facts and the pool's done-line readers still read from the parsed kept lines each Stop - after T377 (callgrind 2026-12-10, sandbox free-tree Stop warm) lane_log::objects 183M (the lane's 8,254 kept lines and the pool's done and moot lines), repairs::offer_in 183M (open_in's done lines, beside T374), facts::facts_in 100M (Reads answered, dones, Mentions), on_main::read_from 69M (spans, Mentions); fold each over the logs' appended lines as lane_log::kept::folded keeps DoneLines (batches, Mentions, ejects by repair, take-mains, moots, answers, done entries), so the Stop parses no kept line, rust/guard/shared/src/lane_log.rs, rust/guard/shared/src/builder_queue/{repairs.rs,facts.rs,policy/on_main.rs}
      research: rendering
- [ ] T379 [kind: local/tooling] an arbiter ask filed with F=483 records its ruling, and so its open tooling fix, under 477 (the session's feature) - every 477 tick is then refused until a 483 task settles it (2026-12-10: ask:refs-json-cascade, built as 483 T12; 477 T352 refused at check-2274 and ejected from lane-396 as r452) - record the fix under the feature the ask names, or let the fix's ARBITER_FIX on another feature's task settle it
      research: rendering
- [ ] T380 [kind: local/tooling] an eject of a ticked task leaves its plan section in archive/plan-done, so its re-tick is refused 'no ### T<n> Approach block in plan.md' (2026-12-10: 477 T363 r450, T373 r451; land's eject_revert/untick.rs, 477 T354, takes back the tasks-done part only) - move the plan section back to the open plan with the untick
      research: rendering
- [ ] T381 [kind: local/tooling] specs/477-lane-builder-followups/archive/index.json lists plan-done/097-T343-T343.md among plan-done's parts but no such file exists (119 listed, 118 on disk, 2026-12-10, found by T363's repair r450) - find which merge or eject dropped the part, and have the archive check catch an index entry with no file
      research: rendering
- [ ] T382 [kind: mechanism/tooling] an eject of a change already promoted at the batch's snapshot cannot be reverted on the candidate: its tick commit archived its plan section, so a revert conflicts there (2026-12-10 lane-395, r451: 26cfc349ab's revert on 9086c51053 rename/delete plan/23-t373.md, modify/delete archive/plan-done/118-T373-T373.md, content plan.md; staging's ea0b5de086 conflicts in archive/INDEX.md and index.json; 13 tasks of 477 and 483 T11 held out) - form the eject's revert with the tick's archive moves undone, or skip ticked changes, in the lane's eject (rust/gate)
      research: rendering
- [ ] T383 [kind: local/tooling] specs/477-lane-builder-followups/archive/plan-done carries ten duplicated part numbers (040 041 042 043 102 112 113 114 116 119, e.g. 119-T363-T363.md and 119-T377-T377.md; 117 files, 2026-12-10, found by T373's repair r451) - find which tick or merge numbers a part already taken and renumber or make the tick's numbering read the files on disk
      research: rendering
- [ ] T387 [kind: mechanism/tooling] the set-down idle check (SESSION_SET_DOWN_CHECKED, rust/guard/shared/src/guards/set_down_hooks/idle.rs, IDLE_SECS 300 s) did not move the coordinator in about 15 hours idle from 2026-12-11 ~12:50Z with owed #234 open (477 T385's report) - find why it said nothing, or whether a coordinator is outside its reach, and fix it
      research: rendering
- [ ] T388 [kind: local/tooling] make plan-delta and the tick disagree on what a plan owes (2026-12-12: 483 T17, built inside 483 T15's repair r457 with 'Built here: T17'; make tick refuses 'no current CLEAR review ... 2 block(s) changed: ### T17, ### T17 Approach' and part A item 12 unanswered, while make plan-delta F=483 on develop and staging both say no block is owed) - one reader of what is owed for both, and a task built inside another's section ticks by that section (plan's inside.rs, 451 T307); NARROWED 2026-12-12: its recorded case was caused by the bold Built-here field inside.rs did not read, fixed by 483 T27 (166c67372b) - what is left is the ask that plan-delta and the tick read what is owed through one reader
      research: rendering
- [ ] T391 [kind: speed/tooling] T389's after-measurement: the first three spec-cycles run with REQUEST_AT=<START> (.claude/agents/spec-cycle.md) - their rounds, minutes (the l7r-spec-cycle/<feature>-r<n>-* write times) and the reply's later-words clause, against 483 T29-T31's before (request.md moved 4 times mid-run, widened to T32/T33 at round 2, 5 rounds, replies 07:01-07:44 on 2026-12-12)
      research: rendering
- [ ] T392 [kind: docs/tooling] a process ident for the spec-cycle's ask frozen at its start (477 T389), replacing the PROCESS: GUESS citations on REQUEST_AT in rust/guard/src/guards/review_round_hooks.rs and .claude/agents/spec-cycle.md, spec-amend.md, spec-fidelity.md, spec-fidelity-verify.md (CONCERN_FITS_EXISTING_IDENT or CONCERN_NEEDS_OWN_IDENT to rule which)
      research: rendering
- [ ] T396 [kind: local/tooling] make builder-brief gives a lane integrate repair of develop's own commits 'F=main' (2026-12-12, r461), which the plan steps refuse; the builder put its section into 477 by hand - name the feature whose task's commit the reds trace to, or a form the plan steps take
      research: rendering
- [ ] T404 [kind: mechanism/tooling] a soft cap's pool pause (make pool-pause SOFT_CAP=1, 477 T401) lifts only when the account's cap is raised above the 7-day figure it was made at, never when the week resets: past seven_day_resets_at the figure falls to the new week's and the hook's wind-down stops (usage_cap._live_pct reads a reset week as no reading), but the pause stands until make pool-resume; record the week's seven_day_resets_at with the pause and lift it past that time too, said once as the raise is - rust/guard/shared/src/pool_hold/soft_cap.rs (raised), rust/gate/crates/task/src/pool_hold.rs (soft_cap)
      research: rendering
- [ ] T398a from 477 T400: the pool's pause no longer silences the wake layers (pool_idle_hooks.rs: the pool and hold rules alone), so the watchdog asks its conditions under a pause too; a session the GM stopped answers it as it answers the Stop, LANE_WAIT_OK naming his stop (folded into T398 late, b4 held T398: kept open at its tick, 477 T37)
      research: rendering
- [ ] T402 [kind: local/tooling] two make builder-checks in one tree deadlock on its cargo target lock (477 T397's build half, 2026-12-12, tree b5): run A (pid 3216347) in its test --dependents step waited on run B's test (pid 3528395) while B waited on A's l7r-rust test --dependents (pid 3613650), both printing 'waiting N s for ~/.cache/l7r-cargo-target/b5' 8+ minutes until killed by hand; the target lock is taken per step, not for the run - hold it for the whole run, or refuse a second run in the tree naming the first
      research: rendering
- [ ] T405 [kind: local/tooling] the no-poll notice for a backgrounded conditional wait (477 T397, key cd591f2bc3ef339e) failed message-check on BREVITY: cut 'Spend the turn on the next thing.' - its wording: 'Your conditional wait was backgrounded (run_in_background); a notice wakes you when its condition holds, at once if it already does.'
      research: rendering
- [ ] T406 [kind: mechanism/tooling] the staged hand-in's audit-register delta check (474 T40, rust/gate/crates/land/src/land/hand_in/audit_register.rs) let 477 T401 through: its builder-done at 2026-12-12T17:07:58Z (builder-pool.log, base staged, commit 4f10ca6fd7) handed in, yet l7r-gate check audit-register --range 15a612a074 4f10ca6fd7 refuses the new numeric constant DEFAULT_CAP (rust/guard/shared/src/pool_hold/soft_cap.rs) and the lane's push-checks refused batch lane-429 on it (r468, ejected) - find why the hand-in's run cleared it (its base, its tool, or its tree read) and pin it with a hand-in test that refuses a new threshold constant
      research: rendering
- [ ] T407 [kind: speed/tooling] the GM's four cuts (2026-12-12, 483 request.md): a builder waits out a fixed 160 s timer (timeout 160 tail, make wait-reply's ceiling) after its plan review has already replied - 2 min idle twice in one trial (2026-12-12, 483 T33 conversion and fix round 1, measured from their transcripts) - wait on the reply itself
      research: rendering
- [ ] T412 [kind: mechanism/tooling] the plan review's bundle (make plan-delta, make decide) carries only its own feature's request.md, so a block answering another feature's GM words (477 T410 cites 483 request.md, the GM's four cuts of 2026-12-12) left the reviewer to read 483 request.md outside the bundle (observed 2026-12-12, method: T410's plan review reply) - put the request a block's heading names into the bundle
      research: rendering
- [ ] T411 [kind: structural/tooling] the md-size bar stalls the lane on files that only grow by appending (RN-190; at least seven stalls 2026-12-10 to -12, each a repair or hand split and a lane round): every rolling-series file (request.md, plan.md, tasks.md, a row-index CLAUDE.md) is rolled over where it is written - make task-add, make file-staged, a builder's hand-in and the lane's own landing roll it with the existing tools instead of refusing - and a non-rolling .md over the bar is refused at commit time in the writer's tree, never first at the lane
      research: rendering
- [ ] T414 [kind: local/tooling] the plan review's bundle (make plan-delta, make decide) holds only its own feature's request.md, so a task filed from another feature's request (477 T408 from 483's request.md, the GM's four cuts of 2026-12-12) was reviewed without the GM's words - the reviewer said so on 2026-12-12; pull in the request a block or task line cites
      research: rendering
- [ ] T415 [kind: mechanism/tooling] make file-staged judges the reviewer notes' coverage (rust/gate/crates/land/src/land/file_staged.rs filed(), coverage::refusals) on the merged commit BEFORE held::without drops a held-back feature directory, so a note pointing into it lands dangling: check-2409 and check-2411 both red on docs/process/reviewer-notes/part-15.md:60, RN-190 pointing at specs/485-task-procedures-by-kind/request.md (485 held back), ejected twice (repair r471) - judge the commit staging actually moves to, after the hold-back, and hold back (or refuse naming) a note or ledger row whose pointer reaches a held-back directory
      research: rendering
- [ ] T416 [kind: structural/tooling] the run list dispatched without the coordinator (RN-191; the GM, 2026-12-12): the lane's runner, which already dispatches its own fix-up builders, briefs and dispatches the run list's next task as a tree frees, so a builder's finish wakes the coordinator only when its report owes the session something (a FOR THE SESSION item, a refusal, a GM question, a filed follow-up to place) or the run list is done or has landed on develop and main (one summary wake); measure the coordinator's wakes per landed task before and after
      research: rendering
- [ ] T413 [kind: mechanism/tooling] a builder's fixed sleep while its plan review is unanswered is told by rule alone (scripts/container/builder/common.md FOREGROUND, the brief's Long runs line, 477 T407): over 151 plan reviews to 2026-12-12, 48 fixed sleeps (timeout 170 tail -f /dev/null, sleep 150, tail --pid=$$) outlasted the reply, 4,636 s idle - a builder guard (builder_confine_hooks) naming make wait-reply FORM=plan-review on a Bash call that only sleeps while the builder's plan-review dispatch has no reply
      research: rendering
- [ ] T417 [kind: local/tooling] the status line's head reads '<Y> / <X> builders active' in place of '<X> build slots' (the GM, 2026-12-12: 'instead of X build slots, it will say Y / X builders active'): Y the builders working now (trees held by a live builder, the runner's repairs included), X the count it reads today (l7r_shared::builder_queue::builders); rust/gate/crates/lane/src/segment.rs slots(), its tests segment/tests/slots.rs, the doc comment's example and 470 T150/T155's history kept
      research: rendering
      research: rendering
- [ ] T425 [kind: local/tooling] a builder tree whose base (develop) lacks a sibling task's plan-review.json, still on staging, judges every changed plan block fresh (485 T02, 2026-12-12: 9 blocks judged, not 2; BLOCKED round 1 on D3-D6, plan decisions not its own, one plan amendment and a resume to clear) - make plan-delta reads staging's plan-review.json verdicts for blocks whose hashes match, as it reads its own
      research: rendering
- [ ] T426 [kind: local/tooling] an integrate repair superseded by a later one stays open and wakes the session every 30 minutes as 'owed with no builder' (r476, 2026-12-12 21:40: main into staging on segment/active.rs; r477 at 21:44 names the same unit and more, owned by the correctness tier's runner) - close an integrate repair whose units a later open one of the same kind covers, and offer neither to the session while the runner owns the later
      research: rendering
- [ ] T427 [kind: mechanism/tooling] make file-staged stops on plan.md/tasks.md conflicts where both sides only appended task stubs (### T<n> sections, task lines) - four hand merges by the session on 2026-12-12 (CARRY_HERE_OK, about 10 min each, one of which dropped a plan amendment's text until a three-way redo): resolve an append-only stub conflict by keeping both sides' sections and lines in task order, and stop only on a changed hunk
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
