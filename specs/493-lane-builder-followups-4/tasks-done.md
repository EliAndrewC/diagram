# 493-lane-builder-followups-4 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T08 (moved from 477 T540) [kind: docs/tooling] the round arbiter's agent file (.claude/agents/round-arbiter.md) names no road for a ruled hand-in, so a ruling past a make builder-done refusal can still say 'commit by hand' (ask:t515-hand-in's route b, 90f1884a89, skipped the audit register's delta check; lane-474 to lane-478 landed nothing, 2026-12-14) - name make builder-done RULED=<trigger> (477 T537, hand_in/waived.rs) as that road, its what naming each file waived by path
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T36 (moved from 477 T640) [perf] [kind: local/tooling] [benefit: 60 min/day, GUESS] make queue takes 37-46 s and make builder-next 76 s (measured 2026-12-16 at load ~36 on 22 cores; user time 20 s for 477, 19 s for 483, so not the feature's size) - both run on the session's and the runner's every scheduling decision and feed the Stop hooks - profile where the time goes (whole-tree reads of every feature's tasks and queues, git calls per task) and bring each under 2 s, measured before and after
      research: rendering
      verify: DONE. already built as 05395d9301 (477 T640, on develop and staging): run-list marks read once, parts preloaded, closes cached, lands-before prefiltered, three git-start tests; under-2 s remainder filed as 477 T727 / 494 T32
