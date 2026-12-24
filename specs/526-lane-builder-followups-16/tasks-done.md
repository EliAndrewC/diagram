# 526-lane-builder-followups-16 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T11 [blocking] [bugfix] [kind: local/tooling] a change whose repair stands on develop holds promotion for ever: lane_tier/src/snapshot/waits.rs later() passes over a repair that was itself ejected, though no revert of it was made and develop holds it (97a933c358 / r711's 8ee807abfa, 2026-12-24 12:00-12:22 PM ET, lifted by make repair-moot C=) - a repair never reverted that develop holds answers
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
