# 526-lane-builder-followups-16 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T11 [blocking] [bugfix] [kind: local/tooling] a change whose repair stands on develop holds promotion for ever: lane_tier/src/snapshot/waits.rs later() passes over a repair that was itself ejected, though no revert of it was made and develop holds it (97a933c358 / r711's 8ee807abfa, 2026-12-24 12:00-12:22 PM ET, lifted by make repair-moot C=) - a repair never reverted that develop holds answers
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T12 [perf] [kind: speed/tooling] [benefit: 82 min/day, tool-rebuilds measurement 2026-12-24] the kept tools are not rebuilt for a move that changes only comments and tests: the comment-only shortcut (scripts/hooks/lib/tool-source.sh, tool-refresh.sh) compares test files and the test-only crate held_git too, so 31 of 96 develop compiles in 36 hours, 123 minutes, gave the same program; compare what the binary compiles
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T27 [bugfix] [kind: local/tooling] a hand-in waiting on an ejected change is not freed by the repair of that change's ejected repair: lane_tier/src/snapshot/waits.rs later() reads the first repair entry alone, so where r<n>'s own repair, keyed main r<n>, was ejected and mended by one keyed main r<m>, neither shares a task nor answers r<n>, and the dependent waits until make repair-moot; the bisection's repaired() misses it the same way; read in the code by 526 T11, the shape stands 4 times in the pool's log (r326, r602, r674, r711), no wait of it observed
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T30 [kind: docs/tooling] RESEARCH_CLAIMS_CHECKED: two passages of docs/process/RESEARCH_CLAIMS_CHECKED/why.md put right, as the round arbiter's accept in 524 T45's close-out ordered: (1) every_decision_claimed, the sentence opening 'The push asks it of each', read against what the push does now and corrected: it does not say that a malformed module-level claim passes the push where the file's units hold another claim (the code fault is 526 T28); (2) known_drift_recorded: the reason an accepted drift whose claim names an open task is still recorded, looked for in the sources the directory cites and added with its source, else the page says no source gives one
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T36 [kind: docs/tooling] REVIEW_ON_GREEN_GATE: docs/process/REVIEW_ON_GREEN_GATE/history.md weighs the exception red_voids now states, a SCOPE=change verdict on a red gate recorded as given and not carried (the arbiter's accept in 524 T51's close-out, for history_on_change and scope_and_reason): name the commit that brought it in (scoped.rs begins at 22eb592bad, 451 T198 T199 T200, 2026-11-23; confirm the gate clause came with it) with the reason it gives, or that no reason is recorded, and say in the card what SCOPE=change marks
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
