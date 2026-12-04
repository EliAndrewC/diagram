# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T147 the tier review of batch lane-153: the fix-up 985cbab1c4's own finding f207 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The fallback writes `ours` back even after the checkout has succeeded. In rust/gate/crates/land/src/land/file_staged/carried.rs, if the checkout succeeds (`moved == true`) and then laid write k fails, the `put.is_err()` loop overwrites every laid file with its pre-move text. That includes files whose laid text had already been written. The clone is now at the tip, so those files undo the tip's change to them, and the returned error is only `<path>: <io error>`. Through file_staged.rs:303 it never says the clone moved. If the session commits those files, it reverts lines that another agent already filed on staging. The test said to cover a laid write, `a_file_that_cannot_be_written_is_said_and_its_edit_kept`, makes the file 0o444 before the call, so it only covers the first base write failing; the after-the-move path has no test. Fix: in the fallback, write `if moved { text } else { ours }` per file, keeping the laid text for files that already have it. Or say in the error that the clone is at `to`. Add a test that makes the second laid file unwritable only after the checkout.
      research: rendering
- [x] T149 [bugfix] the hand-in's fix-up hold releases on any run or beside line of its attempt: `rust/gate/crates/land/src/land/hand_in/fixup/later.rs` running() treats a `run` or `beside` line naming the attempt as its end wherever it stands, not only after the last early line - r196's hand-in was refused 'its gate still runs' by a fix-up re-owed early at 15:42:46 after its attempt's beside line at 15:37:58; built in lane-147 fix-up r196 (352300657f) with its test later/tests.rs a_fix_up_owed_again_after_its_gate_ended_is_not_held_for_that_gate, filed as its own task by 472 T38 (tier review f204); the beside-file reuse edge is 472 T39 Withdrawn 2026-12-04: already built by 352300657f (lane-147 fix-up r196); filed by 472 T38 only to record the scope
      research: rendering
- [ ] T150 [bugfix] a take-main conflict in the correctness tier is filed as a repair nothing starts: 2026-12-04 06:36Z the tier's take-main of origin/main 20331648f3 conflicted in rust/gate/crates/task/src/pool_hold/tests.rs (468 T140 and T146 both added tests) and filed repair r204, which neither runner started; pool-idle offered it to the session, which briefed it by hand (a hand step; the fix took the builder 2 min). The tier's runner starts a take-main repair headless as it does its check repairs (468 T97/T98), and the lane files no integrate repair (r205) behind it while it is open
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
