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
- [ ] T386 [kind: local/tooling] the builder-brief guard reads a Notes line that merely names another task (a case, a report, a waiting decision) as 'build on another task's commit' - three refusals on 2026-12-10/11 (477 T343's brief, 483 T11's r448, 477 T384 twice), each re-sent with reworded notes or BUILDER_BRIEF_OK - refuse only a line that asks the builder to check out, merge, cherry-pick or build on a named commit or task branch
      research: rendering
- [ ] T387 [kind: mechanism/tooling] the set-down idle check (SESSION_SET_DOWN_CHECKED, rust/guard/shared/src/guards/set_down_hooks/idle.rs, IDLE_SECS 300 s) did not move the coordinator in about 15 hours idle from 2026-12-11 ~12:50Z with owed #234 open (477 T385's report) - find why it said nothing, or whether a coordinator is outside its reach, and fix it
      research: rendering
- [ ] T388 [kind: local/tooling] make plan-delta and the tick disagree on what a plan owes (2026-12-12: 483 T17, built inside 483 T15's repair r457 with 'Built here: T17'; make tick refuses 'no current CLEAR review ... 2 block(s) changed: ### T17, ### T17 Approach' and part A item 12 unanswered, while make plan-delta F=483 on develop and staging both say no block is owed) - one reader of what is owed for both, and a task built inside another's section ticks by that section (plan's inside.rs, 451 T307); NARROWED 2026-12-12: its recorded case was caused by the bold Built-here field inside.rs did not read, fixed by 483 T27 (166c67372b) - what is left is the ask that plan-delta and the tick read what is owed through one reader
      research: rendering
- [ ] T390 [kind: speed/tooling] the spec-cycle keeps one spec-amend agent across rounds (RN-187; the GM, 2026-12-12): a later round resumes the round-1 drafting agent with its context (SendMessage to its id) instead of a fresh agent re-reading request.md, spec.md and plan.md - each fresh round took 5-6 minutes of drafting (2026-12-12, /diagram/.git/l7r-spec-cycle/483-t29-* write times); options weighed in the plan section (resume, a fresh agent given only the verdict and diff, as now), with the fallback when the agent cannot be resumed, measured before and after
      research: rendering
- [ ] T391 [kind: speed/tooling] T389's after-measurement: the first three spec-cycles run with REQUEST_AT=<START> (.claude/agents/spec-cycle.md) - their rounds, minutes (the l7r-spec-cycle/<feature>-r<n>-* write times) and the reply's later-words clause, against 483 T29-T31's before (request.md moved 4 times mid-run, widened to T32/T33 at round 2, 5 rounds, replies 07:01-07:44 on 2026-12-12)
      research: rendering
- [ ] T392 [kind: docs/tooling] a process ident for the spec-cycle's ask frozen at its start (477 T389), replacing the PROCESS: GUESS citations on REQUEST_AT in rust/guard/src/guards/review_round_hooks.rs and .claude/agents/spec-cycle.md, spec-amend.md, spec-fidelity.md, spec-fidelity-verify.md (CONCERN_FITS_EXISTING_IDENT or CONCERN_NEEDS_OWN_IDENT to rule which)
      research: rendering
- [ ] T393 [kind: local/tooling] make task-add's next id read from staging's tasks.md too: since 477 T355 a filing never moves the coordinator's tree to staging's tip (rust/gate/crates/land/src/land/file_staged.rs), so the tree sees a builder's filed ids only once develop takes them and its sync-in merges develop; a task-add in the tree can take an id staging already holds, and the next make file-staged stops on taken_ids (rust/gate/crates/task/src/task_add.rs, THE ID)
      research: rendering
- [ ] T394 [kind: local/tooling] land --file-onto-staging (file_staged.rs's file_from, a develop handout's door) files the clone's HEAD without merging the clone's kept ref refs/worktree/l7r-file-staged-kept (477 T355's kept_ref.rs) first, so after a held filing the clone's next round on a file filed beside the held directory stops there as before 477 T44 - make file-staged, which merges the ref, then files it; merge the ref in file_from too
      research: rendering
- [ ] T395 [kind: local/tooling] land --file-onto-staging (file_staged.rs's file_from, a develop handout's door) files the clone's HEAD with no refs.json regeneration: 483 T32's process_refs::filed hooks make file-staged and COMMITTED=1 alone, so a clone spec-cycle commit touching a new-layout ident's naming files reaches staging through the handout with its docs/process/<IDENT>/refs.json stale until the landing's first pass regenerates it (rust/gate/crates/land/src/land/process_refs.rs, file_staged.rs)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
