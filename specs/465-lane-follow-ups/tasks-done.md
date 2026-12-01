# 465-lane-follow-ups - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T01 (moved from 464 T174 by the GM's words of 2026-12-01) [bugfix] the lane crate's cover is red on develop 589f4c3ac5 beyond lane-45's f81 ten (make crate-checks CRATE=rust/gate/crates/lane, 2026-12-01): rust/gate/crates/lane/src/snapshot/direct.rs 246-248, 265, 307 - 464 T161's settle, undo and forget error arms, which need an injected failure; and wake.rs 473, the heartbeat's continue, which 464 T169 (in flight) moves into the None arm - reach them with tests or the next batch touching the lane crate goes red on its cover
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (lane-50), no gate
- [x] T02 (moved from 464 T176 by the GM's words of 2026-12-01) the lane crate's coverage beyond T172's ten lines: at d6ce453a49 make crate-checks CRATE=rust/gate/crates/lane also listed runner/run/snapshot/alone.rs 100,208,233 (464 T163), snapshot/direct.rs 246,247,248,265,307 and wake.rs 473 as lines no test reaches (measured before 4c6391a8c5; re-run cover on staging, reach what is still listed)
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (lane-50), no gate
- [x] T03 lane-48's tier review findings f83 and f84 (edge, .git/l7r-lane/reviews/lane-48.reply.md, on 464 T163's alone batch): the batch ended superseded at ~04:40Z 2026-12-01 and its fix-up r86 was stopped unhanded - its work toward both is saved as .git/l7r-handoffs/r86-f83-f84.patch (10 files, alone.rs, filings.rs, the heartbeat test); start from it, red-first, and name each finding's outcome
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (lane-50), no gate
- [x] T09 tick 464 T71 and T130 once 465 T04's change is on origin/main: their hand-in was ejected and answered by integrate repair r75 (7a4c2848d7, on main), and 465 T04 lets a landed or answered integrate repair release its tasks' ticks - the tick split out of T04's line by lane-50's fix-up r88 (review f85)
      research: rendering
      verify: DONE. 464 T71 and T130 ticked, released by 465 T04 (e109f54a26, on origin/main)
- [x] T04 [bugfix] a task whose hand-in was ejected and then answered by an INTEGRATE repair can never be ticked: make tick refuses 464 T71 and T130 ('ejected by the lane ... ticked only by its repair r75's hand-in landing') though r75's integrate commit 7a4c2848d7 is on origin/main and make repair-moot calls r75 answered - an integrate repair has no done ref to land; let a landed or answered repair's commit on main release its tasks' ticks. The tick of 464 T71 and T130 themselves is 465 T09 (filed for review f85), run once this change is on origin/main; T04 does not close them
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
- [x] T05 [bugfix] a task ticked on two branches archives two parts: 464 T163 was ticked by the session on staging (its hand-in d6ce453a49 on main) and by the lane's tick on main, leaving archive parts 028 and 036, so T131's duplicate-id check held develop at check-387 and check-388 (2026-12-01 ~05:10Z) until the session removed part 036 by hand - make tick refuses a task the other branch already ticked, or the archive merge rule (464 T133) folds two parts of one task into one
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
- [x] T06 [bugfix] the archive merge rule (464 T133, 465 T05) still leaves a same-name part add/add conflict to the caller: two branches each adding a part of the same file name (the same next number and task range) stop the merge for a hand resolution - fold or renumber it as the rule does a numbered collision (465 T05's builder, edffe7970d)
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
- [x] T07 Flaky rustc test a_held_lock_past_the_ceiling_is_said_and_another_directory_s_is_no_wait (rust/gate/crates/rustc/src/rustc/tests/target_lock.rs:151): after drop(lock) the last wait_free said 'waited 0 s ... taking a build slot anyway', so the lock still read held; failed 1 of 2 builder-checks runs under load (r87, 2026-12-01), passed on rerun
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
