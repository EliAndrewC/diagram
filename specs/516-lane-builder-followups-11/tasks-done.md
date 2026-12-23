# 516-lane-builder-followups-11 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T26 [blocking] [kind: speed/tooling] [benefit: 620 min/day, 632 foreground calls of make decide (417, 432 min) and make plan-delta (215, 189 min) in builders' transcripts over the 24 h to 2026-12-23 16:00Z, each call's wall, whatever else stood in the command with it] make decide and make plan-delta answer a builder in seconds: they read and lint text, yet a call takes a median of half a minute, in the foreground, the builder waiting (RN-243). Find where the time goes (a wait for a build of the tree's own gate is the first suspect, as in 516 T21) and remove it; the plan review itself stays in the builder
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
