# Tasks - feature 526, 524's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T11 [blocking] [bugfix] [kind: local/tooling] a change whose repair stands on develop holds promotion for ever: lane_tier/src/snapshot/waits.rs later() passes over a repair that was itself ejected, though no revert of it was made and develop holds it (97a933c358 / r711's 8ee807abfa, 2026-12-24 12:00-12:22 PM ET, lifted by make repair-moot C=) - a repair never reverted that develop holds answers
      research: rendering
- [ ] T12 [perf] [kind: speed/tooling] [benefit: 82 min/day, tool-rebuilds measurement 2026-12-24] the kept tools are not rebuilt for a move that changes only comments and tests: the comment-only shortcut (scripts/hooks/lib/tool-source.sh, tool-refresh.sh) compares test files and the test-only crate held_git too, so 31 of 96 develop compiles in 36 hours, 123 minutes, gave the same program; compare what the binary compiles
      research: rendering
- [ ] T13 [kind: structural/tooling] the drawing programs (l7r-mode-a, hamlet) are built once, for develop, and every tree runs that copy: scripts/gates/l7r-gate.sh builds them in whichever tree runs them, with no reason written, against the rule that tools are compiled in one place (RN-259); taken up when map work resumes
      research: rendering
- [ ] T14 [kind: mechanism/tooling] task-tag takes [perf] and [benefit: <n> min/day, <source>] on a standing task's line, so a task that turns out to save time can be ranked by it (RN-256); 524 T10 and T33 are tagged by it
      research: rendering
- [ ] T15 [kind: local/tooling] git's own cleanup runs once a night and not after a commit: at its default of 6,700 loose objects it ran for 60 to 90 s after nearly every commit on 2026-12-24; gc.auto 30000 was set by hand at 12:09 PM ET and nothing in the repository carries it
      research: rendering
- [ ] T20 [bugfix] [kind: mechanism/tooling] the coordinating session writes to the GM only where something changed for them (RN-253; the GM again, 2026-12-24 1:15 PM ET: "still seems super-chatty"): (1) the Stop's line 'a make run this session started is still running' passes over a make builder-brief that the documentation launcher or the runner started, four needless turns in half an hour; (2) a background job's end that needs no act wakes no turn: its result goes to a file the half-hourly check reads
      research: rendering
