# Tasks - feature 474, docs, records, wording and small bugs: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 21 boxes, docs, records, wording and small bugs, renumbered T01 to T21 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 474 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `474 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling but three: 474 T05 may drop the refusal in `rust/phases/src/seat/margins.rs`, which is placement code
(`docs/reviews.md`, The declaration), or may amend 0058's drawing page; 474 T09 labels a sentence on 0222's drawing page; 474 T11
adds passages to 0140 and 0001. Every task's `research:` line is as it moved from 462. A task whose files include a HELD file
(`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs
`make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: every task but T05 changes no map feature, sheet, glyph or placement rule; T09 and T11 change research pages (0222; 0140
  and 0001) in page sessions, and T05 may amend 0058. T05 changes placement code only if it drops the refusal in
  `rust/phases/src/seat/margins.rs`; it then adds its own occasion line, naming itself, before its push (`docs/reviews.md`, The
  declaration).

## Tasks

- [ ] T18 (462 T368) (451 T368) a string that only names include_str! is read as a compiled-in path (found by T347, 2026-11-26): rust/gate/crates/rustc/src/rustc/kept.rs INCLUDE matches the macro's name inside a string literal, so rust/gate/crates/core/src/build.rs (which lists the macros as strings) gives its crate a compiled-in file named ', ' with an empty id in every test and coverage key and in the small lane's key - harmless today (an empty id never moves; T347 stopped such a path spanning lines, which had moved keys after each rebuild of the checks) but a file really compiled in through a macro written across a string would be missed the same way: read the includes from code::code_text's tokens outside string literals
      research: rendering
- [ ] T20 (462 T534) (451 T534) reviews' prereq reads the one-shot label case-sensitively where spec-lint reads it in any case: rust/gate/crates/reviews/src/reviews/prereq.rs's own ONE_SHOT is r'\bobserved \d{4}-\d{2}-\d{2}\b' where core's (rust/gate/crates/core/src/checks.rs) is (?i), so a figure labeled 'Observed 2026-11-27, method: ...' passes spec-lint and the push but is listed unresolved in a review dispatch's prerequisite check - use core's ONE_SHOT there, pinned by a test (found by 451 T519)
      research: rendering
- [ ] T21 (462 T634) the tier review of batch lane-64: the fix-up 02e4bf4fca's own finding f101 (prose, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - Two statements still describe `--touched` the old way. (1) The module doc of `rust/gate/crates/land/src/land/hand_in/spec_lint.rs`, which the commit did not touch, still says the lint runs "over the WHOLE of each spec file the work touches (`--touched`, against the base the work was applied onto, `L7R_DELTA_BASE`)". After this fix-up, `--touched` removes what `git merge-base HEAD origin/main` holds and uses `L7R_DELTA_BASE` only to pick which files count as touched. (2) The task line for 462 T629 (`specs/462-efficiency-backlog/tasks.md:261`) still says "make builder-checks runs spec-lint --delta on the spec files the hand-in touches". The code runs `--touched`, and someone who follows the line literally in a builder tree gets the develop-based removal that missed the 358 T03 case. Fix: in the module doc, say the whole of each touched file minus what main's merge base already holds in it, with `L7R_DELTA_BASE` choosing the touched files and never the base that is removed. Restate T629's line to name `--touched` and the same rule.
      research: rendering
- [ ] T32 guard-messages red on every lane batch (lanes 75, 78, 79, 80): new-file-hooks refuse 8ec2a05412ee3d7e (a new question file's RESERVED-prefix message, KEY="other") and no-branch-hooks refuse d2d76b9037ed3ce5 (464 T61's main_push.rs, its rendering carries an unmasked /tmp/l7r-hooks-suite-layout-world.sh-p*/ path) owe a message-check verdict or a masking fix; no task held them, so each batch's fix-up was named them
      research: rendering
- [ ] T35 the no-branch main-push message (main_push.rs, key d2d76b9037ed3ce5) fails message-check BREVITY: drop the path-and-task parenthetical, drop 'The correctness tier promotes them to develop, and the lane lands them on main.', shorten 'Under the tiers only the lane moves main (it lands develop's snapshot).' to 'Only the lane moves main.'
      research: rendering
- [ ] T40 the audit register's BACKFILL grew back to 9 after 474 T04 left it at 0 (make audits, 2026-12-02 at develop 28ddc42f4a): guard modules builder_confine_hooks.rs (470 T06) and spec_commit_hooks.rs (467 T44), constants GLOB_LIMIT (467 T18), HUNG_S (470 T18), MEM_LINE_DOWN_S and RESERVE_BYTES (470 T38), RACE_TRIES (468 T69), RANGE_MAX (474 T01), REPAIRS_LOCK_S (lane-72 fix-up r112) - all reached develop through hand-ins and the lane with no entry and no AUDIT_ENTRY_OK row (guard-log audit-register: escaped 2 in all), so the delta check does not run on the staged route; write their entries and make the hand-in's first pass or the correctness tier run check audit-register --delta
      research: rendering
- [ ] T43 [bugfix] rust/gate/crates/plan/src/plan/show.rs lint is red on staging (round arbiter on ask:tier-475-T02-stuck, 2026-12-02; check-668 and check-669 lint-changed): doc_markdown at line 8 and too_many_lines on show (102 of 100) - split show and mark the doc's code names, red first
      research: rendering
- [ ] T44 [blocking] carry lane-92's fix-up r140 (483bb5ccf3, refs/l7r/done/474-T39) onto staging: lane-92 superseded mid-pass (2026-12-02); make carry conflicted in rust/gate/crates/task/src/builder_tree/layout/cutover/tests.rs (463 T119/T121 since changed it on staging - keep staging's side where both pass); r140 mended plan/show.rs (doc_markdown, too_many_lines - the arbiter's third red), slot.rs coverage, the plan and task crates' compile errors and f144-f146; run its lint and coverage to green; not mended: f147 (filed apart) and 470 T55's lint reds
      research: rendering
- [ ] T45 [blocking] carry lane-93's fix-up r143 (a1e52b87a2, refs/l7r/done/474-T31) onto staging: lane-93 superseded mid-pass (2026-12-02); make carry conflicted in 5 files, rust/gate/crates/research/src/verbatim/canon.rs among them (474 T42 changed it on staging since); r143 mended research canon.rs implicit_hasher - the real root of the wide lint every crate built on research inherits - bundle helpers.rs too_many_lines and cutover/restore.rs lint and coverage (470 T58 whole, 470 T57's restore.rs and bundle items); keep 474 T42's canon.rs work and apply r143's implicit_hasher fix to it; not mended: land.rs and pull_tasks.rs coverage (470 T57's remainder)
      research: rendering
