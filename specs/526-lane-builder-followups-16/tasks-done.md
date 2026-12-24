# 526-lane-builder-followups-16 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T11 [blocking] [bugfix] [kind: local/tooling] a change whose repair stands on develop holds promotion for ever: lane_tier/src/snapshot/waits.rs later() passes over a repair that was itself ejected, though no revert of it was made and develop holds it (97a933c358 / r711's 8ee807abfa, 2026-12-24 12:00-12:22 PM ET, lifted by make repair-moot C=) - a repair never reverted that develop holds answers
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T12 [perf] [kind: speed/tooling] [benefit: 82 min/day, tool-rebuilds measurement 2026-12-24] the kept tools are not rebuilt for a move that changes only comments and tests: the comment-only shortcut (scripts/hooks/lib/tool-source.sh, tool-refresh.sh) compares test files and the test-only crate held_git too, so 31 of 96 develop compiles in 36 hours, 123 minutes, gave the same program; compare what the binary compiles
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T30 [kind: docs/tooling] RESEARCH_CLAIMS_CHECKED: two passages of docs/process/RESEARCH_CLAIMS_CHECKED/why.md put right, as the round arbiter's accept in 524 T45's close-out ordered: (1) every_decision_claimed, the sentence opening 'The push asks it of each', read against what the push does now and corrected: it does not say that a malformed module-level claim passes the push where the file's units hold another claim (the code fault is 526 T28); (2) known_drift_recorded: the reason an accepted drift whose claim names an open task is still recorded, looked for in the sources the directory cites and added with its source, else the page says no source gives one
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
