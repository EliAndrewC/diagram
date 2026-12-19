# 497-lane-builder-followups-6 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T02 [bugfix] [kind: local/tooling] make builder-next offers a task whose wait clause names two tasks still open: on 2026-12-19 at 16:27Z it offered 495 T40, whose line opens "(waits: T38, T39 land)" with both open, and the runner tried to brief it; "(waits: T37 lands)" on T38 was kept back. 495 T40, T41 and T42 stand on pool-hold meanwhile: clear those holds with this fix. The readers: the set-down rule of the scheduling policy and pool_hold/run/prioritize.rs, whose WAITS pattern does take the clause, so the two disagree. A test with both forms
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
