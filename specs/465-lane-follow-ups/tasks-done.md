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
