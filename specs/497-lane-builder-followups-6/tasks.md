# Tasks - feature 497, 494's overflow at its task cap

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/02-t16-to-t18.md`
- `tasks/03-t19-to-t38.md`
- `tasks/04-t33.md`
- `tasks/05-t44-to-t69.md`
- `tasks/06-t75-to-t77.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T79 [kind: docs/tooling] 497 T76's falsifier: a day after it is on develop, the dependents' compile step of make builder-checks (check --dependents) read over every check with five or more dependents, waits counted, by steps.py in docs/records/measurements/2026-12-20/497-t76-dependents-check, beside its before (178 steps of five or more, 61,604 s, 37,595 of them waiting, over the day to 2026-12-20T09:50Z); not lower a step: back to one call a crate. One reading with T75's, the same checks' next step
      research: rendering
- [ ] T82 [bugfix] [kind: local/tooling] the wrap-up band of the context cap refuses the read-only words of an allowed step: of 54 refusals in 19 of 60 tasks over 2026-12-19 01:35Z-13:35Z, 13 named cut, 9 cat, 4 awk, 4 echo, 3 sed and 3 ls, and 3 the builder's Edit of its own plan section, which its stop point asks for (docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md, 494 T88). The band passes programs that only read (cut, cat, echo, ls, wc, sort, tr, date, sed and awk that write no file) with every redirect judged as now, and an Edit of the builder's own plan section; code edits stay refused. make wait-reply is 494 T77's. Tests: each passes, sed -i, an awk that writes and an Edit of a source file refused
      research: rendering
- [ ] T83 [bugfix] [kind: local/tooling] seven builder commands of 2026-12-19 01:35Z-13:35Z waited 120 s each on a permission prompt no one could answer and were denied, all correct work: long shell heredocs that write an edit script or a source file, in 7 of 60 tasks (docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md, 494 T88). Find what in them makes the harness ask where bypass mode is on (the commands stand in extract.py's output), and have the hook refuse that form at once naming the Write or Edit tool, or pass it
      research: rendering
- [ ] T87 [kind: local/tooling] a repair of a change promotion ejected lays back its hand-in commit alone: the ejection of 495 T77 (check-3375, 2026-12-20T11:11Z) also reverted the task's three later commits on staging, its close-out's format rounds dc1d96ab33, 2688109b0c and c414388688 (repairs r664 to r666, each ejected with r663), and the tree of r663 held the first commit's work only, so its builder laid the rest by hand. The repair's tree starts with every commit ejected with its own, in their order, and its brief names them. Red-first on that case
      research: rendering
- [ ] T89 [kind: local/tooling] the status line's promoting and its queued count say commits where validating says hand-ins: on 2026-12-20 at 11:25Z it read 26 promoting, of which 2 were finished tasks (490 T82, 497 T78), 8 task filings, 11 merges and carries and 5 an ejected change with its revert, and the GM read it as 26 tasks soon on develop. Both counts say the hand-ins a round would bring to develop, less those ejected, as validating does; a round of filings alone says so. Red-first on that snapshot's shape
      research: rendering
- [ ] T88 [kind: local/tooling] a light tree's hand-in is turned back by a row taken out of docs/settings/md-size-baseline.jsonl: 496 T14, two .md files and that one removed row, was turned back on 2026-12-20 at 07:38Z (refs/l7r/keep/496-T14-light, dc83de6c83), as a document shortened under the size bar drops its row. comments_only in rust/gate/crates/core/src/comment_form/only.rs reads rows only taken out as a document for docs/settings/process-citation-baseline.jsonl alone (BASELINE, pruned); it takes the size baseline by the same rule, a row added or changed still code
      research: rendering
- [ ] T92 [kind: structural/tooling] split l7r_gate_land (59.0k lines) and l7r_gate_task (57.4k), now the largest tool crates, by their module graphs into cohesive crates of about 10-20k lines, as 494 T35 did lane and measure: 147 and 179 commits of develop touched them in the seven days to 2026-12-20, each compiling its whole crate. First the module graphs and a replay of those commits as 494 T41's, then the cut that pays
      research: rendering
- [ ] T93 [kind: structural/tooling] (waits: T92 lands) split the tool crates still over 20k lines once land and task are done (the GM, 2026-12-20: 'We should prioritize the remaining crate splitting'): l7r_guard_run_state 41.8k, guard/shared/records 40.8k, l7r_gate_measure_time 40.0k, guard/shared/queue 36.7k, l7r_gate_checks 36.4k and l7r_gate_lane_batch 33.2k as counted on develop that day, into cohesive crates of about 10-20k lines by their module graphs. Ranked first by what a replay of the last week's commits says each cut saves, the shared guard crates weighed by their dependents; taken in that order, one hand-in a crate
      research: rendering
- [ ] T97 [kind: docs/tooling] read develop's refreshes again two days after T91 is live: whether a critical build still waits for tokens others borrowed, which a cargo keeps while it has crates ready (docs/process/audits/build-slot/part-3.md, 'A critical build grows first'; rust/gate/crates/rustc/src/rustc/slot/pool.rs). One past 5.9 min beside other builds: stop lending the critical path's two tokens
      research: rendering
- [ ] T95 [kind: local/tooling] make task-time leaves out a compile or test that outlives the call that asked it: since 489 T68 a check runs on past its call, so its build, tool-build, cover-build and test lines lie in no one run and are tied to none (rust/gate/crates/measure_time/src/measure/where_time/columns/ran.rs, tie) - over 2026-12-19 01:35Z-13:35Z about 530 lines, 1,290 min, outside the minutes, in pool trees 613.3 min of build and 418.8 of tool-build, 282 of those inside calls of the line's own target. Place them by their tree and time as 494 T89 placed the slot waits (spread, Runs placed), the compile counts with them
      research: rendering
- [ ] T99 [kind: speed/tooling] (waits: T96 lands) 497 T96's falsifier, over a working day after the ninth compiler token is on develop: the builders' builds and checks that ran under 15 s, their wait an hour and the share that waited longer than they ran, with the long builds' wait beside them, by the same scripts (p1.py to p3.py of /home/agent/.claude/jobs/dee7e504/tmp/quick, saved under docs/records/measurements), beside the before of 2026-12-20T05:25Z to 11:40Z (1,126 builds, 24 minutes an hour, 21.8%), and the samples over 9 GiB or with nine rustc live. Quick waits not lower, or long waits up: the word eight becomes the default, and the two lane tokens stop being lent instead (rust/gate/crates/rustc/src/rustc/slot/policy.rs, pool.rs, scripts/hooks/lib/build-slot.sh)
      research: rendering
- [ ] GM review (make gm-reviewed F=497) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
