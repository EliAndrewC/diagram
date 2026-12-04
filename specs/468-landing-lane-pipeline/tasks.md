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

- [ ] T133 promote dev/measurements/2026-12-03/468-t116-owed-after/replay.py (a session transcript's hook-output firings and bytes per window: UserPromptSubmit notes, Stop holds) to a measure subcommand in rust/gate/crates/measure/ with a make target - the hand-in flagged it as the same shape as 2026-11-26/builder-brief-replay/t334-replay.py (461 T211)
      research: rendering
- [ ] T134 the after-figure of 468 T130 (pool-idle's standing over a freed tree with the same next picks, on main since 2026-12-03 13:12Z): Stop blocks over the coordinator session's next 3 h with dev/measurements/2026-12-03/468-t115-hook-cost-after/measure.py - 5 of T107's 12 after-window blocks (10:58Z-13:20Z) re-held a pick the session had passed over by POOL_IDLE_OK because a tree was freed since; T130's case, not measurable in its 3 minutes on main (found by 468 T115)
      research: rendering
- [ ] T143 [bugfix] a builder cannot close work it finds already built when that work is a feature's last open box or a lane repair: make builder-done ALREADY_BUILT= runs task-withdraw, which refuses the feature's last box (its closing check runs only on a tick, which needs the feature report) and finds no specs/main* for a repair (F=main) - 3 session hand steps on 2026-12-03 (464 T178 and 474 T51 ticked by hand with a feature report; r199 and r198 mooted by hand with make repair-moot). ALREADY_BUILT closes each itself: the last box by tick (writing the feature report), a repair by repair-moot
      research: rendering
- [ ] T146 pool-idle blocks once per task filed during a RUN whose rule holds every follow-up: 4 of the coordinator's 11 Stop blocks 2026-12-03 13:12Z-15:40Z (470 T86-T89, each answered by make pool-hold alone; 1.6 forced turns an hour) - 468 T140's pause holds filings only while the pool is paused, which also stops handouts. A hold-on-file setting (filings held as filed while handouts run) would cut them; figures dev/measurements/2026-12-04/468-t134-pool-idle-after-t130/results.md
      research: rendering
- [ ] T147 the tier review of batch lane-153: the fix-up 985cbab1c4's own finding f207 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The fallback writes `ours` back even after the checkout has succeeded. In rust/gate/crates/land/src/land/file_staged/carried.rs, if the checkout succeeds (`moved == true`) and then laid write k fails, the `put.is_err()` loop overwrites every laid file with its pre-move text. That includes files whose laid text had already been written. The clone is now at the tip, so those files undo the tip's change to them, and the returned error is only `<path>: <io error>`. Through file_staged.rs:303 it never says the clone moved. If the session commits those files, it reverts lines that another agent already filed on staging. The test said to cover a laid write, `a_file_that_cannot_be_written_is_said_and_its_edit_kept`, makes the file 0o444 before the call, so it only covers the first base write failing; the after-the-move path has no test. Fix: in the fallback, write `if moved { text } else { ours }` per file, keeping the laid text for files that already have it. Or say in the error that the clone is at `to`. Add a test that makes the second laid file unwritable only after the checkout.
      research: rendering
- [ ] T148 [bugfix] the lane's own tick of a feature's last box is refused for a missing report.md ('tick: refused - this tick would close the feature, and: <feature> has no report.md') and the lane cuts the batch there and holds the change: 2026-12-04 lane-155 cut at 471 T26, the session wrote make feature-report F=471 WRITE=1 by hand (the 3rd such hand step in two days: 474 T51, 464 T178 too). The lane (and builder-done ALREADY_BUILT, 468 T143) writes the feature report itself before a closing tick
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
