# 472-measurement-trials-perf - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T08 [perf] [benefit: 0.5 min/day, its line's 2026-11-29 tails (apply 8-13 s, keep 5-16 s, 2 of 136 hand-in lines, 462 T604)] (462 T614) read a day of the hand-in's apply:<part> and keep:<part> lines (462 T604) in make task-time's hand-in table and cut the part behind apply's 8-13 s and keep's 5-16 s tails of 2026-11-29 (134/136 lines, medians 0.6/0.7 s): rust/gate/crates/land/src/land/hand_in.rs scratched/placed, rust/gate/crates/task/src/builder_done.rs kept_in; keep's long ones ran at CPU pressure median 31% against 3% for its sub-second ones, apply's longest four at 1-3%; a lead: Found::sweep's git ls-files -o walks every untracked directory, 0.22 s idle against 0.07 s with --directory
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
